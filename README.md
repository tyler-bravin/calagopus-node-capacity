# Node Capacity for Calagopus

[![Check](https://img.shields.io/github/actions/workflow/status/tyler-bravin/calagopus-node-capacity/check.yml?style=for-the-badge&label=Check)](https://github.com/tyler-bravin/calagopus-node-capacity/actions/workflows/check.yml)
[![Release](https://img.shields.io/github/v/release/tyler-bravin/calagopus-node-capacity?style=for-the-badge)](https://github.com/tyler-bravin/calagopus-node-capacity/releases/latest)
![Calagopus](https://img.shields.io/badge/Calagopus-1.2.10+-4C8DFF?style=for-the-badge)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-20232A?style=for-the-badge&logo=react&logoColor=61DAFB)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg?style=for-the-badge)](LICENSE)

A [Calagopus Panel](https://calagopus.com) extension that answers the question every host eventually asks: **how full are my nodes, really?** It adds a **Node Capacity** page to the admin area that puts three numbers side by side for every node — what it **offers**, what you've **promised** to servers, and what those servers are **actually using** right now — so overallocation stops being something you find out about when a node runs out of RAM.

Package name: `dev.tylerbravin.capacity` · Requires panel `>=1.2.10` · Tested on 1.2.11

<br>

<!-- Add docs/screenshots/node-capacity.png, then uncomment:
<img src="./docs/screenshots/node-capacity.png" alt="Node Capacity page showing two nodes with allocated vs used memory and disk meters, an overallocation warning and per-server tables">
-->

---

### ✨ Key Features
* **Capacity vs Allocated vs Used**: Each node gets a memory and a disk meter. The thick bar is *allocated* (the sum of every server's limit) against what the node is configured to offer; the thin bar underneath is *live usage* reported by Wings. Seeing both at once is the point — a node can be 150% allocated and perfectly healthy, or 60% allocated and about to fall over.
* **Overallocation Warnings**: Allocation turns yellow above 85% and red above 100%, with an exact "Overallocated by 2.0 GiB (125% of capacity)" line so you know how far over you are, not just that you are.
* **Unlimited Servers Called Out**: Servers with no memory or disk limit can't be added to "allocated", so instead of silently counting them as zero, the meter says how many there are — "1 server has no memory limit and is not counted in allocated".
* **Host RAM at a Glance**: A badge shows the machine's physical RAM in use vs total (from Wings' system overview), separate from the panel's own idea of the node's capacity.
* **Per-Server Breakdown**: A table per node lists every server with its state, memory used / limit and disk used / limit, sorted biggest first. Server names link straight to their admin page.
* **Live, but Never Stuck**: Nodes are queried in parallel with a 5-second timeout each, so one dead node shows a **Wings unreachable** badge instead of holding up the whole page. The page refreshes itself every 30 seconds.
* **Search**: The admin search box filters the server tables by name.
* **Permission-Aware**: The page needs `nodes.read`. Admins who also have `servers.read` get the per-server tables; without it they still see every node's totals, with a note explaining why the breakdown is hidden.

---

### 💻 Technologies Used
* **Backend**: Rust, Axum + utoipa (OpenAPI), SQLx (PostgreSQL), Tokio — built against the panel's `shared` crate
* **Frontend**: React, TypeScript, Mantine, TanStack Query — using the panel's own admin components
* **Data sources**: the panel database for limits, Wings (`fetch_server_resources`, system overview) for live usage
* **CI**: GitHub Actions — builds inside a real panel checkout and packs releases with `panel-rs extensions export`

---

### 🧠 How It Works

The extension registers one admin API route, `GET /api/admin/extensions/dev.tylerbravin.capacity`, and one admin page at **Infrastructure → Node Capacity**.

The route reads every node's configured memory and disk, and every server's limits, straight from the panel database, then groups servers by node. For each node it asks Wings — concurrently, each call capped at 5 seconds — for live per-server resource usage and for the host's system overview. Live numbers are summed per node; a node whose Wings can't be reached is marked `reachable: false` and its usage fields come back as `null` rather than `0`, so "unknown" never masquerades as "idle".

All sizes are in MiB, matching how the panel stores limits, and a limit of `0` means unlimited (excluded from the allocated sum, but counted in `memory_unlimited_servers` / `disk_unlimited_servers`).

<details>
<summary>Response shape</summary>

```jsonc
{
  "servers_visible": true,          // false without servers.read: totals only, empty server lists
  "nodes": [{
    "uuid": "…", "name": "node-eu-1",
    "memory": 16384, "disk": 204800,               // what the node offers
    "memory_allocated": 14336, "disk_allocated": 61440,
    "memory_unlimited_servers": 1, "disk_unlimited_servers": 1,
    "server_count": 3,
    "memory_used": 9120, "disk_used": 30500,       // null when Wings is unreachable
    "host_memory_total": 32000, "host_memory_used": 12000,
    "reachable": true,
    "servers": [{ "uuid": "…", "name": "Survival SMP", "memory_limit": 8192, "disk_limit": 40960,
                  "memory_used": 6100, "disk_used": 21000, "state": "running" }]
  }]
}
```
</details>

---

### 🛠️ Installation

1. Download `dev_tylerbravin_capacity.c7s.zip` from the [latest release](https://github.com/tyler-bravin/calagopus-node-capacity/releases/latest). Each release also has a `.sha256` file to check the download against.
2. In the panel, go to **Admin → Extensions → Install extension** and upload the zip. The panel needs to run the `:heavy` image, which rebuilds itself with the extension.
3. Open **Admin → Infrastructure → Node Capacity**.

To build the zip yourself, zip the **contents** of this repository (not the folder):
```powershell
tar -a -c -f dev_tylerbravin_capacity.c7s.zip Metadata.toml backend frontend
```

---

### 📁 Project Layout
```
Metadata.toml              package name, display name, minimum panel version
backend/Cargo.toml         Rust crate (dependencies come from the panel's workspace)
backend/src/lib.rs         registers the admin API route
backend/src/overview.rs    the capacity endpoint
frontend/src/index.tsx     registers the admin page
frontend/src/CapacityPage.tsx
```

---

### 🚀 Releasing
Every push runs the **Check** workflow, which builds the extension inside the latest panel release: frontend typecheck, lint, format and build, then `cargo fmt`, `clippy` and `test`.

1. Bump `version` in `backend/Cargo.toml`.
2. Add a `## [x.y.z] - date` section to [CHANGELOG.md](CHANGELOG.md).
3. Commit, then `git tag vX.Y.Z` and `git push --tags`.

The **Release** workflow packs the extension with the panel's own `panel-rs extensions export` and publishes a GitHub release with the zip, its `.sha256`, and that version's changelog as the notes.

---

### 📄 License
[MIT](LICENSE) © Tyler Bravin. See [CHANGELOG.md](CHANGELOG.md) for release history.
