use crate::{
    cas::store_object,
    repo::{NORA_INDEX, NORA_MAIN},
};
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string_pretty};
use std::{
    collections::HashMap,
    fs::{metadata, read, read_to_string, write},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Index {
    pub entries: HashMap<String, IndexEntry>,
}

impl Index {
    pub fn load(repo_path: &Path) -> std::io::Result<Self> {
        let index_path = repo_path.join(NORA_MAIN).join(NORA_INDEX);
        if !index_path.is_file() {
            return Ok(Self::default());
        }

        let data = read_to_string(index_path)?;
        let index: Index = from_str(&data).unwrap_or_default();

        Ok(index)
    }

    pub fn save(&self, repo_path: &Path) -> std::io::Result<()> {
        let index_path = repo_path.join(NORA_MAIN).join(NORA_INDEX);
        let data = to_string_pretty(self)?;

        write(index_path, data)?;

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexEntry {
    pub path: PathBuf,
    pub hash: String,
    pub modified_time: u64,
}

pub fn add_file(repo_path: &Path, file_path: &Path) -> std::io::Result<String> {
    let bytes = read(file_path)?;
    let hash = store_object(repo_path, &bytes)?;
    let mut index = Index::load(repo_path)?;
    let relative_path = file_path
        .strip_prefix(repo_path)
        .unwrap_or(file_path)
        .to_string_lossy()
        .into_owned();

    let metadata = metadata(file_path)?;
    let modified_time = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    index.entries.insert(
        relative_path.clone(),
        IndexEntry {
            path: PathBuf::from(relative_path),
            hash: hash.clone(),
            modified_time,
        },
    );
    index.save(repo_path)?;

    Ok(hash)
}
