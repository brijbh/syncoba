# Product requirements · draft 0.1

These IDs describe intended behavior. The [feature matrix](FEATURE-MATRIX.md) proposes delivery order. The [decision register](DECISIONS.md) identifies approvals. Each requirement has a matching [acceptance case](ACCEPTANCE-TESTS.md).

| ID | User outcome | Required behavior |
|---|---|---|
| R01 | Describe the task | Compose a sentence using operation, source, destinations and timing. Explain consequences before Start. |
| R02 | Select locations | Browse, paste or drop files and folders. Allow multi-selection, saved endpoints and a dual-pane picker. Show the resolved target path. |
| R03 | Cross boundaries | Support local/local, local/remote, remote/local and remote/remote across platforms, including cloud. Show unsupported capabilities and actual data route. |
| R04 | Know readiness | Check identity, network when relevant, permissions, space, quotas, path hazards and compatibility per destination. Show unknowns. |
| R05 | Authorize the plan | Preview creations, replacements, skips, conflicts and removals. Bind approval to the current scope. Start automatically after any pending mandatory checks pass for an authorized job. |
| R06 | Choose semantics | Distinguish Copy, Move, Back up, Mirror, Sync, Compare and Verify. Enforce the rules below. |
| R07 | Fan out | Track each destination separately. Pause, resume, retry or remove an optional leg without repeating completed work elsewhere. |
| R08 | Handle large jobs | Stream discovery, bound memory and active work, select a safe transfer strategy and respond to changing conditions. |
| R09 | Recover | Persist progress. Resume transient failures automatically. User pauses survive restart until explicitly resumed. |
| R10 | Repeat reliably | Support immediate, manual, scheduled, on-connect and continuous operation. Reconcile missed changes and avoid overlapping runs. |
| R11 | Validate | Offer content verification and independent audit. Report evidence by file and destination. Surface unsupported guarantees. |
| R12 | See progress | Show phase, unique source size, remaining work, speed and estimate. Provide expandable details, errors and controls. |
| R13 | Receive a result | Retain history, export a complete report to Desktop or a chosen folder and optionally email a redacted report to configured recipients. |
| R14 | Recover previous content | Support version retention and restore previews. Preserve a recoverable copy before destructive replacement when enabled. |
| R15 | Protect access | Use scoped credentials, authenticated endpoints and explicit pairing. Keep secrets out of reports. |
| R16 | Use the app independently | Keyboard operation, readable status, accessible focus, reduced motion, Regular Light, Regular Dark, Terminal White and Terminal Dark. |
| R17 | Consolidate | Map multiple source roots to individual folders on one destination device. Preview the resolved tree and aggregate space by volume. Preserve the originals. |
| R18 | Review duplicates | Show same-content groups, path conflicts and potential savings separately. Skipping requires an approved rule and a verified retained copy. |
| R19 | Move to multiple targets | Make each selected destination required. Defer removal until all required copies are committed and content-verified under the chosen policy. |
| R20 | Optimize each route automatically | Once operation and endpoints are set, evaluate the route, estimate a sustainable rate and tune during authorized work. Expose speed options, measurement status and limits per destination. |
| R21 | Confirm every Move | Show each resolved path, external storage warning, counts and removal policy. Require exact uppercase `MOVE` and a separate confirmation action. Never remember it across runs. |
| R22 | Select a layout | Copy, Move and Sync each support one-to-one, one-to-many and many-to-one. Validate mappings before any write. |

## Operation contract

| Choice | User-facing promise | Edge behavior proposed for review |
|---|---|---|
| Copy | Make a one-time copy and keep originals. | Ask on conflicting content. No further watching. |
| Move | Remove originals only after verified delivery. | One or multiple required destinations. Retain source if verification fails or source changes. |
| Back up | Send new and changed data one way. Keep destination-only files. | A destination edit never flows back. Protect it before replacing. A missing backup can be recreated on the next scan. |
| Mirror | Make the destination match the selected source within scope. | Preview removals, protect excluded files and abort deletion on incomplete scans. |
| Sync | Apply changes in either direction, including deletions. | Use a shared root for one-to-many and isolated destination subfolders for many-to-one. Conflicts require an explicit resolution or an approved rule. |
| Compare | List differences. | Read-only. Indicate the comparison method. |
| Verify | Check existing copies against originals or a trusted manifest. | Read-only. Offer repair as a separate plan. |

## A complete run

A run ends only when every included leg has an explicit outcome. An authorized partial run identifies omitted destinations. A job with failures cannot display unconditional success. Backup monitoring is a persistent job with discrete runs. Watching and last successful backup are separate status fields.
