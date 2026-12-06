# Node Capacity (`dev.tylerbravin.capacity`) v1.0.0

An admin page at **Infrastructure → Node Capacity**. For each node it shows:
- memory and disk **capacity**
- **allocated** (the sum of server limits), with a warning when overallocated
- **live usage** (from Wings)
- host RAM
- a per-server table

API: `GET /api/admin/extensions/dev.tylerbravin.capacity` (requires the `nodes.read` and `servers.read` admin permissions).

## Requirements
Built and type-checked against **Calagopus Panel 1.2.11** (`release-1.2.11`).

## Installing
Zip the **contents** of this repository (not the folder itself) as `dev_tylerbravin_capacity.c7s.zip`:
```bash
zip -r dev_tylerbravin_capacity.c7s.zip Metadata.toml backend frontend
```
Then go to **Admin → Extensions → Install extension**. The panel needs the `:heavy` image, which
rebuilds itself with the extension.

Tagged releases (`v*`) also attach a ready-made `dev_tylerbravin_capacity.c7s.zip` to the GitHub release.

## Layout
```
Metadata.toml        package name, display name, panel version
backend/Cargo.toml   Rust crate (workspace deps from the panel)
backend/src/         Rust: Extension trait, routes and hooks
frontend/src/        TypeScript/React: routes, pages and form extensions
```

## Developing against the panel source
The backend crate uses `{ workspace = true }` dependencies, so it only builds inside the panel's
Cargo workspace:
```bash
git clone --depth 1 --branch release-1.2.11 https://github.com/calagopus/panel.git
# Backend: copy backend/ to panel/backend-extensions/dev_tylerbravin_capacity/ (Cargo.toml + src)
SQLX_OFFLINE=true cargo check -p dev_tylerbravin_capacity
# Frontend: the panel's frontend tsconfig resolves '@/...' and 'shared' imports
```
