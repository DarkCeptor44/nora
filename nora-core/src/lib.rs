#![forbid(unsafe_code)]
// #![warn(clippy::pedantic, missing_debug_implementations, missing_docs)]

pub(crate) mod cas;
pub mod model;

use crate::{
    cas::store_object,
    model::{Index, IndexEntry},
};
use std::{
    fs::{create_dir_all, metadata, read, write},
    io::{Error, ErrorKind},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

pub const GIT_MAIN: &str = ".git";
pub(crate) const NORA_HEAD_FILE: &str = "HEAD";
pub(crate) const NORA_HEADS: &str = "heads";
pub(crate) const NORA_INDEX: &str = "index";
pub const NORA_MAIN: &str = ".nora";
pub(crate) const NORA_OBJS: &str = "objects";
pub(crate) const NORA_REFS: &str = "refs";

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

pub fn init_repository(repo_path: &Path) -> std::io::Result<()> {
    let nora_dir = repo_path.join(NORA_MAIN);
    if nora_dir.is_dir() {
        return Err(Error::new(
            ErrorKind::AlreadyExists,
            "Repository already initialized",
        ));
    }

    create_dir_all(nora_dir.join(NORA_OBJS))?;
    create_dir_all(nora_dir.join(NORA_REFS).join(NORA_HEADS))?;
    write(nora_dir.join(NORA_HEAD_FILE), "ref: refs/heads/master\n")?;

    Ok(())
}
