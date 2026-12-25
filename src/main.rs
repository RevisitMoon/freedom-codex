//! Freedom Codex 的命令行入口。

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};

#[cfg(unix)]
mod app;
mod asar;
#[cfg(unix)]
mod desktop_41015;
#[cfg(unix)]
mod desktop_41890;
#[cfg(unix)]
mod desktop_46709;
#[cfg(unix)]
mod desktop_48034;
#[cfg(unix)]
mod desktop_accessibility;
#[cfg(unix)]
mod desktop_actions;
#[cfg(unix)]
mod desktop_activity;
#[cfg(unix)]
mod desktop_assets;
#[cfg(unix)]
mod desktop_mini;
#[cfg(unix)]
mod desktop_shortcuts;
#[cfg(unix)]
mod desktop_toys;
#[cfg(unix)]
mod desktop_windows;
mod fast_patch;
#[cfg(unix)]
mod installer;
#[cfg(unix)]
mod macos;
#[cfg(unix)]
mod sidebar_patch;
#[cfg(all(windows, target_arch = "x86_64"))]
mod windows;

/// 安装目标与补丁操作。
#[derive(Parser)]
#[command(version, about = "Build and install Freedom Codex desktop patches")]
struct Cli {
    /// App directory to inspect or patch (required on Windows).
    #[arg(long)]
    app: Option<PathBuf>,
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
    /// Stage and verify the macOS patch while the App is still open.
    #[cfg(target_os = "macos")]
    Stage,
    /// Install the patch and preserve the original bundle.
    Install {
        /// Require an already staged patch for this exact version-build.
        #[arg(long)]
        staged_build: Option<String>,
    },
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
        cfg!(any(
            all(target_os = "macos", target_arch = "aarch64"),
            all(windows, target_arch = "x86_64")
        )),
        "This patch supports Apple Silicon macOS and Windows x64."
    );
    let default = Path::new("/Applications/ChatGPT.app");
    let selected = match cli.app.as_deref() {
        Some(path) => path,
        None if cfg!(target_os = "macos") => default,
        None => anyhow::bail!("Use --app to select the installed Windows app directory."),
    };
    let input = expand_home(selected)?;
    let metadata = input
        .symlink_metadata()
        .with_context(|| format!("Open {}", input.display()))?;
    ensure!(
        metadata.is_dir(),
        "Expected a real app directory at {}",
        input.display()
    );
    let app = input
        .canonicalize()
        .with_context(|| format!("Open {}", input.display()))?;
    #[cfg(unix)]
    return match cli.command {
        Command::Status => installer::status(&app),
        Command::Prepare { output } => installer::prepare(&app, &expand_home(&output)?),
        #[cfg(target_os = "macos")]
        Command::Stage => installer::stage(&app),
        Command::Install { staged_build } => installer::install(&app, staged_build.as_deref()),
        Command::Restore => installer::restore(&app),
    };
    #[cfg(all(windows, target_arch = "x86_64"))]
    return match cli.command {
        Command::Status => windows::status(&app),
        Command::Prepare { output } => windows::prepare(&app, &expand_home(&output)?),
        Command::Install { .. } | Command::Restore => {
            anyhow::bail!("On Windows, use prepare to create a standalone copy.")
        }
    };
    #[cfg(not(any(unix, all(windows, target_arch = "x86_64"))))]
    anyhow::bail!("Unsupported platform")
}

fn expand_home(path: &Path) -> Result<PathBuf> {
    let Ok(relative) = path.strip_prefix("~") else {
        return Ok(path.to_path_buf());
    };
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home =
        env::var_os(variable).with_context(|| format!("{variable} is required to expand ~"))?;
    Ok(PathBuf::from(home).join(relative))
}
