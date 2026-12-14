# Syncoba programming constitution

These rules apply to human contributors and coding agents. Start with the [requirements](docs/PRD.md) and [decision register](docs/DECISIONS.md). The current phase is design review.

See [governance](GOVERNANCE.md) for proposing changes and [contributor credits](CONTRIBUTORS.md) for attribution. Report sensitive concerns [privately](SECURITY.md).

## 1. Make the code easy to understand

Give each module one job and an explicit interface. A reader should be able to follow a transfer from selection to planning, execution, verification and reporting. Keep policy decisions in the core. Put platform and provider differences behind adapters. Extract a helper when it names a meaningful operation or isolates a side effect. Avoid splitting a simple operation into files that must always be read together.

Use domain language consistently. A **job** is a saved intention, a **run** is one attempt to execute it, and a **destination** has its own progress and result. Use names that communicate intent and units, such as `verified_bytes`, `retry_delay_seconds`, `destination_version` and `can_remove_original`. Use verbs for actions and questions for predicates. Distinguish bytes read, sent, committed and verified.

## 2. Write comments for the next maintainer

Give every substantive module a short orientation covering purpose, ownership and dependencies. Document public functions with inputs, outputs, units, side effects, failure modes, cancellation and retry behavior where relevant. Include usage examples for non-obvious interfaces. Explain unusual constraints, why a particular algorithm was chosen, which assumptions it depends on and what could go wrong if someone changed it.

Comment freely around concurrency, locks, platform workarounds, recovery boundaries and destructive actions. For example:

```rust
// A resumed job can find a new file at the original path.
// Match its identity and version to the verified transfer before removal.
// If either changed, keep the file and ask the user to review it.
```

Keep comments and examples current in the same change as the behavior. If a comment has to decode a cryptic name, improve the name too.

## 3. Make failures recoverable

Map every user-visible failure to a stable, searchable [error code](docs/ERROR-CATALOG.md). Preserve the underlying cause for sanitized diagnostics. Reuse the same code for the same recovery action across platforms. Distinguish pause, cancellation and ordinary skips from failures.

Recover automatically when a retry is safe. Otherwise explain what happened, what was saved, the smallest safe action and how to confirm the fix. Provide an escalation path for provider outages, administrator-only actions and software defects. Each new error needs a documented example and a reproducible test.

## 4. Protect the user's files

Keep plans separate from writes. Revalidate changed paths, identities and authorizations. Never interpret an inaccessible source as an empty folder. Stage replacements and reconcile interrupted commits. For Move, enforce the [removal rules](docs/DATA-INTEGRITY.md) in the engine, including all required destinations. Test what happens if the process stops between any two irreversible steps.

Retries must be safe to repeat. Persist checkpoints before claiming progress is recoverable. Isolate failures by destination. Keep queues, parallel work, memory, logs and retries bounded. Honor pause and cancellation during scanning and verification too.

## 5. Keep the transfer engine reusable

The engine must run without an application window. Translate UI choices into typed requests, expose progress as structured events and return machine-readable results. Keep UI text, dialogs, account prompts and animations in the caller. See [architecture](docs/ARCHITECTURE.md) for the proposed boundary. A public SDK, external API and third-party plug-in loader are future decisions.

## 6. Test, explain and review each change

- Link the requirement, describe the behavior and give reviewers a short way to reproduce it.
- Check the ordinary case and relevant failures, including interruption, retry, changed input and incompatible capabilities. Add a regression case for each fixed defect.
- Use disposable fixtures. Check final content and the safety of untouched files. Verify that each user-facing error points to a working recovery path.
- Review dependency necessity, maintenance, licensing and platform support. Record measurements for performance claims.
- Keep credentials and private file information out of examples and diagnostics. Review keyboard operation, readable status and reduced motion for UI changes.
- Update the [plain-language guide](docs/QUICK-START.md), error catalog and matching acceptance cases alongside behavior changes. Record checks performed and remaining gaps.
