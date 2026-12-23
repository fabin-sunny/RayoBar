//! One egress gate for HTTP. Localhost is resolved literally, never through a proxy,
//! redirect, or DNS. Cloud authorization covers one immutable request only.
use crate::Error;
use rayobar_core::config::{Ai, Privacy};
use std::path::PathBuf;
use tokio::sync::mpsc;
use url::{Host, Url};

pub type Consent = Box<dyn Fn(String, mpsc::Sender<()>) + Send + Sync>;
pub struct Network {
    pub privacy: Privacy,
    pub offline: bool,
    pub home: PathBuf,
    pub consent: Consent,
}
impl Network {
    pub fn new(ai: &Ai, home: PathBuf, consent: Consent) -> Self {
        Self {
            privacy: ai.privacy_mode,
            offline: ai.offline,
            home,
            consent,
        }
    }
    pub fn endpoint(&self, base: &str) -> Result<(Url, bool), Error> {
        if self.offline {
            return Err(Error::Privacy);
        }
        let mut url = Url::parse(base).map_err(|_| Error::Privacy)?;
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || !matches!(url.scheme(), "http" | "https")
        {
            return Err(Error::Privacy);
        }
        let local = match url.host() {
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            Some(Host::Domain("localhost")) => {
                url.set_host(Some("127.0.0.1"))
                    .map_err(|_| Error::Privacy)?;
                true
            }
            _ => false,
        };
        if !local && (url.scheme() != "https" || self.privacy == Privacy::LocalOnly) {
            return Err(Error::Privacy);
        }
        Ok((url, !local))
    }
    pub fn redact(&self, value: &str) -> String {
        let home = self.home.to_string_lossy();
        let mut clean = value.replace(home.as_ref(), "~");
        if let Some(name) = home.rsplit(['/', '\\']).next().filter(|v| !v.is_empty()) {
            clean = clean.replace(name, "[user]")
        }
        rayobar_exec::audit::redact(&clean)
    }
    pub fn redact_value(&self, value: &mut serde_json::Value) {
        use serde_json::Value;
        match value {
            Value::String(s) => *s = self.redact(s),
            Value::Object(m) => m.values_mut().for_each(|v| self.redact_value(v)),
            Value::Array(a) => a.iter_mut().for_each(|v| self.redact_value(v)),
            _ => (),
        }
    }
    pub async fn permit(&self, payload: String) -> Result<(), Error> {
        if self.offline || self.privacy == Privacy::LocalOnly {
            return Err(Error::Privacy);
        }
        let (tx, mut rx) = mpsc::channel(1);
        (self.consent)(payload, tx);
        rx.recv().await.ok_or(Error::Privacy)
    }
}
pub fn client(seconds: u64) -> Result<reqwest::Client, Error> {
    #[allow(
        deprecated,
        reason = "ring keeps native build requirements low and supports TLS 1.3, without hybrid key exchange"
    )]
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(seconds))
        .build()
        .map_err(|_| Error::Unavailable)
}
pub async fn read(response: reqwest::Response) -> Result<Vec<u8>, Error> {
    if !response.status().is_success() {
        return Err(Error::Unavailable);
    }
    read_bounded(response).await
}
pub(crate) async fn read_bounded(mut response: reqwest::Response) -> Result<Vec<u8>, Error> {
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Error::Unavailable)? {
        if data.len() + chunk.len() > 512 * 1024 {
            return Err(Error::Size);
        }
        data.extend_from_slice(&chunk);
    }
    Ok(data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loopback_only() {
        let config = rayobar_core::config::Config::parse("").unwrap();
        let n = Network::new(&config.ai, "/home/test".into(), Box::new(|_, _| panic!()));
        for bad in [
            "https://localhost.example",
            "http://localhost@remote",
            "http://[::2]",
            "http://10.0.0.2",
        ] {
            assert!(n.endpoint(bad).is_err())
        }
        assert_eq!(
            n.endpoint("http://localhost:11434").unwrap().0.host_str(),
            Some("127.0.0.1")
        );
    }
}

#[cfg(test)]
mod outbound {
    use super::*;
    #[tokio::test]
    async fn preview_is_per_request_and_offline_is_final() {
        let c = rayobar_core::config::Config::parse("[ai]\nprivacy_mode='cloud_allowed'").unwrap();
        let mut network = Network::new(
            &c.ai,
            r"C:\Users\AUser".into(),
            Box::new(|body, tx| {
                if body == "first" {
                    tx.try_send(()).unwrap()
                }
            }),
        );
        let mut fields = serde_json::json!({"path":r"C:\Users\AUser\file","user":"AUser","email":"any@example.org","secret":"password=hidden"});
        network.redact_value(&mut fields);
        let clean = fields.to_string();
        for s in ["AUser", "example.org", "hidden", "Users"] {
            assert!(!clean.contains(s))
        }
        network.permit("first".into()).await.unwrap();
        assert!(network.permit("second".into()).await.is_err());
        network.offline = true;
        assert!(network.permit("first".into()).await.is_err());
        assert!(network.endpoint("http://127.0.0.1").is_err());
    }
}
