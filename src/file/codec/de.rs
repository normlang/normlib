use std::{
    io::{self, Read},
    path::PathBuf,
};

pub trait Deserialize: Sized {
    fn deserialize<R: Read>(r: &mut R) -> io::Result<Self>;
}

impl Deserialize for u16 {
    fn deserialize<R: Read>(r: &mut R) -> io::Result<Self> {
        let mut bytes = [0u8; 2];
        r.read_exact(&mut bytes)?;
        Ok(u16::from_le_bytes(bytes))
    }
}

impl Deserialize for String {
    fn deserialize<R: Read>(r: &mut R) -> io::Result<Self> {
        let len = u16::deserialize(r)? as usize;
        let mut bytes = vec![0u8; len];
        r.read_exact(&mut bytes)?;
        String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

impl Deserialize for PathBuf {
    fn deserialize<R: Read>(r: &mut R) -> io::Result<Self> {
        Ok(PathBuf::from(String::deserialize(r)?))
    }
}

impl<T: Deserialize> Deserialize for Vec<T> {
    fn deserialize<R: Read>(r: &mut R) -> io::Result<Self> {
        let len = u16::deserialize(r)? as usize;
        let mut vec = Vec::with_capacity(len);

        for _ in 0..len {
            vec.push(T::deserialize(r)?);
        }

        Ok(vec)
    }
}
