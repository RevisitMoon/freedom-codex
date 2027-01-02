//! 管理 App 补丁的发布、安装记录和原子回退。

use std::collections::HashMap;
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
    BUNDLE_NAME, BuildIdentity, EARLIER_REPAIR_ASAR_SHA256, PreparedPatch, SupportedBuild,
    copy_bundle, require_unused_path,
};
use crate::macos::verify_bundle;

const NATIVE_TOOLS: &str = "Contents/Resources/cua_node";
const RECEIPT_NAME: &str = "receipt.json";
const EXPERIMENTAL_SKYDIVE_42668: &str =
    "8a63cfd6f46e2786c0c672d752b36e023eb281f6980add9792e03c242804f512";
const BEFORE_SKYDIVE_42668: &str =
    "87d51567d2da175864392cf3051a18f801fefdc7c068420344a489d4059b78e5";
const BEFORE_MODEL_HISTORY_41015: &str =
    "08a82730091b50b3347924bd627e8e35ef750e88a2903a0adcb58c29c56b8972";
const FAST_ONLY_33981: &str = "26aac12fb212a02f16daa2c27685129afaa0ed920b691539863aa02884bdfc70";
const BEFORE_DESKTOP_ACTIONS_38623: &str =
    "742f4e7cb6465a9d9f46aff296b48a2ad2b843fdf3d04221ac38e484a92c3643";
const DESKTOP_ACTIONS_38623: &str =
    "0f10c47dd1f240bac23c5b77ddf6c81f12b2fe31907a2acb4fa15f7c0dd61a7b";
const WINDOWS_ACTIVITY_MINI_38623: &str =
    "3bf3d00fb8d228bd3b6a3c7722ed24fefd529b7bf1590f29e827dbb64cc34e0d";

/// 同一构建的安装收据，与 v0.1.0 使用相同的磁盘格式。
#[derive(Deserialize, Serialize)]
struct Receipt {
    build: String,
    stock_sha256: String,
    patched_sha256: String,
}

/// 选定 App 的本地回退记录。
struct Backup {
    build: SupportedBuild,
    storage: PathBuf,
    directory: PathBuf,
    bundle: PathBuf,
}

impl Backup {
    fn for_app(app: &Path, build: SupportedBuild) -> Result<Self> {
        let parent = app.parent().context("App has no parent directory")?;
        let stem = app.file_stem().context("App has no file name")?;
        let mut storage_name = OsString::from(".freedom-codex-");
        storage_name.push(stem);
        let storage = parent.join(storage_name);
        let mut key = build.key();
        match build.number {
            "33981" => key.push_str("-sidebar"),
            "38623" => key.push_str("-v0.4.7"),
            "38863" => key.push_str("-v0.4.8"),
            "39845" => key.push_str("-v0.4.9"),
            "40556" => key.push_str("-v0.4.10"),
            "41015" => key.push_str("-v0.4.12"),
            "41890" => key.push_str("-v0.4.13"),
            "42668" => key.push_str("-v0.4.16"),
            "46709" => key.push_str("-v0.4.17"),
            "48034" => key.push_str("-v0.4.18"),
            "49173" => key.push_str("-v0.4.19"),
            "49946" => key.push_str("-v0.4.20"),
            _ => {}
        }
        Ok(Self::new(build, storage, &key))
    }

    fn new(build: SupportedBuild, storage: PathBuf, key: &str) -> Self {
        let directory = storage.join(key);
        let bundle = directory.join(BUNDLE_NAME);
        Self {
            build,
            storage,
            directory,
            bundle,
        }
    }

    fn previous_patch(&self, active: &str) -> Result<Option<Self>> {
        let suffix = match (self.build.number, active) {
            ("33981", FAST_ONLY_33981) | ("38623", BEFORE_DESKTOP_ACTIONS_38623) => "",
            ("38623", DESKTOP_ACTIONS_38623) => "-desktop-actions",
            ("42668", EXPERIMENTAL_SKYDIVE_42668) => "-v0.4.15",
            ("42668", BEFORE_SKYDIVE_42668) => "-v0.4.14",
            ("41015", BEFORE_MODEL_HISTORY_41015) => "-v0.4.11",
            ("38623", WINDOWS_ACTIVITY_MINI_38623) => "-v0.4.6",
            _ => return Ok(None),
        };
        let key = self.build.key() + suffix;
        let backup = Self::new(self.build, self.storage.clone(), &key);
        ensure!(
            backup.read()?.patched_sha256 == active,
            "The previous patch does not match its receipt."
        );
        Ok(Some(backup))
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
        self.build.require_bundle(&self.bundle)?;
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
        let stock = self.build.stock_fingerprint();
        ensure!(
            receipt.build == self.build.key()
                && receipt.stock_sha256 == stock
                && patched != &stock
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
        let key = self.build.key();
        let staged = holding
            .path()
            .join(self.directory.file_name().context("Missing backup name")?);
        DirBuilder::new().mode(0o700).create(&staged)?;
        let staged_bundle = staged.join(BUNDLE_NAME);
        copy_bundle(&patched.app(), &staged_bundle)?;
        self.build.require_bundle(&staged_bundle)?;
        let receipt = Receipt {
            build: key,
            stock_sha256: self.build.stock_fingerprint(),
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

    fn staged_or_prepare(&self, app: &Path) -> Result<Receipt> {
        if self.exists()? {
            self.read()
        } else {
            self.prepare(app)
        }
    }
}

/// 显示构建、ASAR 指纹和当前补丁状态。
pub(crate) fn status(app: &Path) -> Result<()> {
    let identity = BuildIdentity::read(app)?;
    println!(
        "{} {} (build {})",
        identity.identifier, identity.version, identity.build
    );
    let Some(build) = identity.supported() else {
        bail!("Unsupported version.");
    };

    let stock = build.stock_fingerprint();
    let digest = build.fingerprint(app)?;
    let backup = Backup::for_app(app, build)?;
    if digest == stock {
        verify_bundle(app, true)?;
        println!("Supported signed original.");
    } else if let Some(previous) = backup.previous_patch(&digest)? {
        verify_bundle(app, false)?;
        verify_expected_bundle(
            &previous.bundle,
            &build.fingerprint(&previous.bundle)?,
            &stock,
            &stock,
        )?;
        if build.number == "33981" {
            println!("Earlier Freedom Codex Fast patch installed. Sidebar update available.");
        } else {
            println!("Earlier Freedom Codex patch installed. Desktop update available.");
        }
    } else if backup.exists()? {
        let receipt = backup.read()?;
        verify_expected_bundle(app, &digest, &receipt.patched_sha256, &stock)?;
        verify_expected_bundle(
            &backup.bundle,
            &build.fingerprint(&backup.bundle)?,
            &stock,
            &stock,
        )?;
        println!(
            "Freedom Codex patch installed. Original App: {}",
            backup.bundle.display()
        );
    } else if !build.split_webview() && digest == EARLIER_REPAIR_ASAR_SHA256 {
        println!(
            "Recognized earlier repair. Restore its original App before installing this version."
        );
    } else {
        bail!("Unrecognized archive fingerprint. No installation is supported on this copy.");
    }
    println!("ASAR fingerprint (SHA-256): {digest}");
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
    println!("ASAR fingerprint (SHA-256): {}", patched.sha256);
    Ok(())
}

/// 在退出 App 之前生成并验证同卷暂存包。
#[cfg(target_os = "macos")]
pub(crate) fn stage(app: &Path) -> Result<()> {
    let build = BuildIdentity::require_supported(app)?;
    let backup = Backup::for_app(app, build)?;
    let _lock = backup.lock()?;
    build.require_bundle(app)?;
    let stock = build.stock_fingerprint();
    let digest = build.fingerprint(app)?;
    let previous = backup.previous_patch(&digest)?;
    let source = if let Some(previous) = &previous {
        verify_bundle(app, false)?;
        &previous.bundle
    } else {
        app
    };
    verify_expected_bundle(source, &build.fingerprint(source)?, &stock, &stock)?;
    let receipt = backup.staged_or_prepare(source)?;
    verify_expected_bundle(
        &backup.bundle,
        &build.fingerprint(&backup.bundle)?,
        &receipt.patched_sha256,
        &stock,
    )?;
    println!("Verified staged patch at {}.", backup.bundle.display());
    Ok(())
}

/// 将已验证的补丁和官方原版原子交换，保留可回退记录。
pub(crate) fn install(app: &Path, staged_build: Option<&str>) -> Result<()> {
    let build = BuildIdentity::require_supported(app)?;
    if let Some(expected) = staged_build {
        ensure!(
            build.key() == expected,
            "Expected already-staged build {expected}."
        );
    }
    let backup = Backup::for_app(app, build)?;
    let _lock = backup.lock()?;
    build.require_bundle(app)?;
    let stock = build.stock_fingerprint();
    let digest = build.fingerprint(app)?;
    let previous = backup.previous_patch(&digest)?;
    if digest != stock && previous.is_none() {
        if backup.exists()? && backup.read()?.patched_sha256 == digest {
            return status(app);
        }
        bail!("Install requires the supported, signed original. Run status to inspect this App.");
    }

    require_stopped(app)?;
    let source = previous
        .as_ref()
        .map_or(app, |backup| backup.bundle.as_path());
    let receipt = if staged_build.is_some() {
        backup.read()?
    } else {
        backup.staged_or_prepare(source)?
    };
    if let Some(previous) = &previous {
        verify_expected_bundle(
            &backup.bundle,
            &build.fingerprint(&backup.bundle)?,
            &receipt.patched_sha256,
            &stock,
        )?;
        // 先通过既有回退槽恢复原版。若中断，重试可从原版继续安装新补丁。
        activate(build, app, &previous.bundle, &digest, &stock)?;
    }
    activate(build, app, &backup.bundle, &stock, &receipt.patched_sha256)?;
    println!("Installed the patch. Open {} as usual.", app.display());
    println!("Original App backup: {}", backup.bundle.display());
    Ok(())
}

/// 使用已有收据找回经过验证的官方原版。
pub(crate) fn restore(app: &Path) -> Result<()> {
    let build = BuildIdentity::require_supported(app)?;
    let backup = Backup::for_app(app, build)?;
    let _lock = backup.lock()?;
    build.require_bundle(app)?;
    let stock = build.stock_fingerprint();
    let digest = build.fingerprint(app)?;
    if digest == stock {
        verify_bundle(app, true)?;
        println!("The original App is already active.");
        return Ok(());
    }
    let backup = backup.previous_patch(&digest)?.unwrap_or(backup);
    let receipt = backup.read()?;
    activate(build, app, &backup.bundle, &receipt.patched_sha256, &stock)?;
    println!(
        "Restored the signed original. Open {} as usual.",
        app.display()
    );
    Ok(())
}

fn activate(
    build: SupportedBuild,
    app: &Path,
    alternate: &Path,
    current_sha: &str,
    alternate_sha: &str,
) -> Result<()> {
    let stock = build.stock_fingerprint();
    for (bundle, expected) in [(app, current_sha), (alternate, alternate_sha)] {
        build.require_bundle(bundle)?;
        require_stopped(bundle)?;
        let actual = build.fingerprint(bundle)?;
        verify_expected_bundle(bundle, &actual, expected, &stock)?;
    }

    // 跨交换保留的浏览器工具及其子进程必须使用完全相同的资源。
    for resource in [NATIVE_TOOLS, "Contents/Resources/codex-cli"] {
        let left = app.join(resource);
        let right = alternate.join(resource);
        if resource != NATIVE_TOOLS && !left.try_exists()? && !right.try_exists()? {
            continue;
        }
        let same = Command::new("/usr/bin/diff")
            .arg("-qr")
            .arg(left)
            .arg(right)
            .status()
            .with_context(|| format!("Compare {resource}"))?;
        ensure!(same.success(), "App bundles differ in {resource}.");
    }
    require_stopped(app)?;
    require_stopped(alternate)?;

    let interrupt = SwapInterrupt::begin()?;
    interrupt.check()?;
    rename_atomically(app, alternate, Rename::Swap)?;
    let validation = verify_bundle(app, alternate_sha == stock).and_then(|()| interrupt.check());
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

fn verify_expected_bundle(bundle: &Path, actual: &str, expected: &str, stock: &str) -> Result<()> {
    ensure!(
        actual == expected,
        "ASAR differs from the expected fingerprint at {}",
        bundle.display()
    );
    verify_bundle(bundle, expected == stock)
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
        .args(["-axo", "pid=,ppid=,comm="])
        .output()
        .context("Read running process paths")?;
    ensure!(
        listing.status.success(),
        "Could not inspect running processes."
    );
    check_processes(app, &listing.stdout)
}

fn split_process_id(row: &[u8]) -> Result<(&[u8], &[u8])> {
    let end = row
        .iter()
        .position(u8::is_ascii_whitespace)
        .context("Missing process field")?;
    let (id, tail) = row.split_at(end);
    ensure!(
        !id.is_empty() && id.iter().all(u8::is_ascii_digit),
        "Invalid process ID"
    );
    Ok((id, tail.trim_ascii_start()))
}

/// 仅允许独立浏览器宿主及它启动的两级工具链继续运行。
fn check_processes(app: &Path, listing: &[u8]) -> Result<()> {
    let mut processes = HashMap::new();
    for row in listing
        .split(|byte| *byte == b'\n')
        .filter(|r| !r.is_empty())
    {
        let fields = row.trim_ascii();
        let (pid, rest) = split_process_id(fields)?;
        let (parent, command) = split_process_id(rest)?;
        processes.insert(pid, (parent, Path::new(OsStr::from_bytes(command))));
    }
    let host = app.join("Contents/Resources/cua_node/bin/node_repl");
    let cli = app.join("Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex");
    let node = app.join("Contents/Resources/cua_node/bin/node");
    for &(parent, executable) in processes.values() {
        if !executable.starts_with(app) || executable == host {
            continue;
        }
        if let Some(&(grandparent, owner)) = processes.get(parent) {
            if executable == cli && owner == host {
                continue;
            }
            if executable == node
                && owner == cli
                && processes
                    .get(grandparent)
                    .is_some_and(|(_, path)| *path == host)
            {
                continue;
            }
        }
        bail!(
            "Quit the selected App before swapping bundles: {}",
            app.display()
        );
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
    use crate::app::BUNDLE_IDENTIFIER;
    use std::fs;

    #[test]
    fn only_browser_owned_workers_survive_swap() {
        let app = Path::new("/Test App.app");
        let host = "  1  0 /Test App.app/Contents/Resources/cua_node/bin/node_repl\n";
        let cli =
            "2 1 /Test App.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex\n";
        let node = "3 2 /Test App.app/Contents/Resources/cua_node/bin/node\n";
        assert!(check_processes(app, format!("{node}{cli}{host}").as_bytes()).is_ok());
        assert!(check_processes(app, cli.as_bytes()).is_err());
        assert!(check_processes(app, node.as_bytes()).is_err());
        assert!(check_processes(app, b"4 1 /Test App.app/Contents/MacOS/ChatGPT").is_err());
        assert!(check_processes(app, b"invalid").is_err());
    }

    #[test]
    fn backup_keeps_existing_receipt_format_and_rejects_other_builds() -> Result<()> {
        let root = Builder::new().tempdir()?;
        let app = root.path().join(BUNDLE_NAME);
        let old = test_backup(&app, "26.1120.50957", "30866")?;
        let new = test_backup(&app, "26.1123.101703", "33106")?;
        assert_eq!(old.storage, new.storage);
        assert_ne!(old.directory, new.directory);
        let old_receipt = old.directory.join(RECEIPT_NAME);
        let new_receipt = new.directory.join(RECEIPT_NAME);
        let legacy_receipt = format!(
            r#"{{"build":"26.1120.50957-30866","stock_sha256":"c6488597167abbbeff5a2422cdbe63f7466143b9770a224c9bc6ac2168631f13","patched_sha256":"{}"}}"#,
            "1".repeat(64),
        );
        fs::write(&old_receipt, legacy_receipt)?;
        old.read()?;
        fs::copy(old_receipt, &new_receipt)?;
        assert!(new.read().is_err());
        let new_record = Receipt {
            build: new.build.key(),
            stock_sha256: new.build.stock_fingerprint(),
            patched_sha256: "1".repeat(64),
        };
        serde_json::to_writer(File::create(new_receipt)?, &new_record)?;
        new.read()?;
        fs::copy(
            old.bundle.join("Contents/Info.plist"),
            new.bundle.join("Contents/Info.plist"),
        )?;
        assert!(new.read().is_err());
        Ok(())
    }

    fn test_backup(app: &Path, version: &str, number: &str) -> Result<Backup> {
        let identity = BuildIdentity {
            version: version.to_owned(),
            build: number.to_owned(),
            identifier: BUNDLE_IDENTIFIER.to_owned(),
        };
        let build = identity
            .supported()
            .context("Expected a supported test build")?;
        let backup = Backup::for_app(app, build)?;
        let contents = backup.bundle.join("Contents");
        fs::create_dir_all(&contents)?;
        plist::to_file_xml(
            contents.join("Info.plist"),
            &std::collections::BTreeMap::from([
                ("CFBundleShortVersionString", version),
                ("CFBundleVersion", number),
                ("CFBundleIdentifier", BUNDLE_IDENTIFIER),
            ]),
        )?;
        Ok(backup)
    }

    #[test]
    fn upgrades_resolve_previous_receipts_separately() -> Result<()> {
        for (version, number, suffix, previous_sha) in [
            (
                "26.1212.21740",
                "41015",
                "-v0.4.11",
                BEFORE_MODEL_HISTORY_41015,
            ),
            (
                "26.1212.41730",
                "42668",
                "-v0.4.15",
                EXPERIMENTAL_SKYDIVE_42668,
            ),
            ("26.1212.41730", "42668", "-v0.4.14", BEFORE_SKYDIVE_42668),
            ("26.1201.41126", "33981", "", FAST_ONLY_33981),
            ("26.1209.21633", "38623", "", BEFORE_DESKTOP_ACTIONS_38623),
            (
                "26.1209.21633",
                "38623",
                "-desktop-actions",
                DESKTOP_ACTIONS_38623,
            ),
            (
                "26.1209.21633",
                "38623",
                "-v0.4.6",
                WINDOWS_ACTIVITY_MINI_38623,
            ),
        ] {
            let root = Builder::new().tempdir()?;
            let backup = test_backup(&root.path().join(BUNDLE_NAME), version, number)?;
            let key = backup.build.key() + suffix;
            let legacy = Backup::new(backup.build, backup.storage.clone(), &key);
            assert_ne!(backup.directory, legacy.directory);
            assert!(backup.previous_patch(previous_sha).is_err());
            fs::create_dir_all(&legacy.directory)?;
            copy_bundle(&backup.bundle, &legacy.bundle)?;
            let receipt = Receipt {
                build: backup.build.key(),
                stock_sha256: backup.build.stock_fingerprint(),
                patched_sha256: previous_sha.to_owned(),
            };
            serde_json::to_writer(File::create(legacy.directory.join(RECEIPT_NAME))?, &receipt)?;
            assert_eq!(
                backup.previous_patch(previous_sha)?.unwrap().bundle,
                legacy.bundle
            );
            assert!(backup.previous_patch(&"1".repeat(64))?.is_none());
            assert!(backup.read().is_err());
        }
        Ok(())
    }

    #[test]
    fn desktop_builds_keep_their_recipe_receipts_across_releases() -> Result<()> {
        let root = Builder::new().tempdir()?;
        let app = root.path().join(BUNDLE_NAME);
        for (version, number, recipe) in [
            ("26.1209.21633", "38623", "v0.4.7"),
            ("26.1209.22210", "38863", "v0.4.8"),
            ("26.1209.32027", "39845", "v0.4.9"),
            ("26.1209.41427", "40556", "v0.4.10"),
            ("26.1212.21740", "41015", "v0.4.12"),
            ("26.1212.32238", "41890", "v0.4.13"),
            ("26.1212.41730", "42668", "v0.4.16"),
            ("26.1215.61830", "46709", "v0.4.17"),
            ("26.1218.51550", "48034", "v0.4.18"),
            ("26.1218.102019", "49173", "v0.4.19"),
            ("26.1218.151242", "49946", "v0.4.20"),
        ] {
            let backup = test_backup(&app, version, number)?;
            assert_eq!(
                backup.directory.file_name(),
                Some(OsStr::new(&format!("{version}-{number}-{recipe}")))
            );
        }
        Ok(())
    }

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
