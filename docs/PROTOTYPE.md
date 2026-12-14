# Syncoba prototype review · 0.4

[Download the HTML prototype](../prototype/Syncoba.html) using GitHub’s Download raw file button. Open the saved file in a desktop browser. It is self-contained. The logo is embedded. No server, installation, actual account or filesystem access is required. Export sample report creates a UTF-8 CSV download on request.

## Compare Activity designs

Open the file to start at 65% of a simulated 32.4 GB copy. Choose A (pixel grids), B (particle stream), or C (combined). Press Play or drag the slider. Switching views preserves the current position. Choose Move or Backup with three destinations to compare the same scenarios. Reset to 65% pauses the animation. Reduced motion freezes travelling particles.

Back to Home opens the full prototype. Copy, Move and Back up also have the A/B/C switch during an active run. The footer reopens the separate comparison without adding sample runs to History. Only a run started on Home creates a report.

## Walkthrough

1. Open **Settings → Try empty Home**. Pick a source and a destination. The picker uses fixed sample folders. Cancel to check that the previous choice survives.
2. Select the operation, then **Help me choose**. Compare Backup and Sync using Add, Edit and Delete. Check that the direction and consequences are clear.
3. Choose **Back up**, use **Add destination** for Travel SSD and Google Drive, and click **Ready** to inspect the sample checks. Enable verification under Options and start the backup.
4. In Activity, disconnect just one destination. Choose **Simulate completion** to finish running legs. Reconnect the offline target, pause and resume it, then simulate completion again. Check History, export a sample report and preview restore.
5. Try Mirror and cancel the removal preview. Switch to Sync and choose a conflict resolution. Try scheduled backup and trigger it from Activity. Switch to dark mode and inspect the same states.
6. Reset demo clears in-memory state. The accelerated clock, rates, device information and checks are illustrative. Watching represents a resting state.

## Activity, cloud and report review

- Use **Connect cloud storage** in Connections or either picker. Google Drive is preconnected. Add a sample OneDrive, Dropbox or Amazon S3 location. No credentials or actual provider requests are involved. Cloud locations can be sources or destinations.
- Copy and Back up allow several destinations. Review the selected Activity design and independent destination controls. Simulate disconnection, complete the active work, then reconnect. The overall result must wait for every destination.
- Move uses one destination. Review the source and target before confirming. The two containers represent selected data left at the source and verified data moved, excluding unrelated disk contents. Pause freezes both. A stopped move retains previously completed work.
- History → Export CSV explains the fields and how to import the report into Excel or Google Sheets. A row represents a destination in a sample run.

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

Additional state checks covered three destinations with a disconnected cloud leg, Move container levels before and after pause, and CSV parsing with three destination rows. Real cloud access and spreadsheet applications were not tested.
