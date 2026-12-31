# NSIS installer assets

- `sidebar.bmp` — Welcome / Finish pages (164×314)
- `header.bmp` — wizard page headers (150×57)
- `hooks.nsh` — confirm before deleting app data on uninstall
- `lang/*.nsh` — full Tauri NSIS EN / 简体中文 strings (required: `customLanguageFiles` replaces the bundled file) plus delete-data confirm

Regenerate bitmaps from the brand mark:

```bash
python src-tauri/installer/generate_nsis_bitmaps.py
```

Wired in `tauri.conf.json` → `bundle.windows.nsis`.
