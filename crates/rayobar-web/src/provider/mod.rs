//! Fixed endpoints and separate credentials keep fallback from leaking provider keys.
//! Even loopback metasearch may forward terms, so preview every search request.
use super::Source;
use rayobar_ai::{
    Error,
    privacy::{self, Network},
};
use rayobar_core::config::{Web, WebProvider};
use serde_json::{Value, json};
use url::Url;
mod duckduckgo;
pub struct Http<'a> {
    pub config: &'a Web,
    pub net: &'a Network,
    pub key: &'a (dyn Fn(WebProvider) -> Option<String> + Sync),
}
pub trait Provider {
    fn search(
        &self,
        kind: WebProvider,
        query: &str,
    ) -> impl Future<Output = Result<Vec<Source>, Error>> + Send;
}
impl Provider for Http<'_> {
    async fn search(&self, kind: WebProvider, query: &str) -> Result<Vec<Source>, Error> {
        use WebProvider::*;
        let base = match kind {
            Searxng => format!("{}/search", self.config.searxng_url.trim_end_matches('/')),
            Brave => "https://api.search.brave.com/res/v1/web/search".into(),
            Tavily => "https://api.tavily.com/search".into(),
            Duckduckgo => "https://html.duckduckgo.com/html/".into(),
        };
        let (mut url, _) = self.net.endpoint(&base)?;
        let api_key = (self.key)(kind);
        if matches!(kind, Brave | Tavily) && api_key.is_none() {
            return Err(Error::Disabled);
        }
        let body = if kind == Tavily {
            Some(json!({"query":query,"max_results":6}).to_string())
        } else {
            url.query_pairs_mut().append_pair("q", query);
            if kind == Searxng {
                url.query_pairs_mut().append_pair("format", "json");
            }
            None
        };
        let preview = match &body {
            Some(s) => format!("POST {url}\n{s}"),
            None => format!("GET {url}"),
        };
        self.net.permit(preview).await?;
        let client = privacy::client(7)?;
        let mut req = if let Some(data) = body {
            client
                .post(url)
                .header("Content-Type", "application/json")
                .body(data)
        } else {
            client.get(url)
        };
        if let Some(key) = api_key {
            req = match kind {
                Brave => req.header("X-Subscription-Token", key),
                Tavily => req.bearer_auth(key),
                _ => req,
            }
        }
        let data = privacy::read(req.send().await.map_err(|_| Error::Unavailable)?).await?;
        if kind == Duckduckgo {
            return duckduckgo::parse(&String::from_utf8_lossy(&data));
        }
        let value: Value = serde_json::from_slice(&data).map_err(|_| Error::Unavailable)?;
        let list = if kind == Brave {
            &value["web"]["results"]
        } else {
            &value["results"]
        };
        Ok(list
            .as_array()
            .ok_or(Error::Unavailable)?
            .iter()
            .filter_map(|e| {
                source(
                    e["title"].as_str()?,
                    e["url"].as_str()?,
                    e[if kind == Brave {
                        "description"
                    } else {
                        "content"
                    }]
                    .as_str()
                    .unwrap_or_default(),
                )
            })
            .take(6)
            .collect())
    }
}

fn source(title: &str, link: &str, snippet: &str) -> Option<Source> {
    let url = Url::parse(link).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || link.len() > 2048
    {
        return None;
    }
    let clean = |s: &str, n| {
        s.chars()
            .filter(|c| {
                !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
            .take(n)
            .collect()
    };
    Some(Source {
        title: clean(title, 160),
        url: url.into(),
        snippet: clean(snippet, 900),
    })
}

/// Extract only fields present in the immutable outgoing request for review.
pub fn search_preview(request: &str) -> Option<(String, String)> {
    if let Some(query) = request.strip_prefix("GET ") {
        let mut url = Url::parse(query).ok()?;
        let value = url
            .query_pairs()
            .find(|(key, _)| key == "q")?
            .1
            .into_owned();
        url.set_query(None);
        return Some((url.to_string(), value));
    }
    let (url, raw) = request.strip_prefix("POST ")?.split_once('\n')?;
    let body: Value = serde_json::from_str(raw).ok()?;
    Some((url.to_owned(), body["query"].as_str()?.to_owned()))
}

#[test]
fn preview_uses_actual_encoded_query() {
    let (_, q) = search_preview("GET https://example.com/?q=Rust+%26+C%2B%2B").unwrap();
    assert_eq!(q, "Rust & C++");
    assert!(search_preview("POST https://example.com/\n{}").is_none());
}
