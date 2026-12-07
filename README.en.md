# Freedom Codex

[简体中文](README.md) · English

Freedom Codex is a command-line tool that patches a local installation of the Codex desktop app. It lets users of custom API providers select speed tiers in the native interface using the app's existing configuration and request flow. Download the tool and its SHA-256 checksum for Windows x64 or Apple Silicon macOS from [GitHub Releases](https://github.com/RevisitMoon/freedom-codex/releases).

## Supported versions

| Release date (UTC+8) | Platform | Version shown in About | Official build | Supported operations |
| --- | --- | --- | --- | --- |
| 2026-12-05 | macOS (Apple Silicon) | `26.1201.41126` | `33981` | Check, prepare a copy, stage, install, restore |
| 2026-12-03 | macOS (Apple Silicon) | `26.1123.101703` | `33106` | Check, prepare a copy, stage, install, restore |
| 2026-12-03 | Windows x64 | `26.1123.101703` | MSIX `26.1123.13983.0` | Check, prepare a standalone copy |
| 2026-11-25 | macOS (Apple Silicon) | `26.1120.50957` | `30866` | Check, prepare a copy, stage, install, restore |

The tool matches each patch against the official build and file fingerprints. After updating Codex, run `status` to check whether the new build is supported.

## macOS

Download `freedom-codex-v0.4.0-macos-arm64.tar.gz` and its `.sha256` file into the same directory.

```bash
shasum -a 256 -c freedom-codex-v0.4.0-macos-arm64.tar.gz.sha256 &&
  tar -xzf freedom-codex-v0.4.0-macos-arm64.tar.gz
./freedom-codex status
/bin/zsh ./install-macos.zsh ./freedom-codex
```

The script stages and verifies the patch before a detached launchd job quits `/Applications/ChatGPT.app`, installs the patch, and reopens the app. It prints a log directory. The `result` file records the exit code and final phase, with `0 complete` indicating success. Pass an AnyProxy Codex launcher that supports `--check` and `--no-alert` (build 3 or newer) to reopen Codex through that launcher.

```bash
/bin/zsh ./install-macos.zsh ./freedom-codex --launcher "/path/to/Codex Proxy Launcher.app"
```

To install manually, run `./freedom-codex stage`, quit Codex, and run `./freedom-codex install`. The official app is kept on the same volume. To restore it, quit Codex and run `./freedom-codex restore`. To build a separate copy, run `./freedom-codex prepare --output /tmp/ChatGPT-Freedom.app` with an unused destination. To select another official copy, put `--app "/path/to/ChatGPT.app"` before the subcommand.

## Windows

Install Codex through the Microsoft Store or the official MSIX. Download `freedom-codex-v0.4.0-windows-x64.zip` and its `.sha256` file, then run these PowerShell commands from the download directory.

```powershell
$archive = 'freedom-codex-v0.4.0-windows-x64.zip'
$expected = (Get-Content "$archive.sha256" -Raw).Trim().Split(' ')[0]
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $expected) {
    throw 'SHA-256 verification failed'
}
Expand-Archive -LiteralPath $archive -DestinationPath '.\freedom-codex'

$package = Get-AppxPackage -Name OpenAI.Codex
$source = Join-Path $package.InstallLocation 'app'
$patcher = '.\freedom-codex\freedom-codex.exe'

& $patcher --app $source status
& $patcher --app $source prepare --output "$PWD\Codex-Freedom"
```

Quit the running Codex instance, then launch `Codex-Freedom\ChatGPT.exe`. The standalone copy runs outside the MSIX package, and modifying the executable invalidates its original Authenticode signature. To return to the official app, quit the copy and open ChatGPT from the Start menu.

## Speed tiers

Choose a tier under **Settings → General → Speed**. The menu reflects the active model catalog and the tiers it declares for the selected model.

- **Fast** sends `service_tier: "priority"`. The bundled catalogs in macOS build `33106` and Windows MSIX `26.1123.13983.0` declare Fast for GPT‑6.2 Sol and Astra.
- **Ultrafast** sends `service_tier: "ultrafast"`. If your provider's online model catalog declares Ultrafast for the selected model, you can configure it with `model_catalog_url` under that provider. Actual acceleration depends on the provider and upstream account.

## Implementation and verification

The tool identifies supported builds by their official file fingerprints, patches the JavaScript for the speed menu and saved tiers, and recomputes ASAR integrity digests. On macOS it updates app metadata and applies local ad-hoc signing. On Windows it updates the embedded archive digests in the standalone copy's `ChatGPT.exe`.

- macOS build `33981` repackages the speed menu and request modules in `webview.asar`. The patch uses a build-specific list of resources and updates settings visibility and the tier on resumed queued turns. The active model catalog continues to determine which speeds are shown.
- The patch for build `33981` updates 16 JavaScript resources. Installation and restoration were verified on a separate copy, and the restored copy passed official signature verification. In an isolated desktop instance, saving Fast caused GPT‑6.2 Astra to send `priority` to a local mock Responses endpoint and display its reply. After reopening the installed app through the proxy launcher, an Electron helper exchanged traffic through the proxy.
- On macOS build `33106` and Windows x64, the native Fast menu and saved tier were verified in isolated configurations. Both Sol and Astra sent `priority` to a local mock Responses endpoint, and their replies appeared in the desktop app.
- Installation and restoration were verified on macOS build `33106`. The restored app passed verification of its official signature and ASAR fingerprints. On build `30866`, the patched ASAR matched the v0.1.0 artifact's fingerprint.
- An isolated Windows test confirmed that Codex sent `ultrafast` to a local mock endpoint when the active model catalog declared that tier.

## Development

Build and run tests from the repository root with Rust 1.89 or newer. Windows also requires the MSVC build tools.

```sh
cargo test --locked
cargo build --release --locked
```

The executable is written to `target/release`. The [release workflow](.github/workflows/release.yml) tests and packages the same version on both platforms.

See [fast_patch.rs](src/fast_patch.rs) and [asar.rs](src/asar.rs) for the shared patch rules and archive handling. Platform-specific code lives in [macos.rs](src/macos.rs), [installer.rs](src/installer.rs), and [windows.rs](src/windows.rs). When reporting a compatibility issue, include your OS, app version, and `status` output.

## License

Freedom Codex source code and the patch tool are available under the [MIT License](LICENSE). The official Codex app and its components are subject to their own license terms.
