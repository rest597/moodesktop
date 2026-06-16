# Moodesktop

Desktop wrapper for [Moodist](https://github.com/remvze/moodist): the Astro app is built into `moodist/dist/` and loaded by [Tauri](https://tauri.app/) (no remote URL in production).

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) and OS [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
- Node.js (for building Moodist and running the CLI)

## Setup

```bash
npm install
npm run web:install
```

`web:install` uses `--ignore-scripts` so Moodist’s Husky hook is not required.

## Development

Runs Astro dev server on port 4321 and opens the Tauri window against it:

```bash
npm run dev
```

## Production build

Builds Moodist, then packages the app:

```bash
npm run build
```

Artifacts appear under `src-tauri/target/release/bundle/`.

## Layout

| Path        | Role                                      |
| ----------- | ----------------------------------------- |
| `moodist/`  | Git clone of upstream Moodist             |
| `src-tauri/`| Tauri Rust project and `tauri.conf.json`|

To refresh Moodist: `cd moodist && git pull && npm run build` (or use `npm run web:build` from the repo root).

## License

The Tauri shell in this folder is minimal scaffolding; Moodist remains MIT-licensed (see `moodist/LICENSE`).
