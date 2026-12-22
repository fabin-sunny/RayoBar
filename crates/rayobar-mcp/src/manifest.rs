//! Resolve names locally. Never use server discovery to expand an allowlist.
use crate::Error;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs::File, io::Read, path::PathBuf};

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    pub name: String,
    pub executable: PathBuf,
    #[serde(default)]
    pub args: Vec<String>,
    pub tools: Vec<String>,
}
fn valid(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}

pub fn validate(paths: &[PathBuf]) -> Result<(), Error> {
    read(paths).map(drop)
}
pub(crate) fn read(paths: &[PathBuf]) -> Result<BTreeMap<String, (Manifest, String)>, Error> {
    let mut all = BTreeMap::new();
    for path in paths {
        let mut raw = String::new();
        let file = File::open(path)?;
        if !file.metadata()?.is_file() {
            return Err(Error::Manifest);
        }
        file.take(65537).read_to_string(&mut raw)?;
        let mut m: Manifest = toml::from_str(&raw).map_err(|_| Error::Manifest)?;
        if raw.len() > 65536
            || !valid(&m.name)
            || m.tools.is_empty()
            || !m.tools.iter().all(|s| valid(s))
            || !m.executable.is_absolute()
            || !m.executable.is_file()
            || m.args.iter().any(|s| s.contains('\0'))
        {
            return Err(Error::Manifest);
        }
        m.executable = m.executable.canonicalize()?;
        if cfg!(windows)
            && !m
                .executable
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
        {
            return Err(Error::Manifest);
        }
        if all.insert(m.name.clone(), (m, raw)).is_some() {
            return Err(Error::Manifest);
        }
    }
    Ok(all)
}
pub(crate) fn fingerprint(m: &Manifest, raw: &str) -> Result<String, Error> {
    let mut hash = Sha256::new();
    hash.update(Sha256::digest(raw.as_bytes()));
    hash.update(Sha256::digest(m.executable.as_os_str().as_encoded_bytes()));
    let mut file = File::open(&m.executable)?;
    let mut buf = [0; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
