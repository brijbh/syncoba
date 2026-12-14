# Errors and remediation

Attach a stable code, operation, affected destination, safe explanation, saved progress, next action and optional sanitized diagnostics. Group repeated failures by cause. Retry only affected items.

| Code | Message | Recovery |
|---|---|---|
| LOC-01 | The source is unavailable. | Reconnect and confirm the original identity. Suspend removals. |
| LOC-02 | These folders overlap. | Choose a separate target and recheck. |
| LOC-03 | Two names map to the same file. | Preview a rename or exclude one item. |
| NET-01 | Connection lost. Progress saved. | Retry with backoff and resume valid checkpoints. |
| NET-02 | The server identity changed. | Stop and verify the new fingerprint independently. |
| AUTH-01 | Sign-in expired. | Reauthorize the selected account and recheck scope. |
| AUTH-02 | Access denied. | Show affected path and required permission. Select an accessible location. |
| CAP-01 | There is insufficient space. | Pause this leg. Free space or revise the plan. |
| CAP-02 | Provider request limit reached. | Honor the retry interval and reduce concurrency. |
| FILE-01 | A file is still changing or locked. | Retry after it settles, then list it for review. |
| FILE-02 | Both copies have changed. | Preserve both and ask for a resolution. |
| DATA-01 | Verification failed. | Preserve the prior copy, retry the affected data and recheck. |
| DATA-02 | Requested verification is unavailable. | Offer read-back or record an incomplete check. |
| JOB-01 | The saved plan is out of date. | Recalculate and review changed consequences. |
| JOB-02 | Progress could not be saved. | Pause publication and recover local storage before continuing. |
| REPORT-01 | Report delivery failed. | Keep the local result and retry only delivery. |

Example for a disconnected drive — “Archive SSD is offline. 42 GB saved. Backup to Server is still running. Reconnect Archive SSD to resume.”
