# Syncoba prototype review · 0.2

[Download the HTML prototype](../prototype/Syncoba.html) using GitHub’s Download raw file button. Open the saved file in a desktop browser. It is self-contained. The logo is embedded. No server, installation, actual account or filesystem access is required. Export sample report creates a JSON download on request.

## Walkthrough

1. Open **Settings → Try empty Home**. Pick a source and a destination. The picker uses fixed sample folders. Cancel to check that the previous choice survives.
2. Select the operation, then **Help me choose**. Compare Backup and Sync using Add, Edit and Delete. Check that the direction and consequences are clear.
3. Choose **Back up**, add Travel SSD with **+**, and click **Ready** to inspect the sample checks. Enable verification under Options and start the backup.
4. In Activity, disconnect just one destination. Choose **Simulate completion** to finish running legs. Reconnect the offline target, pause and resume it, then simulate completion again. Check History, export a sample report and preview restore.
5. Try Mirror and cancel the removal preview. Switch to Sync and choose a conflict resolution. Try scheduled backup and trigger it from Activity. Switch to dark mode and inspect the same states.
6. Reset demo clears in-memory state. The accelerated clock, rates, device information and checks are illustrative. Watching represents a resting state.

## Review boundaries

The prototype covers the main paths through Home, Activity, Connections, History, Settings and the associated dialogs. The detailed file tree, multi-selection, real authentication, companion pairing, operating system tray, detachable monitor, email delivery, live events and durable restart recovery remain design or engineering work. The preview supports one active sample job at a time.

Node state tests with a minimal document stub exercised all seven operations, generated button handler syntax, interrupted fan-out, independent completion, pause and resume, repeat setup, mirror confirmation and stop. Browser layout, keyboard navigation, screen readers and native builds remain unverified. No production transfer tests have run.

## Proposed freeze package

| Decision | Recommendation |
|---|---|
| First owner build | Windows desktop, local and external drives, mounted shares and SFTP in both roles. Include one-to-many Copy and Backup, Compare, Verify and continuous backup. |
| Later scope | Move, Mirror and Sync after destructive-action tests. Cloud connectors, additional desktop OS builds, companion, schedules and email follow. Retain these designs in the prototype. |
| Defaults | Preserve destination-only files, prompt on independent target edits, require a fresh destructive preview, and provide optional version retention with capacity checks. |
| Operation | User-session tray with optional login startup. Explicit pause survives restart. Leave Git operations independent. |
| Architecture | Tauri, Rust, React, TypeScript and SQLite. Evaluate connectors with disposable endpoints. |
| License | Owner choice pending. Review redistribution requirements before release. |

The home direction and brand are approved. Remaining interaction proposals require product-owner review. See the [decision register](DECISIONS.md) for the full list.
