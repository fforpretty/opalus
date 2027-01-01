# Virelai 推广文案草稿（随 v0.8.6 能力整理）

证据来源：README / RELEASE_NOTES / 官网 / 产品能力（写作 · 阶段 · 知识库 · Agent · 演绎 · 备份）。  
定位：Windows 开源桌面写作工作台，Early Access，本地优先，非实时云同步。

下载：https://github.com/fforpretty/virelai/releases/latest  
官网：https://opalus.ink  
源码：https://github.com/fforpretty/virelai

---

## 一句话（通用）

Virelai：给小说与长文作者的开源 Windows 写作台——正文、世界观、阶段回档与可选 AI 在同一处，稿件默认留在你电脑上。

---

## 小红书（xhs）

**标题选项**
1. 写长篇别再「编辑器 + 设定表」来回切了
2. 开源写作软件 Virelai：知识库和正文在一张桌面上
3. Windows 小说作者可以试试这个 Early Access

**正文**

写长篇最烦的不是打字，是设定散、人物乱、章节和世界观对不上。

Virelai（开源，GPL-3.0）把这些放在同一张 Windows 工作台上：

- 写作：成书 / 连载；卷章节；Markdown；**阶段**（整稿快照、分叉、回档）  
- 知识库：人物、地点、设定、关系，还能挂到章节  
- Agent：侧栏助手，基于你已保存的内容提问与协助  
- 故事演绎（Beta）：用知识库选角做角色扮演  
- 备份：本机备份 / 恢复（可选加密）；可选传到你自己的 Google Drive（不是实时同步）

核心写作和知识库可以离线。AI 功能需要你自己配置模型服务。

现在是 v0.8.6 Early Access，安装包在 GitHub Releases。未做商店上架与代码签名，首次可能遇到 SmartScreen——请只从官方 Release 下载。

官网 opalus.ink · 源码 fforpretty/virelai

#小说写作 #写作软件 #开源软件 #世界观设定 #Windows

---

## 知乎（zhihu）

**标题**  
有没有适合长篇小说的「写作 + 知识库」桌面工具？聊聊开源项目 Virelai

**正文要点**

1. 问题：Markdown 编辑器只管正文；设定另开表格/笔记，检索与一致性成本高。  
2. Virelai 尝试把 Writing / Knowledge / Agent / Simulation 放在同一桌面应用（Tauri + 本地 SQLite）。  
3. 数据默认本地；可选账号；不承诺多设备实时同步；加密备份可选手动上云。  
4. Early Access 边界要诚实：无 Authenticode、Agent/演绎依赖自备模型、演绎仍是 Beta。  
5. 适合：愿意接受早期版本、需要本地可控的小说/长文作者。  
6. 结尾给下载与源码链接，欢迎提 Issue。

---

## 微信公众号 / 长文导语

**标题**  
Virelai v0.8.0：把长篇写作与世界观放回本机工作台

**导语**  
如果你写的是长篇或系列，而不是短帖，你真正需要的往往不是「又一个 Markdown 皮肤」，而是章节结构、设定可检索、改动能追溯，并且数据归你管。Virelai 是一个面向 Windows 的开源写作工作台：写作、知识库、AI 助手与故事演绎放在一起；核心链路可离线，云同步不是产品承诺。

**正文结构建议**  
痛点 → 模块一览（表）→ 「不提供实时云同步」说明 → Early Access 限制 → 下载方式 → 开源与反馈入口。

---

## Twitter / X（英文，可拆成线程）

1/ Virelai is an open-source Windows writing workbench for novelists: chapters, worldbuilding knowledge, an Agent sidebar, and story simulation — local-first.

2/ Not “just another Markdown editor.” Knowledge entries, tags, and relationships live next to your manuscript. Core writing works offline.

3/ Backup: local + encrypted `.vlbackup`. Optional upload to *your* Google Drive. No realtime cloud sync.

4/ v0.8.0 Early Access is free to try (GPL-3.0). Unsigned installer — download only from official GitHub Releases.

https://github.com/fforpretty/virelai/releases/latest  
https://opalus.ink

---

## Product Hunt / Show HN 短描述

**Tagline**  
Local-first writing + knowledge workbench for long-form authors (Windows)

**Description**  
Virelai combines manuscript structure, a project knowledge base, an optional AI agent, and story simulation in one open-source desktop app. Your data stays on your machine by default; encrypted backups are optional. Early Access — bring your own model for AI features.

---

## 朋友圈 / 短帖

写长篇的朋友可以看看开源项目 Virelai：Windows 桌面，写作 + 设定库 + AI 助手在一块，稿件默认本地。v0.8.0 Early Access，下载在 GitHub Releases / opalus.ink。

---

## 用 PromoAgent 复跑（网络可用时）

```bash
git clone https://github.com/DeLunnLi/PromoAgent.git
cd PromoAgent
pip install -e .
promoagent setup   # 填 ModelScope 或 OpenAI-compatible key

promoagent draft https://github.com/fforpretty/virelai --platforms xhs,zhihu,wechat,twitter,producthunt --quality polished --output-dir ../Virelai/docs/marketing/promoagent-out
```

或针对本地仓库：

```bash
promoagent draft D:\cursor_workbench\Virelai --platforms xhs,zhihu,twitter --quality polished
```
