# Changelog

All notable changes to this extension are documented here. Versions follow
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-06

First public release.

- Admin page at **Infrastructure → Node Capacity** showing memory and disk capacity, allocated (sum of server limits, with an overallocation warning), live usage from Wings, and host RAM per node.
- Per-server table for each node.
- `GET /api/admin/extensions/dev.tylerbravin.capacity` (needs `nodes.read` and `servers.read`).
