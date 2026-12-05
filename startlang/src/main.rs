//! The `startlang` binary: its command line (`tui`, `run`, `format`, `lsp`),
//! and the command it runs.

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use std::process::exit;

use startlang::{format, lsp, run, tui};

// ============================================================================
// Command line
// ============================================================================

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// interactive session in a terminal UI
    Tui,
    /// interpret a file
    Run {
        path: PathBuf,

        #[arg(long, value_delimiter = ',')]
        /// print the IR built by these phases
        debug: Vec<run::Debug>,
    },

    /// format a file
    Format {
        path: PathBuf,

        #[command(flatten)]
        mode: ModeFlags,
    },

    /// run lsp
    Lsp,
}

/// what `format` does with the formatted text: one flag at most, `--overwrite`
/// without any
#[derive(Args)]
#[group(multiple = false)]
struct ModeFlags {
    /// print formatted file
    #[arg(long)]
    print: bool,

    /// diff view of formatted file
    #[arg(long)]
    diff: bool,

    /// format file inplace
    #[arg(long)]
    overwrite: bool,
}

impl From<ModeFlags> for format::Mode {
    fn from(flags: ModeFlags) -> Self {
        if flags.print {
            format::Mode::Print
        } else if flags.diff {
            format::Mode::Diff
        } else {
            format::Mode::Overwrite
        }
    }
}

impl Commands {
    /// run the command: its exit code
    async fn run(self) -> i32 {
        match self {
            Commands::Tui => tui::run(),
            Commands::Run { path, debug } => run::run(&path, &debug),
            Commands::Format { path, mode } => format::run(&path, mode.into()),
            Commands::Lsp => {
                lsp::run().await;
                0
            }
        }
    }
}

// ============================================================================
// Main
// ============================================================================

#[tokio::main]
async fn main() {
    exit(Cli::parse().command.run().await)
}
