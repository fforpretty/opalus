# Contributing to OPALUS

[English](#english) · [简体中文](#简体中文)

## English

Thanks for helping improve OPALUS.

### License

By contributing, you agree that your contributions are licensed under the **GNU General Public License v3.0 only** (see [`LICENSE`](LICENSE)), matching the rest of the application source.

### Brand assets

Product name and marks under [`assets/brand/`](assets/brand/) are **studio-reserved**. Do not submit PRs that repurpose those assets for non-official products, or that present a fork as an official OPALUS build.

### Do not commit

- API keys, tokens, account credentials, or `.secrets/` material
- Private manuscripts or other user content
- Generated build artifacts (`node_modules/`, `src-tauri/target/`, etc.)

### Build

**Stack:** React + TypeScript (Vite) · Tauri 2 + Rust + SQLite · Windows first.

```bash
npm install
npm run tauri dev
```

Useful checks:

```bash
npm run typecheck
npm run test
# from src-tauri/
cargo test --lib
```

Release bundle: `npm run tauri build`.

### Pull requests

1. Prefer small, focused changes with a clear purpose.
2. Follow existing module boundaries (UI vs Rust services/repositories).
3. Include or update tests when behavior changes.
4. Open a PR against the default branch with a short summary of *why*.

Bugs and Early Access feedback may also go to [OPALUS-Releases Issues](https://github.com/fforpretty/OPALUS-Releases/issues). Do not attach live credentials or private manuscripts.

Source repository: [fforpretty/opalus](https://github.com/fforpretty/opalus).

---

## 简体中文

感谢参与改进 OPALUS。

### 许可

提交贡献即表示同意你的改动以 **GNU General Public License v3.0 only** 授权（见 [`LICENSE`](LICENSE)），与应用源码一致。

### 品牌资产

[`assets/brand/`](assets/brand/) 下的产品名与标志由工作室**保留**。请勿提交将品牌挪用于非官方产品、或将 fork 包装成官方 OPALUS 的改动。

### 请勿提交

- API Key、令牌、账号凭据或 `.secrets/` 内容
- 私密书稿或其他用户内容
- 构建产物（`node_modules/`、`src-tauri/target/` 等）

### 构建

**技术栈：** React + TypeScript（Vite）· Tauri 2 + Rust + SQLite · 以 Windows 为主。

```bash
npm install
npm run tauri dev
```

常用检查：

```bash
npm run typecheck
npm run test
# 在 src-tauri/ 下
cargo test --lib
```

发行构建：`npm run tauri build`。

### Pull Request

1. 改动尽量小而聚焦，说明目的。
2. 遵守现有分层（UI 与 Rust service/repository 分离）。
3. 行为变更时补充或更新测试。
4. 向默认分支开 PR，简述*为什么*改。

缺陷与 Early Access 反馈也可到 [OPALUS-Releases Issues](https://github.com/fforpretty/OPALUS-Releases/issues)。切勿附带真实凭据或私密书稿。

源码仓库：[fforpretty/opalus](https://github.com/fforpretty/opalus)。
