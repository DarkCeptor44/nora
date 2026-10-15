#![forbid(unsafe_code)]
#![warn(clippy::pedantic, missing_debug_implementations, missing_docs)]
#![cfg_attr(
    feature = "bench",
    allow(missing_docs, clippy::must_use_candidate, clippy::missing_errors_doc)
)]

//! # Nora
//!
//! A lightweight, synchronous local version control system engine written in Rust (a "toy Git"). It provides a simple, easy-to-use API for working with codebase tracking and version control. It does not rely on Git, but it does read `.gitignore` files instead of `.noraignore`. The entire project is also meant to resemble Git, such as CAS (Content Addressable Storage), Commit, and Tree objects. Where Nora differs from Git is that it uses JSON for the index for simplicity, and it doesn't compress the objects or store them in sub-directories with extra headers, etc, for inspectability.
//!
//! ## Installation
//!
//! You can add Nora to your project by adding the following to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! nora = { git = "https://github.com/DarkCeptor44/nora.git", branch = "master", default_features = false }
//! ```
//!
//! Or through cargo:
//!
//! ```bash
//! cargo add --git https://github.com/DarkCeptor44/nora.git --no-default-features
//! ```

declare_mod!(cas);
pub(crate) mod error;
pub(crate) mod index;
pub(crate) mod objects;
pub(crate) mod repo;
pub(crate) mod status;
pub(crate) mod test;

pub use crate::{
    error::Error,
    index::{Index, IndexEntry, add_file},
    repo::init_repository,
    status::{RepoStatus, get_status},
};
