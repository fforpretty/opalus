# Virelai — Product Manifesto

**Internal.** This is the product brake pad for maintainers—not marketing copy for the public site. When a feature would make more money or grow faster but violate these lines, do not ship it. Implementation detail lives in ADRs; **this page states what Virelai refuses to become.**

Aligned with `.cursor/rules/project.mdc`, ADR-034 (optional account), ADR-047 (GPL-3.0 open source + reserved brand), and Early Access downloads via GitHub Releases + opalus.ink (not app stores).

---

## English

**Virelai is a local-first writing and knowledge workbench for individual authors.** Your manuscript and lore are the exhibit; tools stay quiet.

### We will not

1. **Require an account or network for core writing and knowledge.** Sign-in is optional. Offline must keep working for projects, chapters, knowledge, scratch notes, and briefs.
2. **Host or sync your writing as a cloud product.** No real-time cloud sync, no automatic multi-device sync, no collaboration rooms. Optional encrypted `.vlbackup` to *your* Google Drive is backup you restore—not sync.
3. **Lock you to one AI vendor.** Providers stay replaceable behind a common interface. Virelai is not an AI novel mill that owns your model relationship.
4. **Mutate your content silently.** Agent WRITE is visible and undoable; DANGER deletes need confirmation before execution. Unsaved drafts are not treated as model context by default.
5. **Sell or exfiltrate your manuscript to run our business.** Local SQLite is the system of record. We do not build features that upload prose to Virelai servers for training or advertising.
6. **Turn the product into a social or multiplayer platform.** Individual writers first; shared live editing and public feeds are out of scope for this product line.
7. **Treat the brand as freely remixable.** Application code is GPL-3.0; product name and marks under `assets/brand/` stay reserved. Do not ship features or packaging that invite trademark-style misuse of the Virelai identity.

### We will

- Keep Windows desktop and user-owned local data as the default path.
- Keep the project **open source under GPL-3.0** and invite contributions that respect that license and the brand reservation.
- Distribute Early Access builds **directly** (official site / GitHub Releases)—not via Microsoft Store or other app stores.
- Prefer principles over growth hacks when the two conflict.

---

## 简体中文

**Virelai 是面向个人作者的本地优先写作与知识工作台。** 文稿与设定是展品，工具只作展签。

### 我们绝不

1. **拿账号或网络卡写作与知识库。** 登录可选。项目、章节、知识、随记与简纲必须能离线使用。
2. **把写作做成云同步产品。** 不做实时云同步、不做自动多端同步、不做多人协作房间。可选加密 `.vlbackup` 存到*你自己的* Google Drive，是备份恢复，不是同步。
3. **绑死单一 AI 厂商。** 提供商可替换。Virelai 不是替你包办模型关系的「AI 写小说机」。
4. **静默改你的内容。** Agent WRITE 可见且可撤销；DANGER 删除须先确认。未保存草稿默认不进模型上下文。
5. **靠出卖或外泄稿件赚钱。** 本地 SQLite 是数据本体。不做把正文上传到 Virelai 服务器用于训练或广告的功能。
6. **把产品做成社交或多人大厅。** 个人作者优先；实时共编与公开展示不在本产品线范围。
7. **把品牌当成可任意挪用的素材。** 应用代码以 GPL-3.0 开源；`assets/brand/` 下的名称与标识仍归工作室保留。不设计鼓励冒充官方或挪用品牌形象的功能与包装。

### 我们会

- 以 Windows 桌面与用户自有本地数据为默认路径。
- 以 **GPL-3.0** 开源，并欢迎遵守该许可与品牌保留的社区贡献。
- Early Access 以**直接分发**为主（官网 / GitHub Releases），不上架 Microsoft Store 或其他应用商店。
- 原则与增长冲突时，优先原则。
