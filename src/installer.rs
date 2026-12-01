//! 管理 App 补丁的发布、安装记录和原子回退。

use std::ffi::{CString, OsStr, OsString};
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::ErrorKind;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use tempfile::Builder;

use crate::app::{
    ASAR_PATH, BUNDLE_NAME, BuildIdentity, EARLIER_REPAIR_ASAR_SHA256, PreparedPatch,
    STOCK_ASAR_SHA256, build_key, copy_bundle, file_sha256, require_unused_path,
};
use crate::macos::verify_bundle;

const NATIVE_TOOLS: &str = "Contents/Resources/cua_node";
const RECEIPT_NAME: &str = "receipt.json";

/// 同一构建的安装收据，与 v0.1.0 使用相同的磁盘格式。
#[derive(Deserialize, Serialize)]
struct Receipt {
    build: String,
    stock_sha256: String,
    patched_sha256: String,
}

/// 选定 App 的本地回退记录。
struct Backup {
    storage: PathBuf,
    directory: PathBuf,
    bundle: PathBuf,
}

impl Backup {
    fn for_app(app: &Path) -> Result<Self> {
        let parent = app.parent().context("App has no parent directory")?;
        let stem = app.file_stem().context("App has no file name")?;
        let mut storage_name = OsString::from(".freedom-codex-");
        storage_name.push(stem);
        let storage = parent.join(storage_name);
        let directory = storage.join(build_key());
        let bundle = directory.join(BUNDLE_NAME);
        Ok(Self {
            storage,
            directory,
            bundle,
        })
    }

    fn lock(&self) -> Result<File> {
        match DirBuilder::new().mode(0o700).create(&self.storage) {
            Ok(()) => (),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => (),
            Err(error) => {
                return Err(error).with_context(|| format!("Create {}", self.storage.display()));
            }
        }
        require_real_dir(&self.storage)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.storage.join("lock"))
            .context("Open the installation lock")?;
        ensure!(
            lock.metadata()?.is_file(),
            "Installation lock must be a regular file."
        );
        lock.lock().context("Acquire the installation lock")?;
        Ok(lock)
    }

    fn exists(&self) -> Result<bool> {
        match self.directory.symlink_metadata() {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => {
                Err(error).with_context(|| format!("Inspect {}", self.directory.display()))
            }
        }
    }

    fn read(&self) -> Result<Receipt> {
        require_real_dir(&self.storage)?;
        require_real_dir(&self.directory)?;
        BuildIdentity::require_supported(&self.bundle)?;
        let path = self.directory.join(RECEIPT_NAME);
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&path)
            .with_context(|| format!("Open {}", path.display()))?;
        let metadata = file.metadata()?;
        ensure!(
            metadata.is_file() && metadata.len() <= 4096,
            "Invalid backup receipt file."
        );
        let receipt: Receipt = serde_json::from_reader(file).context("Read the backup receipt")?;
        let patched = &receipt.patched_sha256;
        ensure!(
            receipt.build == build_key()
                && receipt.stock_sha256 == STOCK_ASAR_SHA256
                && patched != STOCK_ASAR_SHA256
                && patched.len() == 64
                && patched
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')),
            "Invalid backup receipt."
        );
        Ok(receipt)
    }

    fn prepare(&self, app: &Path) -> Result<Receipt> {
        let patched = PreparedPatch::build(app)?;
        let holding = Builder::new()
            .prefix(".prepare-")
            .tempdir_in(&self.storage)?;
        let staged = holding.path().join(build_key());
        DirBuilder::new().mode(0o700).create(&staged)?;
        copy_bundle(&patched.app(), &staged.join(BUNDLE_NAME))?;
        let receipt = Receipt {
            build: build_key(),
            stock_sha256: STOCK_ASAR_SHA256.to_owned(),
            patched_sha256: patched.sha256,
        };
        let mut receipt_file = File::create_new(staged.join(RECEIPT_NAME))?;
        serde_json::to_writer_pretty(&mut receipt_file, &receipt)?;
        receipt_file.sync_all()?;
        rename_atomically(&staged, &self.directory, Rename::Exclusive)?;
        println!(
            "Prepared {} JavaScript resource changes.",
            patched.changed_resources
        );
        Ok(receipt)
    }
}

/// 显示构建、ASAR 指纹和当前补丁状态。
pub(crate) fn status(app: &Path) -> Result<()> {
    let identity = BuildIdentity::read(app)?;
    println!(
        "{} {} (build {})",
        identity.identifier, identity.version, identity.build
    );
    if !identity.supported() {
        println!("Unsupported version.");
        return Ok(());
    }

    let digest = file_sha256(&app.join(ASAR_PATH))?;
    let backup = Backup::for_app(app)?;
    if digest == STOCK_ASAR_SHA256 {
        verify_bundle(app, true)?;
        println!("Supported signed original.");
    } else if backup.exists()? {
        let receipt = backup.read()?;
        verify_expected_bundle(app, &digest, &receipt.patched_sha256)?;
        verify_expected_bundle(
            &backup.bundle,
            &file_sha256(&backup.bundle.join(ASAR_PATH))?,
            STOCK_ASAR_SHA256,
        )?;
        println!(
            "Freedom Codex patch installed. Original App: {}",
            backup.bundle.display()
        );
    } else if digest == EARLIER_REPAIR_ASAR_SHA256 {
        println!(
            "Recognized earlier repair. Restore its original App before installing this version."
        );
    } else {
        println!("Unrecognized archive fingerprint. No installation is supported on this copy.");
    }
    println!("ASAR SHA-256: {digest}");
    Ok(())
}

/// 从官方原版生成补丁，并以独占方式发布到指定的新路径。
pub(crate) fn prepare(app: &Path, output: &Path) -> Result<()> {
    ensure!(
        output.extension() == Some(OsStr::new("app")),
        "Output must end in .app."
    );
    require_unused_path(output)?;
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent
        .canonicalize()
        .context("Resolve the output directory")?;
    ensure!(
        !parent.starts_with(app),
        "Output must be outside the source App."
    );
    let name = output.file_name().context("Output has no file name")?;

    let patched = PreparedPatch::build(app)?;
    let holding = Builder::new()
        .prefix(".freedom-codex-output-")
        .tempdir_in(&parent)?;
    let staged = holding.path().join(name);
    copy_bundle(&patched.app(), &staged)?;
    verify_bundle(&staged, false)?;
    let published = parent.join(name);
    rename_atomically(&staged, &published, Rename::Exclusive)?;
    println!(
        "Prepared {} JavaScript resource changes at {}.",
        patched.changed_resources,
        published.display()
    );
    println!("ASAR SHA-256: {}", patched.sha256);
    Ok(())
}

/// 将已验证的补丁和官方原版原子交换，保留可回退记录。
pub(crate) fn install(app: &Path) -> Result<()> {
    BuildIdentity::require_supported(app)?;
    let backup = Backup::for_app(app)?;
    let _lock = backup.lock()?;
    let digest = file_sha256(&app.join(ASAR_PATH))?;
    if digest != STOCK_ASAR_SHA256 {
        if backup.exists()? && backup.read()?.patched_sha256 == digest {
            return status(app);
        }
        bail!("Install requires the supported, signed original. Run status to inspect this App.");
    }

    require_stopped(app)?;
    let receipt = if backup.exists()? {
        backup.read()?
    } else {
        backup.prepare(app)?
    };
    activate(
        app,
        &backup.bundle,
        STOCK_ASAR_SHA256,
        &receipt.patched_sha256,
    )?;
    println!("Installed the patch. Open {} as usual.", app.display());
    println!("Original App backup: {}", backup.bundle.display());
    Ok(())
}

/// 使用已有收据找回经过验证的官方原版。
pub(crate) fn restore(app: &Path) -> Result<()> {
    BuildIdentity::require_supported(app)?;
    let backup = Backup::for_app(app)?;
    let _lock = backup.lock()?;
    if file_sha256(&app.join(ASAR_PATH))? == STOCK_ASAR_SHA256 {
        verify_bundle(app, true)?;
        println!("The original App is already active.");
        return Ok(());
    }
    let receipt = backup.read()?;
    activate(
        app,
        &backup.bundle,
        &receipt.patched_sha256,
        STOCK_ASAR_SHA256,
    )?;
    println!(
        "Restored the signed original. Open {} as usual.",
        app.display()
    );
    Ok(())
}

fn activate(app: &Path, alternate: &Path, current_sha: &str, alternate_sha: &str) -> Result<()> {
    for (bundle, expected) in [(app, current_sha), (alternate, alternate_sha)] {
        BuildIdentity::require_supported(bundle)?;
        require_stopped(bundle)?;
        let actual = file_sha256(&bundle.join(ASAR_PATH))?;
        verify_expected_bundle(bundle, &actual, expected)?;
    }

    // 运行中的 node_repl 只在其包内资源逐字节相同时允许保留。
    let native_tools = Command::new("/usr/bin/diff")
        .arg("-qr")
        .arg(app.join(NATIVE_TOOLS))
        .arg(alternate.join(NATIVE_TOOLS))
        .status()
        .context("Compare the Computer Use resources")?;
    ensure!(
        native_tools.success(),
        "Computer Use resources differ between the two App bundles."
    );
    require_stopped(app)?;
    require_stopped(alternate)?;

    let interrupt = SwapInterrupt::begin()?;
    interrupt.check()?;
    rename_atomically(app, alternate, Rename::Swap)?;
    let validation =
        verify_bundle(app, alternate_sha == STOCK_ASAR_SHA256).and_then(|()| interrupt.check());
    if let Err(error) = validation {
        if let Err(rollback_error) = rename_atomically(app, alternate, Rename::Swap) {
            bail!(
                "Post-swap verification failed ({error:#}) and rollback failed ({rollback_error:#}). Check {}.",
                alternate.display()
            );
        }
        return Err(error).context("Post-swap verification failed; the previous App was restored");
    }
    Ok(())
}

fn verify_expected_bundle(bundle: &Path, actual: &str, expected: &str) -> Result<()> {
    ensure!(
        actual == expected,
        "ASAR differs from the expected fingerprint at {}",
        bundle.display()
    );
    verify_bundle(bundle, expected == STOCK_ASAR_SHA256)
}

fn require_real_dir(path: &Path) -> Result<()> {
    let metadata = path
        .symlink_metadata()
        .with_context(|| format!("Open {}", path.display()))?;
    ensure!(
        metadata.is_dir(),
        "Expected a real directory at {}",
        path.display()
    );
    Ok(())
}

fn require_stopped(app: &Path) -> Result<()> {
    let listing = Command::new("/bin/ps")
        .args(["-axo", "comm="])
        .output()
        .context("Read running process paths")?;
    ensure!(
        listing.status.success(),
        "Could not inspect running processes."
    );
    let retained = app.join("Contents/Resources/cua_node/bin/node_repl");
    for row in listing.stdout.split(|byte| *byte == b'\n') {
        let executable = Path::new(OsStr::from_bytes(row.trim_ascii()));
        if executable.starts_with(app) && executable != retained {
            bail!(
                "Quit the selected App before swapping bundles: {}",
                app.display()
            );
        }
    }
    Ok(())
}

/// macOS 同卷重命名支持的两种操作。
enum Rename {
    /// 发布到尚未占用的路径。
    Exclusive,
    /// 同时交换两个路径。
    Swap,
}

fn rename_atomically(first: &Path, second: &Path, rename: Rename) -> Result<()> {
    let first_parent = first.parent().context("Source has no parent directory")?;
    let second_parent = second
        .parent()
        .context("Destination has no parent directory")?;
    ensure!(
        first_parent.metadata()?.dev() == second_parent.metadata()?.dev(),
        "Atomic replacement requires both paths on the same volume."
    );
    macos_rename(first, second, rename)
}

#[cfg(target_os = "macos")]
fn macos_rename(first: &Path, second: &Path, rename: Rename) -> Result<()> {
    let source = CString::new(first.as_os_str().as_bytes())?;
    let destination = CString::new(second.as_os_str().as_bytes())?;
    let flags = match rename {
        Rename::Exclusive => libc::RENAME_EXCL,
        Rename::Swap => libc::RENAME_SWAP,
    };
    // 两个 CString 在系统调用返回前保持有效，且均由实际路径构造。
    let result = unsafe { libc::renamex_np(source.as_ptr(), destination.as_ptr(), flags) };
    if result != 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| {
            format!(
                "Atomically rename {} and {}",
                first.display(),
                second.display()
            )
        });
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn macos_rename(_first: &Path, _second: &Path, _rename: Rename) -> Result<()> {
    bail!("Atomic App replacement requires macOS.")
}

/// 收到 Ctrl-C 时先完成交换或回退，再恢复命令行的默认中断处理。
struct SwapInterrupt {
    previous: libc::sigaction,
}

static SWAP_INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn record_swap_interrupt(_: libc::c_int) {
    // 信号处理函数只修改无锁布尔值。
    SWAP_INTERRUPTED.store(true, Ordering::Relaxed);
}

impl SwapInterrupt {
    fn begin() -> Result<Self> {
        SWAP_INTERRUPTED.store(false, Ordering::Relaxed);
        // sigaction 的零值表示空信号集和无额外处理选项。
        let mut action = unsafe { std::mem::zeroed::<libc::sigaction>() };
        action.sa_sigaction = record_swap_interrupt as *const () as libc::sighandler_t;
        let mut previous = MaybeUninit::<libc::sigaction>::uninit();
        // 传入有效的处理器和旧设置的输出缓冲区。
        let result = unsafe { libc::sigaction(libc::SIGINT, &action, previous.as_mut_ptr()) };
        if result != 0 {
            return Err(std::io::Error::last_os_error())
                .context("Handle interrupt during App swap");
        }
        // sigaction 成功时会填充之前的完整设定。
        Ok(Self {
            previous: unsafe { previous.assume_init() },
        })
    }

    fn check(&self) -> Result<()> {
        ensure!(
            !SWAP_INTERRUPTED.load(Ordering::Relaxed),
            "App swap was interrupted."
        );
        Ok(())
    }
}

impl Drop for SwapInterrupt {
    fn drop(&mut self) {
        // 恢复系统调用返回的旧信号设置。
        unsafe { libc::sigaction(libc::SIGINT, &self.previous, std::ptr::null_mut()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_defers_interrupt_until_after_validation() -> Result<()> {
        let interrupt = SwapInterrupt::begin()?;
        interrupt.check()?;
        // 当前进程已安装处理器，signal 仅用于验证交换期间的行为。
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        assert!(interrupt.check().is_err());
        Ok(())
    }
}
