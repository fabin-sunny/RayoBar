//! Planning returns data, never authority. Schema validation and local risk evaluation
//! happen in different crates so a model cannot approve its own output.
pub mod provider;
pub mod schema;
use provider::Provider;
use rayobar_exec::plan::Plan;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid model response after two attempts")]
    Schema,
    #[error("Check the API key in Preferences")]
    ApiKey,
    #[error("Free models are busy. Try again in a few minutes.")]
    Busy,
    #[error("Provider rate limit reached. Try again later")]
    RateLimit,
    #[error("No compatible model available under the current privacy settings")]
    NoRoute,
    #[error("The provider rejected the request (HTTP {0})")]
    Http(u16),
    #[error("The model took too long to respond")]
    Timeout,
    #[error("Provider unavailable or request failed")]
    Unavailable,
    #[error("Provider refused by privacy settings")]
    Privacy,
    #[error("Provider response exceeds the size limit")]
    Size,
    #[error("Set an AI provider and enable AI commands in settings")]
    Disabled,
}

pub fn planner_request(model: &str, prompt: &str, home: &Path) -> Value {
    schema::request::<Plan>(
        model,
        include_str!("../prompts/command_planner.md"),
        &json!({
            "request":prompt,"os":std::env::consts::OS,"cwd":home.display().to_string(),
            "shells":if cfg!(windows){vec!["powershell","cmd"]}else{vec!["bash","sh","zsh","fish"]}
        }),
    )
}
pub async fn plan(provider: &impl Provider, body: Value) -> Result<Plan, Error> {
    schema::ask(provider, body, |p: &Plan| p.validate().is_ok()).await
}

#[cfg(test)]
pub mod mock {
    use super::*;
    use std::sync::Mutex;
    pub struct Mock(pub Mutex<Vec<String>>);
    impl Provider for Mock {
        async fn complete(&self, payload: Value) -> Result<String, Error> {
            assert_eq!(payload["response_format"]["json_schema"]["strict"], true);
            self.0
                .lock()
                .map_err(|_| Error::Unavailable)?
                .pop()
                .ok_or(Error::Unavailable)
        }
    }

    #[tokio::test]
    async fn retries_and_rejects_untrusted_extra_fields() {
        let body = planner_request("mock", "example", Path::new("/home/test"));
        let good = include_str!("../../../tests/fixtures/planner_outputs/list.json");
        let mock = Mock(Mutex::new(vec![good.into(), "{invalid".into()]));
        let p = plan(&mock, body.clone()).await.unwrap();
        assert_eq!(p.steps[0].command, "ls -la");
        let mut injected = serde_json::from_str::<Value>(good).unwrap();
        injected["approval"] = true.into();
        let mock = Mock(Mutex::new(vec![injected.to_string(); 3]));
        assert!(matches!(plan(&mock, body).await, Err(Error::Schema)));
        assert_eq!(mock.0.lock().unwrap().len(), 1);
    }
}
pub mod agent_loop;
pub mod privacy;
pub mod tools;
