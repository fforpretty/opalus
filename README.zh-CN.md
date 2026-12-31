# Virelai

[English](README.md) | [简体中文](README.zh-CN.md)

**v0.7.8 Early Access** — 面向小说与长文作者的**开源**（GPL-3.0）桌面写作与知识工作台。

Virelai **不只是 Markdown 编辑器**。它把**长篇写作、世界观知识管理**与**AI 故事演绎**放在同一张 Windows 工作台上——数据默认留在你的电脑上。

<p align="center">
  <img src="assets/brand/opalus-mark.png" alt="Virelai 标志" width="128" />
</p>

**官网：** [opalus.ink](https://opalus.ink) · **源码：** [fforpretty/virelai](https://github.com/fforpretty/virelai) · **下载：** [GitHub Releases](https://github.com/fforpretty/virelai/releases/latest)

## 你能得到什么（v0.7.8）

| 模块 | 作用 |
|------|------|
| **Writing · 写作** | 项目、卷、嵌套章节、Markdown 编辑器、自动保存、导入/导出 |
| **Knowledge · 知识库** | 人物、地点、设定等类型、标签、关系、章节关联，可跨项目引用 |
| **Agent · 助手** | 侧栏多会话；基于已保存内容检索与提问；写入需确认 |
| **随记与简纲** | 工作区记事本 + 四核故事骨架；可挂到 Agent；纳入数据库备份 |
| **Simulation · 演绎** | Beta：基于知识库选角的角色扮演（单角色 / 多角色互动） |
| **Backup · 备份** | 本机备份/恢复、加密 `.opbackup`，可选上传到**你自己的** Google Drive |

**关于云：** **Virelai 不提供实时云同步。** 你可以选择将加密备份包保存到自己的 Google Drive，并在需要时恢复。多台设备之间**不会**自动保持同步。

## 产品界面示意

Cream Gallery 风格的界面布局示意。真实窗口细节可能略有差异；有实机截图后可替换 [`docs/marketing/screenshots/`](docs/marketing/screenshots/) 下同名文件。

| 写作 | 知识库 |
|:--:|:--:|
| ![写作](docs/marketing/screenshots/01-writing.svg) | ![知识库](docs/marketing/screenshots/02-knowledge.svg) |
| **Agent** | **故事演绎（角色扮演）** |
| ![Agent](docs/marketing/screenshots/03-agent.svg) | ![演绎](docs/marketing/screenshots/04-simulation.svg) |

<p align="center">
  <img src="docs/marketing/screenshots/05-backup.svg" alt="备份说明" width="720" />
</p>

## 状态（Early Access）

- **Virelai v0.7.8 Early Access**，面向 **Windows x64**
- 安装包（当前已发布资源文件名）：`OPALUS_0.7.8_x64-setup.exe`（请从 **[GitHub Releases](https://github.com/fforpretty/virelai/releases)** 下载；官网 [opalus.ink](https://opalus.ink) 亦提供入口）。更名后的新构建产物为 `Virelai_<ver>_x64-setup.exe`。
- **仅直接分发** — 不上架 Microsoft Store 或其他应用商店
- **尚无 Authenticode 代码签名** — 首次运行可能触发 Windows SmartScreen
- **应用内更新**经 GitHub Releases（`latest.json` + ed25519 校验）
- 设置中提供**可选**账号身份（本地写作不强制登录）
- 核心 **写作** 与 **知识库** 可 **离线** 使用
- **Agent** / 演绎需配置模型服务（远程服务还需网络）

已知限制见 [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md)。

## 功能详解

### 写作（Writing）

- 大纲（前置 / 正文 / 后置）、独立章节或分卷、嵌套 Markdown 编辑与自动保存
- 设置中可换章节正文字体（预设 + 导入）、字号与行距
- 章节编辑器显示字数；保存后的字数汇入统计页
- 查找替换（**Ctrl+F** / **Ctrl+H**）、撤销/重做，以及应用内右键菜单
- 大纲支持拖拽排序与搬迁（跨卷或变为独立根章节）
- 支持从 **.txt**、**.md**、**.docx**、**.pdf** 或粘贴导入（Word/PDF 转为纯文本）
- 可导出整本 / 分区 / 单章为 **PDF**（偏纯文本；在可用时使用系统 CJK 字体）

### 知识库（Knowledge）

- 内置与自定义知识类型、条目、标签与关系
- 内置类型预置结构化字段；条目详情分区可折叠
- 项目 **关系图**；写作工作区可建立章节 ↔ 知识关联
- 破坏性删除在应用内确认后再执行

### 统计（Statistics）

- 本机进度看板：工作区总览、写作活动、按项目分解与最近编辑
- 字数仅来自本地库（无云分析）

### 故事演绎（Beta）

- **角色扮演**会话：知识库选角、导演备注、归档/取消归档
- 对最新回合支持重新生成 / 续写 / 编辑并重发，并可切换回复版本
- 会话记忆（手写或自动/混合抽取）
- 角色扮演可选「我的身份」；停止可中断进行中的模型请求

### Agent（侧栏）

- 多会话聊天保存在本地 SQLite（新建 / 切换 / 删除）
- 按项目名称提问与检索已保存内容
- 可 **打开** 项目 / 章节 / 知识条目并跳转到对应工作区
- 可附加文件或粘贴长文本；Agent 可提出导入与其它写入建议
- **WRITE** 立即应用并可在审阅条撤销；**DANGER** 仍需强确认

### 数据

- 设置页提供手动 **备份 / 恢复** 本地数据库
- 密码保护的 **加密 `.opbackup`** 导出/导入
- 登录后可将加密包可选上传到自己的 **Google Drive** — **不是**实时同步
- API Key 存放在 **Windows 凭据管理器**（不会以明文写入 SQLite）

## 安装（Windows x64）

1. 打开 **[GitHub Releases 最新版](https://github.com/fforpretty/virelai/releases/latest)**（或 **v0.7.8** Release）。
2. 下载 **`OPALUS_0.7.8_x64-setup.exe`**。
3. 运行安装程序。若出现 **SmartScreen**，仅在确认来自官方 Release 时选择 **更多信息** → **仍要运行**。
4. 首次启动会在 `%APPDATA%\com.opalus.app\` 下创建本地数据库。

### 系统要求

- Windows **x64**
- **WebView2** 运行时；若本机没有，首次安装可能需要 **联网** 下载
- 可选：远程 AI、应用内更新与 Drive 备份所需的网络

### 卸载

- 默认卸载会 **保留** 应用数据（含数据库）。
- 若选择 **删除应用数据**，通常会清除 `com.opalus.app` 的 Roaming / LocalAppData — 请视为破坏性操作。
- **凭据管理器中的 API Key 不一定随卸载删除**。卸载前尽量在设置中清除密钥。

## 隐私与安全

- **数据库：** `%APPDATA%\com.opalus.app\opalus.sqlite`
- **日志（常见位置）：** `%LOCALAPPDATA%\com.opalus.app\logs\`
- 写作与知识内容保存在本地 SQLite
- **Agent** 只会把进入提示词的材料发送到 **你配置的服务地址**
- 未保存的编辑器草稿默认不会进入模型上下文
- **API Key** 存放在 **Windows 凭据管理器**（服务名 `com.opalus.app.ai-provider`）

请勿在公开反馈渠道中粘贴 API Key、完整书稿或在线数据库文件。

隐私权政策： [opalus.ink/privacy.html](https://opalus.ink/privacy.html)

## 已知限制（摘要）

- 安装包无 Authenticode 签名；SmartScreen 警告属预期现象
- 本发行版不提供 macOS / Linux 安装包
- 无实时云同步或协作；可选账号身份与加密 Drive 备份
- Agent 检索为关键词匹配，非语义检索
- PDF 导入导出偏有损 / 纯文本
- Agent 的写入与危险操作必须经你确认

完整列表：[`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md)。

## v0.7.8 更新摘要

**正文插图**（插入、图注、PDF 嵌入、右键导出/删除）、**Agent 识图**（聊天粘贴/附加图片，气泡内预览与导出），以及相关编辑器与设置打磨。完整说明：[`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md)。

## 产品宣言

内部原则（刹车片）— Virelai **绝不做什么**：[`docs/PRODUCT_MANIFESTO.md`](docs/PRODUCT_MANIFESTO.md)。

## 用户文档

| 文档 | 用途 |
|------|------|
| [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md) | 发行说明（中英双语，可直接用于 GitHub Releases） |
| [`docs/user/USER_GUIDE.md`](docs/user/USER_GUIDE.md) | 安装、写作、知识库、演绎、Agent、备份/恢复 |
| [`docs/user/TROUBLESHOOTING.md`](docs/user/TROUBLESHOOTING.md) | 安装、WebView2、SmartScreen、数据库、AI、备份/恢复 |
| [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md) | 明确的非目标与未完成项 |

## 从源码构建

任何人都可以从本仓库构建 Virelai。贡献指南见 [CONTRIBUTING.md](CONTRIBUTING.md)。

**技术栈：** React + TypeScript（Vite）· Tauri 2 + Rust + SQLite。

```bash
npm install
npm run tauri dev
```

发行 / NSIS 构建：

```bash
npm install
npm run tauri build
```

常见产物：

- `src-tauri/target/release/opalus.exe`
- `src-tauri/target/release/bundle/nsis/OPALUS_0.7.8_x64-setup.exe`

| 命令 | 用途 |
|------|------|
| `npm run tauri dev` | 开发运行 |
| `npm run typecheck` | TypeScript 检查 |
| `npm run test` | 前端 Vitest |
| `npm run tauri build` | 生产二进制 / NSIS |

Rust 测试：在 `src-tauri/` 下执行 `cargo test --lib`。

## 缺陷与反馈

- **缺陷 / Early Access 反馈：** 请使用 **[GitHub Issues](https://github.com/fforpretty/virelai/issues)** 或本仓库 Issues。请写明 Virelai 版本、Windows 版本与可复现步骤（脱敏）。**不要**附带 API Key 或私密书稿。
- **安全相关：** 请私下联系维护者；切勿公开真实凭据。
- **贡献：** 欢迎按 [CONTRIBUTING.md](CONTRIBUTING.md) 提交 PR。贡献即表示同意以 GPL-3.0-only 授权你的改动。

## 许可证

Virelai **应用源码**以 **GNU General Public License v3.0 only** 授权 — 见 [LICENSE](LICENSE)。

官方渠道（[GitHub Releases](https://github.com/fforpretty/virelai/releases)）的 Early Access 安装包仍**免费提供**。你自行接入的 AI / 云服务费用与 Virelai 无关。按 GPL-3.0 再分发须遵守该许可证。

构建中使用的第三方开源组件清单见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)（可用 `npm run licenses:notices` 重新生成）。[`assets/brand/`](assets/brand/) 下品牌名与标志仍由工作室保留专有使用权，**不得**用于非官方产品的商标式使用——详见该目录 README。名称与标志**目前未注册商标**。
