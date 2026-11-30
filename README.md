# freedom-codex

Codex 桌面版使用自定义 API 供应商时的 Fast 修复记录。验证对象为 Apple Silicon 上的 ChatGPT App `26.1120.50957`（build `30866`）。

## 原因

桌面端的模型目录可以声明 Fast，但输入区是否显示速度开关、保存的档位能否读回、请求能否带上该档位，还会经过桌面端的登录方式和供应商检查。这个构建在自定义 API 配置下隐藏了原生 Fast 入口。

## 修改位置

| App 内路径 | 修改内容 |
| --- | --- |
| `Contents/Resources/app.asar` 中的 `webview/assets/` | 修改 34 个前端资源里的速度菜单、档位选择与读取逻辑。 |
| `Contents/Resources/app.asar` 中的 `.vite/build/` | 修改 2 个启动或 app-server 桥接资源，使自定义供应商使用原生档位保存和请求路径。 |
| `Contents/Resources/codex-speed-models.json` | 加载外部模型目录，保留 `gpt-6.2-astra` 和 `gpt-6.2-sol` 原有的 `priority` 档位。 |
| `Contents/Info.plist` 和 `Contents/Frameworks/Codex Framework.framework` | 同步 ASAR 完整性摘要，重新签署修改过的 App。内置 Codex CLI 和 Codex Service helper 保留 OpenAI 签名。 |

速度补丁规则来自 [L1ulee 的 codex-speed-patch v0.1.8](https://github.com/L1ulee/codex-speed-patch/releases/tag/v0.1.8)。本次工作在上述构建上验证了这些规则，另行实现了 App 替换和回退流程。此仓库仅记录修复过程。

## 结果

- 在隔离副本中，通过原生模型菜单开启 Fast。向本地模拟接口发送 `gpt-6.2-astra` 请求时，捕获到 `service_tier: "priority"`，桌面会话收到完整回复。
- 替换后从正式 App 路径启动，继续使用原项目记录和自定义供应商配置。补丁无需常驻进程，原签名 App 已保留用于回退。
- 插件页可以打开。插件安装和浏览器工具未完成端到端验证。
- 供应商决定实际档位。另一次真实中转请求携带 `priority`，完成响应仍报告 `default`。[OpenAI Responses API 档位说明](https://learn.chatgpt.com/api/reference/resources/responses/methods/create)
