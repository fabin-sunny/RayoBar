//! CPU-only GGUF inference. Serialize contexts and release the model after a
//! response. The same strict schema and retry checks run after generation.
use crate::Error;
use llama_cpp_2::{
    context::params::LlamaContextParams,
    llama_backend::LlamaBackend,
    llama_batch::LlamaBatch,
    model::{LlamaModel, params::LlamaModelParams},
    sampling::LlamaSampler,
};
use serde_json::Value;
use std::{num::NonZeroU32, path::Path, sync::Mutex};
static LOCK: Mutex<()> = Mutex::new(());
pub fn complete(path: String, payload: Value) -> Result<String, Error> {
    let _guard = LOCK.lock().map_err(|_| Error::Unavailable)?;
    if !Path::new(&path).is_absolute() || !Path::new(&path).is_file() {
        return Err(Error::Unavailable);
    }
    let mut backend = LlamaBackend::init().map_err(|_| Error::Unavailable)?;
    backend.void_logs();
    let model = LlamaModel::load_from_file(&backend, path, &LlamaModelParams::default())
        .map_err(|_| Error::Unavailable)?;
    let vocab = model.vocab();
    let prompt = format!(
        "{}\nReturn only JSON conforming to this schema {}\nUser data {}\nAssistant\n",
        payload["messages"][0]["content"],
        payload["response_format"]["json_schema"]["schema"],
        payload["messages"][1]["content"]
    );
    let tokens = vocab.tokenize(prompt.as_bytes(), true, false);
    if tokens.is_empty() || tokens.len() > 3072 {
        return Err(Error::Size);
    }
    let mut ctx = model
        .new_context(
            &backend,
            LlamaContextParams::default()
                .with_n_ctx(NonZeroU32::new(4096))
                .with_n_batch(3072)
                .with_n_threads(2)
                .with_n_threads_batch(2),
        )
        .map_err(|_| Error::Unavailable)?;
    let mut batch = LlamaBatch::new(tokens.len(), 1);
    batch
        .add_sequence(&tokens, 0, false)
        .map_err(|_| Error::Size)?;
    let mut sampler = LlamaSampler::greedy();
    let mut output = vec![];
    for i in 0..1024 {
        ctx.decode(&mut batch).map_err(|_| Error::Unavailable)?;
        let token = sampler.sample(&ctx, batch.n_tokens() - 1);
        if vocab.is_eog(token) {
            break;
        }
        output.push(token);
        batch.clear();
        batch
            .add(token, tokens.len() as i32 + i, &[0], true)
            .map_err(|_| Error::Size)?;
    }
    if output.is_empty() {
        return Ok(String::new());
    }
    String::from_utf8(vocab.detokenize(&output, true, false)).map_err(|_| Error::Schema)
}
