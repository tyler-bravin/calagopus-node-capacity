use shared::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod get {
    use serde::Serialize;
    use shared::{
        ApiError, GetState,
        models::{ByUuid, node::Node, user::GetPermissionManager},
        response::{ApiResponse, ApiResponseResult},
    };
    use sqlx::Row;
    use std::{collections::HashMap, time::Duration};
    use utoipa::ToSchema;

    const MIB: u64 = 1024 * 1024;
    const WINGS_TIMEOUT: Duration = Duration::from_secs(5);

    #[derive(ToSchema, Serialize)]
    struct ServerCapacity {
        uuid: uuid::Uuid,
        name: String,
        /// Limits in MiB (0 = unlimited).
        memory_limit: i64,
        disk_limit: i64,
        /// Live usage in MiB, `None` when the node could not be reached.
        memory_used: Option<u64>,
        disk_used: Option<u64>,
        state: Option<String>,
    }

    #[derive(ToSchema, Serialize)]
    struct NodeCapacity {
        uuid: uuid::Uuid,
        name: String,
        /// What the node is configured to offer, in MiB.
        memory: i64,
        disk: i64,
        /// Sum of server limits on this node, in MiB. Unlimited servers (limit 0) add nothing.
        memory_allocated: i64,
        disk_allocated: i64,
        /// Servers on this node with no memory / disk limit.
        memory_unlimited_servers: usize,
        disk_unlimited_servers: usize,
        /// Number of servers on the node (also set when the per-server list is hidden).
        server_count: usize,
        /// Sum of live server usage, in MiB.
        memory_used: Option<u64>,
        disk_used: Option<u64>,
        /// Physical RAM reported by Wings, in MiB.
        host_memory_total: Option<u64>,
        host_memory_used: Option<u64>,
        reachable: bool,
        servers: Vec<ServerCapacity>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        nodes: Vec<NodeCapacity>,
        /// False when the caller lacks `servers.read`: node totals are still returned,
        /// but each node's `servers` list is empty.
        servers_visible: bool,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = UNAUTHORIZED, body = ApiError),
    ))]
    pub async fn route(state: GetState, permissions: GetPermissionManager) -> ApiResponseResult {
        // The page is listed for `nodes.read`; the per-server breakdown also needs `servers.read`.
        permissions.has_admin_permission("nodes.read")?;
        let servers_visible = permissions.has_admin_permission("servers.read").is_ok();

        let db = state.database.read();

        let node_rows = sqlx::query("SELECT uuid, name, memory, disk FROM nodes ORDER BY name")
            .fetch_all(db)
            .await?;
        let server_rows = sqlx::query(
            "SELECT uuid, name, node_uuid, memory, disk FROM servers ORDER BY memory DESC, name",
        )
        .fetch_all(db)
        .await?;

        let mut servers_by_node: HashMap<uuid::Uuid, Vec<(uuid::Uuid, String, i64, i64)>> =
            HashMap::new();
        for row in &server_rows {
            servers_by_node
                .entry(row.get("node_uuid"))
                .or_default()
                .push((
                    row.get("uuid"),
                    row.get("name"),
                    row.get("memory"),
                    row.get("disk"),
                ));
        }

        let futures = node_rows.iter().map(|row| {
            let node_uuid: uuid::Uuid = row.get("uuid");
            let node_name: String = row.get("name");
            let node_memory: i64 = row.get("memory");
            let node_disk: i64 = row.get("disk");
            let servers = servers_by_node.remove(&node_uuid).unwrap_or_default();
            let state = state.clone();

            async move {
                let mut usage = None;
                let mut overview = None;

                if let Ok(node) = Node::by_uuid(&state.database, node_uuid).await {
                    usage = tokio::time::timeout(
                        WINGS_TIMEOUT,
                        node.fetch_server_resources(&state.database),
                    )
                    .await
                    .ok()
                    .and_then(Result::ok);

                    if let Ok(client) = node.api_client(&state.database).await {
                        overview =
                            tokio::time::timeout(WINGS_TIMEOUT, client.get_system_overview())
                                .await
                                .ok()
                                .and_then(Result::ok);
                    }
                }

                let reachable = usage.is_some();
                let mut memory_used_total = 0u64;
                let mut disk_used_total = 0u64;

                let servers = servers
                    .into_iter()
                    .map(|(uuid, name, memory_limit, disk_limit)| {
                        let live = usage.as_ref().and_then(|u| u.get(&uuid));
                        let memory_used = live.map(|r| r.memory_bytes / MIB);
                        let disk_used = live.map(|r| r.disk_bytes / MIB);
                        memory_used_total += memory_used.unwrap_or(0);
                        disk_used_total += disk_used.unwrap_or(0);

                        ServerCapacity {
                            uuid,
                            name,
                            memory_limit,
                            disk_limit,
                            memory_used,
                            disk_used,
                            state: live.map(|r| {
                                serde_json::to_value(r.state)
                                    .ok()
                                    .and_then(|v| v.as_str().map(str::to_string))
                                    .unwrap_or_default()
                            }),
                        }
                    })
                    .collect::<Vec<_>>();

                NodeCapacity {
                    uuid: node_uuid,
                    name: node_name,
                    memory: node_memory,
                    disk: node_disk,
                    memory_allocated: servers.iter().map(|s| s.memory_limit).sum(),
                    disk_allocated: servers.iter().map(|s| s.disk_limit).sum(),
                    memory_unlimited_servers: servers
                        .iter()
                        .filter(|s| s.memory_limit == 0)
                        .count(),
                    disk_unlimited_servers: servers.iter().filter(|s| s.disk_limit == 0).count(),
                    server_count: servers.len(),
                    memory_used: reachable.then_some(memory_used_total),
                    disk_used: reachable.then_some(disk_used_total),
                    host_memory_total: overview.as_ref().map(|o| o.memory.total_bytes / MIB),
                    host_memory_used: overview.as_ref().map(|o| o.memory.used_bytes / MIB),
                    reachable,
                    servers: if servers_visible { servers } else { Vec::new() },
                }
            }
        });

        let nodes = futures_util::future::join_all(futures).await;

        ApiResponse::new_serialized(Response {
            nodes,
            servers_visible,
        })
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .with_state(state.clone())
}
