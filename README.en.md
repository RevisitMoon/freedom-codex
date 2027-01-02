# Freedom Codex

[简体中文](README.md) · English

Freedom Codex patches a local installation of the official Codex desktop app. It enables native speed tier selection with custom API providers. On supported macOS builds, it also enables sidebar sections for local projects while signed out of ChatGPT. v0.4.20 adds support for macOS build `49946`. Download the tool and its SHA-256 checksum for Windows x64 or Apple Silicon macOS from [GitHub Releases](https://github.com/RevisitMoon/freedom-codex/releases).

## Separate Skydive sign-in (macOS 42668, 46709, 48034, 49173 and 49946)

Choose **File → Skydive…** in the work window. Before first use, run the following commands and sign in with an eligible ChatGPT account.

```sh
mkdir -p -m 700 "$HOME/.codex-skydive"
CODEX_HOME="$HOME/.codex-skydive" /Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex -c 'cli_auth_credentials_store="file"' login
```

The work window keeps its provider, history and local sections. The menu reopens a running Skydive or starts the signed original preserved by the installer with a separate profile. If the official window appears, open Skydive from its sidebar. It may have a separate Dock icon. Account eligibility, network policy and system permissions still apply. Quit any older trial window first. Quit both instances before rollback. The patch does not copy conversations or delete the separate login.

## Supported versions

| Release date (UTC+8) | Platform | Version shown in About | Official build | Supported operations |
| --- | --- | --- | --- | --- |
| 2027-01-02 | macOS (Apple Silicon) | `26.1218.151242` | `49946` | Check, prepare a copy, stage, install, restore |
| 2026-12-29 | macOS (Apple Silicon) | `26.1218.102019` | `49173` | Check, prepare a copy, stage, install, restore |
| 2026-12-23 | macOS (Apple Silicon) | `26.1218.51550` | `48034` | Check, prepare a copy, stage, install, restore |
| 2026-12-21 | macOS (Apple Silicon) | `26.1215.61830` | `46709` | Check, prepare a copy, stage, install, restore |
| 2026-12-16 | macOS (Apple Silicon) | `26.1212.41730` | `42668` | Check, prepare a copy, stage, install, restore |
| 2026-12-15 | macOS (Apple Silicon) | `26.1212.32238` | `41890` | Check, prepare a copy, stage, install, restore |
| 2026-12-15 | macOS (Apple Silicon) | `26.1212.21740` | `41015` | Check, prepare a copy, stage, install, restore |
| 2026-12-14 | macOS (Apple Silicon) | `26.1209.41427` | `40556` | Check, prepare a copy, stage, install, restore |
| 2026-12-13 | macOS (Apple Silicon) | `26.1209.32027` | `39845` | Check, prepare a copy, stage, install, restore |
| 2026-12-13 | macOS (Apple Silicon) | `26.1209.22210` | `38863` | Check, prepare a copy, stage, install, restore |
| 2026-12-11 | macOS (Apple Silicon) | `26.1209.21633` | `38623` | Check, prepare a copy, stage, install, restore |
| 2026-12-09 | macOS (Apple Silicon) | `26.1204.51411` | `36969` | Check, prepare a copy, stage, install, restore |
| 2026-12-05 | macOS (Apple Silicon) | `26.1201.41126` | `33981` | Check, prepare a copy, stage, install, restore |
| 2026-12-03 | macOS (Apple Silicon) | `26.1123.101703` | `33106` | Check, prepare a copy, stage, install, restore |
| 2026-12-03 | Windows x64 | `26.1123.101703` | MSIX `26.1123.13983.0` | Check, prepare a standalone copy |
| 2026-11-25 | macOS (Apple Silicon) | `26.1120.50957` | `30866` | Check, prepare a copy, stage, install, restore |

The tool matches each patch against the official build and file fingerprints. An official Codex update replaces the application bundle. After updating, run `status` and use a patch release that supports the new build.

## Restored features

macOS builds `48034`, `49173` and `49946` cover the following **18 capabilities**. Multiple controls that perform the same action count once. The verification column includes results from earlier builds. Results for the newest builds appear below.

Builds `48034`, `49173` and `49946` share the [desktop patch logic](src/desktop_48034.rs). Other links in the table refer to earlier builds or shared logic.

| Feature | Native control | Supported builds | Stock gate and patch | Verification and prerequisites |
| --- | --- | --- | --- | --- |
| Fast | Settings → General → Speed | All builds listed above | Stock restricts the menu and requests by account type. The patch uses native tier validation for custom providers. [Speed patch](src/fast_patch.rs) | On `38623` and Windows, the isolated test endpoint received `service_tier: "priority"`. Actual speed depends on the upstream provider. |
| Ultrafast | Settings → General → Speed | All builds listed above, subject to the catalog | Uses the same speed patch and keeps the stock model catalog check. | The Windows test endpoint received `service_tier: "ultrafast"`. The provider's catalog must declare the tier for the current model. |
| Local project sections | Project sidebar menu → Section | macOS `33981`, `36969`, `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Stock reads sections and menu access from the signed-in account. The patch uses a separate local preference. [Sections patch](src/sidebar_patch.rs) | Isolated tests confirmed that sections survive a restart and projects keep their own working directories. |
| Spotlight search | Settings → Keyboard shortcuts, default `⌥K` | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | A rollout gates the search shortcut. The patch uses the native control when local Codex is available. [Shortcuts patch](src/desktop_shortcuts.rs) | The shortcut was visible in an isolated desktop. |
| Region screenshots | Settings → Keyboard shortcuts, `⌃⇧4` for the current chat and `⌃⌥⇧4` for a new one | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | A separate rollout gates region screenshots. The shortcuts patch keeps the original capture and draft behavior. | Both controls were visible in an isolated desktop. Capture requires macOS screen recording permission. |
| Appshots | Settings → Appshots, default both Command keys together | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | A rollout gates Appshots. The patch retains workspace policy and macOS permissions. [Appshots patch](src/desktop_actions.rs) | An isolated test saw the native tab and destination control and confirmed that a workspace denial takes precedence. Actual capture of the frontmost window remains to be verified. |
| Blank new window | macOS menu bar → File → New Window | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | The File menu depends on the desktop multi-window gate. The patch adds a separate local availability signal. [Windows patch](src/desktop_windows.rs) | The native menu opened a blank home window in an isolated desktop. |
| Open an existing chat in a new window | Chat title menu, Command-click the sidebar row, or command menu | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | A chat-window gate controls the title menu, sidebar, and command menu. The patch adds those controls for private local chats. | The sidebar and command menu opened the same existing local chat in an isolated desktop. |
| Activity view | Sidebar bell | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | A rollout gates Activity. The patch enables the native view for local chats. [Activity patch](src/desktop_activity.rs) | The native list displayed a running local chat in an isolated desktop. |
| On-demand Mini | Settings → Mini & Pets → Visibility → On demand | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | An on-demand rollout controls both the preference and overlay mode. The patch restores the setting and overlay state together. [Mini patch](src/desktop_mini.rs) | An isolated test verified persistence across restarts, Wake Mini, and hiding an already visible Mini on switching modes. Dismissal by clicking outside the window remains to be verified on a live desktop. |
| Confetti cannon | Settings → General → Toys | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | The Toys rollout hides the control. The patch enables the local control with its original defaults. [Toys patch](src/desktop_toys.rs) | v0.4.7. Off by default. The setting persisted after manual activation and a restart. The native command drew confetti after activation in an isolated desktop. |
| Audio visualizer | Settings → General → Toys | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Uses the same Toys gate as Confetti cannon. The native audio permission check still applies. | v0.4.7. Off by default. The native setting persisted after manual activation and a restart. System audio capture requires macOS permission. The animation reacting to audio remains to be verified on a live desktop. |
| Focus completed responses | Settings → Accessibility → Focus completed responses | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | An accessibility rollout gates the control. The patch exposes selected options for local Codex. [Accessibility patch](src/desktop_accessibility.rs) | v0.4.7. In an open chat, an isolated test confirmed that focus moved from the composer to the start of the final reply on completion. The provider must return `phase: "final_answer"`. |
| High contrast mode | Settings → Appearance → High contrast mode on 48034, Accessibility on older builds | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Build 48034 uses the native Appearance control with System, On, and Off options. | v0.4.7. An isolated test changed the setting from System to On, confirmed it was saved, and observed six interface color values change. |
| Reading focus | Settings → Accessibility → Reading focus | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Uses the accessibility patch and keeps the native reading range and controls. | v0.4.7. An isolated test verified Sentence mode and its passage navigation controls on a mock reply. |
| Plain-language replies | Settings → Accessibility → Plain-language replies | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Uses the accessibility patch and keeps the original instruction for new replies. | v0.4.7. After enabling the setting, the mock Responses endpoint received the original plain-language instruction. |
| Explain selected text | Settings → Accessibility → Explain selected text | macOS `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Uses the accessibility patch and keeps the original selection and explanation request. | v0.4.7. An isolated test dragged over reply text to expose the action. Clicking it sent the request and displayed the mock explanation in the native panel. |
| Follow mouse | Settings → Accessibility → Reading focus → Follow mouse | macOS `41015`, `41890`, `42668`, `46709`, `48034`, `49173`, `49946` | Adds the local accessibility entry while retaining its dependency on Reading focus. | Hidden with Reading focus off. Selecting Sentence revealed the switch in the isolated app. |

### Other reviewed items (26)

| Feature | Audit status | Evidence or dependency |
| --- | --- | --- |
| GPT‑6.3 Astra and Persistent | Native model and reasoning support in `38863` and `39845` | The configured Codex catalog supplies the model and reasoning options. Persistent also depends on native eligibility checks and the provider runtime. The sleep countdown in `39845` reflects native runtime state. |
| Project source filter | `39845` checks native ChatGPT capability | The original filter shows ChatGPT and local project options when ChatGPT projects are available. |
| Plan mode | Available in the original app | The Plan action in the composer can switch to native Plan mode. |
| Local automations | Configurable in the original app | Uses the original local automation policy and the `in_app_local_automation` configuration. |
| Automatically organize chats | Requires the original sidebar prediction service | Reads account identity, custom sections, and rollout state to move new chats into matching sections. |
| Assign chats to local projects | Original data-migration switch | The switch controls chat membership in the project backend. Sidebar sections use separate state. |
| Workspace tools | Requires the original tools and runtime | Workspace dependency tools apply to local chats and depend on settings and runtime installation. |
| Browser settings | Visible in the original app | An isolated stock install showed settings for in-app browser history, extensions, downloads, and site permissions. |
| Plan skill | Bundled, runtime verification pending | An original rollout controls whether the installed Plan skill can be invoked from the composer. |
| Conversation topics | Requires the original generation service | Topic generation needs the active account identity and App Server text generation. |
| Deep Research | Bundled, requires tools | Completing the workflow requires web research, delegation, and document tools. |
| In-app browser and Chrome | Native navigation verified in stock and patched copies | Both in-app browsers opened an isolated localhost test page. Agent-driven browser actions depend on original browser authorization and the native handshake. |
| Agent browsing-history access | Requires original authorization | The original history approval logic passed checks with synthetic data. Reading actual history still needs end-to-end authorization verification. |
| Computer Use, Record and Replay, and Computer History | Bundled, requires original authorization | Each plugin depends on its availability checks, native components, and system permissions. |
| Voice and dictation | Requires original services | Use the original voice or transcription service and require macOS microphone permission. |
| Show predictions | Requires original account and remote configuration | Suggests the next message in the composer. The original prediction service checks the signed-in account and remote configuration. |
| Ambient suggestions | Requires its own original rollout and service | The original app checks its rollout state and preference separately from composer predictions. |
| New cloud pages | Requires original account identity | The native page creation flow checks the current authenticated account. |
| Visualize Live | Depends on the plugin variant and rollout | Standard Visualize is bundled, with the original release state selecting the live variant. |
| Canvas, Notebook, and Dream Memory | Restricted by the original build flavor | The bundled plugin loader and host apply internal-build checks to these capabilities. |
| Codex Cloud, mobile remote control, and connectors | Requires original services | Depend on their respective account, workspace, and service authorizations. |
| Skydive | Stock components | Verify the app, helper signatures and Hyperdrive link. Account eligibility, service access and OS permissions still apply. |
| Linked local folders | Native workflow | Sections store local project keys without linking, disconnecting or migrating folders. |
| Chats on multiple computers | Status messages | The sidebar reports an ambiguous or unavailable computer. Remote devices still require authentication. |
| Worktrees | Requires a Git repository | The app retains native creation and path checks. Sections do not create worktrees. |
| Code review | Requires context and access | Local diffs and remote reviews retain their respective repository and authorization requirements. |

## macOS

Download `freedom-codex-v0.4.14-macos-arm64.tar.gz` and its `.sha256` file into the same directory.

```bash
shasum -a 256 -c freedom-codex-v0.4.14-macos-arm64.tar.gz.sha256 &&
  tar -xzf freedom-codex-v0.4.14-macos-arm64.tar.gz
./freedom-codex status
/bin/zsh ./install-macos.zsh ./freedom-codex
```

The script stages and verifies the patch before a detached launchd job quits `/Applications/ChatGPT.app`, installs the patch, and reopens the app. The same command upgrades v0.4.0 on macOS build `33981` or v0.4.3 through v0.4.6 on build `38623` using the saved official bundle. The script prints a log directory. The `result` file records the exit code and final phase, with `0 complete` indicating success. Pass an AnyProxy Codex launcher that supports `--check` and `--no-alert` (build 3 or newer) to reopen Codex through that launcher.

The launcher owns the proxy configuration. Without `--launcher`, the script opens the app normally after installation. With a launcher, it checks the target and runs `--check` before quitting. An existing patched instance with a proxy flag is retained. Its launch origin and network traffic remain unverified. A successful worker result covers installation and process checks only.

```bash
/bin/zsh ./install-macos.zsh ./freedom-codex --wait-for-exit --launcher "/path/to/Codex Proxy Launcher.app"
```

Pass `--wait-for-exit` to choose when to quit Codex. Once `ready` in the log directory contains `waiting`, quit Codex to start installation. If Codex has already exited, the worker proceeds immediately. This option can be combined with `--launcher`.

To install manually, run `./freedom-codex stage`, quit Codex, and run `./freedom-codex install`. The official app is kept on the same volume. To restore it, quit Codex and run `./freedom-codex restore`. To build a separate copy, run `./freedom-codex prepare --output /tmp/ChatGPT-Freedom.app` with an unused destination. To select another official copy, put `--app "/path/to/ChatGPT.app"` before the subcommand.

If the installer reports `Processes still using the selected App`, check which files those processes have loaded. A crash reporter can still display the original path after Sparkle moves the old app. Retry once the old processes exit and keep process checks enabled.

## Windows

Install Codex through the Microsoft Store or the official MSIX. Download `freedom-codex-v0.4.14-windows-x64.zip` and its `.sha256` file, then run these PowerShell commands from the download directory.

```powershell
$archive = 'freedom-codex-v0.4.14-windows-x64.zip'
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

## GPT‑6.3 Astra through a gateway

The desktop app reads the Codex-format endpoint configured as `model_catalog_url`. A gateway may return `gpt-6.3-astra` in `/v1/models` while its separate Codex catalog still lacks the model metadata. Add the official entry to the Codex catalog and make sure the requesting API key can route the model. Use `visibility: "list"` and a compatible bundled Codex version. Builds `38863` and `39845` bundle Codex `0.177.1` and `0.177.3` respectively. Both meet the Astra entry's `0.177.0` minimum. The gateway's catalog determines which speeds and reasoning levels are available. [OpenAI catalog update](https://github.com/openai/codex/pull/67276) · [Gateway catalog protocol](https://learn.chatgpt.com/docs/enterprise/roll-out-a-gateway)

## Local project sections

On macOS builds `33981`, `36969`, `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, and `48034`, open a local project's sidebar menu and choose **New section…** under **Section** or **Move to section**. For example, create an `OPS` section and add other projects from the same menu. Each project keeps its own working directory and its chats.

Codex normally uses the signed-in account to load custom sections and decide whether to show the menu. [sidebar_patch.rs](src/sidebar_patch.rs) modifies the menu, project placement, and section state in `webview.asar`. The desktop app saves sections for local folder projects in a dedicated on-device setting when using a custom provider.

## Local macOS shortcuts and windows

In builds `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, and `48034`, look in **Settings → Keyboard shortcuts** for Spotlight search and the commands that attach a screenshot selection to the current or a new chat. The defaults are `⌥K`, `⌃⇧4`, and `⌃⌥⇧4`, respectively. Each screenshot goes into the draft for you to send. macOS handles screen recording permissions, and the app checks whether the chat accepts images.

[desktop_shortcuts.rs](src/desktop_shortcuts.rs) enables the controls for API key and sign-in-free configurations with access to local Codex. The app uses its existing shortcut handlers. Codex Cloud, mobile remote control, and connectors rely on their respective service authorizations. [Official feature availability](https://learn.chatgpt.com/docs/pricing#feature-availability)

**Settings → Appshots** has controls for the frontmost-window capture shortcut and its destination. The default shortcut is pressing both Command keys at once. Appshots uses macOS screen recording and accessibility permissions and honors the workspace policy. [Appshots documentation](https://learn.chatgpt.com/docs/appshots)

In builds `38623`, `38863`, `39845`, `40556`, `41015`, `41890`, `42668`, `46709`, and `48034`, separate rollout checks govern these controls. The patch restores the controls for API key and sign-in-free configurations with local Codex access and uses the existing native handlers.

- **Multiple windows**. Use macOS **File → New Window** to open a blank home window. Open the existing local chat through its title menu, by Command-clicking its sidebar row, or through **Open in new window** in the command menu. [Windows patch](src/desktop_windows.rs)
- **Activity**. Open Activity from the sidebar bell to see unread chats, active chats, and chats waiting for a response on the current machine. [Activity patch](src/desktop_activity.rs)
- **On-demand Mini**. Under **Settings → Mini & Pets → Visibility**, choose **On demand**. Choose **Wake Mini** or use your configured shortcut to show it. Click outside the window to dismiss it. [Mini patch](src/desktop_mini.rs)

## Implementation and verification

The tool identifies supported builds by their official file fingerprints, patches the JavaScript for the speed menu and saved tiers, and recomputes ASAR integrity digests. On macOS it updates app metadata and applies local ad-hoc signing. On Windows it updates the embedded archive digests in the standalone copy's `ChatGPT.exe`.

- v0.4.20 · `26.1218.151242 / 49946` · [macOS 49946](docs/releases/v0.4.20.md)
- v0.4.19 supports `26.1218.102019 / 49173` with bundled CLI `0.180.0-alpha.5.1`. The installer verifies both the main and renderer archives and keeps a separate signed original for this build to restore.
- v0.4.18 supports `26.1218.51550 / 48034` with bundled CLI `0.180.0-alpha.5.1`. This build combines speed, section and window modules and checks Activity by mode. Twelve renderer scripts and three main-process scripts passed syntax checks. An isolated upgrade retained an existing section, its new name, project membership and Fast across restart. A mock endpoint received `priority` and, with a test catalog, `ultrafast`. Official automatic updates replace the local patch. Run `status` to check compatibility after an update.
- v0.4.17 supports `26.1215.61830 / 46709` with bundled CLI `0.179.0`. All 31 renderer scripts and three main-process scripts passed syntax checks. An isolated desktop retained a project section across restart and showed Speed, shortcuts, Appshots, Mini, Toys and accessibility settings. A mock endpoint received `priority` for Fast and `ultrafast` for Sol with a test catalog declaring that tier. Review of the other 26 capabilities covered resources and dependencies. Account, OS permission and service-dependent actions still require individual verification.
- v0.4.14 supports `26.1212.41730 / 42668`. Two renderer filenames changed since `41890`. All 27 patched renderer scripts and 3 main-process scripts passed syntax checks. The bundled CLI remains `0.178.0-alpha.5`. This patch does not change how the CLI sends tools to providers.
- v0.4.13 supports `26.1212.32238 / 41890` and keeps all 18 local controls. The update combined two window handlers and renamed variables in sections and other modules. The [new rules](src/desktop_41890.rs) remap 14 paths, adjust nine matches and apply both window edits to the same file. The patch changes 27 renderer scripts and three main-process scripts. Bundled Codex remains at `0.178.0-alpha.5`. The installer keeps a separate original and preserves the Skydive and Aperitif signatures.
  - All 30 scripts passed syntax checks. A mock endpoint received Astra `priority` from the isolated desktop and Sol `ultrafast` from the bundled CLI. Tests with simulated state covered six speed modules and five history modules, including model switching, policy denial, and user and session isolation. Actual speed depends on the provider.
  - Isolated checks covered section and Mini persistence after restart, Activity, new windows from File, sidebar ⌘-click and the command palette, in-app browsing on loopback, Toys and Follow mouse. Appshots, Spotlight and screenshot controls were inspected. System capture and external browser extensions were untested.
- v0.4.12 fixes speed restoration when switching back to a model with API key authentication. The menu and requests recognized API keys, but the native history resolver discarded the saved tier. The [speed rules](src/desktop_41015.rs) now share the authentication check and retain model and configuration constraints. Tests with mocked state exercised all five native history modules across Astra and Sol, denied policy, identity changes and session changes. Without a user ID the app retains in-session history. Without an authentication method it skips model history. The [installer](src/installer.rs) recognizes the v0.4.11 receipt for direct upgrades.
- v0.4.11 supports `26.1212.21740 / 41015` with bundled Codex `0.178.0-alpha.5`. New module exports and derived section state broke the earlier matches. The patch updates 31 scripts covering six speed menus, four request paths, two settings indexes and tier resolution in both processes. Native per-model history remains in place. Without an account ID, rely on saved configuration across restarts.
- Isolated checks covered Fast settings, section persistence, blank and existing chat windows, Activity, Mini, Toys, accessibility, Appshots, shortcuts and loopback navigation in the embedded browser. Mock endpoints observed Astra `priority` and Sol `ultrafast` from the bundled client. Provider speed and the Chrome extension connection remain unverified. Installation, repeat installation, restore and reinstall passed. The settings UI retained Mini on demand, confetti and the audio visualizer after restart. The selected launcher reopened the installed app. Checks covered the receipt, original backup and bidirectional proxy traffic.
- v0.4.10 supports `40556` with bundled Codex `0.177.4`. Ten of the 35 targeted scripts changed. Updated sidebar visibility, native menu resources and policy references for shortcuts and Mini. The existing speed rules still match. Isolated tests covered section persistence, both window actions, Activity, Mini, Toys switches, accessibility controls, Appshots and shortcut settings, browser navigation and Astra Fast (`priority`). The bundled client sent Sol `ultrafast` to a local mock. These checks do not measure upstream speed. Chrome bridge access was unavailable. Restore and reinstall passed. The installed app reopened through the selected launcher. Its patch fingerprint matched the isolated copy, the browser helper retained its original signature, and the proxy carried traffic in both directions.
- The installer fixes a malformed graceful-quit script. A surviving browser host may keep its own bundled Codex worker and that worker’s Node child across a swap only when both resource trees are identical. Other application processes still block the swap. The installer verifies the new PID and patch receipt after relaunch.
- The static review compared 21 related capabilities and found the same 280 numeric IDs for the inspected JavaScript rollout pattern in both builds. This comparison does not establish server-side availability.
- v0.4.9 reuses the speed rules on macOS build `39845` and updates the assets and references for the sidebar, shortcuts, windows, Activity, and Mini. Verification covers archive integrity, the generated JavaScript, and the browser helper's official signature.
- v0.4.8 updates 35 JavaScript resources on macOS build `38863` to port the existing controls and restore an additional provider-scoped speed request path. The patch updates both archive digests. The stock and patched copies of `Codex (Aperitif)` pass official signature verification and have the same executable SHA-256. An isolated install and rollback restored the stock signature and ASAR fingerprints.
- Isolated desktop tests on `38863` verified section persistence and project paths across restart, three shortcut controls, Appshots settings, separate windows, Activity, Mini wake and preference persistence, both Toys controls, all five accessibility settings, and in-app browser navigation. Astra appeared in the native picker with the gateway's catalog, and a mock request with Fast configured included `service_tier: "priority"`. Screenshots and system audio capture require macOS permissions. The Chrome extension and agent bridge use original authorizations.
- v0.4.7 restores Toys and accessibility controls on macOS build `38623` while retaining local permissions and native settings behavior. Isolated checks compared against stock, confirmed Toys persistence after restart, drew confetti, and exercised all five accessibility settings. The same build passed regression checks for local sections, native windows, Activity, Mini restart and wake, browser navigation to a local page, and the Fast request tier. [Toys patch](src/desktop_toys.rs) · [Accessibility patch](src/desktop_accessibility.rs)
- The v0.4.6 patch for macOS build `38623` updates 34 JavaScript resources. Isolated desktop tests opened a blank home window from the File menu, opened the same chat from the sidebar and command menu, displayed an active chat in Activity, and reloaded the Mini on-demand preference after a restart. The mock endpoint still received `service_tier: "priority"` from the Fast configuration. An in-place patch upgrade and restoration of the official signature were verified on an isolated copy.
- The patch for macOS build `38623` reuses the existing local section storage key. An isolated test selected Fast from the native menu and captured `service_tier: "priority"` at the mock endpoint. It also confirmed that sections survived a restart, projects retained their working directories, and all three shortcut settings appeared. Appshots settings were visible, and a selector test confirmed that workspace denial still takes precedence. Native capture needs verification with system permission. The patch retains and verifies the official signature of the `Codex (Aperitif)` helper.
- The speed and section patches for macOS build `36969` update 27 JavaScript resources and reuse the local section storage key from `33981`. Isolated tests confirmed that a request sent with Fast configured included `service_tier: "priority"`, sections survived a restart, and projects in a section used their own working directories. Restoring the official bundle recovered its fingerprints and signature. The patch retains and verifies the official signature of the `Codex (Aperitif)` helper. Browser connectivity needs verification after installation.
- macOS build `33981` repackages the speed menu and request modules in `webview.asar`. The patch uses a build-specific list of resources and updates settings visibility and the tier on resumed queued turns. The active model catalog continues to determine which speeds are shown.
- The Fast and section patches for build `33981` update 23 JavaScript resources. In an isolated desktop instance, an `OPS` section and its two local projects survived a restart and kept their working directories. GPT‑6.2 Astra sent `priority` to a local mock Responses endpoint and displayed its reply. During the v0.4.0 rollout, an Electron helper exchanged traffic through the proxy after the installed app reopened through the proxy launcher.
- On macOS build `33106` and Windows x64, the native Fast menu and saved tier were verified in isolated configurations. Both Sol and Astra sent `priority` to a local mock Responses endpoint, and their replies appeared in the desktop app.
- Installation and restoration were verified on macOS build `33106`. The restored app passed verification of its official signature and ASAR fingerprints. On build `30866`, the patched ASAR matched the v0.1.0 artifact's fingerprint.
- An isolated Windows test confirmed that Codex sent `ultrafast` to a local mock endpoint when the active model catalog declared that tier.

## Release checklist

1. Check the [official feed](https://persistent.oaistatic.com/codex-app-prod/appcast.xml) and update to the latest compatible build. Record the signed version and both ASAR hashes. Unsupported macOS versions and unknown fingerprints now fail `status`.
2. Review the 18 restored controls and 26 other items, including new restrictions. Complete all changes before building. Run Rust checks, `zsh scripts/test-install-macos.zsh`, script syntax checks and a consolidated isolated regression including restore.
3. Recheck build and fingerprints before swapping. Verify the worker result, receipt, original backup and stable process. On the release machine verify the selected launcher and actual bidirectional traffic independently. Stop on failure.
4. After acceptance, commit, tag and push. Verify the remote commit, peeled tag, both release packages and their SHA-256 files.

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
