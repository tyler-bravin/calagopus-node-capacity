# Changelog

All notable changes to this extension are documented here. Versions follow
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-06

First public release.

- Admin page at **Infrastructure → Node Capacity** showing memory and disk capacity, allocated (sum of server limits, with an overallocation warning), live usage from Wings, and host RAM per node.
- Per-server table for each node.
- `GET /api/admin/extensions/dev.tylerbravin.capacity` for the same data.
- Servers with no memory or disk limit are counted and called out on each meter instead of silently adding nothing to "allocated".
- The page needs only `nodes.read`; the per-server tables also need `servers.read`, and admins without it see node totals with an explanation.
- Nodes whose Wings can't be reached within 5 seconds show **Wings unreachable** instead of delaying the page.
