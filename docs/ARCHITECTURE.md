# Proposed architecture

A Tauri desktop shell hosts React and TypeScript views. A Rust core owns filesystem and connector access. SQLite persists local job state. Evaluate mature transfer engines against the [transfer contract](TRANSFER-ENGINE.md) before selecting one. The design does not require a central account.

## Component boundaries

| Component | Responsibility |
|---|---|
| Desktop UI | Submit typed intentions, display paged results and subscribe to throttled state changes. |
| Job coordinator | Own job revisions, schedules, worker leases, cancellation and recovery. |
| Planner | Resolve paths and endpoint capabilities, compare inventories and bind approval to a revision. |
| Connector | Expose typed list, read, stage, commit and verification operations. Return capability and retry metadata. |
| Transfer workers | Execute bounded tasks per destination and checkpoint durable progress. |
| Watcher | Coalesce events, mark dirty roots on overflow and request reconciliation. |
| Reporter | Derive summaries from committed outcomes, export and deliver with separate permissions. |

## Persistence and restart

Store endpoint IDs and secret-store references, job revisions, run IDs, destination legs, indexed inventory pages, file fingerprints, verified ranges, conflicts, outcomes and report delivery attempts. A unique key on run, destination and relative path prevents duplicate work. Serialize overlapping writers by canonical endpoint and path. Use transactions for lease changes and progress. On restart reclaim stale leases and reconcile staged or already committed output before retrying.

The UI may reconnect to a running coordinator. Decide tray versus service lifecycle before implementation. Exit must disclose running jobs. Persist pause and stop intent. A companion may supply remote events, hashing and direct transfer only after explicit pairing. Standard connectors remain independently usable.

## Reuse boundary

A desktop caller supplies a typed request with authorized roots, operation, mappings, limits and verification policy. Planning returns an inspectable plan with a revision and required approvals. Execution accepts the approved revision and emits structured events keyed by run and destination. The caller may request pause, resume or cancellation. Final results distinguish delivery, verification and cleanup.

The core depends on small capability interfaces for storage, checkpoints and access to scoped credentials. Implementations translate platform-specific behavior. Callers cannot bypass safety policies through an alternate UI. Keep Tauri types, webview handles and dialog calls outside the core. A headless test must be able to create a plan, execute on disposable storage, interrupt, resume and inspect results without loading a desktop runtime.

An external library or CLI can later adapt this boundary. Decide public API stability, serialization versions and packaging when an external consumer exists.

## Presentation layer

Follow the [production UI library baseline](UI-DESIGN-SYSTEM.md). Use React Aria Components, CSS Modules, shared theme tokens, bundled Inter and JetBrains Mono fonts, and Lucide React icons. Keep progress rendering separate from execution. Verify visual consistency against the approved prototype using simulated events.
