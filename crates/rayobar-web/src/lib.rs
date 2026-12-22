//! Cache retrieved evidence in memory. If synthesis fails the user still has the
//! exact numbered result list and can inspect sources in the default browser.
pub mod cite;
pub mod provider;
use rayobar_ai::{privacy::Network, provider::Provider, schema};
use rayobar_core::config::{Privacy, Web, WebProvider};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, time::Instant};

#[derive(Clone, Debug, Serialize)]
pub struct Source {
    pub title: String,
    pub url: String,
    pub snippet: String,
}
#[derive(Clone, Debug)]
pub struct Page {
    pub answer: String,
    pub sources: Vec<Source>,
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
        if c.providers.is_empty() || net.privacy == Privacy::LocalOnly {
            return Err("Enable web providers and cloud access in settings".into());
        }
        let http = provider::Http {
            config: c,
            net,
            key: keys,
        };
        let query = net.redact(q);
        let sources = self.lookup(c, &http, &query).await?;
        let answer = if let Some((provider, name)) = model {
            let body = schema::request::<Answer>(
                name,
                include_str!("../../rayobar-ai/prompts/web_answer.md"),
                &serde_json::json!({"question":query,"untrusted_data":sources}),
            );
            match schema::ask(provider, body, |v: &Answer| {
                v.answer.len() < 8192 && cite::valid(&v.answer, sources.len())
            })
            .await
            {
                Ok(a) => a.answer,
                Err(e) => format!("{e}. Showing sources only."),
            }
        } else {
            "Search results".into()
        };
        Ok(Page { answer, sources })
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
        assert!(page.answer.contains("sources only"));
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
