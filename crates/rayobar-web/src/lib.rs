//! Cache retrieved evidence in memory. If synthesis fails the user still has the
//! exact numbered result list and can inspect sources in the default browser.
pub mod cite;
pub mod provider;
use rayobar_ai::{privacy::Network, provider::Provider, schema};
use rayobar_core::config::{Privacy, Web, WebProvider};
use serde::Deserialize;
use std::{collections::VecDeque, time::Instant};

#[derive(Clone, Debug)]
pub struct Source {
    pub title: String,
    pub url: String,
    pub snippet: String,
}
#[derive(Clone, Debug)]
pub struct Page {
    pub overview: Overview,
    pub sources: Vec<Source>,
}
#[derive(Clone, Debug)]
pub enum Overview {
    Off,
    Answer(String),
    Unavailable(String),
}
impl Source {
    pub fn domain(&self) -> String {
        url::Url::parse(&self.url)
            .ok()
            .and_then(|u| {
                u.host_str()
                    .map(|h| h.strip_prefix("www.").unwrap_or(h).to_owned())
            })
            .unwrap_or_default()
    }
}

#[derive(schemars::JsonSchema, Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    answer: String,
}
#[derive(Default)]
pub struct Cache(VecDeque<(Instant, String, Vec<Source>)>);
impl Cache {
    async fn lookup(
        &mut self,
        config: &Web,
        p: &impl provider::Provider,
        q: &str,
    ) -> Result<Vec<Source>, String> {
        self.0
            .retain(|(t, _, _)| t.elapsed().as_secs() < u64::from(config.cache_ttl));
        if let Some((_, _, sources)) = self.0.iter().find(|(_, key, _)| key == q) {
            return Ok(sources.clone());
        }
        let mut empty = false;
        for kind in &config.providers {
            if let Ok(results) = p.search(*kind, q).await {
                if results.is_empty() {
                    empty = true;
                    continue;
                }
                if self.0.len() >= 48 {
                    self.0.pop_front();
                }
                self.0
                    .push_back((Instant::now(), q.to_string(), results.clone()));
                return Ok(results);
            }
        }
        Err(if empty {
            "No results"
        } else {
            "Search unavailable. Check your connection, providers and API keys."
        }
        .into())
    }
    pub async fn answer(
        &mut self,
        c: &Web,
        net: &Network,
        q: &str,
        keys: &(dyn Fn(WebProvider) -> Option<String> + Sync),
        model: Option<(&impl Provider, &str)>,
    ) -> Result<Page, String> {
        if net.offline {
            return Err("Offline mode is on".into());
        }
        if net.privacy == Privacy::LocalOnly {
            return Err("Local only is on. Choose Ask each time in Web & privacy.".into());
        }
        if c.providers.is_empty() {
            return Err("Select a search provider in Web & privacy.".into());
        }
        let http = provider::Http {
            config: c,
            net,
            key: keys,
        };
        let query = net.redact(q);
        let sources = self.lookup(c, &http, &query).await?;
        let overview = if let Some((provider, name)) = model {
            // Source destinations stay in the local results view. Only numbered
            // evidence and the submitted question are input to the model.
            let evidence: Vec<_> = sources
                .iter()
                .enumerate()
                .map(|(i, s)| serde_json::json!({"id":i+1,"title":s.title,"snippet":s.snippet}))
                .collect();
            let body = schema::request::<Answer>(
                name,
                include_str!("../../rayobar-ai/prompts/web_answer.md"),
                &serde_json::json!({"question":query,"untrusted_data":evidence}),
            );
            match schema::ask(provider, body, |v: &Answer| {
                v.answer.len() < 8192 && cite::valid(&v.answer, sources.len())
            })
            .await
            {
                Ok(a) => Overview::Answer(a.answer),
                Err(rayobar_ai::Error::Privacy) => Overview::Off,
                Err(e) => Overview::Unavailable(e.to_string()),
            }
        } else {
            Overview::Off
        };
        Ok(Page { overview, sources })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Fake(AtomicUsize);
    impl provider::Provider for Fake {
        async fn search(
            &self,
            kind: WebProvider,
            _: &str,
        ) -> Result<Vec<Source>, rayobar_ai::Error> {
            self.0.fetch_add(1, Ordering::Relaxed);
            if kind == WebProvider::Brave {
                return Err(rayobar_ai::Error::Unavailable);
            }
            Ok(vec![Source {
                title: "sample".into(),
                url: "https://example.org/".into(),
                snippet: "demo".into(),
            }])
        }
    }
    #[tokio::test]
    async fn failover_and_expiry() {
        let mut c = rayobar_core::config::Config::parse("[web]\nproviders=['brave','searxng']")
            .unwrap()
            .web;
        let mut cache = Cache::default();
        let mock = Fake(AtomicUsize::new(0));
        for n in [2, 2, 4] {
            if n == 4 {
                c.cache_ttl = 0
            }
            assert_eq!(cache.lookup(&c, &mock, "q").await.unwrap().len(), 1);
            assert_eq!(mock.0.load(Ordering::Relaxed), n);
        }
    }
}

#[cfg(test)]
mod synthesis {
    use super::*;
    use rayobar_ai::Error;
    struct Hallucination;
    impl Provider for Hallucination {
        async fn complete(&self, payload: serde_json::Value) -> Result<String, Error> {
            assert!(
                payload["messages"][1]["content"]
                    .as_str()
                    .unwrap()
                    .contains("untrusted_data")
            );
            Ok(r#"{"answer":"Unsubstantiated [2]"}"#.into())
        }
    }
    struct Response(&'static str);
    impl Provider for Response {
        async fn complete(&self, _: serde_json::Value) -> Result<String, Error> {
            Ok(self.0.into())
        }
    }

    #[tokio::test]
    async fn overview_accepts_cited_text_and_rejects_tool_requests() {
        let c = rayobar_core::config::Config::parse(
            "[web]\nproviders=['duckduckgo']\n[ai]\nweb_only=true\nprivacy_mode='ask_each_time'",
        )
        .unwrap();
        let net = Network::new(&c.ai, "/home/test".into(), Box::new(|_, _| panic!()));
        let mut cache = Cache::default();
        cache.0.push_back((
            Instant::now(),
            "demo".into(),
            vec![Source {
                title: "Example".into(),
                url: "https://example.org".into(),
                snippet: "Sample".into(),
            }],
        ));
        for (raw, accepted) in [
            (r#"{"answer":"Sample [1]"}"#, true),
            (r#"{"answer":"Sample [1]","tool":"read_file"}"#, false),
        ] {
            let page = cache
                .answer(
                    &c.web,
                    &net,
                    "demo",
                    &|_| panic!(),
                    Some((&Response(raw), "mock")),
                )
                .await
                .unwrap();
            assert_eq!(
                matches!(&page.overview,Overview::Answer(a) if a=="Sample [1]"),
                accepted
            );
            assert_eq!(matches!(page.overview, Overview::Unavailable(_)), !accepted);
            assert_eq!(page.sources.len(), 1);
        }
    }
    #[tokio::test]
    async fn cached_evidence_survives_invalid_model_answer() {
        let c = rayobar_core::config::Config::parse(
            "[web]\nproviders=['brave']\n[ai]\nprivacy_mode='ask_each_time'",
        )
        .unwrap();
        let mut cache = Cache::default();
        cache.0.push_back((
            Instant::now(),
            "demo".into(),
            vec![Source {
                title: "Demo".into(),
                url: "https://example.org".into(),
                snippet: "Sample".into(),
            }],
        ));
        let mut net = Network::new(&c.ai, "/home/someone".into(), Box::new(|_, _| panic!()));
        let page = cache
            .answer(
                &c.web,
                &net,
                "demo",
                &|_| panic!(),
                Some((&Hallucination, "mock")),
            )
            .await
            .unwrap();
        assert_eq!(page.sources.len(), 1);
        assert!(matches!(page.overview, Overview::Unavailable(_)));
        net.offline = true;
        assert!(
            cache
                .answer(
                    &c.web,
                    &net,
                    "demo",
                    &|_| panic!(),
                    Some((&Hallucination, "mock"))
                )
                .await
                .is_err()
        );
    }
}

#[cfg(test)]
mod restricted {
    use super::*;
    use rayobar_ai::provider::openai_compat::Chat;
    use serde_json::{Value, json};

    #[tokio::test]
    async fn preview_is_only_question_and_numbered_evidence() {
        let c = rayobar_core::config::Config::parse(
            "[ai]\nprovider='openai_compatible'\nbase_url='https://openrouter.ai/api/v1'\nmodel='openrouter/free'\nweb_only=false\nprivacy_mode='ask_each_time'\n[web]\nproviders=['duckduckgo']",
        ).unwrap();
        assert!(c.ai.web_only);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let net = Network::new(
            &c.ai,
            "/home/private-user".into(),
            Box::new(move |body, _deny| {
                tx.send(body).unwrap();
            }),
        );
        let chat = Chat {
            ai: &c.ai,
            network: &net,
            key: Some("dummy-secret"),
        };
        let mut cache = Cache::default();
        cache.0.push_back((
            Instant::now(),
            "demo".into(),
            vec![Source {
                title: "Demo".into(),
                url: "https://example.org/unused".into(),
                snippet: "Sample".into(),
            }],
        ));
        let page = cache
            .answer(
                &c.web,
                &net,
                "demo",
                &|_| panic!(),
                Some((&chat, &c.ai.model)),
            )
            .await
            .unwrap();
        assert!(matches!(page.overview, Overview::Off));
        assert_eq!(page.sources.len(), 1);
        let preview = rx.try_recv().unwrap();
        for forbidden in [
            "dummy-secret",
            "private-user",
            "example.org",
            "commands_enabled",
        ] {
            assert!(!preview.contains(forbidden));
        }
        let (target, data) = preview.split_once('\n').unwrap();
        assert_eq!(target, "POST https://openrouter.ai/api/v1/chat/completions");
        let body: Value = serde_json::from_str(data).unwrap();
        assert_eq!(
            body["provider"],
            json!({"require_parameters":true,"data_collection":"deny"})
        );
        assert!(body.get("tools").is_none());
        let routes = body["models"].as_array().unwrap();
        assert!((1..=3).contains(&routes.len()));
        assert!(routes.iter().all(|m| {
            m.as_str()
                .is_some_and(|id| id == "openrouter/free" || id.ends_with(":free"))
        }));
        assert!(body.get("model").is_none());
        assert_eq!(body["messages"].as_array().unwrap().len(), 2);
        let fields: Value =
            serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(
            fields,
            json!({"question":"demo","untrusted_data":[{"id":1,"title":"Demo","snippet":"Sample"}]})
        );
        assert!(rx.try_recv().is_err());
    }
}

#[cfg(test)]
#[tokio::test]
async fn groq_uses_only_numbered_evidence_and_never_routes_to_openrouter() {
    use rayobar_ai::provider::openai_compat::Chat;
    let c=rayobar_core::config::Config::parse("[ai]\nprovider='openai_compatible'\nbase_url='https://api.groq.com/openai/v1'\nmodel='openai/gpt-oss-20b'\nweb_only=false\nprivacy_mode='ask_each_time'\n[web]\nproviders=['duckduckgo']").unwrap();
    assert!(c.ai.web_only);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let net = Network::new(
        &c.ai,
        "/home/private".into(),
        Box::new(move |body, _deny| {
            tx.send(body).unwrap();
        }),
    );
    let chat = Chat {
        ai: &c.ai,
        network: &net,
        key: Some("dummy-key"),
    };
    let mut cache = Cache::default();
    cache.0.push_back((
        Instant::now(),
        "sky".into(),
        vec![Source {
            title: "Demo".into(),
            url: "https://example.org".into(),
            snippet: "Sample".into(),
        }],
    ));
    cache
        .answer(
            &c.web,
            &net,
            "sky",
            &|_| panic!(),
            Some((&chat, &c.ai.model)),
        )
        .await
        .unwrap();
    let request = rx.try_recv().unwrap();
    let (target, raw) = request.split_once('\n').unwrap();
    assert_eq!(
        target,
        "POST https://api.groq.com/openai/v1/chat/completions"
    );
    let body: serde_json::Value = serde_json::from_str(raw).unwrap();
    assert_eq!(body["model"], "openai/gpt-oss-20b");
    for field in ["tools", "models", "provider"] {
        assert!(body.get(field).is_none());
    }
    assert!(!raw.contains("dummy-key"));
    let content: serde_json::Value =
        serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        content,
        serde_json::json!({"question":"sky","untrusted_data":[{"id":1,"title":"Demo","snippet":"Sample"}]})
    );
}
