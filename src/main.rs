#![forbid(unsafe_code)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use nora::{add_file, get_status, init_repository};
use std::{
    env::current_dir,
    path::{Path, PathBuf},
};

const BIN_NAME: &str = env!("CARGO_BIN_NAME");

#[derive(Debug, Parser)]
#[command(about, version, long_about = None, propagate_version = true)]
struct App {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Add a file to the repository", aliases = ["a"])]
    Add {
        #[arg(help = "The file to add")]
        file: PathBuf,
    },

    #[command(about = "Create a new commit", aliases = ["c"])]
    Commit {
        #[arg(short, long, help = "The commit message")]
        message: String,
    },

    #[command(about = "Initialize a new repository", aliases = ["i"])]
    Init,

    #[command(about = "Show the status of the repository", aliases = ["s"])]
    Status,
}

fn main() {
    if let Err(e) = main_impl() {
        eprintln!("{}", format!("{BIN_NAME}: {e:?}").red());
    }
}

fn main_impl() -> Result<()> {
    let args = App::parse();

    match args.command {
        Command::Add { file } => handle_add(&file)?,
        Command::Init => handle_init()?,
        Command::Status => handle_status()?,
        _ => todo!(),
    }

    Ok(())
}

fn handle_add(file_path: &Path) -> Result<()> {
    let current_dir = current_dir()?;
    let hashes = add_file(&current_dir, file_path)?;

    println!("Added files to index:");
    for hash in hashes {
        println!("  {hash}");
    }
    println!();

    Ok(())
}

fn handle_init() -> Result<()> {
    let current_dir = current_dir()?;
    let nora_dir = init_repository(&current_dir)?;

    println!(
        "{}",
        format!(
            "Initialized empty nora repository in {}",
            nora_dir.display()
        )
        .green()
    );
    Ok(())
}

fn handle_status() -> Result<()> {
    let current_dir = current_dir()?;
    let status = get_status(&current_dir)?;

    if status.untracked.is_empty() && status.modified.is_empty() && status.deleted.is_empty() {
        println!("Working tree clean");
        return Ok(());
    }

    if !status.modified.is_empty() {
        println!("Changes not staged for commit:");
        for path in status.modified {
            println!("\tmodified:    {}", path.display());
        }
        println!();
    }

    if !status.deleted.is_empty() {
        println!("Changes not staged for commit (deleted):");
        for path in status.deleted {
            println!("\tdeleted:    {}", path.display());
        }
        println!();
    }

    if !status.untracked.is_empty() {
        println!("Untracked files:");
        for path in status.untracked {
            println!("\t{}:", path.display());
        }
    }

    Ok(())
}
