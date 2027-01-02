# Virelai — Release updater checklist (ADR-044)

Maintainer-only. Do **not** commit private keys or passwords.

## One-time: signing keys

```bash
npm run tauri signer generate -- -w <secure-path>/opalus.key -p "<password>" --ci
```

- Keep `<secure-path>/opalus.key` offline / in a password manager vault.
- Copy the **public** key string into `src-tauri/tauri.conf.json` → `plugins.updater.pubkey` (must match every signed release).
- If you lose the private key or password, existing installs **cannot** accept new signed updates until users reinstall a build with a new pubkey.

Local workspace convenience (gitignored): `.secrets/opalus.key` + `.secrets/opalus.key.pub` + `.secrets/opalus.key.password` (private-key passphrase; keep offline / in a password manager too).

## Build a signed release

PowerShell (example):

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "<secure-path>\opalus.key"   # path or key contents
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "<password>"        # if the key has one
npm run tauri build
```

Expect under `src-tauri/target/release/bundle/nsis/` (or `$env:CARGO_TARGET_DIR/release/bundle/nsis/` when that env is set):

- `Virelai_<ver>_x64-setup.exe`
- `Virelai_<ver>_x64-setup.exe.sig`

## Local staging layout (`dist-release/`)

`dist-release/` is **gitignored** local staging for maintainers (not the GitHub upload target itself). Use **only** this tree — do not invent `release-artifacts/` or scatter installers elsewhere.

```
dist-release/
  v0.8.6/
    Virelai_0.8.6_x64-setup.exe
    Virelai_0.8.6_x64-setup.exe.sig
    latest.json
    RELEASE_BODY.md          # optional; copy from docs/user/RELEASE_BODY.md
  v0.8.4/
    …
```

Rules:

- One folder per version: `dist-release/v<ver>/`.
- Put `latest.json` **inside** that version folder (the file uploaded to GitHub Releases must still be named exactly `latest.json`).
- Do **not** keep a loose `dist-release/latest.json` at the staging root.
- After `tauri build`, copy the NSIS exe + `.sig` into `dist-release/v<ver>/`, write `latest.json` there (see template below / `docs/ops/latest.json.example`), then upload from that folder.

## Publish to GitHub Releases

1. Create GitHub Release tag `v<ver>` on [`fforpretty/virelai`](https://github.com/fforpretty/virelai/releases).
2. Upload `Virelai_<ver>_x64-setup.exe` (and optionally the `.sig` file for audit).
3. Upload **`latest.json`** as a release asset with that exact name (required for `/releases/latest/download/latest.json`).

Template (`signature` = **full contents** of the `.sig` file, not a path):

```json
{
  "version": "<ver>",
  "notes": "<short EN notes; optional ZH in the same string>",
  "pub_date": "<RFC3339>",
  "platforms": {
    "windows-x86_64": {
      "url": "https://github.com/fforpretty/virelai/releases/download/v<ver>/Virelai_<ver>_x64-setup.exe",
      "signature": "<contents of Virelai_<ver>_x64-setup.exe.sig>"
    }
  }
}
```

4. Paste release notes from `docs/user/RELEASE_BODY.md` (or the matching section in `docs/user/RELEASE_NOTES.md`).
5. After upload, verify `https://github.com/fforpretty/virelai/releases/latest/download/latest.json` returns the new version.

## App endpoints

Configured in `tauri.conf.json`:

`https://github.com/fforpretty/virelai/releases/latest/download/latest.json`

## First updater-capable install

Users on builds **before** ADR-044 must install one updater-capable setup manually; later versions can then update in-app.
