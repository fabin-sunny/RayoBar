//! Structured chat only. Never honor model-selected URLs, function calls or shell actions.
use crate::{
    Error,
    privacy::{self, Network},
    provider::Provider,
};
use rayobar_core::config::{Ai, Provider as Kind};
use serde_json::Value;

pub struct Chat<'a> {
    pub ai: &'a Ai,
    pub network: &'a Network,
    pub key: Option<&'a str>,
}
impl Provider for Chat<'_> {
    async fn complete(&self, mut payload: Value) -> Result<String, Error> {
        if self.ai.provider == Kind::LocalInproc {
            #[cfg(feature = "local-inproc")]
            {
                let path = self.ai.model.clone();
                return tokio::task::spawn_blocking(move || {
                    super::local_inproc::complete(path, payload)
                })
                .await
                .map_err(|_| Error::Unavailable)?;
            }
            #[cfg(not(feature = "local-inproc"))]
            return Err(Error::Disabled);
        }
        if self.ai.provider == Kind::None {
            return Err(Error::Disabled);
        }
        let (url, cloud) = self.network.endpoint(&format!(
            "{}/chat/completions",
            self.ai.base_url.trim_end_matches('/')
        ))?;
        if self.ai.overview_preset() && self.key.is_none() {
            return Err(Error::ApiKey);
        }
        if self.ai.openrouter_free() {
            // A busy free endpoint can return 429 even when the key still has
            // quota. One reviewed request, free routes only, same data policy.
            payload
                .as_object_mut()
                .ok_or(Error::Schema)?
                .remove("model");
            payload["models"] = serde_json::json!([
                "liquid/lfm-3-1.7b:free",
                "particle-ai/particle-1:free",
                Ai::FREE_MODEL
            ]);
            payload["provider"] = serde_json::json!({
                "require_parameters": true,
                "data_collection": "deny"
            });
        }
        if cloud {
            let input = &mut payload["messages"][1]["content"];
            let mut fields: Value = serde_json::from_str(input.as_str().ok_or(Error::Schema)?)
                .map_err(|_| Error::Schema)?;
            self.network.redact_value(&mut fields);
            *input = fields.to_string().into();
        }
        let body = payload.to_string();
        if body.len() > 128 * 1024 {
            return Err(Error::Size);
        }
        if cloud {
            self.network.permit(format!("POST {url}\n{body}")).await?;
        }
        let mut req = privacy::client(45)?
            .post(url)
            .header("Content-Type", "application/json")
            .body(body);
        if let Some(key) = self.key {
            req = req.bearer_auth(key);
        }
        let response = req.send().await.map_err(|e| {
            if e.is_timeout() {
                Error::Timeout
            } else {
                Error::Unavailable
            }
        })?;
        match response.status().as_u16() {
            401 => return Err(Error::ApiKey),
            429 => {
                // Keep arbitrary provider diagnostics out of the UI and logs.
                if self.ai.openrouter_free()
                    && let Ok(bytes) = privacy::read_bounded(response).await
                    && let Ok(info) = serde_json::from_slice::<Value>(&bytes)
                    && info["error"]["metadata"]["provider_name"].is_string()
                {
                    return Err(Error::Busy);
                }
                return Err(Error::RateLimit);
            }
            404 | 503 if self.ai.openrouter_free() => return Err(Error::NoRoute),
            status if !response.status().is_success() => return Err(Error::Http(status)),
            _ => {}
        }
        let data = privacy::read(response).await?;
        let json: Value = serde_json::from_slice(&data).map_err(|_| Error::Unavailable)?;
        json["choices"][0]["message"]["content"]
            .as_str()
            .map(String::from)
            .ok_or(Error::Schema)
    }
}
pub async fn probe(ai: &Ai) -> bool {
    let net = Network::new(ai, Default::default(), Box::new(|_, _| {}));
    let Ok((url, false)) = net.endpoint(&format!("{}/models", ai.base_url.trim_end_matches('/')))
    else {
        return false;
    };
    let Ok(client) = privacy::client(2) else {
        return false;
    };
    client
        .get(url)
        .send()
        .await
        .is_ok_and(|r| r.status().is_success())
}
