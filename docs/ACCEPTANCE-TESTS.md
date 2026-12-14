# Acceptance suite · design baseline

All cases are **planned**. Start with synthetic data in isolated roots, a separate test account and known fixture digests. Capture OS, connector, build SHA, settings, observed result, logs with secrets removed and before/after inventories. Use passed, failed, blocked or untested.

| Case | Requirement | Exercise | Expected evidence |
|---|---|---|---|
| AT01 | R01 | Switch Copy → Back up → Sync with locations selected. | Grammar, CTA, direction and deletion explanation agree. Examples perform zero writes. |
| AT02 | R02 | Drop two folders, paste a path, cancel picker and add overlapping target. | Selection survives cancel. Resolved paths shown. Overlap blocked. |
| AT03 | R03 | Run all four local/remote pairings, then a cloud relay. | Each supported route is disclosed and correct. Unsupported routes give a reason before transfer. |
| AT04 | R04 | Disconnect network, revoke write access, simulate full disk and introduce case collisions. | Correct per-target errors, local-only paths work offline, zero unintended writes. |
| AT05 | R05 | Change target during a delayed scan and after preview approval. | Old response ignored. Old approval cannot start revised destructive work. |
| AT06 | R06 | Run the operation scenarios below. | Final inventories match each contract. |
| AT07 | R07 | Copy to two targets, unplug one, attach wrong volume then reconnect original. | Healthy leg completes once. Wrong volume refused. Only pending work resumes. |
| AT08 | R08 | Execute [benchmark fixtures](PERFORMANCE.md) under load. | Record budgets, responsiveness and independent completion. |
| AT09 | R09 | Pause, restart, resume, interrupt in flight and crash immediately after publication. | User pause persists. Recovery reconciles output, retains complete files and invalidates stale checkpoints. |
| AT10 | R10 | Burst edits, overflow the watcher, sleep through a schedule and reconnect. | Eventual inventory matches. No duplicate writer or overlapping run. |
| AT11 | R11 | Change one byte without changing size and request Full. Disable remote hashing. | Corruption detected by digest or authorized read-back. Unsupported full checks stay incomplete. |
| AT12 | R12 | Transfer 100 GB to two empty targets with retries. | Show 100 GB selected and 200 GB planned writes. Replays do not inflate completion. |
| AT13 | R13 | Export mixed results, then simulate failed email delivery. | Counts reconcile, opt-in enforced, no secrets disclosed and retry sends only the report. |
| AT14 | R14 | Replace a file twice, restore the earlier version elsewhere. | Restored digest matches the chosen version. Current copy stays intact. |
| AT15 | R15 | Change host key, revoke pairing, swap a link outside scope and inspect diagnostics. | Access blocked, no escaped writes, no secrets in logs or reports. |
| AT16 | R16 | Switch among all four themes during a run, reopen the app and check saved appearance. Complete setup using keyboard and screen reader at 200% zoom and reduced motion. | Progress preserved, preferred theme restored when storage is available. Full controls reachable, focus restored, statuses announced without color dependence. |
| AT17 | R17 | Map three sources of 10, 30 and 60 GB into three folders on one volume. Disconnect the largest after the first two finish. | Plan for 100 GB before overhead. Show 40% delivered and resume only outstanding work. Reject alias overlaps and insufficient combined space. |
| AT18 | R18 | Try equal-size different bytes, identical bytes under distinct names, case-only collisions and a file changed after scanning. | Preserve distinct content. Count verified savings only where the user approves a skip. Revalidate the retained copy. |
| AT19 | R19 | Move to three targets. Corrupt one copy, disconnect a verified target and interrupt cleanup on retry. | Required receipts gate removal. Preserve unverified originals. Recover the cleanup journal without removing new files or duplicating completed deliveries. |
| AT20 | R20 | Try a short local copy, a mixed-size job, a shared network link and a throttled cloud leg. Change target mid-check and interrupt a diagnostic. | Discard stale measurements. No preapproval writes or billable probes. Keep short jobs moving, honor caps, retune on contention, remove only owned test data and report uncertainty. Verification and Move rules remain enforced. |
| AT21 | R21 | Try blank, lowercase, trailing spaces, Enter alone, cancellation, replay and changed endpoint identity. Repeat with remote input, removable output and cloud. | Only exact MOVE plus explicit confirmation authorizes the reviewed plan. Native calls without approval fail closed. New runs and restart cleanup re-prompt. |
| AT22 | R22 | Exercise all nine layout and operation combinations. Interrupt one branch, edit the same hub file on two peers and try same-named sources. | No silent overwrite or sync echo. Required Move receipts gate removal. Mappings survive retry and appear individually in reports. |

## AT06 · operation fixtures

Reset both roots before each case. Start with source A and destination-only B.

- Copy A then change the original. The copy retains its original bytes and B remains.
- Move A with forced verification failure. Source survives. On a verified repeat only the selected original is removed.
- Back up A, edit A and run again. Delete source A and repeat. Destination retains the updated A and B.
- Mirror after preview. B appears on the removal list. Cancel leaves B untouched. An incomplete source scan also protects B. An approved complete run removes B.
- Sync an established common A. Edit on both sides while offline. Preserve both versions pending resolution. Test a separate one-sided deletion with the approved policy.
- Compare and Verify modified fixtures. Both produce read-only reports. Compare lists differences and Verify records actual evidence.

## Owner acceptance

Deliver a build identifier, install and uninstall instructions, known issues and results by platform. First run a small disposable Windows-to-Linux backup. Observe create, edit, delete, network recovery and restore before authorizing real data.
