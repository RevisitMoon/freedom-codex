# freedom-codex

给 Codex 桌面版发布按构建适配的补丁。当前修复自定义 API 供应商下缺失的原生 Fast 档位，适用于 Apple Silicon macOS 上的两个 ChatGPT App 构建。

| 版本 | 构建号 | 资源布局 |
| --- | --- | --- |
| `26.1123.101703` | `33106` | 主进程在 `app.asar`，渲染器在 `webview.asar` |
| `26.1120.50957` | `30866` | 主进程和渲染器均在 `app.asar` |

## 使用方法

下载适用于 Apple Silicon macOS 的预构建工具与校验文件。运行工具需要本机的官方原版 App 和 macOS 系统工具。

- [freedom-codex v0.2.0 下载](dist/freedom-codex-v0.2.0-macos-arm64.tar.gz)
- [SHA-256 校验文件](dist/freedom-codex-v0.2.0-macos-arm64.tar.gz.sha256)

在下载目录校验并解包。

```bash
shasum -a 256 -c freedom-codex-v0.2.0-macos-arm64.tar.gz.sha256
tar -xzf freedom-codex-v0.2.0-macos-arm64.tar.gz
```

也可以在仓库目录用 Rust 1.89 或更新版本执行 `cargo build --release --locked`。源码构建方式的可执行文件在 `./target/release/freedom-codex`。

下面命令从解包目录执行。默认 App 路径为 `/Applications/ChatGPT.app`。

```bash
./freedom-codex status
```

可以从原版先生成一个单独的补丁副本。输出目录需已存在，目标 App 名称需尚未被占用。

```bash
./freedom-codex prepare --output /tmp/ChatGPT-Freedom.app
```

安装到原路径前退出所选 App。

```bash
./freedom-codex install
```

恢复时同样先退出 App。

```bash
./freedom-codex restore
```

可以在子命令前加 `--app "/其他路径/ChatGPT.app"` 指定原版。安装会将官方原版保存在同卷的隐藏目录中，路径由命令输出。若 `status` 识别出此前的速度补丁，需用当时保留的官方原版生成副本，或先恢复官方原版再执行安装。

## 原因

这两个构建的内置模型目录已经为 `gpt-6.2-astra` 和 `gpt-6.2-sol` 提供 `priority`。桌面端的速度菜单和保存档位的读取流程按登录方式筛选，导致部分自定义 API 配置走不到现有 Fast 逻辑。

`33106` 扩展了打包结构。渲染器资源重新编号并迁到单独的 `webview.asar`，Framework 的 ASAR 校验同时纳入两个归档。更新后的官方 App 使用全新的资源包，需要针对这份原版重新生成补丁。

## 修改位置

| 源码 | 在本机重写的内容 |
| --- | --- |
| [fast_patch.rs](src/fast_patch.rs) | 更新 ASAR 的 `webview/assets/async/` 与 `.vite/build/app-server-host.js`，让 API 供应商也能进入原生速度菜单、档位读取和请求路径。继续使用 App 的模型目录与配置限制。 |
| [asar.rs](src/asar.rs) | 写入修改后的 JavaScript 资源及其完整性记录，保留原有归档数据。 |
| [macos.rs](src/macos.rs) | 同步 `Info.plist` 中各个 ASAR 的头摘要，以及 `Codex Framework.framework` 的联合摘要，为修改后的外层 App 和受影响组件生成 ad-hoc 本地签名。保留内置 Codex CLI、Codex Service 和 Computer Use 的官方签名。 |
| [app.rs](src/app.rs) | 校验原版构建、官方签名和 ASAR 指纹，生成补丁副本。 |
| [installer.rs](src/installer.rs) | 管理备份和安装收据，原子交换 App 与备份。 |

仓库发布补丁程序源码和构建产物。补丁程序在本机从官方原版生成 App，运行补丁后的 App 无需常驻进程。补丁处理 App 包，项目、会话和供应商设置继续由 App 原样使用。

此前本机使用的修复参考了 [L1ulee/codex-speed-patch v0.1.8](https://github.com/L1ulee/codex-speed-patch/releases/tag/v0.1.8)。本仓库自行编写规则、归档重写、签名与安装代码，参考了前次修复的现象和 ASAR 完整性处理方式。

## 验证结果

- `33106` 原版的 Astra 菜单在自定义供应商下没有 Fast，请求也未携带速度档位。补丁副本在无 ChatGPT 登录的隔离配置中通过了 Astra 和 Sol 的原生菜单、档位保存、`service_tier: "priority"` 请求与回复检查。
- `33106` 在另一份副本完成安装和回退，恢复后的原版签名与双归档指纹均通过校验。
- `30866` 重新生成的补丁 ASAR 保持与 `v0.1.0` 相同的 SHA-256。
- 在 Apple Silicon macOS 26.2 上，用 Rust 生成的副本和本机模拟 Responses 接口复测。无需登录 ChatGPT，即可从原生菜单开启 Fast，Astra 请求携带 `service_tier: "priority"`，回复完整显示在桌面会话里。相同补丁逻辑在 `v0.1.0` 也验证了 Sol。
- 在另一份 App 副本上完成安装、状态检查和回退，恢复后的签名与 ASAR 指纹均通过原版校验。交换后验签期间发送 Ctrl-C，程序也能恢复原来的 App。
- 模拟接口验证了桌面端的请求和回复链路。实际加速由所用供应商支持情况决定。

## 桌面版更新后

每版补丁绑定已验证的构建和官方 ASAR 指纹。桌面版更新后，重新核对原生 Fast 判断、归档完整性和签名路径。用官方原版副本验证补丁、安装和回退后，将原因、解决方案、源码、Apple Silicon 构建产物及 SHA-256 校验文件一起提交到发布仓库，再打版本标签。
