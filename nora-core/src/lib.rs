#![forbid(unsafe_code)]
#![warn(clippy::pedantic, missing_debug_implementations, missing_docs)]

//! # Nora
//!
//! A simple version control system written to understand how something like Git works.

pub(crate) mod cas;
pub(crate) mod index;
pub(crate) mod objects;
pub(crate) mod repo;
pub(crate) mod status;

pub use crate::{
    index::{Index, IndexEntry, add_file},
    repo::init_repository,
    status::{RepoStatus, get_status},
};
