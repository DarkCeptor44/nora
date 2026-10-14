#![forbid(unsafe_code)]

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;

const BIN_NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(about, version, long_about = None, propagate_version = true)]
struct App {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Add a file to the repository")]
    Add {
        #[arg(help = "The file to add")]
        file: PathBuf,
    },

    #[command(about = "Create a new commit")]
    Commit {
        #[arg(short, long, help = "The commit message")]
        message: String,
    },

    #[command(about = "Initialize a new repository")]
    Init,
}

fn main() {
    if let Err(e) = main_impl() {
        eprintln!("{}", format!("{BIN_NAME}: {e:?}").red());
    }
}

fn main_impl() -> Result<()> {
    let args = App::parse();

    println!("{args:?}");

    Ok(())
}
