use crate::{
    Error,
    error::Result,
    repo::{NORA_MAIN, NORA_OBJS},
};
use std::{
    fs::create_dir_all,
    hash::Hasher,
    io::{Error as IOError, ErrorKind as IOErrorKind, Write},
    path::Path,
};
use tempfile::NamedTempFile;
use twox_hash::XxHash3_64;

pub fn hash_content(bytes: &[u8]) -> String {
    let mut hasher = XxHash3_64::with_seed(0);
    hasher.write(bytes);
    format!("{:016x}", hasher.finish())
}

pub fn store_object(repo_path: &Path, bytes: &[u8]) -> Result<String> {
    let hash = hash_content(bytes);
    let obj_dir = repo_path.join(NORA_MAIN).join(NORA_OBJS);
    create_dir_all(&obj_dir)?;

    let obj_path = obj_dir.join(&hash);
    let obj_path_parent = obj_path.parent().ok_or(Error::IO(IOError::new(
        IOErrorKind::NotFound,
        "parent directory not found",
    )))?;
    if !obj_path.is_file() {
        let mut file = NamedTempFile::new_in(obj_path_parent)?;
        file.write_all(bytes)?;
        file.flush()?;
        match file.persist(&obj_path) {
            Ok(_) => {}
            Err(e) if e.error.kind() == IOErrorKind::AlreadyExists => {}
            Err(e) => return Err(Error::IO(e.error)),
        }
    }

    Ok(hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::fs::{read, read_dir};
    use tempfile::tempdir;

    #[test]
    fn test_hash_content_determinism() {
        let data = b"nora content-addressable storage";
        let hash1 = hash_content(data);
        let hash2 = hash_content(data);

        assert_eq!(hash1, hash2, "hashes should be equal");
        assert!(!hash1.is_empty(), "hash should not be empty");
    }

    #[test]
    fn test_hash_content_uniqueness() {
        let data1 = b"content a";
        let data2 = b"content b";

        let hash1 = hash_content(data1);
        let hash2 = hash_content(data2);

        assert_ne!(hash1, hash2, "hashes should be different");
    }

    #[test]
    fn test_store_object_creates_file() -> Result<()> {
        let dir = tempdir()?;
        let repo_path = dir.path();
        let data = b"hello nora cas";
        let hash = store_object(repo_path, data)?;
        let obj_path = repo_path.join(NORA_MAIN).join(NORA_OBJS).join(&hash);

        assert!(obj_path.is_file(), "object file should exist");

        let content = read(&obj_path)?;
        assert_eq!(content, data, "content should be equal");

        Ok(())
    }

    #[test]
    fn test_store_object_idempotency() -> Result<()> {
        let dir = tempdir()?;
        let repo_path = dir.path();
        let data = b"duplicate object test";

        let hash1 = store_object(repo_path, data)?;
        let hash2 = store_object(repo_path, data)?;

        assert_eq!(hash1, hash2, "hashes should be equal");

        let obj_dir = repo_path.join(NORA_MAIN).join(NORA_OBJS);
        let entries: Vec<_> = read_dir(obj_dir)?.collect();
        assert_eq!(entries.len(), 1, "object directory should have one entry");

        Ok(())
    }
}
