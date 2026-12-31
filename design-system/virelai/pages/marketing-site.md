# Marketing site (`site/`) — page override

**Overrides** `MASTER.md` for static pages under `site/` only. App shell still follows `docs/DESIGN_SYSTEM.md`.

## Intent

UI UX Pro Max: **Bento Grid Showcase** + dense product demo for a feature-rich desktop tool.
Keep Cream Gallery mood (curated exhibition), not teal SaaS chrome.

| Gallery metaphor | Virelai site |
|------------------|--------------|
| Curated collections | Equal 3×2 feature grid (Writing / Knowledge / Agent / Simulation / Backup) |
| Exhibition wall | Product UI hung as framed shots + CSS workbench mock in hero |
| Artist profiles | Writer audience plaques (paired with workflow on wide screens) |
| Minting interface | **Acquire Early Access** download — **no** Web3 / NFT mint |

## Visual

- Cream gallery walls `#F3EBE0` / raised `#FFFAF3` / rail `#EBE2D4`
- Espresso ink `#1C1917`; bronze `#A67C52` sparingly (labels, rules)
- Sharp frames, hairline borders, near-zero radius
- Display: Georgia + CJK serif; UI: system sans — **no** Google webfonts
- Shell width capped at `72rem` (gallery measure); fluid gutters
- Density: tighter section padding; scannable grids over long single-column lists
- Motion: subtle fade/rise + bento stagger via CSS; honor `prefers-reduced-motion`
- Avoid: neon Web3, glassmorphism, purple SaaS, emoji icons, hero marketing cards

## Pattern

Hero (copy + workbench mock) → Principles strip (4) → Bento features → Exhibition gallery → Audience | Workflow dual → Acquire → FAQ 2-col → Feedback band.
