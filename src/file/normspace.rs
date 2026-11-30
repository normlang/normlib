use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use crate::{
    core::Id16,
    file::{
        config::Config,
        metadata::{Metadata, Payload},
        workspace::Workspace,
    },
};

pub struct Normspace {
    path: PathBuf,
    metadata: Metadata<NormspaceMeta>,
}

struct NormspaceMeta {
    _workspaces: Vec<Workspace>,
}

impl Normspace {
    pub const DOT_DIR_NAME: &'static str = ".normspace";

    pub fn add(name: &str) -> io::Result<Id16> {
        let mut config = Config::new()?;
        let dir = env::current_dir()?;
        config.new_normspace(name, &dir)
    }

    pub fn list() -> io::Result<()> {
        let config = Config::new()?;

        for normspace in config.normspaces() {
            println!(
                "{:04X} {} {}",
                normspace.id,
                normspace.name,
                normspace.path.to_str().unwrap_or_default()
            );
        }

        Ok(())
    }

    pub fn remove(id: Id16) -> io::Result<()> {
        let mut config = Config::new()?;
        config.remove_normspace(id)?;
        Ok(())
    }

    pub fn update(id: Id16, name: Option<&str>, path: Option<&Path>) -> io::Result<()> {
        let mut config = Config::new()?;
        config.update_normspace(id, name, path)?;
        Ok(())
    }

    pub fn with_path(path: &Path) -> io::Result<Self> {
        let dot_dir_path = path.join(Self::DOT_DIR_NAME);
        fs::create_dir(&dot_dir_path)?;

        let data = NormspaceMeta {
            _workspaces: Vec::new(),
        };

        Ok(Normspace {
            path: dot_dir_path,
            metadata: Metadata::new(data),
        })
    }

    pub fn write(&self) -> io::Result<()> {
        self.metadata.write(&self.path)?;
        Ok(())
    }
}

impl Payload for NormspaceMeta {
    const MAGIC: [u8; 8] = [0xb3, 0xff, 0xca, 0x01, 0xf3, 0xc7, 0x64, 0x9d];
    const VERSION: u16 = 1;

    fn serialize(&self) -> io::Result<Vec<u8>> {
        Ok(Vec::new())
    }

    fn deserialize(_version: u16, _bytes: &[u8]) -> io::Result<Self> {
        Ok(NormspaceMeta {
            _workspaces: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn create_normspace() {
        let tmp_dir = tempdir().unwrap();
        let root = tmp_dir.path().join("ns");
        let normspace = Normspace::with_path(&root).unwrap();
        let dot_dir = root.join(Normspace::DOT_DIR_NAME);

        assert!(root.is_dir());
        assert!(dot_dir.is_dir());
        assert_eq!(normspace.path, root);
    }
}
