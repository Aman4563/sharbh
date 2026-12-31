section: Added
* Connect to remote Streamable HTTP MCP servers through a private `srx-proxy` child with `McpManager::connect_remote`.
* Sign a one-time receipt for each request. Before this change, `srx-proxy` refused each request of `StreamableHttpMcpClient` with status `403`.
* Refuse an unattached session, the `AirgapLocal` egress tier, redirects, and untrusted certificates.
