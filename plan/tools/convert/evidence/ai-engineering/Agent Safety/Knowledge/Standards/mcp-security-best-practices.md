---
type: knowledge
kind: standard
url: https://modelcontextprotocol.io/specification/2025-06-18/basic/security_best_practices
---

# MCP: Security Best Practices

OAuth, token handling and scope risks for MCP servers and proxies.

<https://modelcontextprotocol.io/specification/2025-06-18/basic/security_best_practices>

## Locator

> Use principle of least privilege for proxy process permissions
> — Security Best Practices, Model Context Protocol

> “Token passthrough” is an anti-pattern where an MCP server accepts tokens from an MCP client without validating that the tokens were properly issued to the MCP server and passes them through to the downstream API.
> — Token Passthrough, MCP Security Best Practices

> Attackers can exploit MCP proxy servers that connect to third-party APIs, creating “ confused deputy ” vulnerabilities.
> — Confused Deputy Problem, MCP Security Best Practices

> Poor scope design increases token compromise impact, elevates user friction, and obscures audit trails.
> — Scope Minimization, MCP Security Best Practices

Cited by [Agent Safety](../../Agent Safety.md).
