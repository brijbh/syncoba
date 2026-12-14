# Development plan and release gates

Current phase — design and specification. The owner approves the product baseline before autonomous application implementation.

| Milestone | Deliverable | Exit evidence |
|---|---|---|
| M0 · Freeze | Remaining screens, simulated clickable prototype, release scope and policy decisions | Owner records approved revision in the decision register |
| M1 · Local safety | Isolated inventory, read-only comparison, preflight and job journal | Collision, root escape and stale approval tests |
| M2 · First transfer | Local staged copy, recovery, validation, reporting and accessible progress | Crash-window and digest evidence |
| M3 · Remote backup | SFTP, independent destinations, continuous monitoring and history | Offline target resumes, second target continues, restore succeeds |
| M4 · Broader operations | Approved provider, scheduling, sync, move and mirror capabilities | Capability matrix and destructive-action suite for each supported combination |
| M5 · Candidate | Platform packages, accessibility and security reviews, benchmarks | Reproducible build instructions, checksum manifest, tested upgrade and uninstall |
| M6 · Owner test | Versioned candidate, limitations and acceptance script | Owner feedback, fixes and explicit release decision |

## Working agreement

After freeze, break work into reviewable changes linked to requirement IDs. Record completed checks, open risks and next actions with each change. Independent review covers data loss, security, accessibility and performance. Resolve routine defects within scope. Escalate changes to user-visible semantics, permissions, cost or approved scope.

## Distribution proposal

Run isolated CI across Windows, macOS and Linux for supported targets. Test clean install, upgrade with saved jobs, interrupted migration, rollback and uninstall with optional settings removal. Preserve user data and history. Require package provenance and signature verification for automated updates. Package the [GPLv3 license](../LICENSE), make the corresponding source available for each distributed desktop build and review compatibility and notices for redistributed components before release. Publishing packages, initiating real transfers and connecting personal accounts require separate authorization.

## Engineering review

Apply the [programming constitution](../CONTRIBUTING.md) at every milestone. Include recovery tests, documentation updates and evidence for performance claims in the change review. Exercise the engine from a headless test harness before coupling it to desktop controls.
