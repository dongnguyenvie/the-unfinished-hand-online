# Site pages: screenshots

Every page of the site in English and Vietnamese, from `pnpm --filter web build` served by `vite preview`, in headless
Chrome (Playwright). Desktop is 1440×900, phone 390×844. Each page was also checked for horizontal scroll at both
widths (none) and for console errors (none).

| File                                | What                                                     |
| ----------------------------------- | -------------------------------------------------------- |
| `<lang>-<page>-desktop.webp`        | the first screen at 1440×900, scaled to 1080 wide        |
| `<lang>-<page>-phone.webp`          | the first screen at 390×844                              |
| `<lang>-<page>-desktop-full.webp`   | the whole page at 1440 wide, scaled to 480 wide          |

Pages: `home` (`/`, `/vi/`), `about`, `story`, `classes`, `guide` (How to play) and `rates` (Crafting rates).

The pictures inside the pages come from `pnpm e2e site-shots` (`docs/playtest/runs/site-shots/report.md`).
