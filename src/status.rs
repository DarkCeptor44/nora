use crate::{
    cas::hash_content,
    index::Index,
    repo::{GIT_IGNORE, GIT_MAIN, NORA_MAIN},
};
use globset::{Glob, GlobSet, GlobSetBuilder};
use std::{
    collections::HashSet,
    fs::{read, read_dir, read_to_string},
    path::{Path, PathBuf},
};

/// The status of a repository
#[derive(Debug)]
pub struct RepoStatus {
    /// Untracked files
    pub untracked: Vec<PathBuf>,

    /// Modified files
    pub modified: Vec<PathBuf>,

    /// Deleted files
    pub deleted: Vec<PathBuf>,
}

/// Gets the status of a repository
///
/// ## Arguments
///
/// * `repo_path` - The path to the repository
///
/// ## Returns
///
/// * `anyhow::Result<RepoStatus>` - The status of the repository
///
/// ## Errors
///
/// * `anyhow::Error` - If the status could not be retrieved
pub fn get_status<P>(repo_path: P) -> anyhow::Result<RepoStatus>
where
    P: AsRef<Path>,
{
    fn inner(repo_path: &Path) -> anyhow::Result<RepoStatus> {
        let index = Index::load(repo_path)?;
        let ignore_set = load_gitignore(repo_path)?;

        let mut untracked = Vec::new();
        let mut modified = Vec::new();
        let mut seen_in_workdir = HashSet::new();

        scan_dir(
            repo_path,
            repo_path,
            &index,
            &ignore_set,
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

    inner(repo_path.as_ref())
}

pub fn load_gitignore(repo_path: &Path) -> anyhow::Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    let gitignore_path = repo_path.join(GIT_IGNORE);

    let nora_aux = format!("{NORA_MAIN}/**");
    let git_aux = format!("{GIT_MAIN}/**");

    builder.add(Glob::new(&nora_aux)?);
    builder.add(Glob::new(&git_aux)?);
    builder.add(Glob::new(NORA_MAIN)?);
    builder.add(Glob::new(GIT_MAIN)?);

    if gitignore_path.is_file() {
        let content = read_to_string(gitignore_path)?;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let pattern = if let Some(stripped) = line.strip_prefix('/') {
                stripped
            } else {
                line
            };
            let formatted_pattern = if pattern.ends_with('/') {
                format!("{pattern}**")
            } else {
                pattern.to_string()
            };

            if let Ok(glob) = Glob::new(&formatted_pattern) {
                builder.add(glob);
            }
        }
    }

    Ok(builder.build().unwrap_or_default())
}

pub fn scan_dir(
    dir: &Path,
    repo_path: &Path,
    index: &Index,
    ignore_set: &GlobSet,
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
        let rel_path = path
            .strip_prefix(repo_path)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();

        if ignore_set.is_match(&rel_path) {
            continue;
        }

        if path.is_dir() {
            scan_dir(
                &path, repo_path, index, ignore_set, untracked, modified, seen,
            )?;
        } else if path.is_file() {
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
