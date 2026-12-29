section: Added
* Add `srx mcp listen`, which serves the app-control tools to external MCP clients over stdio or loopback `StreamableHTTP`.
* Require `--egress lan` or `--egress internet` and one `--allow-tool <name>` grant for each tool call; `McpRouter` checks `Cedar` and uses a single-use permit.
* Require a bearer token and valid `Host` and `Origin` headers on the `StreamableHTTP` listener.
* Do not serve `srx.schedule.create` to external MCP clients, because a schedule runs after the session ends.
