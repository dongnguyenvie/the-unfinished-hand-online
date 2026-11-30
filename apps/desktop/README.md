# Desktop app

A Tauri 2 window over the web client's `/play/` build. The game code is `apps/web` unchanged; this folder only holds
the shell (`src-tauri`) and its icons. Why Tauri and what it does not do: `docs/decisions.md` ("Desktop app").

## Build (macOS)

Needs what `pnpm generate` needs (Rust, `wasm-bindgen`), plus Xcode's command line tools.

```sh
pnpm generate            # once, and after contract, sim or content changes
pnpm desktop:build       # web build for the live API, then the Tauri release build
```

Out: `apps/desktop/src-tauri/target/release/bundle/macos/The Unfinished Hand.app` and `bundle/dmg/*.dmg`.
The app is not signed or notarized: open it the first time with right click, Open.

- `VITE_API_URL=https://other-api pnpm desktop:build` points it at another server.
- `pnpm desktop:dev` opens a debug build (right click, Inspect Element, for the web inspector).
- `pnpm --filter desktop desktop:icons` redraws every icon from `src-tauri/icons/source.png` (1024 × 1024): the web app's tile icon
  (`apps/web/tools/icon/glyph.svg`, as `make-icons.mjs` draws it) inside Apple's 824 px grid.

## The server must allow the app

The page's origin is `tauri://localhost` on macOS (`http://tauri.localhost` on Windows). The API and the game server
accept only the origins they list, so add it to both `CORS_ALLOWED_ORIGINS` and `GAME_ALLOWED_ORIGINS`
(`docs/deploy.md`). Until then the game draws but sign-in and play fail.
