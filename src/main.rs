//! Freedom Codex 的命令行入口。

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};

mod app;
mod asar;
mod fast_patch;
mod installer;
mod macos;

/// 安装目标与补丁操作。
#[derive(Parser)]
#[command(version, about = "Build and install the Codex desktop Fast patch")]
struct Cli {
    /// App bundle to inspect or patch.
    #[arg(long, default_value = "/Applications/ChatGPT.app")]
    app: PathBuf,
    #[command(subcommand)]
    command: Command,
}

/// 本地 App 包支持的操作。
#[derive(Subcommand)]
enum Command {
    /// Inspect the App without modifying it.
    Status,
    /// Generate a verified copy at a new path.
    Prepare {
        #[arg(long)]
        output: PathBuf,
    },
    /// Install the patch and preserve the original bundle.
    Install,
    /// Atomically restore the signed original bundle.
    Restore,
}

fn main() -> ExitCode {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("freedom-codex: {error:#}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(cli: Cli) -> Result<()> {
    ensure!(
        cfg!(all(target_os = "macos", target_arch = "aarch64")),
        "This patch supports Apple Silicon macOS only."
    );
    let input = expand_home(&cli.app)?;
    let metadata = input
        .symlink_metadata()
        .with_context(|| format!("Open {}", input.display()))?;
    ensure!(
        metadata.is_dir(),
        "Expected a real .app directory at {}",
        input.display()
    );
    let app = input
        .canonicalize()
        .with_context(|| format!("Open {}", input.display()))?;
    match cli.command {
        Command::Status => installer::status(&app),
        Command::Prepare { output } => installer::prepare(&app, &expand_home(&output)?),
        Command::Install => installer::install(&app),
        Command::Restore => installer::restore(&app),
    }
}

fn expand_home(path: &Path) -> Result<PathBuf> {
    let Ok(relative) = path.strip_prefix("~") else {
        return Ok(path.to_path_buf());
    };
    let home = env::var_os("HOME").context("HOME is required to expand ~")?;
    Ok(PathBuf::from(home).join(relative))
}
