# AGENTS.md

Monorepo for a curtain-order management system. Two independent halves, no shared toolchain:
- `back/` — Rust 2024 + actix-web 4 backend (binary name `order-management`).
- `front/` — uni-app (Vue 3) frontend, a HBuilderX-standard project.

## Conventions
- All code comments, README docs, and user-facing error messages are in **Simplified Chinese**. Match this style when writing/editing docs, comments, and commit messages.
- No test suite exists in either half and there is no CI. Verification for backend changes is `cargo build` / `cargo run`. Trust executable source (Rust modules, `.env.example`) over the READMEs if they ever disagree.
- 每次更新完成后同步至 `/mnt/d/desktop/order-manager`。

## Backend (`back/`)
- Run: `ADMIN_TOKEN=<your-token> cargo run`. The app **refuses to start** if `ADMIN_TOKEN` is unset or empty, so it must be provided (env var or a `.env` is NOT auto-loaded by cargo — export it).
- Config env vars (all optional except `ADMIN_TOKEN`): `BIND_ADDR` (default `0.0.0.0:21888`), `DATA_DIR` (default `data/`), `ORDER_PREFIX` (default `T`), `ID_DIGITS` (default `3`).
- Storage is JSON files — no database. Layout under `DATA_DIR`: `orders/YYYY/MM/YYYY-MM-DD.json` (split by order date), `catalog/brands.json`, `catalog/templates.json`, `auth/tokens.json`. `data/` and `target/` are gitignored.
- Auth uses the `X-Api-Token` header, enforced globally via a middleware in `src/main.rs`. `ADMIN_TOKEN` is superuser; sub-Tokens carry a fine-grained `permissions` list (e.g. `order:create`), issued via `/api/token/issue`; they can only access granted endpoints (401 = invalid token, 403 = valid but missing permission). `GET /api/token/me` returns the current token's `is_admin` + `permissions`. Legacy sub-Tokens without `permissions` default to all business permissions. API surface is fully documented in `back/README.md`.
- `TokenStore`/`BrandStore`/`TemplateStore`/`OrderStore` live in `src/auth.rs`, `src/catalog.rs`, `src/storage.rs`; order HTTP handlers in `src/order/handlers.rs`.

## Frontend (`front/`)
- HBuilderX-standard project: **no `package.json`, no npm build/install**. Open the directory in HBuilderX IDE and run via 运行 → 运行到浏览器 / 手机 or 发行 → 云打包 (APK). `unpackage/dist` is IDE build output.
- Config lives in `pages.json` (routes + tabBar) and `manifest.json` (app name, Android permissions, `usesCleartextTraffic: true` for plain-HTTP local backend). Both files support `//` comments.
- Server address + API Token are persisted on-device via `uni.setStorageSync`; the app talks straight to the backend on `http://<ip>:21888` using the `X-Api-Token` header.

## Docker
- `back/docker-compose.yml` builds & runs the backend: reads `ADMIN_TOKEN` from env/`.env`, maps `21888:21888`, mounts `./data:/data`, restarts unless stopped.