use crate::{Error, error::Result};
use std::{
    fs::{create_dir_all, write},
    path::{Path, PathBuf},
};

pub(crate) const GIT_IGNORE: &str = ".gitignore";
pub(crate) const GIT_MAIN: &str = ".git";
pub(crate) const NORA_HEAD_FILE: &str = "HEAD";
pub(crate) const NORA_HEADS: &str = "heads";
pub(crate) const NORA_INDEX: &str = "index";
pub(crate) const NORA_MAIN: &str = ".nora";
pub(crate) const NORA_OBJS: &str = "objects";
pub(crate) const NORA_REFS: &str = "refs";

/// Initializes a repository
///
/// ## Arguments
///
/// * `repo_path` - The path to the repository
///
/// ## Returns
///
/// * `Result<PathBuf, Error>` - The path to the repository
///
/// ## Errors
///
/// * `nora::Error` - If the repository could not be initialized
pub fn init_repository<P>(repo_path: P) -> Result<PathBuf>
where
    P: AsRef<Path>,
{
    fn inner(repo_path: &Path) -> Result<PathBuf> {
        let nora_dir = repo_path.join(NORA_MAIN);
        if nora_dir.is_dir() {
            return Err(Error::AlreadyInitialized(nora_dir));
        }

        create_dir_all(nora_dir.join(NORA_OBJS))?;
        create_dir_all(nora_dir.join(NORA_REFS).join(NORA_HEADS))?;
        write(nora_dir.join(NORA_HEAD_FILE), "ref: refs/heads/master\n")?;

        Ok(nora_dir)
    }

    inner(repo_path.as_ref())
}
