# Node Capacity (`dev.tylerbravin.capacity`) v1.0.0

An admin page at **Infrastructure → Node Capacity**. For each node it shows:
- memory and disk **capacity**
- **allocated** (the sum of server limits), with a warning when overallocated
- **live usage** (from Wings)
- host RAM
- a per-server table

API: `GET /api/admin/extensions/dev.tylerbravin.capacity` (requires the `nodes.read` and `servers.read` admin permissions).

## Screenshots
<!-- Add images to docs/screenshots/ and reference them here, e.g.
![Main page](docs/screenshots/main.png) -->
_Coming soon._

## Requirements
Calagopus Panel **1.2.10 or newer**, running the `:heavy` image (it rebuilds itself with the
extension). Built and tested against 1.2.11.

## Installing
1. Download `dev_tylerbravin_capacity.c7s.zip` from the latest [release](../../releases/latest).
   Each release also has a `.sha256` file you can check the download against.
2. In the panel, go to **Admin → Extensions → Install extension** and upload the zip.

To build the zip yourself from a checkout, zip the **contents** of the repository (not the folder):
```powershell
tar -a -c -f dev_tylerbravin_capacity.c7s.zip Metadata.toml backend frontend
```

## Layout
```
Metadata.toml        package name, display name, panel version
backend/Cargo.toml   Rust crate (workspace deps from the panel)
backend/src/         Rust: Extension trait, routes and hooks
frontend/src/        TypeScript/React: routes, pages and form extensions
```

## Releasing
Every push is built inside the latest panel release by the **Check** workflow (frontend typecheck,
lint, format and build; `cargo fmt`, `clippy` and `test`). To release:
1. Bump `version` in `backend/Cargo.toml` and the version in this README's heading.
2. Add a `## [x.y.z] - date` section to [CHANGELOG.md](CHANGELOG.md).
3. Commit, then tag and push: `git tag vX.Y.Z` and `git push --tags`.

The **Release** workflow packs the extension with the panel's own `panel-rs extensions export` and
publishes a GitHub release with the zip, its `.sha256`, and the changelog section as notes.

## Changelog
See [CHANGELOG.md](CHANGELOG.md).

## License
[MIT](LICENSE) © Tyler Bravin
