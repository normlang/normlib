use std::{
    io::{self, Write},
    path::PathBuf,
};

pub trait Serialize {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()>;
}

impl Serialize for u16 {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()> {
        w.write_all(&self.to_le_bytes())
    }
}

impl Serialize for str {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()> {
        let len = u16::try_from(self.len()).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "string is too long for u16 length prefix",
            )
        })?;
        len.serialize(w)?;
        w.write_all(self.as_bytes())
    }
}

impl Serialize for String {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()> {
        self.as_str().serialize(w)
    }
}

impl Serialize for PathBuf {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()> {
        let s = self.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "path is not valid UTF-8")
        })?;
        s.serialize(w)
    }
}

impl<T: Serialize> Serialize for Vec<T> {
    fn serialize<W: Write>(&self, w: &mut W) -> io::Result<()> {
        let len = u16::try_from(self.len()).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "vec is too long for u16 length prefix",
            )
        })?;

        len.serialize(w)?;

        for elem in self {
            elem.serialize(w)?;
        }

        Ok(())
    }
}
