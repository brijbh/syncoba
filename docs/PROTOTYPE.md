# Syncoba prototype review · 0.7

[Download the HTML prototype](../prototype/Syncoba.html) using GitHub’s Download raw file button. Open the saved file in a desktop browser. It is self-contained. The logo is embedded. No server, installation, actual account or filesystem access is required. Export sample report creates a UTF-8 CSV download on request.

## Activity preview

The file opens on Home. Select Activity preview in the footer for a simulated backup to Server, Travel SSD and Google Drive. The initial snapshot shows 78%, 92% and 25%. Pause or scrub the timeline, switch to Copy or Move, or reset to the approved snapshot. The timeline is an accelerated demonstration. Rates and counts are examples. Reduced motion disables moving packets and initial autoplay.

Use Back to Home to configure a run. Its Activity view uses the same visualization for Copy, Back up and Move. Pause or disconnect one destination in its own panel. The footer reopens the standalone preview. Only runs started from Home create reports.

## Walkthrough

1. Open **Settings → Try empty Home**. Pick a source and a destination. The picker uses fixed sample folders. Cancel to check that the previous choice survives.
2. Select the operation, then **Help me choose**. Compare Backup and Sync using Add, Edit and Delete. Check that the direction and consequences are clear.
3. Choose **Back up**, use **Add destination** for Travel SSD and Google Drive, and click **Ready** to inspect the sample checks. Enable verification under Options and start the backup.
4. In Activity, disconnect just one destination. Choose **Simulate completion** to finish running legs. Reconnect the offline target, pause and resume it, then simulate completion again. Check History, export a sample report and preview restore.
5. Try Mirror and cancel the removal preview. Switch to Sync and choose a conflict resolution. Try scheduled backup and trigger it from Activity. Open Settings → Appearance and compare all four themes. The selection applies immediately. Browser storage availability determines whether the preference survives reload.
6. Reset demo clears in-memory state. The accelerated clock, rates, device information and checks are illustrative. Watching represents a resting state.

## Activity, cloud and report review

- Use **Connect cloud storage** in Connections or either picker. Google Drive is preconnected. Add a sample OneDrive, Dropbox or Amazon S3 location. No credentials or actual provider requests are involved. Cloud locations can be sources or destinations.
- Copy and Back up allow several destinations. Review the curved branches and independent destination controls. Simulate disconnection, complete the active work, then reconnect. The overall result must wait for every destination.
- Try Copy, Move and Sync with one or several sources or destinations. For Move, type MOVE and explicitly confirm. Configured Move runs simulate whole-job verification. The separate animation preview illustrates per-file removal.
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
| License | [GPL-3.0-only](../LICENSE) for the desktop application and prototype. Review redistributed dependencies before release. |

The home direction and brand are approved. Remaining interaction proposals require product-owner review. See the [decision register](DECISIONS.md) for the full list.

Additional state checks covered three destinations with a disconnected cloud leg, Move container levels before and after pause, and CSV parsing with three destination rows. Real cloud access and spreadsheet applications were not tested.

The layout controls, typed checkpoint and reports are simulated. A consolidated run divides the fixed sample size equally across its input folders. Native authorization, durable verification, real peer reconciliation and source deletion require engine implementation and tests.
