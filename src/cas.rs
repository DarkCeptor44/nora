use crate::{
    error::Result,
    repo::{NORA_MAIN, NORA_OBJS},
};
use std::{
    fs::{create_dir_all, write},
    hash::Hasher,
    path::Path,
};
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
    if !obj_path.is_file() {
        write(obj_path, bytes)?;
    }

    Ok(hash)
}
