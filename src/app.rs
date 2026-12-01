//! 校验桌面版构建，并在临时目录生成已签名的补丁副本。

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tempfile::{Builder, TempDir};

use crate::{asar::Archive, fast_patch::speed_replacements, macos};

pub(crate) const VERSION: &str = "26.1120.50957";
pub(crate) const BUILD: &str = "30866";
pub(crate) const BUNDLE_IDENTIFIER: &str = "com.openai.codex";
pub(crate) const STOCK_ASAR_SHA256: &str =
    "c6488597167abbbeff5a2422cdbe63f7466143b9770a224c9bc6ac2168631f13";
pub(crate) const EARLIER_REPAIR_ASAR_SHA256: &str =
    "d2a8e993e9a6a6a570bcf78eefb169b11af569c982d1efda8a580a96c0dba0b0";
pub(crate) const ASAR_PATH: &str = "Contents/Resources/app.asar";
pub(crate) const BUNDLE_NAME: &str = "ChatGPT.app";

/// 从 App 的 Info.plist 读取的版本与标识。
#[derive(Deserialize)]
pub(crate) struct BuildIdentity {
    #[serde(rename = "CFBundleShortVersionString")]
    pub(crate) version: String,
    #[serde(rename = "CFBundleVersion")]
    pub(crate) build: String,
    #[serde(rename = "CFBundleIdentifier")]
    pub(crate) identifier: String,
}

impl BuildIdentity {
    /// 读取实际 App 包的身份，拒绝指向其他路径的 App 符号链接。
    pub(crate) fn read(app: &Path) -> Result<Self> {
        let info = app
            .symlink_metadata()
            .with_context(|| format!("Open {}", app.display()))?;
        ensure!(
            info.is_dir() && app.extension() == Some(OsStr::new("app")),
            "Expected a real .app directory at {}",
            app.display()
        );
        let plist = app.join(macos::PLIST);
        plist::from_file(&plist).with_context(|| format!("Read {}", plist.display()))
    }

    /// 当前补丁只接受已验证的桌面版构建。
    pub(crate) fn supported(&self) -> bool {
        self.identifier == BUNDLE_IDENTIFIER && self.version == VERSION && self.build == BUILD
    }

    /// 拒绝未适配的构建并输出期望的应用版本。
    pub(crate) fn require_supported(app: &Path) -> Result<()> {
        ensure!(
            Self::read(app)?.supported(),
            "Unsupported App at {}. Expected {BUNDLE_IDENTIFIER} {VERSION} ({BUILD}).",
            app.display()
        );
        Ok(())
    }
}

/// 与原安装收据兼容的版本与构建键。
pub(crate) fn build_key() -> String {
    format!("{VERSION}-{BUILD}")
}

/// 将签名后的 App 与临时目录绑定，由持有者决定何时发布副本。
pub(crate) struct PreparedPatch {
    directory: TempDir,
    pub(crate) sha256: String,
    pub(crate) changed_resources: usize,
}

impl PreparedPatch {
    /// 在隔离目录内复制官方 App、重写 ASAR 并校验生成结果。
    pub(crate) fn build(source: &Path) -> Result<Self> {
        verify_stock_bundle(source)?;
        let directory = Builder::new()
            .prefix("freedom-codex-build-")
            .tempdir_in("/private/tmp")?;
        let staged = directory.path().join(BUNDLE_NAME);
        copy_bundle(source, &staged)?;
        // 复制期间桌面版可能自动更新，需要重新校验副本。
        verify_stock_bundle(&staged)?;

        let installed_archive = staged.join(ASAR_PATH);
        let archive = Archive::open(&installed_archive)?;
        let replacements = speed_replacements(&archive)?;
        ensure!(!replacements.is_empty(), "No verified Fast rules matched.");
        let rewritten_archive = directory.path().join("app.asar");
        let new_header_digest = archive.rewrite(&rewritten_archive, &replacements)?;
        fs::set_permissions(
            &rewritten_archive,
            fs::metadata(&installed_archive)?.permissions(),
        )?;
        fs::rename(&rewritten_archive, &installed_archive)?;

        macos::finalize_bundle(&staged, archive.header_digest(), &new_header_digest)?;
        macos::verify_bundle(&staged, false)?;
        let sha256 = file_sha256(&installed_archive)?;
        Ok(Self {
            directory,
            sha256,
            changed_resources: replacements.len(),
        })
    }

    pub(crate) fn app(&self) -> PathBuf {
        self.directory.path().join(BUNDLE_NAME)
    }
}

fn verify_stock_bundle(app: &Path) -> Result<()> {
    BuildIdentity::require_supported(app)?;
    ensure!(
        file_sha256(&app.join(ASAR_PATH))? == STOCK_ASAR_SHA256,
        "Source ASAR differs from the supported, signed original at {}",
        app.display()
    );
    macos::verify_bundle(app, true)
}

/// 按顺序读取文件内容，避免将整个 ASAR 加载到内存。
pub(crate) fn file_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| format!("Read {}", path.display()))?;
    let mut digest = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(format!("{:x}", digest.finalize()))
}

/// 复制 App 包并保留包内符号链接和签名文件。
pub(crate) fn copy_bundle(source: &Path, destination: &Path) -> Result<()> {
    require_unused_path(destination)?;
    let status = Command::new("/bin/cp")
        .arg("-cR")
        .arg(source)
        .arg(destination)
        .status()
        .context("Start macOS cp")?;
    ensure!(
        status.success(),
        "Could not copy the App to {}",
        destination.display()
    );
    Ok(())
}

/// 新产物只能写到尚未占用的路径，悬空符号链接也视为占用。
pub(crate) fn require_unused_path(path: &Path) -> Result<()> {
    match path.symlink_metadata() {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("Inspect {}", path.display())),
        Ok(_) => anyhow::bail!("Path already exists: {}", path.display()),
    }
}
