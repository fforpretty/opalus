# Marketing site (`site/`) — page override

**Overrides** `MASTER.md` for static pages under `site/` only. App shell still follows `docs/DESIGN_SYSTEM.md`.

## Intent

UI UX Pro Max prompt: elegant NFT art gallery landing — **mood only**.
Map to Virelai product marketing:

| Gallery metaphor | Virelai site |
|------------------|-------------|
| Curated collections | Feature rooms (Writing / Knowledge / Agent / Simulation / Backup) |
| Exhibition previews | Product UI hung as wall works |
| Artist profiles | Writer audience plaques (not crypto artists) |
| Minting interface | **Acquire Early Access** download (admission) — **no** Web3 / NFT mint |

## Visual

- Cream gallery walls `#F3EBE0` / raised `#FFFAF3` / rail `#EBE2D4`
- Espresso ink `#1C1917`; bronze `#A67C52` sparingly (labels, rules)
- Sharp frames, hairline borders, near-zero radius on exhibition frames
- Display: Georgia + CJK serif; UI: system sans — **no** Google webfonts
- Motion: subtle fade/rise via CSS + IntersectionObserver; honor `prefers-reduced-motion`
- Avoid: neon Web3, glassmorphism, purple SaaS, pill clusters, hero cards

## Pattern

Scroll storytelling: Intro → Problem → Collections → Exhibition → Path → Acquire → FAQ → Feedback.
