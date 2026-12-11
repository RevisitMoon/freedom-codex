# Freedom Codex

简体中文 · [English](README.en.md)

Freedom Codex 为本机的 Codex 官方桌面版生成补丁。使用自定义 API 供应商时，可以在原生界面选择速度档位。受支持的 macOS 构建还可以在未登录 ChatGPT 的情况下，用侧边栏分区整理本地项目。构建 `38623` 还恢复 Spotlight、选区截图、Appshots、多窗口、活动视图和 Mini 按需显示。Windows x64 和 Apple Silicon macOS 的工具与 SHA-256 校验文件可从 [GitHub Releases](https://github.com/RevisitMoon/freedom-codex/releases) 下载。

## 支持的版本

| 发布日期（UTC+8） | 平台 | 「关于」页版本 | 官方构建 | 支持的操作 |
| --- | --- | --- | --- | --- |
| 2026-12-11 | macOS（Apple Silicon） | `26.1209.21633` | `38623` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-09 | macOS（Apple Silicon） | `26.1204.51411` | `36969` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-05 | macOS（Apple Silicon） | `26.1201.41126` | `33981` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-03 | macOS（Apple Silicon） | `26.1123.101703` | `33106` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-03 | Windows x64 | `26.1123.101703` | MSIX `26.1123.13983.0` | 检查、生成独立副本 |
| 2026-11-25 | macOS（Apple Silicon） | `26.1120.50957` | `30866` | 检查、生成副本、暂存、安装、回退 |

补丁按版本和官方文件指纹匹配。Codex 更新后，先运行 `status` 检查是否支持当前构建。

## macOS

下载 `freedom-codex-v0.4.6-macos-arm64.tar.gz` 和对应的 `.sha256` 文件，放在同一目录中。

```bash
shasum -a 256 -c freedom-codex-v0.4.6-macos-arm64.tar.gz.sha256 &&
  tar -xzf freedom-codex-v0.4.6-macos-arm64.tar.gz
./freedom-codex status
/bin/zsh ./install-macos.zsh ./freedom-codex
```

安装脚本先暂存并校验补丁，再由独立的 launchd 任务退出 `/Applications/ChatGPT.app`、安装并重启。已安装 v0.4.0 的构建 `33981`，或已安装 v0.4.3 至 v0.4.5 补丁的构建 `38623`，可以用同一命令从已保存的官方原版升级。终端会打印日志目录，其中 `result` 记录任务的退出码和最后阶段，`0 complete` 表示成功。如果使用支持 `--check` 和 `--no-alert` 的 AnyProxy Codex 启动器（构建号 3 或更高），可在同一次安装中走该启动器重开桌面端。

```bash
/bin/zsh ./install-macos.zsh ./freedom-codex --wait-for-exit --launcher "/代理启动器/ChatGPT Codex 代理启动.app"
```

如需自行决定何时退出 Codex，可给安装脚本加 `--wait-for-exit`。日志目录中的 `ready` 写出 `waiting` 后，退出 Codex 即可开始安装。如果 Codex 已经退出，后台任务直接继续。该选项可与 `--launcher` 一起使用。

手动安装时，先运行 `./freedom-codex stage`，再退出 Codex 并运行 `./freedom-codex install`。同一卷保留官方原版。回退时先退出 Codex，再运行 `./freedom-codex restore`。如需生成独立副本，可运行 `./freedom-codex prepare --output /tmp/ChatGPT-Freedom.app`，输出路径必须尚不存在。命令行工具可在子命令前加 `--app "/其他路径/ChatGPT.app"` 选择官方原版。

## Windows

需要从微软商店或官方 MSIX 安装的 Codex。下载 `freedom-codex-v0.4.6-windows-x64.zip` 和对应的 `.sha256` 文件，在下载目录运行以下 PowerShell 命令。

```powershell
$archive = 'freedom-codex-v0.4.6-windows-x64.zip'
$expected = (Get-Content "$archive.sha256" -Raw).Trim().Split(' ')[0]
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $expected) {
    throw 'SHA-256 校验失败'
}
Expand-Archive -LiteralPath $archive -DestinationPath '.\freedom-codex'

$package = Get-AppxPackage -Name OpenAI.Codex
$source = Join-Path $package.InstallLocation 'app'
$patcher = '.\freedom-codex\freedom-codex.exe'

& $patcher --app $source status
& $patcher --app $source prepare --output "$PWD\Codex-Freedom"
```

退出正在运行的 Codex，再启动 `Codex-Freedom\ChatGPT.exe`。独立副本在 MSIX 包外运行，修改后的主程序不再通过原有的 Authenticode 签名验证。要回到官方版，退出副本，从开始菜单打开 ChatGPT。

## 速度档位

在 Codex 的 **设置 → 常规 → 速度** 中选择档位。菜单依据当前模型目录及其支持的档位生成。

- **Fast** 对应请求中的 `service_tier: "priority"`。macOS 构建 `33106` 和 Windows MSIX `26.1123.13983.0` 的内置目录为 GPT‑6.2 Sol 和 Astra 声明了 Fast。
- **Ultrafast** 对应 `service_tier: "ultrafast"`。若供应商的在线模型目录为当前模型声明了该档位，可在对应供应商配置下使用 `model_catalog_url`。实际加速由供应商和上游账号决定。

## 本地项目分区

适用于 macOS 构建 `33981`、`36969` 和 `38623`。打开侧边栏本地项目旁的菜单，从 **分区（Section）** 或 **移至分区（Move to section）** 中选择 **新建分区（New section…）**，例如创建一个 `OPS` 分区。其他项目可以通过同一菜单加入 `OPS`。每个项目继续使用自己的目录，聊天继续归在对应项目下。

Codex 原版从登录账号读取自定义分区，并用同一个账号判断是否显示分区菜单。[sidebar_patch.rs](src/sidebar_patch.rs) 修改 `webview.asar` 中的分区菜单、项目放置和分区状态。使用自定义供应商时，分区保存在桌面端独立的本地设置中，只接收本机目录项目。

## macOS 本地快捷键与窗口

在构建 `38623` 的 **设置 → 键盘快捷键** 中可找到 Spotlight 搜索、将选区截图附到当前聊天、将选区截图附到新聊天。默认快捷键依次为 `⌥K`、`⌃⇧4` 和 `⌃⌥⇧4`。截图进入草稿，由你发送。系统按原有流程处理屏幕录制权限，应用会检查当前聊天能否接收图片。

[desktop_shortcuts.rs](src/desktop_shortcuts.rs) 为已能在本机使用 Codex 的 API Key 用户和无需登录的本地配置启用这些入口，沿用原生快捷键和执行路径。Codex Cloud、手机远控和连接器依赖各自的服务端授权。 [官方功能可用性](https://learn.chatgpt.com/docs/pricing#feature-availability)

**设置 → Appshots** 提供前台窗口截取的快捷键和目的地设置，默认同时按下两侧的 Command 键。系统会按正常流程申请屏幕录制和辅助功能权限，托管工作区的 Appshots 策略仍然生效。 [Appshots 文档](https://learn.chatgpt.com/docs/appshots)

构建 `38623` 中以下入口原本各自受发布开关控制。补丁为已获准在本机使用 Codex 的 API Key 用户和免登录配置恢复入口，复用原生操作。

- **多窗口**。通过 macOS **文件 → 新建窗口**打开空白首页。打开现有本地聊天可用标题菜单、侧栏 `⌘` 点击或命令面板的 **在新窗口打开**。 [窗口补丁](src/desktop_windows.rs)
- **活动**。通过侧栏铃铛进入活动视图，查看未读、运行中或等待回应的本机聊天。 [活动补丁](src/desktop_activity.rs)
- **Mini 按需显示**。在 **设置 → Mini & Pets → 可见性** 选择 **按需显示**，用 **唤醒 Mini** 或已设置的快捷键唤出，点击浮窗外收起。 [Mini 补丁](src/desktop_mini.rs)

## 实现与验证

工具对照官方文件指纹定位支持的构建，更新速度菜单和档位读取相关的 JavaScript，并重新计算 ASAR 完整性摘要。macOS 同步 App 元数据并进行本地 ad-hoc 签名，Windows 同步独立副本的 `ChatGPT.exe` 中的归档摘要。

- v0.4.6 的 macOS 构建 `38623` 补丁共更新 34 个 JavaScript 资源。隔离桌面实测验证了文件菜单打开空白首页、侧栏和命令面板在独立窗口打开同一聊天、活动视图显示正在运行的聊天，以及 Mini 按需显示设置跨重启保留。模拟接口仍收到 Fast 请求的 `service_tier: "priority"`。同构建升级及恢复官方签名通过隔离验证。
- macOS 构建 `38623` 的分区沿用先前的存储键。隔离测试从原生菜单切入 Fast，模拟接口收到了 `service_tier: "priority"`。另验证了分区跨重启保留、各项目的工作目录独立，以及三个快捷键设置项可见。Appshots 设置可见，策略测试确认管理员禁用时仍会关闭入口。实际截取需在系统授权后验证。构建保留并验证 `Codex (Aperitif)` 助手的官方签名。
- macOS 构建 `36969` 的速度和分区补丁共更新 27 个 JavaScript 资源，分区沿用 `33981` 的本地存储键。隔离测试验证了配置 Fast 后请求携带 `service_tier: "priority"`、分区在重启后保留、分区内的项目使用各自的目录，以及回退后恢复官方指纹和签名。打包时保留并校验 `Codex (Aperitif)` 助手的官方签名。浏览器连接需要在正式安装后验证。
- macOS 构建 `33981` 重新打包了 `webview.asar` 中的速度菜单和请求模块。补丁使用该构建专用的资源列表，并调整设置项可见性与队列恢复时的档位读取。模型目录继续决定菜单中的速度选项。
- 构建 `33981` 的 Fast 和分区补丁共更新 23 个 JavaScript 资源。隔离桌面实例中新建 `OPS` 分区并加入两个本地项目后，重启仍能读回分区和两个项目，各自保留原工作目录。GPT‑6.2 Astra 向本地模拟 Responses 接口发送了 `priority`，并显示了回复。v0.4.0 首次适配该构建时，正式 App 通过代理启动器重开后已观察到 Electron 子进程的代理双向流量。
- macOS 构建 `33106` 和 Windows x64 在隔离配置下通过原生 Fast 菜单和档位保存验证。Sol 和 Astra 均向本地模拟 Responses 接口发送了 `priority`，桌面正常显示回复。
- macOS 构建 `33106` 验证了安装和回退，恢复后的官方签名及 ASAR 指纹通过校验。构建 `30866` 生成的补丁 ASAR 与 v0.1.0 的产物指纹一致。
- Windows 的隔离测试在模型目录声明 Ultrafast 后，捕获到客户端发送 `ultrafast`。该测试的上游是本地模拟接口。

## 开发

在仓库目录使用 Rust 1.89 或更新版本构建并运行测试。Windows 还需要 MSVC 构建工具。

```sh
cargo test --locked
cargo build --release --locked
```

可执行文件位于 `target/release`。[发布工作流](.github/workflows/release.yml) 在两种平台上测试并打包同一版本。

公共补丁规则和归档处理见 [fast_patch.rs](src/fast_patch.rs) 与 [asar.rs](src/asar.rs)。平台适配分别位于 [macos.rs](src/macos.rs)、[installer.rs](src/installer.rs) 和 [windows.rs](src/windows.rs)。反馈兼容性问题时，请附上系统、应用版本和 `status` 输出。

## 许可证

Freedom Codex 的源码和补丁工具采用 [MIT 许可证](LICENSE)。官方 Codex 应用及其组件适用各自的许可条款。
