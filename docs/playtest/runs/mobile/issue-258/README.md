# Issue #258: phone HUD, before and after

- `mock-before-*` / `mock-after-*`: a static HUD page (the built CSS with hand-written markup and placeholder icons) at
  the same three sizes, from the build without and with the fix. Not the running game.
- `e2e-after-*`: from `pnpm e2e mobile` (the running game). That run was made before the talk prompt fix and before
  the last rebase, so its talk button still shows the label running out of the box.
- Desktop: compare `e2e-after-desktop-1280x720.jpg` with `../235-bo-desktop-1280x720.jpg` (an earlier run of the base).
- Talk prompt after the fix: `mock-prompt-568x320.jpg` (the button alone, built CSS).
