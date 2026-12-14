# Progress, history and reports

Activity shows the current phase, destination health, completed and total bytes, file count, throughput and estimated time. Use “Calculating” until there is sufficient evidence. Keep Pause, Resume and Stop visible. Expand for current paths, skipped entries, retries, active streams, network conditions and diagnostics.

## Report contract

- Identify run, job revision, operation, start and end timestamps with zone, route, sanitized endpoints, exclusions and selected verification level.
- Separate unique selection, planned destination bytes, completed bytes, actual traffic, skipped and failed work. Record per-leg outcomes, elapsed time, interruptions, retry counts, conflicts and checks performed.
- Reconcile every planned item with one terminal state per leg. Verification is an independent field. Record partial, cancelled and unresolved work explicitly.
- Save a summary and paged item details locally. Offer a full export to Desktop or a selected folder. Escape untrusted names in each format. Confirm overwrite and offer a redacted preview.
- Email requires consent for recipients and included fields. Default to counts and outcomes. Track delivery independently. Group continuous jobs into periodic summaries or errors only.

Example — 100 items targeted to two locations. Drive completes 100. Server completes 97, skips two identical items and fails one. Report 200 planned outcomes, 197 transferred, two skipped and one failed. Overall status is partial. Retry the failed Server item only.

## CSV export

Offer CSV as the primary spreadsheet export. Explain the row unit before downloading. The prototype exports one row per destination with UTC times, operation, endpoints, status, percentage, selected GB, verification and conflict outcome. Selected GB repeats for each target. Summing it counts planned destination work, not unique source data. Use UTF-8 with BOM, quote fields, escape embedded quotes and neutralize untrusted formula prefixes.

Excel users can open the file directly or choose Data → From Text/CSV. Google Sheets users choose File → Import → Upload. Include these instructions in the export dialog. A full production report also needs item-level evidence and retry details.
