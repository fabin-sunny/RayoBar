//! Append redacted structured events, linking each record to the exact previous JSON.
//! A local hash chain detects accidental gaps, but cannot attest against a local writer.
use crate::{Error, plan::Review};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

static LOCK: Mutex<()> = Mutex::new(());
const ROTATE: u64 = 4 * 1024 * 1024;

pub fn redact(s: &str) -> String {
    static FILTER: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
    let filter=FILTER.get_or_init(||regex::Regex::new(r"(?i)(?:[\w-]*(?:key|token|secret|password|passwd|authorization)[\w-]*|bearer)\s*[:= ]+\s*[^\r\n]+|(?:sk-|ghp_|github_pat_|xox[baprs]-)\S+|[\w.+-]+@[\w.-]+|[a-zA-Z0-9_+/=-]{32,}").ok());
    filter.as_ref().map_or_else(
        || "[redacted]".into(),
        |f| f.replace_all(s, "[redacted]").into_owned(),
    )
}
fn clean(v: &mut Value) {
    match v {
        Value::String(s) => *s = redact(s),
        Value::Array(a) => a.iter_mut().for_each(clean),
        Value::Object(o) => o.values_mut().for_each(clean),
        _ => {}
    }
}
fn hash(line: &[u8]) -> String {
    Sha256::digest(line)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn append(dir: &Path, mut data: Value) -> Result<(), Error> {
    let _lock = LOCK.lock().map_err(|_| Error::Audit)?;
    fs::create_dir_all(dir)?;
    let path = dir.join("audit.jsonl");
    let old = dir.join("audit.1.jsonl");
    let bytes = if path.try_exists()? {
        fs::read(&path)?
    } else if old.try_exists()? {
        fs::read(&old)?
    } else {
        Vec::new()
    };
    let previous = if bytes.is_empty() {
        "0".repeat(64)
    } else {
        if !bytes.ends_with(b"\n") {
            return Err(Error::Audit);
        }
        let line = bytes[..bytes.len() - 1]
            .rsplit(|b| *b == b'\n')
            .next()
            .ok_or(Error::Audit)?;
        serde_json::from_slice::<Value>(line).map_err(|_| Error::Audit)?;
        hash(line)
    };
    clean(&mut data);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Audit)?
        .as_millis();
    let mut line =
        serde_json::to_vec(&json!({"time_ms":stamp,"previous_hash":previous,"event":data}))
            .map_err(|_| Error::Audit)?;
    line.push(b'\n');
    if path.try_exists()? && bytes.len() as u64 >= ROTATE {
        fs::rename(&path, &old)?;
    }
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(path)?;
    file.write_all(&line)?;
    file.sync_data()?;
    Ok(())
}
pub fn record(
    dir: &Path,
    r: &Review,
    status: &str,
    code: Option<i32>,
    ms: u64,
) -> Result<(), Error> {
    append(
        dir,
        json!({"review":r,"risk":r.risk()?,"approval":true,"status":status,"exit_code":code,"duration_ms":ms}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_and_redacts() {
        let temp = tempfile::tempdir().unwrap();
        for _ in 0..2 {
            append(temp.path(), json!({"prompt":"password=never-log-me"})).unwrap();
        }
        let text = fs::read_to_string(temp.path().join("audit.jsonl")).unwrap();
        assert!(!text.contains("never-log-me"));
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(
            serde_json::from_str::<Value>(lines[1]).unwrap()["previous_hash"],
            hash(lines[0].as_bytes())
        );
    }
}
