use crate::{NORA_INDEX, NORA_MAIN};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string_pretty};
use std::{
    collections::HashMap,
    fs::{read_to_string, write},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commit {
    pub parent_hash: Option<String>,
    pub tree_hash: String,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntry {
    pub name: String,
    pub path: PathBuf,
    pub hash: String,
}
