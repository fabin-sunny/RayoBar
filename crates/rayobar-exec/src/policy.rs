//! Policy only narrows what can be approved. An allow entry never bypasses a click.
use crate::{Error, risk::Risk};
use serde::Deserialize;
use std::{fs, path::Path};
#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    deny: Vec<Risk>,
    ask: Vec<Risk>,
    allow: Vec<Risk>,
}

impl Policy {
    pub fn load(path: &Path) -> Result<Self, Error> {
        let data = match fs::read_to_string(path) {
            Ok(data) => data,
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && path.file_name() == Some(std::ffi::OsStr::new("policy.toml")) =>
            {
                include_str!("../../../config/policy.default.toml").into()
            }
            Err(e) => return Err(e.into()),
        };
        toml::from_str(&data).map_err(|_| Error::Policy)
    }
    pub fn check(&self, r: Risk) -> Result<(), Error> {
        if r == Risk::Privileged
            || self.deny.contains(&r)
            || !(self.ask.contains(&r) || self.allow.contains(&r))
        {
            Err(Error::Denied)
        } else {
            Ok(())
        }
    }
}
