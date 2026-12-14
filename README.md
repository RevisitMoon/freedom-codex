# Freedom Codex

简体中文 · [English](README.en.md)

Freedom Codex 为本机的 Codex 官方桌面版生成补丁。使用自定义 API 供应商时，可以在原生界面选择速度档位。受支持的 macOS 构建还可以在未登录 ChatGPT 的情况下，用侧边栏分区整理本地项目。v0.4.10 将全部 17 项已恢复功能适配到 macOS 构建 `40556`。Windows x64 和 Apple Silicon macOS 的工具与 SHA-256 校验文件可从 [GitHub Releases](https://github.com/RevisitMoon/freedom-codex/releases) 下载。

## 支持的版本

| 发布日期（UTC+8） | 平台 | 「关于」页版本 | 官方构建 | 支持的操作 |
| --- | --- | --- | --- | --- |
| 2026-12-14 | macOS（Apple Silicon） | `26.1209.41427` | `40556` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-13 | macOS（Apple Silicon） | `26.1209.32027` | `39845` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-13 | macOS（Apple Silicon） | `26.1209.22210` | `38863` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-11 | macOS（Apple Silicon） | `26.1209.21633` | `38623` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-09 | macOS（Apple Silicon） | `26.1204.51411` | `36969` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-05 | macOS（Apple Silicon） | `26.1201.41126` | `33981` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-03 | macOS（Apple Silicon） | `26.1123.101703` | `33106` | 检查、生成副本、暂存、安装、回退 |
| 2026-12-03 | Windows x64 | `26.1123.101703` | MSIX `26.1123.13983.0` | 检查、生成独立副本 |
| 2026-11-25 | macOS（Apple Silicon） | `26.1120.50957` | `30866` | 检查、生成副本、暂存、安装、回退 |

补丁按版本和官方文件指纹匹配。Codex 安装官方更新时会替换整个 App。更新后先运行 `status`，再使用支持新构建的补丁版本。

## 已恢复的功能

macOS 构建 `40556` 共恢复 **17 项**。每种原生操作计一项，同一操作的菜单和快捷键合并统计。表中保留早期构建的验证记录，最新构建的结果见下方实现与验证。

| 功能 | 原生入口 | 适用构建 | 原版限制与修复 | 验证与前置条件 |
| --- | --- | --- | --- | --- |
| Fast | 设置 → 常规 → 速度 | 上表全部构建 | 原版按账号类型限制菜单和请求。补丁让自定义供应商使用原有档位校验。[速度补丁](src/fast_patch.rs) | `38623` 和 Windows 隔离测试的模拟接口收到 `service_tier: "priority"`。速度由上游决定。 |
| Ultrafast | 设置 → 常规 → 速度 | 上表全部构建，取决于模型目录 | 沿用同一速度补丁，保留原版的模型目录检查。 | Windows 隔离测试的模拟接口收到 `service_tier: "ultrafast"`。供应商目录须为当前模型声明该档位。 |
| 本地项目分区 | 侧栏项目菜单 → 分区 | macOS `33981`、`36969`、`38623`、`38863`、`39845`、`40556` | 原版以登录账号读取分区状态和显示菜单。补丁为本地项目接入独立设置。[分区补丁](src/sidebar_patch.rs) | 隔离测试确认分区跨重启保存，项目保留各自的工作目录。 |
| Spotlight 搜索 | 设置 → 键盘快捷键，默认 `⌥K` | macOS `38623`、`38863`、`39845`、`40556` | 搜索快捷键受桌面发布开关控制。补丁在本机 Codex 可用时复用原有入口。[快捷键补丁](src/desktop_shortcuts.rs) | 隔离测试确认快捷键入口可见。 |
| 选区截图 | 设置 → 键盘快捷键，当前聊天 `⌃⇧4`、新聊天 `⌃⌥⇧4` | macOS `38623`、`38863`、`39845`、`40556` | 选区截图有独立发布开关。快捷键补丁沿用原生截图和草稿路径。 | 隔离测试确认两个入口可见。实际截取需系统屏幕录制权限。 |
| Appshots | 设置 → Appshots，默认同时按两侧 Command 键 | macOS `38623`、`38863`、`39845`、`40556` | Appshots 有独立发布开关。补丁保留工作区策略和系统权限。[Appshots 补丁](src/desktop_actions.rs) | 隔离测试确认原生设置页和目的地选项可见，并验证了工作区拒绝策略。实际前台窗口截取待验证。 |
| 新建空白窗口 | 系统菜单 → 文件 → 新建窗口 | macOS `38623`、`38863`、`39845`、`40556` | 文件菜单依赖桌面多窗口开关。补丁为本机发布额外菜单可用状态。[窗口补丁](src/desktop_windows.rs) | 隔离桌面实测打开空白首页。 |
| 在新窗口打开已有聊天 | 聊天标题菜单、侧栏 `⌘` 点击、命令面板 | macOS `38623`、`38863`、`39845`、`40556` | 原版用聊天窗口开关控制标题菜单、侧栏和命令。补丁只为本机私有聊天补充入口。 | 隔离桌面实测侧栏和命令面板打开同一个本地聊天。 |
| 活动视图 | 侧栏铃铛 | macOS `38623`、`38863`、`39845`、`40556` | 活动入口受发布开关控制。补丁基于本机聊天启用原生视图。[活动补丁](src/desktop_activity.rs) | 隔离桌面实测列表显示正在运行的本地聊天。 |
| Mini 按需显示 | 设置 → Mini & Pets → 可见性 → 按需显示 | macOS `38623`、`38863`、`39845`、`40556` | 可见性选项及浮窗模式受按需发布开关控制。补丁同步恢复设置与浮窗状态。[Mini 补丁](src/desktop_mini.rs) | 隔离测试确认选项跨重启保存、可以唤醒 Mini，且切换时能收起已显示的浮窗。点击浮窗外收起待实机验证。 |
| 彩纸礼炮（Confetti cannon） | 设置 → 常规 → Toys | macOS `38623`、`38863`、`39845`、`40556` | 原版 Toys 发布开关隐藏入口。补丁启用本机入口并保留默认设置。[Toys 补丁](src/desktop_toys.rs) | v0.4.7。默认关闭，手动开启后跨重启保留。隔离测试确认原生命令在开启后实际绘制彩纸。 |
| 音频可视化 | 设置 → 常规 → Toys | macOS `38623`、`38863`、`39845`、`40556` | 与彩纸礼炮共用 Toys 发布开关。补丁沿用原生音频服务的授权检查。 | v0.4.7。隔离测试确认默认关闭，手动开启后跨重启保留。采集系统音频需 macOS 授权，随音频变化的效果待实机验证。 |
| 聚焦已完成的回复 | 设置 → 无障碍 → Focus completed responses | macOS `38623`、`38863`、`39845`、`40556` | 原版无障碍发布开关控制入口。补丁为本机开放指定选项。[无障碍补丁](src/desktop_accessibility.rs) | v0.4.7。隔离测试中，已打开聊天的模拟最终回复完成时，焦点从输入框移到回复开头。供应商须返回 `phase: "final_answer"`。 |
| 高对比度 | 设置 → 无障碍 → High contrast mode | macOS `38623`、`38863`、`39845`、`40556` | 复用无障碍补丁的本机判定，保留原版的系统、开启和关闭选项。 | v0.4.7。隔离测试从跟随系统切换为开启并保存，确认六项界面颜色值随之改变。 |
| 阅读聚焦 | 设置 → 无障碍 → Reading focus | macOS `38623`、`38863`、`39845`、`40556` | 复用无障碍补丁的本机判定，保留原有阅读范围和控件。 | v0.4.7。隔离测试在模拟回复中验证了逐句聚焦和段落导航控件。 |
| 通俗语言回复 | 设置 → 无障碍 → Plain-language replies | macOS `38623`、`38863`、`39845`、`40556` | 复用无障碍补丁的本机判定，沿用原版的新回复指令。 | v0.4.7。启用后，模拟 Responses 接口收到了原版的通俗语言指令。 |
| 解释选中文字 | 设置 → 无障碍 → Explain selected text | macOS `38623`、`38863`、`39845`、`40556` | 复用无障碍补丁的本机判定，沿用原版选中文本与解释请求。 | v0.4.7。隔离测试通过拖选回复文字显示解释操作，点击后才发送请求，并在原生面板显示模拟接口返回的解释。 |

### 其他已核查项（21 项）

| 功能 | 审计状态 | 依据或依赖 |
| --- | --- | --- |
| GPT‑6.3 Astra 和 Persistent | `38863`、`39845` 原版具备模型和推理界面 | 模型及推理档由实际 Codex 目录提供，Persistent 同时依赖原生资格检查和供应商运行时。`39845` 的睡眠倒计时反映原生运行状态。 |
| 项目来源筛选 | `39845` 原版检查 ChatGPT 能力 | 原版在 ChatGPT 项目可用时显示 ChatGPT 和本地项目两个来源选项。 |
| Plan 模式 | 原版已有 | 聊天输入框的 Plan 操作能切换至原生 Plan 模式。 |
| 本地自动化 | 原版提供配置 | 使用原版的本地自动化策略和 `in_app_local_automation` 配置。 |
| 自动整理聊天（Automatically organize chats） | 依赖原版侧栏预测服务 | 查询账号身份、自定义分区和发布状态，按匹配结果将新聊天移入分区。 |
| 将聊天分配到本地项目 | 原版数据迁移开关 | 该开关控制项目后端的聊天归属数据，侧栏自定义分区使用独立的状态。 |
| 工作区工具 | 依赖原版工具和运行时 | 工作区依赖工具用于本地聊天，受设置和运行时安装状态控制。 |
| 浏览器设置 | 原版实测可见 | 内置浏览器的历史记录、扩展、下载和网站权限设置在原版隔离测试中可见。 |
| Plan 技能 | 随包提供，实测待完成 | 由原版发布开关控制，可从输入框调用已安装的 Plan 技能。 |
| 对话主题（Conversation topics） | 依赖原版生成服务 | 生成主题需要当前账号标识和 App Server 文本生成。 |
| Deep Research | 随包提供，依赖工具 | 完整流程需要网页研究、任务委派与文档工具。 |
| 内置浏览器与 Chrome | 原版与补丁版实测内置浏览器可导航 | 两版的内置浏览器均在隔离环境打开了本机测试页面。智能体操作依赖原版浏览器授权和本机组件握手。 |
| 智能体读取浏览历史 | 依赖原版授权 | 原版的历史访问审批逻辑通过合成数据用例。实际读取的授权链路仍待端到端验证。 |
| 计算机操作、录制回放与计算机历史 | 随包提供，依赖原版授权 | 插件受各自的可用性判定、本机组件和系统权限约束。 |
| 语音及听写 | 依赖原版服务 | 使用原版语音或转写服务，并依赖系统麦克风权限。 |
| 显示预测（Show predictions） | 依赖原版账号和远端配置 | 在输入框建议下一条消息，原版需要已认证账号和已启用的远端预测配置。 |
| 上下文建议（Ambient suggestions） | 依赖独立的原版开关与服务 | 原版单独判断其发布状态与设置，使用独立于输入框预测的建议逻辑。 |
| 新建云端页面 | 依赖原版账号 | 原生页面创建流程校验当前已认证的账号身份。 |
| Visualize 实时模式 | 依赖插件版本和发布开关 | 普通 Visualize 随包提供，实时模式由原版发布状态选择插件变体。 |
| Canvas、Notebook 与 Dream Memory | 原版内部构建控制 | 捆绑插件和启动器对这些能力使用内部构建判定。 |
| Codex Cloud、手机远控与连接器 | 依赖原版服务 | 各自依赖账号、工作区和服务端授权。 |

## macOS

下载 `freedom-codex-v0.4.10-macos-arm64.tar.gz` 和对应的 `.sha256` 文件，放在同一目录中。

```bash
shasum -a 256 -c freedom-codex-v0.4.10-macos-arm64.tar.gz.sha256 &&
  tar -xzf freedom-codex-v0.4.10-macos-arm64.tar.gz
./freedom-codex status
/bin/zsh ./install-macos.zsh ./freedom-codex
```

安装脚本先暂存并校验补丁，再由独立的 launchd 任务退出 `/Applications/ChatGPT.app`、安装并重启。已安装 v0.4.0 的构建 `33981`，或已安装 v0.4.3 至 v0.4.6 补丁的构建 `38623`，可以用同一命令从已保存的官方原版升级。终端会打印日志目录，其中 `result` 记录任务的退出码和最后阶段，`0 complete` 表示成功。如果使用支持 `--check` 和 `--no-alert` 的 AnyProxy Codex 启动器（构建号 3 或更高），可在同一次安装中走该启动器重开桌面端。

代理配置由启动器管理。不传 `--launcher` 时安装完成后正常打开 App。指定启动器时，退出前核对目标并运行 `--check`。已打补丁且带代理参数的现有实例会保留，启动来源和流量仍需单独确认。`0 complete` 仅表示对应安装任务完成，不能证明网络已连通。

```bash
/bin/zsh ./install-macos.zsh ./freedom-codex --wait-for-exit --launcher "/代理启动器/ChatGPT Codex 代理启动.app"
```

如需自行决定何时退出 Codex，可给安装脚本加 `--wait-for-exit`。日志目录中的 `ready` 写出 `waiting` 后，退出 Codex 即可开始安装。如果 Codex 已经退出，后台任务直接继续。该选项可与 `--launcher` 一起使用。

手动安装时，先运行 `./freedom-codex stage`，再退出 Codex 并运行 `./freedom-codex install`。同一卷保留官方原版。回退时先退出 Codex，再运行 `./freedom-codex restore`。如需生成独立副本，可运行 `./freedom-codex prepare --output /tmp/ChatGPT-Freedom.app`，输出路径必须尚不存在。命令行工具可在子命令前加 `--app "/其他路径/ChatGPT.app"` 选择官方原版。

## Windows

需要从微软商店或官方 MSIX 安装的 Codex。下载 `freedom-codex-v0.4.10-windows-x64.zip` 和对应的 `.sha256` 文件，在下载目录运行以下 PowerShell 命令。

```powershell
$archive = 'freedom-codex-v0.4.10-windows-x64.zip'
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

## 网关中的 GPT‑6.3 Astra

桌面端通过 `model_catalog_url` 读取 Codex 专用的模型目录。网关的 `/v1/models` 即使返回了 `gpt-6.3-astra`，Codex 目录仍可能缺少该模型的元数据。应在 Codex 目录补入官方条目，并确认请求方的 API Key 可路由到该模型。条目使用 `visibility: "list"`，且桌面端内置 Codex 须满足条目版本要求。构建 `38863` 和 `39845` 分别内置 Codex `0.177.1` 和 `0.177.3`，均满足 Astra 的最低版本 `0.177.0`。速度和推理档以该供应商实际返回的目录为准。 [OpenAI 模型目录更新](https://github.com/openai/codex/pull/67276) · [网关模型目录协议](https://learn.chatgpt.com/docs/enterprise/roll-out-a-gateway)

## 本地项目分区

适用于 macOS 构建 `33981`、`36969`、`38623`、`38863`、`39845` 和 `40556`。打开侧边栏本地项目旁的菜单，从 **分区（Section）** 或 **移至分区（Move to section）** 中选择 **新建分区（New section…）**，例如创建一个 `OPS` 分区。其他项目可以通过同一菜单加入 `OPS`。每个项目继续使用自己的目录，聊天继续归在对应项目下。

Codex 原版从登录账号读取自定义分区，并用同一个账号判断是否显示分区菜单。[sidebar_patch.rs](src/sidebar_patch.rs) 修改 `webview.asar` 中的分区菜单、项目放置和分区状态。使用自定义供应商时，分区保存在桌面端独立的本地设置中，只接收本机目录项目。

## macOS 本地快捷键与窗口

在构建 `38623`、`38863`、`39845` 和 `40556` 的 **设置 → 键盘快捷键** 中可找到 Spotlight 搜索、将选区截图附到当前聊天、将选区截图附到新聊天。默认快捷键依次为 `⌥K`、`⌃⇧4` 和 `⌃⌥⇧4`。截图进入草稿，由你发送。系统按原有流程处理屏幕录制权限，应用会检查当前聊天能否接收图片。

[desktop_shortcuts.rs](src/desktop_shortcuts.rs) 为已能在本机使用 Codex 的 API Key 用户和无需登录的本地配置启用这些入口，沿用原生快捷键和执行路径。Codex Cloud、手机远控和连接器依赖各自的服务端授权。 [官方功能可用性](https://learn.chatgpt.com/docs/pricing#feature-availability)

**设置 → Appshots** 提供前台窗口截取的快捷键和目的地设置，默认同时按下两侧的 Command 键。系统会按正常流程申请屏幕录制和辅助功能权限，托管工作区的 Appshots 策略仍然生效。 [Appshots 文档](https://learn.chatgpt.com/docs/appshots)

构建 `38623`、`38863`、`39845` 和 `40556` 中以下入口原本各自受发布开关控制。补丁为已获准在本机使用 Codex 的 API Key 用户和免登录配置恢复入口，复用原生操作。

- **多窗口**。通过 macOS **文件 → 新建窗口**打开空白首页。打开现有本地聊天可用标题菜单、侧栏 `⌘` 点击或命令面板的 **在新窗口打开**。 [窗口补丁](src/desktop_windows.rs)
- **活动**。通过侧栏铃铛进入活动视图，查看未读、运行中或等待回应的本机聊天。 [活动补丁](src/desktop_activity.rs)
- **Mini 按需显示**。在 **设置 → Mini & Pets → 可见性** 选择 **按需显示**，用 **唤醒 Mini** 或已设置的快捷键唤出，点击浮窗外收起。 [Mini 补丁](src/desktop_mini.rs)

## 实现与验证

工具对照官方文件指纹定位支持的构建，更新速度菜单和档位读取相关的 JavaScript，并重新计算 ASAR 完整性摘要。macOS 同步 App 元数据并进行本地 ad-hoc 签名，Windows 同步独立副本的 `ChatGPT.exe` 中的归档摘要。

- v0.4.10 适配 `40556`，内置 Codex `0.177.4`。35 个目标脚本中有 10 个发生变化。更新分区可见性、原生菜单资源及快捷键和 Mini 的权限引用，沿用速度规则。隔离验证覆盖分区重启保留、两类窗口、活动视图、Mini、Toys 开关、五项无障碍入口、Appshots 和快捷键设置、内置浏览器导航及 Astra Fast（`priority`）。内置客户端向本地模拟接口发送了 Sol `ultrafast`。未测量上游速度。Chrome 桥接服务不可用。回退和重装通过。正式应用通过指定启动器重开，补丁收据与隔离副本指纹一致，浏览器助手保留原厂签名，观察到代理双向流量。
- 修正自动退出分支中错误处理语句被误当成 JavaScript 的问题。独立浏览器宿主可能在 App 退出后保留内置 Codex 子进程及其 Node 子进程。安装器校验进程归属，并逐文件比较两份浏览器和内置 Codex 资源。其他应用进程仍会阻止交换。重新启动后复核主进程 PID 和补丁收据。
- 对 21 项相关能力做静态复查。两版脚本中本次匹配到的 280 个数字发布开关 ID 相同，服务端可用性仍需单独确认。
- v0.4.9 为 macOS 构建 `39845` 复用速度规则，适配新版侧栏、快捷键、窗口、活动视图和 Mini 的资源及引用。验证覆盖新包的完整归档、生成的 JavaScript 和浏览器助手官方签名。
- v0.4.8 为 macOS 构建 `38863` 更新 35 个 JavaScript 资源，迁移现有恢复项，并补齐另一条按供应商读取速度档位的路径。补丁同步两个 ASAR 的完整性摘要。原版与补丁版的 `Codex (Aperitif)` 助手均通过官方签名校验，可执行文件的 SHA-256 一致。隔离安装和回退恢复了原版签名与 ASAR 指纹。
- `38863` 的隔离桌面测试验证了本地分区与项目路径跨重启保留、三个快捷键入口、Appshots 设置、独立窗口、活动视图、Mini 唤醒与设置持久化、两项 Toys、五项无障碍设置及内置浏览器导航。Astra 出现在使用网关目录的原生模型选择器中，预设 Fast 档位的模拟请求携带了 `service_tier: "priority"`。系统截图和音频采集需要相应的 macOS 权限，Chrome 扩展和智能体桥接需要原版授权。
- v0.4.7 对 macOS 构建 `38623` 恢复 Toys 和无障碍入口，并保留本机权限和原生设置行为。隔离测试覆盖原版对照、Toys 选项重启保留、彩纸绘制和五项无障碍设置操作。同一构建通过了本地分区、原生窗口、活动视图、Mini 重启和唤醒、浏览器本机页面及 Fast 档位的回归测试。[趣味功能补丁](src/desktop_toys.rs) · [无障碍补丁](src/desktop_accessibility.rs)
- v0.4.6 的 macOS 构建 `38623` 补丁共更新 34 个 JavaScript 资源。隔离桌面实测验证了文件菜单打开空白首页、侧栏和命令面板在独立窗口打开同一聊天、活动视图显示正在运行的聊天，以及 Mini 按需显示设置跨重启保留。模拟接口仍收到 Fast 请求的 `service_tier: "priority"`。同构建升级及恢复官方签名通过隔离验证。
- macOS 构建 `38623` 的分区沿用先前的存储键。隔离测试从原生菜单切入 Fast，模拟接口收到了 `service_tier: "priority"`。另验证了分区跨重启保留、各项目的工作目录独立，以及三个快捷键设置项可见。Appshots 设置可见，策略测试确认管理员禁用时仍会关闭入口。实际截取需在系统授权后验证。构建保留并验证 `Codex (Aperitif)` 助手的官方签名。
- macOS 构建 `36969` 的速度和分区补丁共更新 27 个 JavaScript 资源，分区沿用 `33981` 的本地存储键。隔离测试验证了配置 Fast 后请求携带 `service_tier: "priority"`、分区在重启后保留、分区内的项目使用各自的目录，以及回退后恢复官方指纹和签名。打包时保留并校验 `Codex (Aperitif)` 助手的官方签名。浏览器连接需要在正式安装后验证。
- macOS 构建 `33981` 重新打包了 `webview.asar` 中的速度菜单和请求模块。补丁使用该构建专用的资源列表，并调整设置项可见性与队列恢复时的档位读取。模型目录继续决定菜单中的速度选项。
- 构建 `33981` 的 Fast 和分区补丁共更新 23 个 JavaScript 资源。隔离桌面实例中新建 `OPS` 分区并加入两个本地项目后，重启仍能读回分区和两个项目，各自保留原工作目录。GPT‑6.2 Astra 向本地模拟 Responses 接口发送了 `priority`，并显示了回复。v0.4.0 首次适配该构建时，正式 App 通过代理启动器重开后已观察到 Electron 子进程的代理双向流量。
- macOS 构建 `33106` 和 Windows x64 在隔离配置下通过原生 Fast 菜单和档位保存验证。Sol 和 Astra 均向本地模拟 Responses 接口发送了 `priority`，桌面正常显示回复。
- macOS 构建 `33106` 验证了安装和回退，恢复后的官方签名及 ASAR 指纹通过校验。构建 `30866` 生成的补丁 ASAR 与 v0.1.0 的产物指纹一致。
- Windows 的隔离测试在模型目录声明 Ultrafast 后，捕获到客户端发送 `ultrafast`。该测试的上游是本地模拟接口。

## 发布检查表

1. 核对[官方更新源](https://persistent.oaistatic.com/codex-app-prod/appcast.xml)，先更新到兼容的最新版，记录官方签名、版本和双 ASAR 指纹。macOS 下未知版本或未识别指纹的 `status` 返回非零。
2. 复查 17 项恢复功能、21 项其他能力和新增限制。完成所有修改再构建，运行 Rust 检查、`zsh scripts/test-install-macos.zsh` 和脚本语法检查，集中验证隔离副本及回退。
3. 替换前复核版本与指纹。检查后台结果、收据、原版备份和稳定运行的主进程。发布机单独验证所选启动器和实际双向流量，关键检查失败即停止。
4. 正式验收通过后提交、打标签并推送。核对远端提交和标签指向，回下载双平台产物并核验 SHA-256。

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
