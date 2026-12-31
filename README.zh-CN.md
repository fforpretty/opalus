# Virelai

[English](README.md) | [简体中文](README.zh-CN.md)

**v0.8.4 Early Access** — 面向小说与长文作者的**开源**（GPL-3.0）桌面写作与知识工作台。

Virelai **不只是 Markdown 编辑器**。它把**长篇写作、世界观、文稿阶段与 AI 协助**放在同一张 Windows 工作台上——稿件与设定默认留在你的电脑上。

<p align="center">
  <img src="assets/brand/virelai-mark.png" alt="Virelai 标志" width="128" />
</p>

**官网：** [opalus.ink](https://opalus.ink) · **源码：** [fforpretty/virelai](https://github.com/fforpretty/virelai) · **下载：** [GitHub Releases](https://github.com/fforpretty/virelai/releases/latest)

## 产品特点

| 特点 | 含义 |
|------|------|
| **本地优先** | 写作与知识库可离线；本地 SQLite 是数据本体，不靠账号才能开写 |
| **一文一世界** | 章节大纲与设定库同桌；人物 / 地点 / 关系能挂回正文 |
| **阶段可回档** | 整稿快照：分叉试写法、切换回档、对比与按章并入（不是实时云同步） |
| **AI 可替换** | Agent / 演绎用你自己配置的模型；写入可见、可确认、WRITE 可撤销 |
| **备份归你** | 备份 / 恢复合一入口，可选加密；Drive 只是你自己的网盘备份，**不做实时多端同步** |
| **开源桌面** | GPL-3.0；Windows x64 直接分发（非应用商店） |

## 功能一览（v0.8.4）

| 模块 | 你能做什么 |
|------|------------|
| **写作** | 成书 / 连载格式；卷章节大纲；Markdown；阶段时间线；导入导出 |
| **知识库** | 类型与条目、标签、关系图、章节关联、跨项目引用 |
| **随记与简纲** | 工作区记事本 + 四核故事骨架；可挂到 Agent |
| **Agent** | 侧栏多会话；检索已保存内容；确认后写入 |
| **故事演绎** | Beta：知识库选角的角色扮演（单 / 多角色） |
| **数据** | 本机备份 / 恢复（可选加密 `.vlbackup`）；可选上传到你的 Google Drive |

## 产品界面示意

Cream Gallery 风格的界面布局示意。真实窗口细节可能略有差异。

| 写作 | 知识库 |
|:--:|:--:|
| ![写作](site/media/screenshots/01-writing.png) | ![知识库](site/media/screenshots/02-knowledge.png) |
| **Agent** | **故事演绎（角色扮演）** |
| ![Agent](site/media/screenshots/03-agent.png) | ![演绎](site/media/screenshots/04-simulation.png) |

<p align="center">
  <img src="site/media/screenshots/05-backup.png" alt="备份说明" width="720" />
</p>

## 状态（Early Access）

- **Virelai v0.8.4 Early Access**，面向 **Windows x64**
- 安装包：`Virelai_0.8.4_x64-setup.exe`（请从 **[GitHub Releases](https://github.com/fforpretty/virelai/releases)** 下载；官网 [opalus.ink](https://opalus.ink) 亦提供入口）
- **仅直接分发** — 不上架 Microsoft Store 或其他应用商店
- **尚无 Authenticode 代码签名** — 首次运行可能触发 Windows SmartScreen
- **应用内更新**经 GitHub Releases（`latest.json` + ed25519 校验）
- 设置中提供**可选**账号身份（本地写作不强制登录）
- 核心 **写作** 与 **知识库** 可 **离线** 使用
- **Agent** / 演绎需配置模型服务（远程服务还需网络）

已知限制见 [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md)。

## 功能详解

### 写作

- 新建项目可选 **成书**（前置 / 正文 / 后置）或 **网络连载**（仅正文）；创建后不可改
- 侧栏 **大纲 | 阶段**；分卷或独立章节、嵌套、拖拽排序与搬迁
- Markdown 编辑与自动保存；正文字体（预设 + 导入）、字号、行距
- **文稿阶段：** 整稿快照；分叉、切回、对比、按章并入（每项目最多 100 档）
- 编辑器字数；保存后汇入统计页
- 查找替换（**Ctrl+F** / **Ctrl+H**）、撤销/重做、应用内右键菜单
- 导入 **.txt** / **.md** / **.docx** / **.pdf** 或粘贴；导出整本 / 分区 / 单章 **PDF**

### 知识库

- 内置与自定义类型、条目、标签与关系
- 内置类型预置字段；条目详情可折叠
- 项目 **关系图**；写作区可建章节 ↔ 知识关联
- 破坏性删除须应用内确认

### 随记、简纲与统计

- 工作区记事本 + 四核故事骨架；可挂到 Agent；纳入数据库备份
- 本机进度看板（总览、活动、按项目、最近编辑）— 无云分析

### Agent（侧栏）

- 多会话保存在本地 SQLite；检索 / 提问基于**已保存**内容
- 可打开项目 / 章节 / 条目并跳到对应工作区
- 可附加文件或长文本；提出导入与其它写入建议
- **WRITE** 可审阅撤销；**DANGER** 须强确认

### 故事演绎（Beta）

- 知识库选角的角色扮演；导演备注；归档/取消归档
- 重新生成 / 续写 / 编辑并重发；可切换回复版本
- 会话记忆（手写或自动/混合）；可选「我的身份」；停止可中断请求

### 数据

- 设置 → **备份 / 恢复**（导出可选加密）
- 恢复支持普通 SQLite 或加密 `.vlbackup`
- 登录后可将加密包可选上传到自己的 **Google Drive** — **不是**同步
- API Key 在 **Windows 凭据管理器**（不以明文写入 SQLite）

## 安装（Windows x64）

1. 打开 **[GitHub Releases 最新版](https://github.com/fforpretty/virelai/releases/latest)**（或 **v0.8.4** Release）。
2. 下载 **`Virelai_0.8.4_x64-setup.exe`**。
3. 运行安装程序。若出现 **SmartScreen**，仅在确认来自官方 Release 时选择 **更多信息** → **仍要运行**。
4. 首次启动会在 `%APPDATA%\com.virelai.app\` 下创建本地数据库。

### 系统要求

- Windows **x64**
- **WebView2** 运行时；若本机没有，首次安装可能需要 **联网** 下载
- 可选：远程 AI、应用内更新与 Drive 备份所需的网络

### 卸载

- 默认卸载会 **保留** 应用数据（含数据库）。
- 若选择 **删除应用数据**，通常会清除 `com.virelai.app` 的 Roaming / LocalAppData — 请视为破坏性操作。
- **凭据管理器中的 API Key 不一定随卸载删除**。卸载前尽量在设置中清除密钥。

## 隐私与安全

- **数据库：** `%APPDATA%\com.virelai.app\virelai.sqlite`
- **日志（常见位置）：** `%LOCALAPPDATA%\com.virelai.app\logs\`
- 写作与知识内容保存在本地 SQLite
- **Agent** 只会把进入提示词的材料发送到 **你配置的服务地址**
- 未保存的编辑器草稿默认不会进入模型上下文
- **API Key** 存放在 **Windows 凭据管理器**（服务名 `com.virelai.app.ai-provider`）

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

## v0.8.4 更新摘要

文稿**阶段**（分叉 / 切换 / 对比 / 按章并入）、**成书 | 网络连载**写作格式，以及合并后的**备份 / 恢复**入口（可选加密）。完整说明：[`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md)。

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

- `src-tauri/target/release/virelai.exe`
- `src-tauri/target/release/bundle/nsis/Virelai_0.8.4_x64-setup.exe`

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
