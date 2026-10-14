#![forbid(unsafe_code)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use nora_core::{NORA_MAIN, init_repository};
use std::{env::current_dir, path::PathBuf};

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

    match args.command {
        Command::Init => handle_init()?,
        _ => todo!(),
    }

    Ok(())
}

fn handle_init() -> Result<()> {
    let current_dir = current_dir()?;
    init_repository(&current_dir)?;

    println!(
        "{}",
        format!(
            "Initialized empty nora repository in {}",
            current_dir.join(NORA_MAIN).display()
        )
        .green()
    );
    Ok(())
}
