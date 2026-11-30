use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use crate::{
    core::Id16,
    file::{
        codec::{de::Deserialize, ser::Serialize},
        metadata::{Metadata, Payload},
        normspace::Normspace,
    },
};

pub struct Config {
    path: PathBuf,
    metadata: Metadata<ConfigMeta>,
}

pub struct ConfigMeta {
    normspaces: Vec<NormspaceMeta>,
}

pub struct NormspaceMeta {
    pub id: Id16,
    pub name: String,
    pub path: PathBuf,
}

impl Config {
    pub const DIR_NAME: &'static str = "norm";

    pub fn new() -> io::Result<Self> {
        let user_config_dir = dirs::config_dir().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "invalid user config directory")
        })?;

        Ok(Self::with_path(&user_config_dir)?)
    }

    pub fn with_path(path: &Path) -> io::Result<Self> {
        let norm_config_dir = path.join(Self::DIR_NAME);

        let norm_config = if !norm_config_dir.exists() {
            fs::create_dir(&norm_config_dir)?;
            let data = ConfigMeta {
                normspaces: Vec::new(),
            };
            let config = Config {
                path: norm_config_dir,
                metadata: Metadata::new(data),
            };
            config.write()?;
            config
        } else {
            Self::read_from_path(&norm_config_dir)?
        };

        Ok(norm_config)
    }

    pub fn write(&self) -> io::Result<()> {
        self.metadata.write(&self.path)?;
        Ok(())
    }

    fn read_from_path(path: &Path) -> io::Result<Self> {
        let metadata = Metadata::read(path)?;
        Ok(Config {
            path: path.to_path_buf(),
            metadata,
        })
    }

    pub fn new_normspace(&mut self, name: &str, dir: &Path) -> io::Result<Id16> {
        let id = self.metadata.next_id().ok_or(io::ErrorKind::InvalidData)?;
        let file_name = format!("ns!{:04X}", id.into_inner());
        let path = dir.join(file_name);
        fs::create_dir(&path)?;

        let normspace = Normspace::with_path(&path)?;
        normspace.write()?;

        let normspace_meta = NormspaceMeta {
            id,
            name: String::from(name),
            path,
        };

        self.metadata.payload_mut().normspaces.push(normspace_meta);
        self.write()?;

        Ok(id)
    }

    pub fn normspaces(&self) -> &[NormspaceMeta] {
        &self.metadata.payload().normspaces
    }

    pub fn remove_normspace(&mut self, id: Id16) -> io::Result<()> {
        for (i, normspace) in self.normspaces().iter().enumerate() {
            if normspace.id == id {
                fs::remove_dir_all(normspace.path.to_str().ok_or(io::ErrorKind::InvalidData)?)?;
                self.metadata.payload_mut().normspaces.remove(i);
                self.write()?;
                return Ok(());
            }
        }

        Err(io::Error::new(io::ErrorKind::NotFound, "id not found"))
    }

    pub fn update_normspace(
        &mut self,
        id: Id16,
        name: Option<&str>,
        path: Option<&Path>,
    ) -> io::Result<()> {
        for normspace in self.metadata.payload_mut().normspaces.iter_mut() {
            if normspace.id == id {
                if let Some(name) = name {
                    normspace.name = name.to_string();
                }

                if let Some(path) = path {
                    normspace.path = path.to_path_buf();
                }

                self.write()?;
                return Ok(());
            }
        }

        Err(io::Error::new(io::ErrorKind::NotFound, "id not found"))
    }
}

impl Payload for ConfigMeta {
    const MAGIC: [u8; 8] = [0x5a, 0xe1, 0x0c, 0x93, 0x7f, 0xd4, 0x28, 0xb6];
    const VERSION: u16 = 1;

    fn serialize(&self) -> io::Result<Vec<u8>> {
        let mut result: Vec<u8> = Vec::new();
        self.normspaces.serialize(&mut result)?;
        Ok(result)
    }

    fn deserialize(version: u16, bytes: &[u8]) -> io::Result<Self> {
        _ = version;

        let mut slice = bytes;
        let normspaces = Vec::<NormspaceMeta>::deserialize(&mut slice)?;

        Ok(ConfigMeta { normspaces })
    }
}

impl Serialize for NormspaceMeta {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()> {
        self.id.serialize(w)?;
        self.name.serialize(w)?;
        self.path.serialize(w)
    }
}

impl Deserialize for NormspaceMeta {
    fn deserialize<R: Read>(r: &mut R) -> io::Result<Self> {
        let id = Id16::deserialize(r)?;
        let name = String::deserialize(r)?;
        let path = PathBuf::deserialize(r)?;
        Ok(NormspaceMeta { id, name, path })
    }
}
