//! Resolve paths once so the CLI and resident process agree across working directories.
use crate::error::Error;
use directories::{BaseDirs, ProjectDirs};
use std::path::PathBuf;

#[derive(Clone)]
pub struct Paths {
    pub home: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl Paths {
    pub fn discover() -> Result<Self, Error> {
        let project = ProjectDirs::from("", "", "RayoBar").ok_or(Error::NoHome)?;
        Ok(Self {
            home: BaseDirs::new().ok_or(Error::NoHome)?.home_dir().into(),
            config: project.config_dir().join("config.toml"),
            data: project.data_local_dir().into(),
            cache: project.cache_dir().into(),
        })
    }
}
