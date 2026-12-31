section: Added
* Call one tool on a remote Streamable HTTP MCP server with `srx mcp remote` (worker: `srx-mcp remote`). The default egress tier is `airgap`, which refuses the connection. Cedar authorizes each tool call.
* Pin the URL, the tool definition, and the risk of an earlier call with `--pin`.
* Known limits: the only credential source is the OS keychain (`keychain://`). Private LAN addresses are refused, also with `--egress lan`.
* A remote tool call no longer blocks its async executor thread.
