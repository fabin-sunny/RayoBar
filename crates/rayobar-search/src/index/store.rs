//! Sort by basename so prefix hits need a binary search and a short sequential scan.
//! Each record is a kind byte and a NUL-terminated path. A compact offset per record
//! avoids allocating a String per indexed file on every startup.
use rayobar_platform::files::{Mmap, snapshot};
use std::{
    cmp::Ordering,
    io::{self, Write},
    path::Path,
};
use tempfile::NamedTempFile;

const MAGIC: &[u8; 4] = b"RYB1";
const HEADER: usize = 16;

pub struct Store {
    map: Mmap,
    offsets: Vec<u32>,
}

pub fn name(path: &str) -> &str {
    path.rsplit(std::path::MAIN_SEPARATOR)
        .next()
        .unwrap_or(path)
}
fn folded(s: &str) -> impl Iterator<Item = u8> + '_ {
    s.bytes().map(|b| b.to_ascii_lowercase())
}
fn order(a: &str, b: &str) -> Ordering {
    folded(name(a)).cmp(folded(name(b))).then_with(|| a.cmp(b))
}

impl Store {
    pub fn build(path: &Path, scope: u64, mut entries: Vec<(String, bool)>) -> io::Result<Self> {
        entries.sort_unstable_by(|a, b| order(&a.0, &b.0));
        entries.dedup_by(|a, b| a.0 == b.0);
        let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(parent)?;
        let mut temp = NamedTempFile::new_in(parent)?;
        let mut out = io::BufWriter::new(&mut temp);
        out.write_all(MAGIC)?;
        out.write_all(&scope.to_le_bytes())?;
        out.write_all(&[0; 4])?;
        let mut crc = crc32fast::Hasher::new();
        for (path, dir) in entries {
            for part in [&[if dir { b'd' } else { b'f' }][..], path.as_bytes(), &[0]] {
                crc.update(part);
                out.write_all(part)?;
            }
        }
        out.flush()?;
        drop(out);
        use std::io::{Seek, SeekFrom};
        temp.seek(SeekFrom::Start(12))?;
        temp.write_all(&crc.finalize().to_le_bytes())?;
        temp.persist(path)?;
        Self::load(path, scope)
    }

    pub fn load(path: &Path, scope: u64) -> io::Result<Self> {
        let map = snapshot(path)?;
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        if map.len() < HEADER
            || map.len() > u32::MAX as usize
            || &map[..4] != MAGIC
            || map[4..12] != scope.to_le_bytes()
            || map[12..16] != crc32fast::hash(&map[HEADER..]).to_le_bytes()
        {
            return Err(bad());
        }
        let data = std::str::from_utf8(&map[HEADER..]).map_err(|_| bad())?;
        let mut offsets = Vec::new();
        let mut cursor = HEADER;
        for item in data.split_terminator('\0') {
            if item.len() < 2 || !matches!(item.as_bytes()[0], b'd' | b'f') {
                return Err(bad());
            }
            offsets.push(cursor as u32);
            cursor += item.len() + 1;
        }
        if cursor != map.len() {
            return Err(bad());
        }
        Ok(Self { map, offsets })
    }

    pub fn len(&self) -> usize {
        self.offsets.len()
    }
    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }
    fn at(&self, i: usize) -> (&str, bool) {
        let start = self.offsets[i] as usize;
        let end = self
            .offsets
            .get(i + 1)
            .map_or(self.map.len(), |n| *n as usize);
        (
            std::str::from_utf8(&self.map[start + 1..end - 1]).unwrap_or_default(),
            self.map[start] == b'd',
        )
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, bool)> {
        (0..self.len()).map(|i| self.at(i))
    }
    pub fn prefix<'a>(&'a self, query: &'a str) -> impl Iterator<Item = (&'a str, bool)> + 'a {
        let mut left = 0;
        let mut right = self.len();
        while left < right {
            let mid = left + (right - left) / 2;
            if folded(name(self.at(mid).0)).cmp(folded(query)).is_lt() {
                left = mid + 1;
            } else {
                right = mid;
            }
        }
        (left..self.len())
            .map(|i| self.at(i))
            .take_while(move |(p, _)| {
                name(p)
                    .get(..query.len())
                    .is_some_and(|s| s.eq_ignore_ascii_case(query))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_version_scope_and_checksum() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("index");
        let store = Store::build(
            &path,
            1,
            vec![("hello.txt".into(), false), ("alpha".into(), true)],
        )
        .unwrap();
        assert_eq!(store.prefix("HE").next(), Some(("hello.txt", false)));
        assert!(Store::load(&path, 2).is_err());
        let mut bytes = std::fs::read(&path).unwrap();
        for pos in [3, 16] {
            bytes[pos] ^= 1;
            std::fs::write(&path, &bytes).unwrap();
            assert!(Store::load(&path, 1).is_err());
            bytes[pos] ^= 1;
        }
    }
}
