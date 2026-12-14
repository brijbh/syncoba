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

## How to add a failure

Use one central catalog for user messages, support lookup and future machine-readable results. Assign a stable category and number. Never recycle retired codes. Translate provider errors at the connector boundary. Preserve a redacted cause and retry classification separately from localized prose. Never use translated text to drive recovery.

Include the affected item or destination, impact on originals, confirmed progress, action label, retry conditions, success check and a fallback if the action fails. Offer automatic retry only for transient operations safe to repeat. Avoid generic permission escalation or bypassing identity checks. If a cause is unknown, preserve the original and provide a sanitized diagnostic reference.

### Example · CAP-01

**The archive drive needs 8 GB more space.** The original files are safe. The second destination is still copying.

1. Free at least 8 GB on the archive drive or choose another destination.
2. Select **Check space again**. A different destination requires a fresh preview.
3. When the check passes, select **Resume** and confirm progress advances.

If the warning persists, check the account quota or ask the storage owner to review it. This is proposed product copy, with illustrative amounts.

### Proposed coverage checks

- Trigger each mapped failure in a disposable fixture. Confirm the code is searchable and the recommended action resolves the simulated cause or clearly identifies who can.
- Confirm that a failed retry leaves completed work and originals intact. Repeated notices should share one incident count.
- For an unexpected failure use **SYS-01**. Pause the affected work, identify the last confirmed state, offer sanitized diagnostics and avoid unsupported claims about recovery.
- For review, count cases resolved automatically, resolved by a user following the guide, requiring an administrator or provider, and requiring a code fix. Track these separately so the self-service goal can be measured without collecting user telemetry.
