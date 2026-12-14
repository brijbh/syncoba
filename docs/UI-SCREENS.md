# Screen inventory

## Approved Home · variation 3

![Backup setup with sentence controls on the left and a one-way backup explanation on the right](assets/home.png)

Public mockup with sample locations and illustrative counts. The approved decision covers layout and visual direction. Refine the destination edit message to “Edits on Server do not go back to Laptop. A later backup may replace them.” Explain the configured retention rule alongside it.

## Remaining design review

| Screen or state | What the user must see and do |
|---|---|
| Empty home | Choose an operation, drop files or get help. Explain what is missing before Start. |
| Operation menu | Read plain-language consequences and try add/edit/delete examples. |
| Dual-pane picker | Browse local, saved and remote endpoints, paste paths, inspect selections and resolve collisions. |
| Multiple destinations | Add and remove targets, read route and independent health, see aggregate transfer volume. |
| Preflight | Inspect checks, unknowns, warnings, action counts, exclusions and any deletion preview. |
| Activity | See overall progress and per-target throughput, estimates, remaining bytes, retries, pause and stop. |
| Watching | Show last good run, pending changes, connection health and next scan. |
| Compact monitor | Follow a job, pause or return to Activity. Closing monitor leaves the job visible in Activity. |
| Connections | Test, save, pair, reconnect or revoke access. Show permissions and companion benefits. |
| Interruption | Explain retained progress, next retry, affected endpoint and manual recovery. |
| Conflict | Compare timestamps, paths and available hashes. Choose an outcome and inspect its scope. |
| Completion | Separate delivery, verification and reporting outcomes. Retry failures or export a report. |
| History and restore | Filter runs, open reports, repeat with new checks, preview and restore older versions. |
| Settings | Manage bandwidth, concurrency, startup, notifications, retention, accessibility and privacy. |

Prototype with synthetic data. Review loading, empty, offline, error, keyboard, narrow window and all four appearance themes before freezing the screen set.

[Explore the clickable prototype and review coverage](PROTOTYPE.md). The remaining screens are proposals for review.

## Approved Activity · Option C

Show the unique selected size, file count and folder count above the animation. Use a single blue source matrix, a shared junction and curved arrows ending at green destination matrices. Each 10 × 10 grid represents the selected dataset. Report a percentage and rate or connection state next to each destination.

Copy and Back up keep the source full. Move reduces the source only after verified delivery. Pause freezes a branch, disconnection marks it with an amber dashed line, and completion stops its particles. Other destinations proceed independently. Preserve numeric progress and respect reduced-motion preferences. See [interactive preview](PROTOTYPE.md).

## Move review and location selection

Keep the four themes and approved sentence layout. Expose Add source and Add destination for Copy, Move and Sync. Selecting several locations on one side limits the other side to one. Show the complete folder mapping before submission. The Move dialog includes the external-location warning where applicable, original-removal consequences, an accessible plain-text MOVE field, Cancel and a disabled-until-valid Confirm move button. Use [the security contract](SECURITY.md) for authorization.
