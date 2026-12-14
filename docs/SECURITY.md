# Security design · draft

Protect source files, backup history, endpoint identities, credentials, local state and reports. Trust boundaries include the webview, native core, local users, remote providers, paired devices and report recipients.

| Risk | Required control | Evidence |
|---|---|---|
| Misleading path or link | Resolve and recheck roots, reject traversal and alias loops before mutation | Link-swap and overlapping-root tests |
| Endpoint impersonation | Verify SSH host keys and TLS identities. Require independent verification for changed trust. | A replaced host key blocks transfer and preserves the saved identity |
| Excess privilege | Run with user-scoped access. Request only necessary paths and provider scopes. | Read-only connections can compare but cannot write |
| Secret disclosure | Store keys and tokens through OS credential facilities. Redact URLs, tokens, names and paths in diagnostics by default. | Inspect logs, database exports, crash reports and email |
| Untrusted filenames | Treat remote names and metadata as data. Escape HTML, guard CSV formulas and avoid shell interpolation. | Malformed names render literally |
| Unintended loss | Preview destructive changes, bind approval to scope and recheck revision | Changing the target invalidates authorization |
| Companion misuse | Require explicit time-limited pairing, authenticated encrypted sessions, scoped roots and revocation | Revoked peer cannot start or resume work |

Keep telemetry off by default. Explain network access before first use. Require explicit recipient selection for email. Separate update verification from transfer credentials. Review dependency licenses and release provenance before distribution.

## Reporting security issues

Follow the [security reporting instructions](../SECURITY.md) to contact the maintainer privately. Keep credentials, private paths, exploit details and raw user logs out of public issues. Public bug reports should use synthetic reproductions.
