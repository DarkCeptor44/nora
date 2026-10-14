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

/// An in-memory representation of the index
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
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
    /// * `std::io::Result<Index>` - The index
    ///
    /// ## Errors
    ///
    /// * `std::io::Error` - If the index could not be loaded
    pub fn load<P>(repo_path: P) -> std::io::Result<Self>
    where
        P: AsRef<Path>,
    {
        fn inner(repo_path: &Path) -> std::io::Result<Index> {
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
    /// * `std::io::Error` - If the index could not be saved
    pub fn save<P>(&self, repo_path: P) -> std::io::Result<()>
    where
        P: AsRef<Path>,
    {
        fn inner(index: &Index, repo_path: &Path) -> std::io::Result<()> {
            let index_path = repo_path.join(NORA_MAIN).join(NORA_INDEX);
            let data = to_string_pretty(index)?;

            write(index_path, data)?;

            Ok(())
        }

        inner(self, repo_path.as_ref())
    }
}

/// An entry in the index
#[derive(Debug, Clone, Serialize, Deserialize)]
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
/// * `file_path` - The path to the file
///
/// ## Returns
///
/// * `std::io::Result<String>` - The hash of the file
///
/// ## Errors
///
/// * `std::io::Error` - If the file could not be added
pub fn add_file<P, Q>(repo_path: P, file_path: Q) -> std::io::Result<String>
where
    P: AsRef<Path>,
    Q: AsRef<Path>,
{
    fn inner(repo_path: &Path, file_path: &Path) -> std::io::Result<String> {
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

    inner(repo_path.as_ref(), file_path.as_ref())
}
