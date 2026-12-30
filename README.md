# Nora

A lightweight, synchronous local version control system engine written in Rust (a "toy Git"). It provides a simple, easy-to-use API for working with codebase tracking and version control. It does not rely on Git, but it does read `.gitignore` files instead of `.noraignore`. The entire project is also meant to resemble Git, such as CAS (Content Addressable Storage), Commit, and Tree objects. Where Nora differs from Git is that it uses JSON for the index for simplicity, and it doesn't compress the objects or store them in sub-directories with extra headers, etc, for inspectability.

## Installation

```bash
cargo install --git https://github.com/DarkCeptor44/nora
```

To use it as a library, add `nora` as a dependency in your `Cargo.toml`:

```toml
[dependencies]
nora = { git = "https://github.com/DarkCeptor44/nora.git", branch = "master", default_features = false }
# `default_features = false` prevents pulling in CLI dependencies like clap for just library use
```

Or through cargo:

```bash
cargo add --git https://github.com/DarkCeptor44/nora.git --no-default-features
```
