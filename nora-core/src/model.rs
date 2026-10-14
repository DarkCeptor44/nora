use crate::{GIT_MAIN, NORA_INDEX, NORA_MAIN, cas::hash_content};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string_pretty};
use std::{
    collections::{HashMap, HashSet},
    fs::{read, read_dir, read_to_string, write},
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

#[derive(Debug)]
pub struct RepoStatus {
    pub untracked: Vec<PathBuf>,
    pub modified: Vec<PathBuf>,
    pub deleted: Vec<PathBuf>,
}

pub fn get_status(repo_path: &Path) -> std::io::Result<RepoStatus> {
    let index = Index::load(repo_path)?;
    let mut untracked = Vec::new();
    let mut modified = Vec::new();
    let mut seen_in_workdir = HashSet::new();

    fn scan_dir(
        dir: &Path,
        repo_path: &Path,
        index: &Index,
        untracked: &mut Vec<PathBuf>,
        modified: &mut Vec<PathBuf>,
        seen: &mut HashSet<String>,
    ) -> std::io::Result<()> {
        if !dir.is_dir() {
            return Ok(());
        }

        for entry in read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let file_name = entry.file_name();
            let name_lossy = file_name.to_string_lossy();

            if path.is_dir() && (name_lossy == NORA_MAIN || name_lossy == GIT_MAIN) {
                continue;
            }

            if path.is_dir() {
                scan_dir(&path, repo_path, index, untracked, modified, seen)?;
            } else if path.is_file() {
                let rel_path = path
                    .strip_prefix(repo_path)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned();

                seen.insert(rel_path.clone());
                if let Some(index_entry) = index.entries.get(&rel_path) {
                    let bytes = read(&path)?;
                    let current_hash = hash_content(&bytes);

                    if current_hash != index_entry.hash {
                        modified.push(PathBuf::from(rel_path));
                    }
                } else {
                    untracked.push(PathBuf::from(rel_path));
                }
            }
        }

        Ok(())
    }

    scan_dir(
        repo_path,
        repo_path,
        &index,
        &mut untracked,
        &mut modified,
        &mut seen_in_workdir,
    )?;

    let mut deleted = Vec::new();
    for rel_path in index.entries.keys() {
        if !seen_in_workdir.contains(rel_path) {
            deleted.push(PathBuf::from(rel_path));
        }
    }

    Ok(RepoStatus {
        untracked,
        modified,
        deleted,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntry {
    pub name: String,
    pub path: PathBuf,
    pub hash: String,
}
