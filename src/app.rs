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

use crate::{
    asar::Archive,
    desktop_accessibility, desktop_actions, desktop_activity,
    desktop_assets::DesktopAssets,
    desktop_mini, desktop_shortcuts, desktop_toys, desktop_windows,
    fast_patch::{RendererLayout, host_replacement, renderer_replacements},
    macos::{self, ArchiveChange},
    sidebar_patch,
};

pub(crate) const BUNDLE_IDENTIFIER: &str = "com.openai.codex";
pub(crate) const EARLIER_REPAIR_ASAR_SHA256: &str =
    "d2a8e993e9a6a6a570bcf78eefb169b11af569c982d1efda8a580a96c0dba0b0";
pub(crate) const APP_ARCHIVE: &str = "Resources/app.asar";
pub(crate) const WEBVIEW_ARCHIVE: &str = "Resources/webview.asar";
pub(crate) const BUNDLE_NAME: &str = "ChatGPT.app";

/// 已验证的桌面构建及其官方 ASAR 指纹。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct SupportedBuild {
    pub(crate) version: &'static str,
    pub(crate) number: &'static str,
    app_sha256: &'static str,
    webview_sha256: Option<&'static str>,
    renderer: RendererLayout,
}

const SUPPORTED_BUILDS: [SupportedBuild; 15] = [
    SupportedBuild {
        version: "26.1120.50957",
        number: "30866",
        app_sha256: "c6488597167abbbeff5a2422cdbe63f7466143b9770a224c9bc6ac2168631f13",
        webview_sha256: None,
        renderer: RendererLayout::Legacy,
    },
    SupportedBuild {
        version: "26.1123.101703",
        number: "33106",
        app_sha256: "8d05f03fdb181ba648e84dd6f28f8d4dd6a36f6bf6a9d250ec9cd9630c70718b",
        webview_sha256: Some("5609ffc31be92c3fea3193bec625386595bdb74b84c48916c096d6ebe191c578"),
        renderer: RendererLayout::Build33106,
    },
    SupportedBuild {
        version: "26.1201.41126",
        number: "33981",
        app_sha256: "05840a4e07133d80d22cb1653841c1679c903090bd230d0f59f523f0be1541ce",
        webview_sha256: Some("b6a93f6112445258f41c4b1b629bf8af689b76f89d9541e104f5060d70c8a2a1"),
        renderer: RendererLayout::Build33981,
    },
    SupportedBuild {
        version: "26.1204.51411",
        number: "36969",
        app_sha256: "0cb47d4c712741a54cef7340ed0e46409ddcc48c627124ad71be137b7ba56afe",
        webview_sha256: Some("a62a4b75c74d4298fc44f9bf36908d543b6c8d7e6da237c34cb9ce91d6f4aef6"),
        renderer: RendererLayout::Build36969,
    },
    SupportedBuild {
        version: "26.1209.21633",
        number: "38623",
        app_sha256: "4bfbdebd4cddf923266f7458d8b48eb450b59331fd6d5bc1d78dac10cc807a82",
        webview_sha256: Some("38b0c25945cf61fbb6e51ba38a70c657ce45889cba1fe9d023a52f0c48cab147"),
        renderer: RendererLayout::Build38623,
    },
    SupportedBuild {
        version: "26.1209.22210",
        number: "38863",
        app_sha256: "d9cce2f25be340d2b94b706269325e7d1ac7e7efa5fac8d16386a3514739081d",
        webview_sha256: Some("7d65c5d3d189393254df673d14af62e6b25a3220845e8f8ca89108408ccaacd1"),
        renderer: RendererLayout::Build38863,
    },
    SupportedBuild {
        version: "26.1209.32027",
        number: "39845",
        app_sha256: "cc92cc408fe7eb08473d5e2216df9ff787ff882aadd406f4691378a9264ba9d0",
        webview_sha256: Some("20ec22a75d2fd7fee6a13358617716437887a77d1f9dfb48c1615d561db40947"),
        renderer: RendererLayout::Build38863,
    },
    SupportedBuild {
        version: "26.1209.41427",
        number: "40556",
        app_sha256: "5263f5ab0f2f08a8648e47b3b80adeada62d7718b75d894d4cca9b9044e5e86e",
        webview_sha256: Some("a2f3c118a012a47870f97351c6d2375cdceff0c477a45e439a3bca4814cb11e1"),
        renderer: RendererLayout::Build38863,
    },
    SupportedBuild {
        version: "26.1212.21740",
        number: "41015",
        app_sha256: "51a569e4bc9be31730acab40f443b1898481d5dce136a3897176fe953a738773",
        webview_sha256: Some("1e1290b835735baed2759f63a8c9deaacf1d25755ce2c1a8babe89abecec3917"),
        renderer: RendererLayout::Build41015,
    },
    SupportedBuild {
        version: "26.1212.32238",
        number: "41890",
        app_sha256: "2039e630e0478e900e0a8ae00306ef03118d775a2092292279ca840ebbe6f8ca",
        webview_sha256: Some("235a93bc547bab5673e3a369c3ddf5c8d88f3e2315e4e980a76c7419edcd8eae"),
        renderer: RendererLayout::Build41015,
    },
    SupportedBuild {
        version: "26.1212.41730",
        number: "42668",
        app_sha256: "2fe52c62f16360aedd841f22bda59328ec875b9718fa968b29f067ef88ae23ed",
        webview_sha256: Some("8ae4e3122f8ab1e27d5de6d0257a7b9242a513664aafe2536ef6a557afc44b56"),
        renderer: RendererLayout::Build41015,
    },
    SupportedBuild {
        version: "26.1215.61830",
        number: "46709",
        app_sha256: "dad0d677fc16ed36a19b3a2ff694bc83db3964f05cff5bbd386fdc4435c03e97",
        webview_sha256: Some("51036c796595ce6506a0a378d2479fafadb730059add4150d8d5c17c250ed611"),
        renderer: RendererLayout::Build46709,
    },
    SupportedBuild {
        version: "26.1218.51550",
        number: "48034",
        app_sha256: "1239f6424b6b10fccfea89d68932b626e4f9b8039e7bdb0f8f111d3e13a83c30",
        webview_sha256: Some("a41488522e51d771d7a0352c05ffe0d45a593b0532eb2ae06e48bc573faa2edd"),
        renderer: RendererLayout::Build48034,
    },
    SupportedBuild {
        version: "26.1218.102019",
        number: "49173",
        app_sha256: "ae9f7458936080367bfb1f6f1f371cf8651557f06545f0c1fd0e5c03086eb5f9",
        webview_sha256: Some("a86afd07a59a80f4f4f2c980f919725d1f862be4206926edbe06f2d278ecbaa1"),
        renderer: RendererLayout::Build49173,
    },
    SupportedBuild {
        version: "26.1218.151242",
        number: "49946",
        app_sha256: "f269f23cb75e3468e53f619578c471394494be22df21313d11aacb0a66ec9770",
        webview_sha256: Some("47ca92a55e959974bda927bb02f1229f0216e62399091733ec29ef09a50f92a2"),
        renderer: RendererLayout::Build49946,
    },
];

impl SupportedBuild {
    /// 包含版本号和构建号的安装收据键。
    pub(crate) fn key(self) -> String {
        format!("{}-{}", self.version, self.number)
    }

    /// 新构建将渲染器单独打包为 webview.asar。
    pub(crate) fn split_webview(self) -> bool {
        self.webview_sha256.is_some()
    }

    /// 官方原版归档指纹，用于验证备份和记录回退状态。
    pub(crate) fn stock_fingerprint(self) -> String {
        archive_fingerprint(self.app_sha256, self.webview_sha256)
    }

    /// 读取 App 的全部受支持归档，旧构建保留原来的单归档指纹。
    pub(crate) fn fingerprint(self, app: &Path) -> Result<String> {
        let contents = app.join("Contents");
        let main = file_sha256(&contents.join(APP_ARCHIVE))?;
        let webview = self
            .split_webview()
            .then(|| file_sha256(&contents.join(WEBVIEW_ARCHIVE)))
            .transpose()?;
        Ok(archive_fingerprint(&main, webview.as_deref()))
    }

    /// 确认路径仍指向当前操作选择的桌面构建。
    pub(crate) fn require_bundle(self, app: &Path) -> Result<()> {
        ensure!(
            BuildIdentity::require_supported(app)? == self,
            "The App build changed at {}",
            app.display()
        );
        Ok(())
    }
}

fn archive_fingerprint(main: &str, webview: Option<&str>) -> String {
    let Some(webview) = webview else {
        return main.to_owned();
    };
    let mut digest = Sha256::new();
    digest.update(main.as_bytes());
    digest.update(webview.as_bytes());
    format!("{:x}", digest.finalize())
}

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

    /// 匹配已有适配和指纹的桌面构建。
    pub(crate) fn supported(&self) -> Option<SupportedBuild> {
        SUPPORTED_BUILDS.into_iter().find(|build| {
            self.identifier == BUNDLE_IDENTIFIER
                && self.version == build.version
                && self.build == build.number
        })
    }

    /// 拒绝未适配的构建，避免修改布局未知的 App。
    pub(crate) fn require_supported(app: &Path) -> Result<SupportedBuild> {
        let identity = Self::read(app)?;
        identity.supported().with_context(|| {
            format!(
                "Unsupported App {} {} at {}",
                identity.version,
                identity.build,
                app.display()
            )
        })
    }
}

/// 将签名后的 App 与临时目录绑定，由持有者决定何时发布副本。
pub(crate) struct PreparedPatch {
    directory: TempDir,
    pub(crate) sha256: String,
    pub(crate) changed_resources: usize,
}

impl PreparedPatch {
    /// 在隔离目录复制官方 App、重写指定归档并验签。
    pub(crate) fn build(source: &Path) -> Result<Self> {
        let build = BuildIdentity::require_supported(source)?;
        verify_stock_bundle(source, build)?;
        let directory = Builder::new()
            .prefix("freedom-codex-build-")
            .tempdir_in("/private/tmp")?;
        let staged = directory.path().join(BUNDLE_NAME);
        copy_bundle(source, &staged)?;
        // 复制期间桌面版可能自动更新，需要重新校验副本。
        verify_stock_bundle(&staged, build)?;

        let contents = staged.join("Contents");
        let main = Archive::open(&contents.join(APP_ARCHIVE))?;
        let webview = build
            .split_webview()
            .then(|| Archive::open(&contents.join(WEBVIEW_ARCHIVE)))
            .transpose()?;
        let renderer_archive = webview.as_ref().unwrap_or(&main);
        let mut renderer_edits = renderer_replacements(renderer_archive, build.renderer)?;
        if matches!(
            build.renderer,
            RendererLayout::Build33981
                | RendererLayout::Build36969
                | RendererLayout::Build38623
                | RendererLayout::Build38863
        ) {
            sidebar_patch::add_replacements(renderer_archive, build.number, &mut renderer_edits)?;
        }
        let mut main_edits = vec![host_replacement(&main, build.renderer)?];
        if matches!(
            build.renderer,
            RendererLayout::Build41015
                | RendererLayout::Build46709
                | RendererLayout::Build48034
                | RendererLayout::Build49173
                | RendererLayout::Build49946
        ) {
            crate::desktop_41015::apply(
                build.number,
                renderer_archive,
                &mut renderer_edits,
                &main,
                &mut main_edits,
            )?;
        } else if let Some(assets) = DesktopAssets::for_build(build.number) {
            desktop_actions::add_replacements(renderer_archive, &assets, &mut renderer_edits)?;
            desktop_shortcuts::add_replacements(renderer_archive, &assets, &mut renderer_edits)?;
            desktop_windows::add_renderer_replacements(
                renderer_archive,
                &assets,
                &mut renderer_edits,
            )?;
            desktop_windows::add_main_replacements(&main, &assets, &mut main_edits)?;
            desktop_activity::add_replacements(renderer_archive, &assets, &mut renderer_edits)?;
            desktop_mini::add_replacements(renderer_archive, &assets, &mut renderer_edits)?;
            desktop_toys::add_replacements(renderer_archive, &assets, &mut renderer_edits)?;
            desktop_accessibility::add_replacements(
                renderer_archive,
                &assets,
                &mut renderer_edits,
            )?;
        }
        let changed_resources = renderer_edits.len() + main_edits.len();
        let mut pending = Vec::with_capacity(2);
        if let Some(webview) = &webview {
            pending.push((WEBVIEW_ARCHIVE, webview, renderer_edits));
            pending.push((APP_ARCHIVE, &main, main_edits));
        } else {
            let mut combined = renderer_edits;
            combined.append(&mut main_edits);
            pending.push((APP_ARCHIVE, &main, combined));
        }

        let rewritten_archive = directory.path().join("rewritten.asar");
        let mut headers = Vec::with_capacity(pending.len());
        for (resource, archive, edits) in pending {
            let destination = contents.join(resource);
            let new_digest = archive.rewrite(&rewritten_archive, &edits)?;
            fs::set_permissions(
                &rewritten_archive,
                fs::metadata(&destination)?.permissions(),
            )?;
            fs::rename(&rewritten_archive, &destination)?;
            headers.push((resource, archive.header_digest(), new_digest));
        }

        let changes = headers
            .iter()
            .map(|(resource, original_header, new_header)| ArchiveChange {
                resource,
                original_header,
                new_header,
            })
            .collect::<Vec<_>>();
        macos::finalize_bundle(&staged, &changes)?;
        macos::verify_bundle(&staged, false)?;
        let sha256 = build.fingerprint(&staged)?;
        Ok(Self {
            directory,
            sha256,
            changed_resources,
        })
    }

    pub(crate) fn app(&self) -> PathBuf {
        self.directory.path().join(BUNDLE_NAME)
    }
}

fn verify_stock_bundle(app: &Path, build: SupportedBuild) -> Result<()> {
    build.require_bundle(app)?;
    ensure!(
        build.fingerprint(app)? == build.stock_fingerprint(),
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
