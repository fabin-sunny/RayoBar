//! Providers transport JSON only. They cannot access the runner, approval UI or tools.
use crate::Error;
use serde_json::Value;
use std::future::Future;

pub trait Provider: Send + Sync {
    fn complete(&self, payload: Value) -> impl Future<Output = Result<String, Error>> + Send;
}
pub mod openai_compat;
