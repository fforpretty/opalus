# OPALUS — Release updater checklist (ADR-044)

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

Expect under `src-tauri/target/release/bundle/nsis/`:

- `OPALUS_<ver>_x64-setup.exe`
- `OPALUS_<ver>_x64-setup.exe.sig`

## Publish to OPALUS-Releases

1. Create GitHub Release tag `v<ver>` on [OPALUS-Releases](https://github.com/fforpretty/OPALUS-Releases).
2. Upload `OPALUS_<ver>_x64-setup.exe` (and optionally the `.sig` file for audit).
3. Upload **`latest.json`** as a release asset with that exact name (required for `/releases/latest/download/latest.json`).

Template (`signature` = **full contents** of the `.sig` file, not a path):

```json
{
  "version": "<ver>",
  "notes": "<short EN notes; optional ZH in the same string>",
  "pub_date": "<RFC3339>",
  "platforms": {
    "windows-x86_64": {
      "url": "https://github.com/fforpretty/OPALUS-Releases/releases/download/v<ver>/OPALUS_<ver>_x64-setup.exe",
      "signature": "<contents of OPALUS_<ver>_x64-setup.exe.sig>"
    }
  }
}
```

4. Paste release notes from `docs/user/RELEASE_NOTES.md` / `RELEASE_BODY.md`.

## App endpoints

Configured in `tauri.conf.json`:

`https://github.com/fforpretty/OPALUS-Releases/releases/latest/download/latest.json`

## First updater-capable install

Users on builds **before** ADR-044 must install one updater-capable setup manually; later versions can then update in-app.
