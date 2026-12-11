# Freedom Codex

[简体中文](README.md) · English

Freedom Codex patches a local installation of the official Codex desktop app. It enables native speed tier selection with custom API providers. On supported macOS builds, it also enables sidebar sections for local projects while signed out of ChatGPT. Build `38623` also restores Spotlight search, region screenshots, Appshots, multiple windows, the Activity view, and on-demand Mini. Download the tool and its SHA-256 checksum for Windows x64 or Apple Silicon macOS from [GitHub Releases](https://github.com/RevisitMoon/freedom-codex/releases).

## Supported versions

| Release date (UTC+8) | Platform | Version shown in About | Official build | Supported operations |
| --- | --- | --- | --- | --- |
| 2026-12-11 | macOS (Apple Silicon) | `26.1209.21633` | `38623` | Check, prepare a copy, stage, install, restore |
| 2026-12-09 | macOS (Apple Silicon) | `26.1204.51411` | `36969` | Check, prepare a copy, stage, install, restore |
| 2026-12-05 | macOS (Apple Silicon) | `26.1201.41126` | `33981` | Check, prepare a copy, stage, install, restore |
| 2026-12-03 | macOS (Apple Silicon) | `26.1123.101703` | `33106` | Check, prepare a copy, stage, install, restore |
| 2026-12-03 | Windows x64 | `26.1123.101703` | MSIX `26.1123.13983.0` | Check, prepare a standalone copy |
| 2026-11-25 | macOS (Apple Silicon) | `26.1120.50957` | `30866` | Check, prepare a copy, stage, install, restore |

The tool matches each patch against the official build and file fingerprints. After updating Codex, run `status` to check whether the new build is supported.

## macOS

Download `freedom-codex-v0.4.6-macos-arm64.tar.gz` and its `.sha256` file into the same directory.

```bash
shasum -a 256 -c freedom-codex-v0.4.6-macos-arm64.tar.gz.sha256 &&
  tar -xzf freedom-codex-v0.4.6-macos-arm64.tar.gz
./freedom-codex status
/bin/zsh ./install-macos.zsh ./freedom-codex
```

The script stages and verifies the patch before a detached launchd job quits `/Applications/ChatGPT.app`, installs the patch, and reopens the app. The same command upgrades v0.4.0 on macOS build `33981` or v0.4.3 through v0.4.5 on build `38623` using the saved official bundle. The script prints a log directory. The `result` file records the exit code and final phase, with `0 complete` indicating success. Pass an AnyProxy Codex launcher that supports `--check` and `--no-alert` (build 3 or newer) to reopen Codex through that launcher.

```bash
/bin/zsh ./install-macos.zsh ./freedom-codex --wait-for-exit --launcher "/path/to/Codex Proxy Launcher.app"
```

Pass `--wait-for-exit` to choose when to quit Codex. Once `ready` in the log directory contains `waiting`, quit Codex to start installation. If Codex has already exited, the worker proceeds immediately. This option can be combined with `--launcher`.

To install manually, run `./freedom-codex stage`, quit Codex, and run `./freedom-codex install`. The official app is kept on the same volume. To restore it, quit Codex and run `./freedom-codex restore`. To build a separate copy, run `./freedom-codex prepare --output /tmp/ChatGPT-Freedom.app` with an unused destination. To select another official copy, put `--app "/path/to/ChatGPT.app"` before the subcommand.

## Windows

Install Codex through the Microsoft Store or the official MSIX. Download `freedom-codex-v0.4.6-windows-x64.zip` and its `.sha256` file, then run these PowerShell commands from the download directory.

```powershell
$archive = 'freedom-codex-v0.4.6-windows-x64.zip'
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

## Local project sections

On macOS builds `33981`, `36969`, and `38623`, open a local project's sidebar menu and choose **New section…** under **Section** or **Move to section**. For example, create an `OPS` section and add other projects from the same menu. Each project keeps its own working directory and its chats.

Codex normally uses the signed-in account to load custom sections and decide whether to show the menu. [sidebar_patch.rs](src/sidebar_patch.rs) modifies the menu, project placement, and section state in `webview.asar`. The desktop app saves sections for local folder projects in a dedicated on-device setting when using a custom provider.

## Local macOS shortcuts and windows

In build `38623`, look in **Settings → Keyboard shortcuts** for Spotlight search and the commands that attach a screenshot selection to the current or a new chat. The defaults are `⌥K`, `⌃⇧4`, and `⌃⌥⇧4`, respectively. Each screenshot goes into the draft for you to send. macOS handles screen recording permissions, and the app checks whether the chat accepts images.

[desktop_shortcuts.rs](src/desktop_shortcuts.rs) enables the controls for API key and sign-in-free configurations with access to local Codex. The app uses its existing shortcut handlers. Codex Cloud, mobile remote control, and connectors rely on their respective service authorizations. [Official feature availability](https://learn.chatgpt.com/docs/pricing#feature-availability)

**Settings → Appshots** has controls for the frontmost-window capture shortcut and its destination. The default shortcut is pressing both Command keys at once. Appshots uses macOS screen recording and accessibility permissions and honors the workspace policy. [Appshots documentation](https://learn.chatgpt.com/docs/appshots)

In build `38623`, separate rollout checks govern these controls. The patch restores the controls for API key and sign-in-free configurations with local Codex access and uses the existing native handlers.

- **Multiple windows**. Use macOS **File → New Window** to open a blank home window. Open the existing local chat through its title menu, by Command-clicking its sidebar row, or through **Open in new window** in the command menu. [Windows patch](src/desktop_windows.rs)
- **Activity**. Open Activity from the sidebar bell to see unread chats, active chats, and chats waiting for a response on the current machine. [Activity patch](src/desktop_activity.rs)
- **On-demand Mini**. Under **Settings → Mini & Pets → Visibility**, choose **On demand**. Choose **Wake Mini** or use your configured shortcut to show it. Click outside the window to dismiss it. [Mini patch](src/desktop_mini.rs)

## Implementation and verification

The tool identifies supported builds by their official file fingerprints, patches the JavaScript for the speed menu and saved tiers, and recomputes ASAR integrity digests. On macOS it updates app metadata and applies local ad-hoc signing. On Windows it updates the embedded archive digests in the standalone copy's `ChatGPT.exe`.

- The v0.4.6 patch for macOS build `38623` updates 34 JavaScript resources. Isolated desktop tests opened a blank home window from the File menu, opened the same chat from the sidebar and command menu, displayed an active chat in Activity, and reloaded the Mini on-demand preference after a restart. The mock endpoint still received `service_tier: "priority"` from the Fast configuration. An in-place patch upgrade and restoration of the official signature were verified on an isolated copy.
- The patch for macOS build `38623` reuses the existing local section storage key. An isolated test selected Fast from the native menu and captured `service_tier: "priority"` at the mock endpoint. It also confirmed that sections survived a restart, projects retained their working directories, and all three shortcut settings appeared. Appshots settings were visible, and a selector test confirmed that workspace denial still takes precedence. Native capture needs verification with system permission. The patch retains and verifies the official signature of the `Codex (Aperitif)` helper.
- The speed and section patches for macOS build `36969` update 27 JavaScript resources and reuse the local section storage key from `33981`. Isolated tests confirmed that a request sent with Fast configured included `service_tier: "priority"`, sections survived a restart, and projects in a section used their own working directories. Restoring the official bundle recovered its fingerprints and signature. The patch retains and verifies the official signature of the `Codex (Aperitif)` helper. Browser connectivity needs verification after installation.
- macOS build `33981` repackages the speed menu and request modules in `webview.asar`. The patch uses a build-specific list of resources and updates settings visibility and the tier on resumed queued turns. The active model catalog continues to determine which speeds are shown.
- The Fast and section patches for build `33981` update 23 JavaScript resources. In an isolated desktop instance, an `OPS` section and its two local projects survived a restart and kept their working directories. GPT‑6.2 Astra sent `priority` to a local mock Responses endpoint and displayed its reply. During the v0.4.0 rollout, an Electron helper exchanged traffic through the proxy after the installed app reopened through the proxy launcher.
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
