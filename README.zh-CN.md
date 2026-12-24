# OPALUS

[English](README.md) | [简体中文](README.zh-CN.md)

**v0.6.1 Early Access** — 面向小说与长文作者的**专有闭源**桌面写作与知识工作台。

OPALUS 帮你在同一处管理项目、章节与世界观设定。需要时，可在设置中接入你自己的 OpenAI 兼容模型服务，用可收起的 **Agent** 侧栏协助检索、提问与确认后的写入。

<p align="center">
  <img src="assets/brand/opalus-mark.png" alt="OPALUS 标志" width="128" />
</p>

## 状态（Early Access）

- **OPALUS v0.6.1 Early Access**，面向 **Windows x64**
- Windows 安装包：`OPALUS_0.6.1_x64-setup.exe`（请从 **[OPALUS-Releases](https://github.com/fforpretty/OPALUS-Releases/releases)** 下载）
- **尚无 Authenticode 代码签名** — 首次运行可能触发 Windows SmartScreen 警告
- **应用内更新**经 OPALUS-Releases（ed25519 校验）；可选将加密备份上传到你自己的 Google Drive；**暂无**完整云同步
- 设置中提供**可选**账号身份（本地写作不强制登录）
- 核心 **写作** 与 **知识库** 可 **离线** 使用
- **Agent** 需配置模型服务（远程服务还需网络）

已知限制见 [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md)。

## 功能

### 写作（Writing）

- 项目、卷与嵌套章节；Markdown 编辑器与自动保存
- 章节编辑器显示字数；保存后的字数汇入统计页
- 查找替换（**Ctrl+F** / **Ctrl+H**）、撤销/重做，以及应用内右键菜单（剪切/复制/粘贴、选区加入 Agent、匹配知识条目时转到知识库）
- 目录栏支持拖拽排序（含章节跨卷移动）
- 支持从一或多个 **.txt**、**.md**、**.docx**、**.pdf** 文件或粘贴导入（Word/PDF 转为纯文本）
- 导出整本项目或单章为 **PDF**（偏纯文本；在可用时使用系统 CJK 字体）

### 知识库（Knowledge）

- 内置与自定义知识类型、条目、标签与关系
- 内置类型预置结构化字段；条目详情分区可折叠
- 项目 **关系图** 栏目；写作工作区可建立章节 ↔ 知识关联
- 破坏性删除在应用内确认后再执行

### 统计（Statistics）

- 本机进度看板：工作区总览、写作活动（今日/本周/本月与 7/30/90 日图）、按项目写作/知识库分解与最近编辑
- 章节字数与保存增减仅来自本地库（无云分析）

### 故事演绎（Beta）

- **角色扮演**与**场景演绎**会话：知识库选角、导演备注、归档/取消归档
- 对最新回合支持重新生成 / 续写 / 编辑并重发，并可切换回复版本
- 会话记忆（手写或自动/混合抽取）；场景剧情长度上限（含不限篇幅）
- 角色扮演可选「我的身份」；停止可中断进行中的模型请求

### Agent（侧栏）

- 多会话聊天保存在本地 SQLite（新建 / 切换 / 删除）
- 按项目名称提问与检索已保存内容（无需单独“绑定”步骤）
- 可 **打开** 项目 / 章节 / 知识条目并跳转到对应工作区
- 可附加文件或粘贴长文本；Agent 可提出导入与其它写入建议
- **WRITE** 立即应用并可在审阅条撤销；**DANGER** 仍需强确认

### 数据

- 设置页提供手动 **备份 / 恢复** 本地数据库（恢复前应用内确认）
- 密码保护的 **加密 `.opbackup`** 导出/导入；登录后可将加密包可选上传到自己的 **Google Drive**
- API Key 存放在 **Windows 凭据管理器**（不会以明文写入 SQLite）

## 安装（Windows x64）

1. 打开 **[OPALUS-Releases](https://github.com/fforpretty/OPALUS-Releases/releases)**，选择 **v0.6.1** Release。
2. 下载 **`OPALUS_0.6.1_x64-setup.exe`**。
3. 运行安装程序。若出现 **SmartScreen**（“Windows 已保护你的电脑”），仅在确认来自本仓库官方 Release 时，选择 **更多信息** → **仍要运行**。
4. 首次启动会在 `%APPDATA%\com.opalus.app\` 下创建本地数据库。

### 系统要求

- Windows **x64**
- **WebView2** 运行时。安装包使用 Tauri 的 **download bootstrapper**：若本机没有 WebView2，首次安装可能需要 **联网** 下载。
- 可选：访问远程 AI 服务时的网络

### 卸载

- 默认卸载会 **保留** 应用数据（含数据库）。
- 若选择 **删除应用数据**，通常会清除 `com.opalus.app` 的 Roaming / LocalAppData（数据库与常见日志）— 请视为破坏性操作。
- **凭据管理器中的 API Key 不一定随卸载删除**。卸载前尽量在设置中清除密钥。

## 隐私与安全

- **数据库：** `%APPDATA%\com.opalus.app\opalus.sqlite`
- **日志（常见位置）：** `%LOCALAPPDATA%\com.opalus.app\logs\`
- 写作与知识内容保存在本地 SQLite
- **Agent** 只会把进入提示词的材料（已保存的项目内容、你附加的暂存导入）发送到 **你配置的服务地址**
- 未保存的编辑器草稿默认不会进入模型上下文
- **API Key** 存放在 **Windows 凭据管理器**（服务名 `com.opalus.app.ai-provider`）

请勿在公开反馈渠道中粘贴 API Key、完整书稿或在线数据库文件。

## 已知限制（摘要）

- 安装包无 Authenticode 签名；SmartScreen 警告属预期现象
- 本发行版不提供 macOS / Linux 安装包
- 无云同步或协作；可选账号身份与应用内更新
- Agent 检索为关键词匹配，非语义检索
- PDF 导入导出偏有损 / 纯文本
- Agent 的写入与危险操作必须经你确认

完整列表：[`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md)。

## v0.6.1 更新摘要

**应用内更新**、**关闭时收到托盘**，以及列表的**进行中 | 已归档**切换。完整说明：[`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md)。

## 用户文档

| 文档 | 用途 |
|------|------|
| [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md) | 发行说明（中英双语，可直接用于 GitHub Releases） |
| [`docs/user/USER_GUIDE.md`](docs/user/USER_GUIDE.md) | 安装、写作、知识库、演绎、Agent、备份/恢复 |
| [`docs/user/TROUBLESHOOTING.md`](docs/user/TROUBLESHOOTING.md) | 安装、WebView2、SmartScreen、数据库、AI、备份/恢复 |
| [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md) | 明确的非目标与未完成项 |

## 从源码构建（仅授权维护者）

OPALUS 为**专有闭源**软件。源码构建仅面向有仓库访问权限的授权维护者，不是公开分发途径。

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
- `src-tauri/target/release/bundle/nsis/OPALUS_0.6.1_x64-setup.exe`

| 命令 | 用途 |
|------|------|
| `npm run tauri dev` | 开发运行 |
| `npm run typecheck` | TypeScript 检查 |
| `npm run test` | 前端 Vitest |
| `npm run tauri build` | 生产二进制 / NSIS |

Rust 测试：在 `src-tauri/` 下执行 `cargo test --lib`。

## 缺陷与反馈

- **缺陷 / Early Access 反馈：** 请使用 **[OPALUS-Releases Issues](https://github.com/fforpretty/OPALUS-Releases/issues)**。请写明 OPALUS 版本、Windows 版本与可复现步骤（脱敏）。**不要**附带 API Key 或私密书稿。
- **安全相关：** 请私下联系维护者；切勿公开真实凭据。
- **贡献：** 不接受外部 PR 与社区源码贡献。OPALUS 为闭源项目。

## 许可证

专有软件 — 见 [LICENSE](LICENSE)。保留所有权利。
