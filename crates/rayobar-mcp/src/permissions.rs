//! The jobs worker serializes all grant writes. Each click advances exactly one
//! stage, even when another window or an external edit changes the grants file.
use crate::{
    Error,
    manifest::{self, Manifest},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

type Grants = BTreeMap<String, BTreeSet<String>>;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Extension,
    Tool,
    Invoke,
}
#[derive(Clone)]
pub struct Request {
    server: Manifest,
    tool: String,
    arguments: Value,
    digest: String,
    stage: Stage,
}
impl std::fmt::Debug for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MCP")
            .field(&self.server.name)
            .field(&self.tool)
            .field(&self.stage)
            .finish()
    }
}
pub struct Authorized(Request);
impl Authorized {
    pub fn executable(&self) -> &Path {
        &self.0.server.executable
    }
    pub fn args(&self) -> &[String] {
        &self.0.server.args
    }
    pub fn tool(&self) -> &str {
        self.0.tool()
    }
    pub fn arguments(&self) -> &Value {
        &self.0.arguments
    }
}
fn load(data: &Path) -> Result<Grants, Error> {
    match fs::read(data.join("mcp-grants.json")) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Grants::new()),
        Err(e) => Err(e.into()),
    }
}
fn stage(grants: &Grants, key: &str, tool: &str) -> Stage {
    match grants.get(key) {
        None => Stage::Extension,
        Some(tools) if tools.contains(tool) => Stage::Invoke,
        _ => Stage::Tool,
    }
}
impl Request {
    pub fn inspect(paths: &[PathBuf], data: &Path, input: &str) -> Result<Self, Error> {
        let mut parts = input.trim().splitn(3, ' ');
        let name = parts.next().ok_or(Error::Usage)?;
        let tool = parts.next().ok_or(Error::Usage)?.to_owned();
        let args = parts.next().unwrap_or("{}");
        if args.len() > 8192 {
            return Err(Error::Usage);
        }
        let arguments: Value = serde_json::from_str(args)?;
        let (server, raw) = manifest::read(paths)?.remove(name).ok_or(Error::Usage)?;
        if !server.tools.contains(&tool) || !arguments.is_object() {
            return Err(Error::Usage);
        }
        let digest = manifest::fingerprint(&server, &raw)?;
        let stage = stage(&load(data)?, &digest, &tool);
        Ok(Self {
            server,
            tool,
            arguments,
            digest,
            stage,
        })
    }
    pub fn name(&self) -> &str {
        &self.server.name
    }
    pub fn tool(&self) -> &str {
        &self.tool
    }
    pub fn stage(&self) -> Stage {
        self.stage
    }
    pub fn fingerprint(&self) -> &str {
        &self.digest
    }
    pub fn preview(&self) -> String {
        format!(
            "{:?} {:?}\n{}\nSHA-256 {}",
            self.server.executable, self.server.args, self.arguments, self.digest
        )
    }
    fn verify(&self, paths: &[PathBuf], data: &Path) -> Result<Grants, Error> {
        let (server, raw) = manifest::read(paths)?
            .remove(self.name())
            .ok_or(Error::Changed)?;
        let grants = load(data)?;
        if self.digest != manifest::fingerprint(&server, &raw)?
            || stage(&grants, &self.digest, &self.tool) != self.stage
        {
            return Err(Error::Changed);
        }
        Ok(grants)
    }
    pub fn grant_click(mut self, paths: &[PathBuf], data: &Path) -> Result<Self, Error> {
        let mut grants = self.verify(paths, data)?;
        let tools = grants.entry(self.digest.clone()).or_default();
        match self.stage {
            Stage::Extension => self.stage = Stage::Tool,
            Stage::Tool => {
                tools.insert(self.tool.clone());
                self.stage = Stage::Invoke
            }
            Stage::Invoke => return Err(Error::Changed),
        }
        fs::create_dir_all(data)?;
        let mut tmp = tempfile::NamedTempFile::new_in(data)?;
        serde_json::to_writer(&mut tmp, &grants)?;
        tmp.as_file().sync_all()?;
        tmp.persist(data.join("mcp-grants.json"))
            .map_err(|e| e.error)?;
        Ok(self)
    }
    pub fn invoke_click(self, paths: &[PathBuf], data: &Path) -> Result<Authorized, Error> {
        if self.stage != Stage::Invoke {
            return Err(Error::Changed);
        }
        self.verify(paths, data)?;
        Ok(Authorized(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grants_are_separate_and_bound_to_server_and_tool() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        let exe = data.join("example.exe");
        fs::write(&exe, b"one").unwrap();
        let paths = [data.join("server.toml")];
        fs::write(
            &paths[0],
            format!("name='demo'\nexecutable={exe:?}\ntools=['list','read']"),
        )
        .unwrap();
        let get = |input| Request::inspect(&paths, data, input);
        assert!(get("demo other").is_err());
        assert!(get("demo list []").is_err());
        let r = get("demo list").unwrap();
        assert!(r.clone().invoke_click(&paths, data).is_err());
        let t = r.clone().grant_click(&paths, data).unwrap();
        assert!(r.grant_click(&paths, data).is_err());
        assert!(t.clone().invoke_click(&paths, data).is_err());
        let ready = t.grant_click(&paths, data).unwrap();
        assert_eq!(get("demo read").unwrap().stage(), Stage::Tool);
        assert!(get("demo list").unwrap().invoke_click(&paths, data).is_ok());
        fs::write(&exe, b"two").unwrap();
        assert!(ready.invoke_click(&paths, data).is_err());
        assert_eq!(get("demo list").unwrap().stage(), Stage::Extension);
    }
}
