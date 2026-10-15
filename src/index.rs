use crate::{
    cas::store_object,
    error::{Error, Result},
    repo::{NORA_INDEX, NORA_MAIN},
    status::load_gitignore,
};
use globset::GlobSet;
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string_pretty};
use std::{
    collections::HashMap,
    fs::{metadata, read, read_dir, read_to_string, write},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

/// An in-memory representation of the index
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    /// The files in the index
    pub entries: HashMap<String, IndexEntry>,
}

impl Index {
    /// Loads the index from disk
    ///
    /// ## Arguments
    ///
    /// * `repo_path` - The path to the repository
    ///
    /// ## Returns
    ///
    /// * `Result<Index, Error>` - The index
    ///
    /// ## Errors
    ///
    /// * `nora::Error` - If the index could not be loaded
    pub fn load<P>(repo_path: P) -> Result<Self>
    where
        P: AsRef<Path>,
    {
        fn inner(repo_path: &Path) -> Result<Index> {
            let index_path = repo_path.join(NORA_MAIN).join(NORA_INDEX);
            if !index_path.is_file() {
                return Ok(Index::default());
            }

            let data = read_to_string(index_path)?;
            let index: Index = from_str(&data).unwrap_or_default();

            Ok(index)
        }

        inner(repo_path.as_ref())
    }

    /// Saves the index to disk
    ///
    /// ## Arguments
    ///
    /// * `repo_path` - The path to the repository
    ///
    /// ## Errors
    ///
    /// * `nora::Error` - If the index could not be saved
    pub fn save<P>(&self, repo_path: P) -> Result<()>
    where
        P: AsRef<Path>,
    {
        fn inner(index: &Index, repo_path: &Path) -> Result<()> {
            let index_path = repo_path.join(NORA_MAIN).join(NORA_INDEX);
            let data = to_string_pretty(index)?;

            write(index_path, data)?;

            Ok(())
        }

        inner(self, repo_path.as_ref())
    }
}

/// An entry in the index
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IndexEntry {
    /// The path to the file
    pub path: PathBuf,

    /// The hash of the file
    pub hash: String,

    /// The modified time of the file
    pub modified_time: u64,
}

/// Adds a file to the index
///
/// ## Arguments
///
/// * `repo_path` - The path to the repository
/// * `entry_path` - The path to the file
///
/// ## Returns
///
/// * `Result<Vec<String>, Error>` - The hashes of the files added
///
/// ## Errors
///
/// * `nora::Error` - If the file could not be added
pub fn add_file<P, Q>(repo_path: P, entry_path: Q) -> Result<Vec<String>>
where
    P: AsRef<Path>,
    Q: AsRef<Path>,
{
    fn inner(repo_path: &Path, entry_path: &Path) -> Result<Vec<String>> {
        let ignore_set = load_gitignore(repo_path)?;
        let full_path = if entry_path.is_absolute() {
            entry_path.to_path_buf()
        } else {
            repo_path.join(entry_path)
        };

        let mut files = Vec::new();
        if full_path.is_file() {
            let rel_str = to_relative_slash(repo_path, &full_path);
            if ignore_set.is_match(&rel_str) {
                return Err(Error::Ignored(PathBuf::from(rel_str)));
            }

            files.push(full_path);
        } else if full_path.is_dir() {
            resolve_paths(&full_path, repo_path, &ignore_set, &mut files)?;
        }

        let mut index = Index::load(repo_path)?;
        let mut hashes = Vec::new();

        for file_path in files {
            let rel_str = to_relative_slash(repo_path, &file_path);
            let bytes = read(&file_path)?;
            let hash = store_object(repo_path, &bytes)?;

            let metadata = metadata(&file_path)?;
            let modified_time = metadata
                .modified()?
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            index.entries.insert(
                rel_str.clone(),
                IndexEntry {
                    path: PathBuf::from(&*rel_str),
                    hash: hash.clone(),
                    modified_time,
                },
            );
            hashes.push(hash);
        }

        index.save(repo_path)?;

        Ok(hashes)
    }

    inner(repo_path.as_ref(), entry_path.as_ref())
}

pub fn resolve_paths(
    dir: &Path,
    repo_path: &Path,
    ignore_set: &GlobSet,
    files: &mut Vec<PathBuf>,
) -> Result<()> {
    for entry in read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let rel_str = to_relative_slash(repo_path, &path);

        if ignore_set.is_match(&rel_str) {
            continue;
        }

        if path.is_dir() {
            resolve_paths(&path, repo_path, ignore_set, files)?;
        } else if path.is_file() {
            files.push(path);
        }
    }

    Ok(())
}

pub fn to_relative_slash(repo_path: &Path, file_path: &Path) -> String {
    let rel = file_path.strip_prefix(repo_path).unwrap_or(file_path);
    rel.to_string_lossy().replace('\\', "/")
}
