# Moodesktop — how this Tauri app works

This document is a **long-form architecture and workflow guide** for future you (or anyone) who wants to understand or extend the project. It explains how the desktop shell relates to the embedded web app, what runs when, and sensible places to hook in native behavior.

---

## 1. What you actually have

**Moodesktop** is not a “ported” rewrite of Moodist. It is a **thin native shell** around the same **Moodist** web application you would run in a browser, packaged so that:

- A **Rust + Tauri** binary owns the OS window, menus (if you add them), lifecycle, and updates (if you configure them).
- A **WebView** (Wry on top of the system WebKit / WebView2) renders the UI.
- In **development**, the WebView loads the UI from a **local dev server** (Astro’s `astro dev`).
- In **production**, the WebView loads **static files** produced by `astro build` and copied/embedded according to Tauri’s `frontendDist` setting—**no remote URL** is required for the app to function offline once built.

The upstream Moodist project lives under `moodist/` (a clone of [remvze/moodist](https://github.com/remvze/moodist)). The root `package.json` and `src-tauri/` folder are the **wrapper** that turns that site into a desktop app.

---

## 2. Big-picture architecture

```text
┌─────────────────────────────────────────────────────────────┐
│  OS process: moodesktop (Rust)                              │
│  ┌───────────────────────────────────────────────────────┐  │
│  │  Tauri runtime (window, events, optional native APIs) │  │
│  └──────────────────────────┬──────────────────────────┘  │
│                               │                              │
│  ┌────────────────────────────▼──────────────────────────┐  │
│  │  WebView (system browser engine in a native surface)   │  │
│  │  ┌────────────────────────────────────────────────────┐│  │
│  │  │  Moodist UI: HTML/CSS/JS (Astro + React + Howler)  ││  │
│  │  │  - Same logic as the public web app                ││  │
│  │  │  - No @tauri-apps/api usage in the tree today      ││  │
│  │  └────────────────────────────────────────────────────┘│  │
│  └─────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

**Important implication:** almost all product behavior (sounds, mixing, UI, state) lives in **JavaScript inside the WebView**. The Rust side is intentionally **minimal**—it only boots Tauri with default settings. That is why the integration “just works”: you are shipping a known-good static site inside a browser control.

---

## 3. Repository layout (what each part is for)

| Path | Role |
|------|------|
| `package.json` (repo root) | Orchestrates **Tauri CLI** (`@tauri-apps/cli`) and scripts that delegate into `moodist/`. |
| `src-tauri/` | The **Rust crate** Tauri builds: `Cargo.toml`, `src/main.rs`, `src/lib.rs`, `tauri.conf.json`, icons, **capabilities** (permissions model in Tauri 2). |
| `moodist/` | The **Moodist** Astro application: pages, React islands, assets, audio data, stores, PWA integration, etc. |
| `moodist/dist/` | Output of `astro build`. In production builds, Tauri treats this as **`frontendDist`** (see config). |
| `README.md` | Short human setup: prerequisites, `npm run dev`, `npm run build`, layout table. |

You can think of it as **two npm projects** (root + `moodist/`) and **one Cargo project** (`src-tauri/`).

---

## 4. How Tauri wires the WebView to Moodist

All of the glue is in `src-tauri/tauri.conf.json` under the `build` key:

- **`beforeDevCommand`**: `npm run dev --prefix moodist`  
  When you run `npm run dev` from the repo root, Tauri starts the Moodist dev server **before** opening the window.

- **`devUrl`**: `http://localhost:4321`  
  The WebView navigates here in development. Astro 4’s default dev port is **4321**, which matches this URL.

- **`beforeBuildCommand`**: `npm run build --prefix moodist`  
  A **release** `tauri build` runs a production Astro build first so `moodist/dist/` exists and is fresh.

- **`frontendDist`**: `../moodist/dist`  
  Path is relative to `src-tauri/`. Tauri packages these static assets for the release app and serves them from the app bundle (not from the network).

So:

- **Dev loop:** `tauri dev` → start Astro → open window to localhost → hot reload works as in a browser (within WebView limits).
- **Prod loop:** `tauri build` → `astro build` → compile Rust → bundle static UI into the native artifact under `src-tauri/target/release/bundle/`.

---

## 5. The Rust side (what runs today)

### `src-tauri/src/main.rs`

- Sets `windows_subsystem = "windows"` in release on Windows so there is no extra console window.
- Calls `moodesktop_lib::run()`.

### `src-tauri/src/lib.rs`

- Tauri 2 bootstrap with **mini-player invoke commands** (see `commands.rs`).
- **`on_window_event`**: when the user closes the **`main`** window, the close is intercepted (`CloseRequested` → `prevent_close`) and the window is **hidden** instead of destroyed, so the WebView (Howler playback + `MiniPlayerBridge`) keeps running in the background.
- On **macOS**, `setup` registers the menu-bar tray and mini popover (`macos_menu_bar.rs`).

### `src-tauri/src/macos_menu_bar.rs` (macOS only)

- Tray icon: **left-click** toggles the mini player popover only. **Right-click** opens a menu: Open Moodist, Mini player…, Quit Moodist (`exit(0)`).
- **Dock icon click** (when the main window is hidden): handled via `RunEvent::Reopen` in `lib.rs` — shows and focuses the main window.

### `src-tauri/src/commands.rs`

- Commands invoked from the mini webview; they emit events to the **`main`** webview.

There are **no filesystem / shell plugins** in the baseline sense; capabilities add `allow-mini-player` for those commands.

### `src-tauri/Cargo.toml`

- Depends on **`tauri` 2** with **`tray-icon`**, **`image-png`**, and **`macos-private-api`** (for the borderless mini window).
- Build script uses **`tauri-build` 2** (`build.rs` only calls `tauri_build::build()`).

### `src-tauri/capabilities/default.json`

Tauri 2 uses a **capabilities** system: each window gets a named capability with an explicit permission set. Here:

- Window labels **`main`** and **`mini`** (mini is created at runtime on macOS).
- Permissions **`core:default`** and **`allow-mini-player`** — baseline plus mini-player invoke commands.

---

## 6. Tauri app metadata and windowing

From `tauri.conf.json` (condensed meaning):

- **`productName` / window `title`**: “Moodist” (what users see).
- **`identifier`**: `com.moodesktop.app` — bundle ID style string for installers and OS integration.
- **`version`**: Shell version (can diverge from Moodist’s own `package.json` version).
- **Window `main`**: 1200×800, resizable; this is the primary UI window. On **macOS**, a **`mini`** webview window is created at runtime for the menu-bar popover (not listed in `tauri.conf.json` windows).
- **`withGlobalTauri`**: `false` — the frontend does not expose a global `window.__TAURI__` injection pattern; you would use the JS API package if you add integration later.
- **`security.csp`**: `null` — no custom Content-Security-Policy string in config. For hardening a production desktop app you may later want a tight CSP; for local asset loading and third-party embeds (e.g. YouTube in Moodist) this can require careful tuning.

---

## 7. The Moodist web app (what the WebView runs)

### Stack (from `moodist/package.json` and `astro.config.mjs`)

- **Astro 4** — static site generator; pages are mostly `.astro` with **React islands** where interactivity is needed (`client:load`, etc.).
- **React 18** — interactive UI (sound controls, modals, toolbar, …).
- **Howler** — Web Audio–based playback; Moodist mixes many concurrent sounds.
- **Zustand** — lightweight client state (e.g. sound store, favorites).
- **Framer Motion / Motion** — animation.
- **Radix UI** — accessible primitives.
- **PWA** — `@vite-pwa/astro` registers a service worker in the **browser** deployment; inside Tauri the service worker may or may not behave exactly like Chrome—usually static assets still load from `file`/custom protocol handlers Tauri uses. The app is fundamentally **offline-first** once built because assets ship with the binary.

### Entry page

`moodist/src/pages/index.astro` composes marketing sections plus the main `<App client:load />` React root from `@/components/app`.

### Core app component

`moodist/src/components/app/app.tsx` wires:

- Sound categories and **favorites** (with a synthetic “Favorites” category).
- **Howler** `AudioContext` resume on `visibilitychange` when the document becomes visible—relevant for **background tabs** and sometimes for **desktop** lifecycle when the window is obscured or minimized (browser engines may suspend audio).
- Global **fade-out** event subscription that coordinates `pause` / `lock` / `unlock` on the sound store.

There is **no `@tauri-apps/api` import** in the Moodist tree today, so the UI is **agnostic** to whether it runs in Safari, Chrome, or Tauri—good for maintainability.

---

## 8. npm scripts map (mental model for commands)

**Repo root `package.json`:**

| Script | What it does |
|--------|----------------|
| `npm run dev` | `tauri dev` → `beforeDevCommand` runs Astro dev server → WebView opens `devUrl`. |
| `npm run build` | `tauri build` → `beforeBuildCommand` builds Astro → Rust release build → OS bundles. |
| `npm run web:install` | `npm install --prefix moodist --ignore-scripts` — installs Moodist deps **without** running Moodist’s `prepare` (Husky), which you do not need inside this wrapper workflow. |
| `npm run web:build` | `npm run build --prefix moodist` — Astro production build only. |

**Moodist `moodist/package.json`:** upstream scripts (`astro dev`, `astro build`, Biome lint, release tooling, etc.).

---

## 9. Prerequisites (why both Node and Rust)

- **Node.js**: installs JS tooling, runs Astro dev/build, supplies `@tauri-apps/cli` for `tauri dev` / `tauri build`.
- **Rust + platform Tauri deps**: compiles the native binary and links WebView libraries per OS.

The root `README.md` links to official Tauri v2 prerequisite docs—follow those when Xcode / WebView2 / Linux webkitgtk versions matter.

---

## 10. Typical workflows

### First-time setup

```bash
npm install              # root: Tauri CLI
npm run web:install      # moodist: Astro/React/etc. (--ignore-scripts)
```

### Daily development

```bash
npm run dev
```

You get reload/HMR behavior from Vite/Astro **subject to WebView devtools support** on your OS.

### Production-like testing

```bash
npm run build
```

Inspect `src-tauri/target/release/bundle/` for `.app` (macOS), `.msi`/`.exe` (Windows), `.deb`/`.AppImage` (Linux, depending on targets).

### Updating Moodist from upstream

```bash
cd moodist && git pull
# optionally: npm install if lockfile or deps changed
npm run build    # or from repo root: npm run web:build
```

Then rebuild the Tauri app so `frontendDist` picks up new `dist/`.

---

## 11. Where to extend things (when you “code into this”)

### A. UI / product features (most changes)

Work in **`moodist/`** like any Astro/React repo:

- Components under `moodist/src/components/`
- State under `moodist/src/stores/`
- Sound definitions under `moodist/src/data/`
- Styles under `moodist/src/styles/`

Run `npm run dev` from the **repo root** so Tauri’s window points at the dev server.

### B. Desktop-only behavior in the frontend

If you need small **conditional** behavior in the WebView:

- Prefer **feature detection** or a build-time flag (Vite `define`, Astro env) over user-agent hacks.
- For **native** file pickers, notifications, deep OS integration, you will eventually add **`@tauri-apps/api`** to `moodist` (or a small bridge package) and call **commands** implemented in Rust.

### C. Native / Rust side

Edit **`src-tauri/src/lib.rs`** (and optionally split into modules) to:

- Register **commands** (`#[tauri::command]`) callable from JS.
- Subscribe to **window events** (close, file drop, deep links).
- Add **plugins** from Tauri ecosystem (logging, single instance, autostart, …).

Then update **`src-tauri/capabilities/default.json`** so the `main` window’s capability includes the **permissions** those APIs require. Tauri 2 is strict: missing permissions cause runtime denials.

### D. Packaging / branding

- **Icons**: `src-tauri/icons/` (referenced from `tauri.conf.json` `bundle.icon`).
- **Name / id / version**: `tauri.conf.json` and `Cargo.toml` should stay coherent for installers and auto-update (if added later).

---

## 12. Design decisions worth remembering

1. **Minimal Rust** — fastest path to a stable desktop app; all complexity stays in the maintained Moodist codebase.
2. **Embedded static build** — predictable offline behavior; no dependency on `moodist.app` being online.
3. **Separate versions** — Moodist `2.x` in `moodist/package.json` vs shell `0.1.0` is normal; bump either side when you ship.
4. **`web:install` ignores scripts** — avoids Husky/git-hook assumptions in a consumer repo that only needs the built artifacts.
5. **No Tauri–JS bridge yet** — zero IPC overhead and zero permission surface; add deliberately when a feature truly needs the native layer.

---

## 13. Troubleshooting angles (when something breaks)

- **Port mismatch**: if Astro ever changes dev port, update `devUrl` in `tauri.conf.json` to match.
- **`beforeDevCommand` / `beforeBuildCommand` failures**: Tauri will surface non-zero exits from npm; run the inner command alone (`npm run dev --prefix moodist`) to see the real error.
- **Stale UI in release builds**: confirm `moodist/dist/` was rebuilt; delete it and rebuild if you suspect cache issues.
- **Audio quirks**: desktop WebViews differ; Howler’s `AudioContext` suspend/resume and `visibilitychange` handling in `app.tsx` are the first place to debug **silent-after-minimize** style bugs.
- **Permissions errors after adding Rust APIs**: revisit `capabilities/default.json` and Tauri 2 permission identifiers for each plugin/command.

---

## 14. License note (not legal advice)

The **wrapper** scaffolding and your changes in the repo root / `src-tauri` are yours to license. **Moodist** remains under its own license (MIT in upstream). Ship notes for end users accordingly if you distribute binaries.

---

## 15. Quick reference — files that define “how it works”

| File | Why it matters |
|------|----------------|
| `src-tauri/tauri.conf.json` | Dev server command, dev URL, `frontendDist`, window, bundle, security. |
| `src-tauri/capabilities/default.json` | Tauri 2 permissions for the `main` window. |
| `src-tauri/src/lib.rs` | Rust entry; extend here for native behavior. |
| `src-tauri/Cargo.toml` | Crate name, Tauri version, features. |
| `package.json` (root) | Developer commands delegating to Tauri + Moodist. |
| `moodist/astro.config.mjs` | React + PWA integration for the web app. |
| `moodist/src/pages/index.astro` | Top-level page shell. |
| `moodist/src/components/app/app.tsx` | Main interactive app wiring (audio + state). |

---

You can treat this file as the **onboarding doc** for the desktop shell: when in doubt, assume **Moodist is the product** and **Tauri is the delivery mechanism**, until you intentionally add cross-boundary features that require Rust, permissions, and `@tauri-apps/api`.
