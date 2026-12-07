//! 从已验证的 Windows x64 构建生成可单独启动的 Fast 补丁副本。

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::windows::fs::MetadataExt;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use tempfile::Builder;

use crate::asar::Archive;
use crate::fast_patch::{RendererLayout, host_replacement, renderer_replacements};

const VERSION: &str = "26.1123.13983.0";
const EXECUTABLE: &str = "ChatGPT.exe";
const MAIN: &str = "resources/app.asar";
const WEBVIEW: &str = "resources/webview.asar";
const STOCK: [(&str, &str); 3] = [
    (
        EXECUTABLE,
        "3a79fd7b59256a5c82ab449aeb5cb665d075be007621ee62a500b40f9097b612",
    ),
    (
        MAIN,
        "3242972edaa620ccb7d50a7bd5cc6c62815d0334ade4303808911e483ae8aed9",
    ),
    (
        WEBVIEW,
        "5609ffc31be92c3fea3193bec625386595bdb74b84c48916c096d6ebe191c578",
    ),
];

pub(crate) fn status(app: &Path) -> Result<()> {
    verify_stock(app)?;
    println!("Windows x64 {VERSION}: verified stock Fast patch source");
    Ok(())
}

pub(crate) fn prepare(source: &Path, output: &Path) -> Result<()> {
    verify_stock(source)?;
    let name = output
        .file_name()
        .context("Specify an output directory name")?;
    let parent = output.parent().filter(|p| !p.as_os_str().is_empty());
    let parent = parent.unwrap_or(Path::new(".")).canonicalize()?;
    ensure!(
        !parent.starts_with(source),
        "Output must be outside the source app"
    );
    let output = parent.join(name);
    match output.symlink_metadata() {
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error).with_context(|| format!("Inspect {}", output.display())),
        Ok(_) => bail!("Path already exists: {}", output.display()),
    }

    let directory = Builder::new()
        .prefix(".freedom-codex-")
        .tempdir_in(parent)?;
    let app = directory.path().join("app");
    copy_tree(source, &app)?;
    verify_stock(&app)?;

    let main = Archive::open(&app.join(MAIN))?;
    let webview = Archive::open(&app.join(WEBVIEW))?;
    let host_edits = [host_replacement(&main, RendererLayout::Build33106)?];
    let renderer_edits = renderer_replacements(&webview, RendererLayout::Build33106)?;
    let main_output = directory.path().join("app.asar");
    let webview_output = directory.path().join("webview.asar");
    let main_header = main.rewrite(&main_output, &host_edits)?;
    let webview_header = webview.rewrite(&webview_output, &renderer_edits)?;
    let executable = app.join(EXECUTABLE);
    let original = fs::read(&executable)?;
    let patched = replace_integrity(
        original,
        [main.header_digest(), webview.header_digest()],
        [&main_header, &webview_header],
    )?;

    // Replace only files in the temporary copy. Keep the original MSIX files untouched.
    for (path, rewritten) in [(MAIN, main_output), (WEBVIEW, webview_output)] {
        let file = app.join(path);
        fs::remove_file(&file)?;
        fs::rename(rewritten, file)?;
    }
    fs::remove_file(&executable)?;
    fs::write(&executable, patched)?;
    fs::rename(&app, &output).with_context(|| format!("Publish {}", output.display()))?;
    println!(
        "Prepared Windows x64 {VERSION} at {} ({} resources changed)",
        output.display(),
        host_edits.len() + renderer_edits.len()
    );
    Ok(())
}

fn verify_stock(app: &Path) -> Result<()> {
    for (resource, expected) in STOCK {
        let path = app.join(resource);
        let mut file = File::open(&path).with_context(|| format!("Read {}", path.display()))?;
        let mut digest = Sha256::new();
        io::copy(&mut file, &mut digest)?;
        ensure!(
            format!("{:x}", digest.finalize()) == expected,
            "{} differs from Windows x64 {VERSION} stock",
            path.display()
        );
    }
    Ok(())
}

fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir(destination)?;
    for item in source.read_dir()? {
        let item = item?;
        let source = item.path();
        let metadata = source.symlink_metadata()?;
        let destination = destination.join(item.file_name());
        const REPARSE_POINT: u32 = 0x400;
        ensure!(
            metadata.file_attributes() & REPARSE_POINT == 0,
            "Unexpected reparse point: {}",
            source.display()
        );
        if metadata.is_dir() {
            copy_tree(&source, &destination)?;
        } else {
            ensure!(
                metadata.is_file(),
                "Expected a file at {}",
                source.display()
            );
            let mut input = File::open(&source)?;
            let mut output = File::create_new(&destination)?;
            io::copy(&mut input, &mut output)?;
        }
    }
    Ok(())
}

fn replace_integrity(
    mut image: Vec<u8>,
    stock_hashes: [&str; 2],
    patched_hashes: [&str; 2],
) -> Result<Vec<u8>> {
    // The fingerprint above pins this PE to the build with this exact integrity resource.
    // Each digest occupies the same space, so the PE resource layout is unchanged.
    let resource = |[main, webview]: [&str; 2]| {
        format!(
            r#"[{{"file":"resources\\app.asar","alg":"SHA256","value":"{main}"}},{{"file":"resources\\webview.asar","alg":"SHA256","value":"{webview}"}}]"#
        )
    };
    let stock = resource(stock_hashes);
    let patched = resource(patched_hashes);
    ensure!(
        stock.len() == patched.len(),
        "Unexpected ASAR digest length"
    );
    let mut offsets = image
        .windows(stock.len())
        .enumerate()
        .filter_map(|(offset, bytes)| (bytes == stock.as_bytes()).then_some(offset));
    let offset = offsets
        .next()
        .context("Executable has no stock ASAR integrity resource")?;
    ensure!(
        offsets.next().is_none(),
        "Ambiguous ASAR integrity resource"
    );
    image[offset..offset + patched.len()].copy_from_slice(patched.as_bytes());
    Ok(image)
}
