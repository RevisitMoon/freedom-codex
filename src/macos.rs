//! 校验 macOS 应用包，并更新暂存副本的 ASAR 完整性与代码签名。

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use anyhow::{Context, Result, ensure};
use plist::{Dictionary, Value};
use sha2::{Digest, Sha256};

use crate::app::{BUILD, BUNDLE_IDENTIFIER, VERSION};
use crate::asar::Archive;

/// 应用包内 Info.plist 的相对路径。
pub(crate) const PLIST: &str = "Contents/Info.plist";

const ASAR_RESOURCE: &str = "Resources/app.asar";
const INTEGRITY_KEY: &str = "ElectronAsarIntegrity";
const ASAR_ALGORITHM: &str = "SHA256";
const ELECTRON: &str = "Contents/Frameworks/Codex Framework.framework";
const SPARKLE: &str = "Contents/Frameworks/Sparkle.framework";
const SERVICE_NAME: &str = "Codex (Service).app";
const CLI: &str = "Contents/Resources/codex-cli/CodexCLI.app";
const COMPUTER_USE: &str =
    "Contents/Resources/cua_node/lib/node_modules/@oai/sky/Codex Computer Use.app";
const OPENAI_REQUIREMENT: &str =
    r#"-R=anchor apple generic and certificate leaf[subject.OU] = "2DC432GLL2""#;
const REQUIRED_SECTION_SIZE: usize = 66;
const DIGEST_OFFSET: usize = 34;

fn codesign<T: AsRef<OsStr>>(
    path: &Path,
    arguments: impl IntoIterator<Item = T>,
) -> Result<Output> {
    let output = Command::new("/usr/bin/codesign")
        .args(arguments)
        .arg(path)
        .output()
        .with_context(|| format!("无法运行 codesign 检查或签名 {}。", path.display()))?;
    ensure!(
        output.status.success(),
        "codesign 处理 {} 失败。{}",
        path.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output)
}

fn read_integrity(path: &Path) -> Result<(Dictionary, String)> {
    let plist: Dictionary = plist::from_file(path).context("无法读取应用的 Info.plist。")?;
    ensure!(
        plist.get("CFBundleIdentifier").and_then(Value::as_string) == Some(BUNDLE_IDENTIFIER)
            && plist
                .get("CFBundleShortVersionString")
                .and_then(Value::as_string)
                == Some(VERSION)
            && plist.get("CFBundleVersion").and_then(Value::as_string) == Some(BUILD),
        "应用的标识或版本与支持的构建不匹配。"
    );
    let entries = plist
        .get(INTEGRITY_KEY)
        .and_then(Value::as_dictionary)
        .context("Info.plist 缺少 Electron ASAR 完整性数据。")?;
    ensure!(
        entries.len() == 1,
        "Info.plist 的 ASAR 完整性条目数量不匹配。"
    );
    let entry = entries
        .get(ASAR_RESOURCE)
        .and_then(Value::as_dictionary)
        .context("Info.plist 缺少应用 ASAR 的完整性条目。")?;
    ensure!(
        entry.get("algorithm").and_then(Value::as_string) == Some(ASAR_ALGORITHM),
        "Info.plist 中的 ASAR 完整性算法不匹配。"
    );
    let digest = entry
        .get("hash")
        .and_then(Value::as_string)
        .context("Info.plist 中的 ASAR 摘要格式无效。")?
        .to_owned();
    Ok((plist, digest))
}

fn integrity_payload(header_digest: &str) -> [u8; 32] {
    Sha256::digest(format!("{ASAR_RESOURCE}{ASAR_ALGORITHM}{header_digest}")).into()
}

fn framework_integrity_offset(framework: &mut File, header_digest: &str) -> Result<u64> {
    const MACHO_MAGIC: u32 = 0xfeed_facf;
    const CPU_ARM64: u32 = 0x0100_000c;
    const LC_SEGMENT_64: u32 = 0x19;
    const COMMAND_HEADER: usize = 8;
    const SEGMENT_HEADER: usize = 72;
    const SECTION_HEADER: usize = 80;

    let mut header = [0_u8; 32];
    framework
        .read_exact(&mut header)
        .context("无法读取 Framework 的 Mach-O 头。")?;
    let read_u32 = |bytes: &[u8], start: usize| {
        u32::from_le_bytes([
            bytes[start],
            bytes[start + 1],
            bytes[start + 2],
            bytes[start + 3],
        ])
    };
    ensure!(
        read_u32(&header, 0) == MACHO_MAGIC && read_u32(&header, 4) == CPU_ARM64,
        "Framework 的 Mach-O 架构不是 Apple Silicon。"
    );
    let count = read_u32(&header, 16) as usize;
    let length = read_u32(&header, 20) as usize;
    ensure!(
        length <= 128 * 1024 && count <= length / COMMAND_HEADER,
        "Framework 的 Mach-O 加载命令表大小无效。"
    );
    let mut commands = vec![0; length];
    framework
        .read_exact(&mut commands)
        .context("无法读取 Framework 的加载命令表。")?;
    let mut remaining = commands.as_slice();
    let mut location = None;
    for _ in 0..count {
        ensure!(
            remaining.len() >= COMMAND_HEADER,
            "Framework 的加载命令头不完整。"
        );
        let size = read_u32(remaining, 4) as usize;
        ensure!(
            (COMMAND_HEADER..=remaining.len()).contains(&size),
            "Framework 的加载命令大小无效。"
        );
        let (command, rest) = remaining.split_at(size);
        remaining = rest;
        if read_u32(command, 0) != LC_SEGMENT_64 {
            continue;
        }
        ensure!(command.len() >= SEGMENT_HEADER, "Framework 的段头不完整。");
        let (sections, remainder) = command[SEGMENT_HEADER..].as_chunks::<SECTION_HEADER>();
        ensure!(
            remainder.is_empty() && read_u32(command, 64) as usize == sections.len(),
            "Framework 的 Mach-O 节表大小无效。"
        );
        for section in sections {
            if &section[..16] != b"__asar_integrity" || &section[16..32] != b"__DATA_CONST\0\0\0\0"
            {
                continue;
            }
            let payload_size = u64::from_le_bytes(section[40..48].try_into()?);
            let offset = u64::from(read_u32(section, 48));
            ensure!(
                location.is_none()
                    && payload_size == REQUIRED_SECTION_SIZE as u64
                    && offset + payload_size <= framework.metadata()?.len(),
                "Framework 的 ASAR 完整性节重复或大小无效。"
            );
            location = Some(offset);
        }
    }
    ensure!(remaining.is_empty(), "Framework 的加载命令表存在多余字节。");
    let offset = location.context("Framework 缺少 ASAR 完整性节。")?;
    framework.seek(SeekFrom::Start(offset))?;
    let mut payload = [0; REQUIRED_SECTION_SIZE];
    framework.read_exact(&mut payload)?;
    ensure!(
        payload[32..DIGEST_OFFSET] == [1, 1]
            && payload[DIGEST_OFFSET..] == integrity_payload(header_digest),
        "Framework 的 ASAR 完整性记录与预期的归档头摘要不匹配。"
    );
    Ok(offset + DIGEST_OFFSET as u64)
}

/// 只读检查 ASAR、Mach-O 和签名，原版应用及保留的助手须由 OpenAI 签名。
pub(crate) fn verify_bundle(app: &Path, original: bool) -> Result<()> {
    let (_, plist_digest) = read_integrity(&app.join(PLIST))?;
    let archive = Archive::open(&app.join("Contents").join(ASAR_RESOURCE))?;
    ensure!(
        plist_digest == archive.header_digest(),
        "Info.plist 的 ASAR 摘要与实际的归档头不匹配。"
    );
    let electron = app.join(ELECTRON);
    let mut binary = File::open(electron.join("Codex Framework"))?;
    framework_integrity_offset(&mut binary, &plist_digest)?;
    if original {
        codesign(app, ["--verify", "--deep", "--strict", OPENAI_REQUIREMENT])?;
    } else {
        codesign(app, ["--verify", "--deep", "--strict"])?;
        let identity = codesign(app, ["-dv"])?;
        ensure!(
            String::from_utf8_lossy(&identity.stderr)
                .lines()
                .any(|line| line == "Signature=adhoc"),
            "补丁版外层应用应使用 ad-hoc 签名。"
        );
    }
    for component in [
        app.join(CLI),
        electron.join("Helpers").join(SERVICE_NAME),
        app.join(COMPUTER_USE),
    ] {
        codesign(&component, ["--verify", "--strict", OPENAI_REQUIREMENT])?;
    }
    Ok(())
}

fn staged_path(app: &Path, path: &Path) -> Result<PathBuf> {
    let resolved = path
        .canonicalize()
        .with_context(|| format!("无法解析 {}。", path.display()))?;
    ensure!(
        resolved.starts_with(app),
        "暂存应用中的路径指向应用包外。{}",
        path.display()
    );
    let metadata = resolved.metadata()?;
    ensure!(
        !metadata.is_file() || metadata.nlink() == 1,
        "拒绝修改硬链接。{}",
        path.display()
    );
    Ok(resolved)
}

fn resign(app: &Path, path: &Path, entitlements_file: &Path, electron_process: bool) -> Result<()> {
    staged_path(app, path)?;
    let mut arguments: Vec<OsString> = [
        "--force",
        "--sign",
        "-",
        "--timestamp=none",
        "--preserve-metadata=identifier,flags",
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    let extracted = codesign(path, ["-d", "--entitlements", "-", "--xml"])?;
    if !extracted.stdout.is_empty() || electron_process {
        let mut entitlements = if extracted.stdout.is_empty() {
            Dictionary::new()
        } else {
            plist::from_bytes(&extracted.stdout).context("无法解析原有代码签名的授权项。")?
        };
        if path == app {
            // 外层 ad-hoc 签名无法声明绑定原发行者身份的授权项。
            let restricted = entitlements
                .keys()
                .filter(|key| {
                    key.starts_with("com.apple.developer.")
                        || matches!(
                            key.as_str(),
                            "com.apple.application-identifier" | "keychain-access-groups"
                        )
                })
                .cloned()
                .collect::<Vec<_>>();
            for key in restricted {
                entitlements.remove(&key);
            }
        }
        if electron_process {
            // Electron 仍需载入保有原发行者签名的原生组件。
            entitlements.insert(
                "com.apple.security.cs.disable-library-validation".into(),
                Value::Boolean(true),
            );
        }
        plist::to_file_xml(entitlements_file, &entitlements)?;
        arguments.push("--entitlements".into());
        arguments.push(entitlements_file.as_os_str().to_owned());
    }
    codesign(path, arguments)?;
    Ok(())
}

/// 仅修改 `/private/tmp` 下的暂存应用，替换两处完整性摘要并按内到外签名。
pub(crate) fn finalize_bundle(
    app: &Path,
    original_header_digest: &str,
    new_header_digest: &str,
) -> Result<()> {
    let app = app.canonicalize().context("无法解析待签名的暂存应用。")?;
    ensure!(
        app.starts_with("/private/tmp") && app.extension() == Some(OsStr::new("app")),
        "只能签名 /private/tmp 下的暂存应用。"
    );
    let plist_path = staged_path(&app, &app.join(PLIST))?;
    let archive_path = staged_path(&app, &app.join("Contents").join(ASAR_RESOURCE))?;
    let (mut plist, plist_digest) = read_integrity(&plist_path)?;
    ensure!(
        plist_digest == original_header_digest,
        "Info.plist 的原版 ASAR 摘要不匹配。"
    );
    ensure!(
        Archive::open(&archive_path)?.header_digest() == new_header_digest,
        "暂存 ASAR 的归档头与预期的新摘要不匹配。"
    );
    let electron = app.join(ELECTRON);
    let framework_binary = staged_path(&app, &electron.join("Codex Framework"))?;
    let mut framework = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&framework_binary)?;
    let offset = framework_integrity_offset(&mut framework, original_header_digest)?;

    let helpers_path = staged_path(&app, &electron.join("Helpers"))?;
    let mut helpers = fs::read_dir(helpers_path)?
        .collect::<std::io::Result<Vec<_>>>()?
        .into_iter()
        .filter(|entry| entry.path().extension() == Some(OsStr::new("app")))
        .collect::<Vec<_>>();
    ensure!(
        helpers.len() == 8
            && helpers
                .iter()
                .any(|entry| entry.file_name() == SERVICE_NAME),
        "Electron 助手应用集合与受支持构建不匹配。"
    );
    helpers.sort_by_key(std::fs::DirEntry::file_name);
    for helper in &helpers {
        ensure!(
            helper.file_type()?.is_dir(),
            "Electron 助手应用必须是实际目录。{}",
            helper.path().display()
        );
    }
    let sparkle = app.join(SPARKLE);
    let sparkle_version = staged_path(&app, &sparkle.join("Versions/Current"))?;
    let sparkle_components = [
        "XPCServices/Downloader.xpc",
        "XPCServices/Installer.xpc",
        "Autoupdate",
        "Updater.app",
    ];
    for component in sparkle_components {
        staged_path(&app, &sparkle_version.join(component))?;
    }

    framework.seek(SeekFrom::Start(offset))?;
    framework.write_all(&integrity_payload(new_header_digest))?;
    drop(framework);
    let plist_entry = plist
        .get_mut(INTEGRITY_KEY)
        .and_then(Value::as_dictionary_mut)
        .and_then(|entries| entries.get_mut(ASAR_RESOURCE))
        .and_then(Value::as_dictionary_mut)
        .context("无法更新 Info.plist 的 ASAR 完整性条目。")?;
    plist_entry.insert("hash".into(), Value::String(new_header_digest.into()));
    plist::to_file_xml(&plist_path, &plist).context("无法写入更新后的 Info.plist。")?;

    let temporary = tempfile::Builder::new()
        .prefix("freedom-codex-sign-")
        .tempdir_in(app.parent().context("暂存应用缺少父目录。")?)?;
    let entitlements_file = temporary.path().join("entitlements.plist");
    for component in sparkle_components {
        resign(
            &app,
            &sparkle_version.join(component),
            &entitlements_file,
            false,
        )?;
    }
    resign(&app, &sparkle, &entitlements_file, false)?;
    for helper in helpers {
        // Service 保持发行者签名，供系统授权和原生辅助程序使用。
        if helper.file_name() != SERVICE_NAME {
            resign(&app, &helper.path(), &entitlements_file, true)?;
        }
    }
    resign(&app, &electron, &entitlements_file, false)?;
    resign(&app, &app, &entitlements_file, true)?;
    Ok(())
}
