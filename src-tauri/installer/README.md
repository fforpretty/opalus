# NSIS installer assets

- `sidebar.bmp` — Welcome / Finish pages (164×314)
- `header.bmp` — wizard page headers (150×57)

Regenerate from the brand mark:

```bash
python src-tauri/installer/generate_nsis_bitmaps.py
```

Wired in `tauri.conf.json` → `bundle.windows.nsis` (`sidebarImage`, `headerImage`, `installerIcon`, `languages`, `displayLanguageSelector`).
