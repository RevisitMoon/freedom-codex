# freedom-codex

给 Codex 桌面版发布按构建适配的补丁。当前修复自定义 API 供应商下缺失的原生 Fast 档位，适用于 Apple Silicon macOS 上的 ChatGPT App `26.1120.50957`（build `30866`）。

## 使用方法

需要 Python 3.9 或更新版本，以及本机的官方原版 App。在仓库目录执行以下命令。默认 App 路径为 `/Applications/ChatGPT.app`。

```bash
python3 -m freedom_codex status
```

可以从原版先生成一个单独的补丁副本。输出目录需已存在，目标 App 名称需尚未被占用。

```bash
python3 -m freedom_codex prepare --output /tmp/ChatGPT-Freedom.app
```

安装到原路径前退出所选 App。

```bash
python3 -m freedom_codex install
```

恢复时同样先退出 App。

```bash
python3 -m freedom_codex restore
```

可以在子命令前加 `--app "/其他路径/ChatGPT.app"` 指定原版。安装会将官方原版保存在同卷的隐藏目录中，路径由命令输出。若 `status` 识别出此前的速度补丁，需用当时保留的官方原版生成副本，或先恢复官方原版再执行安装。

## 原因

这个构建的内置模型目录已经为 `gpt-6.2-astra` 和 `gpt-6.2-sol` 提供 `priority`。桌面端的速度菜单和保存档位的读取流程按登录方式筛选，导致部分自定义 API 配置走不到现有 Fast 逻辑。

## 修改位置

| 源码 | 在本机重写的内容 |
| --- | --- |
| [speed.py](freedom_codex/speed.py) | 更新 ASAR 的 `webview/assets/async/` 与 `.vite/build/app-server-host.js`，让 API 供应商也能进入原生速度菜单、档位读取和请求路径。继续使用 App 的模型目录与配置限制。 |
| [asar.py](freedom_codex/asar.py) | 写入修改后的 JavaScript 资源及其完整性记录，保留原有归档数据。 |
| [macos.py](freedom_codex/macos.py) | 同步 `Info.plist` 与 `Codex Framework.framework` 的 ASAR 完整性摘要，为修改后的外层 App 和受影响组件生成 ad-hoc 本地签名。保留内置 Codex CLI、Codex Service 和 Computer Use 的官方签名。 |
| [installer.py](freedom_codex/installer.py) | 校验原版构建、官方签名和 ASAR 指纹，生成补丁副本，原子交换 App 与备份。 |

所有改动由仓库源码在本机生成。仓库仅发布补丁源码，运行 App 时无需额外后台进程。补丁处理 App 包，项目、会话和供应商设置继续由 App 原样使用。

此前本机使用的修复参考了 [L1ulee/codex-speed-patch v0.1.8](https://github.com/L1ulee/codex-speed-patch/releases/tag/v0.1.8)。本仓库自行编写规则、归档重写、签名与安装代码，参考了前次修复的现象和 ASAR 完整性处理方式。

## 验证结果

- 在 Apple Silicon macOS 26.2 上，用隔离配置和本机模拟 Responses 接口验证。无需登录 ChatGPT 即可从原生菜单开启 Fast，配置会保存 `priority`，`gpt-6.2-astra` 和 `gpt-6.2-sol` 的请求都携带 `service_tier: "priority"`，回复完整显示在桌面会话里。
- 在另一份 App 副本上完成安装、状态检查和回退，恢复后的签名与 ASAR 指纹均通过原版校验。
- 模拟接口验证了桌面端的请求和回复链路。实际加速由所用供应商支持情况决定。

## 桌面版更新后

每版补丁绑定已验证的构建和官方 ASAR 指纹。桌面版更新后需重新核对原生 Fast 判断、归档完整性和签名路径，用该版本的官方原版生成副本，验证桌面行为后再发布相应 Git 标签。
