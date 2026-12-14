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

Prototype with synthetic data. Review loading, empty, offline, error, keyboard, narrow window and dark states before freezing the screen set.

[Explore the clickable prototype and review coverage](PROTOTYPE.md). The remaining screens are proposals for review.

## Activity review 0.3

Show one aggregate progress ring and one independently controlled panel per destination for Copy and Back up. Use a labeled Add destination action and expose cloud setup from either picker. Move replaces the ring with two labeled containers tracking verified removals and verified arrivals. Retain numeric amounts for accessibility, honor reduced motion and show the consequence of stopping before removal. See [prototype scenarios](PROTOTYPE.md).

## Activity comparison 0.4 · pending selection

Evaluate three alternatives to the ring and containers. A uses 100 squares per location, B uses a stream between percentage indicators, and C combines the grid and stream. Blue denotes selected source data and green denotes destination progress. The grid shows selected data rather than physical capacity. Move counts only verified moves. Compare identical checkpoints using the [interactive review](PROTOTYPE.md). The initial C selection is a preview default.
