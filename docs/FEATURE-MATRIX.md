# Proposed delivery sequence

All entries describe plans. No release scope is frozen.

| Area | First testable slice | Subsequent capability |
|---|---|---|
| Operations | Preview, Copy, Back up, Compare, Verify | Move, Mirror and two-way Sync after destructive-action tests |
| Locations | Local folders, external drives, mounted shares, SFTP | WebDAV, native network connectors, cloud accounts |
| Selection | Files, folders, multiple selections and destination picker | Saved sets, favorites and filter presets |
| Topology | One source to one or several independent destinations | Multi-source Copy, multi-destination Move, remote relay and provider-side copy |
| Automation | Manual, immediate, continuous watch and reconciliation | Schedules, on-connect and sleep controls |
| Recovery | Durable queue, file-level restart, content verification | Verified chunk checkpoints and remote delta algorithms |
| Reports | Local history, Desktop HTML report, CSV and JSON | PDF, opt-in email and scheduled summaries |
| Platforms | Windows desktop with Linux SFTP test endpoint | Native macOS and Linux clients, optional paired companion |
| Interaction | Approved home, contextual help, progress, errors, history | Floating monitor, tray controls, expanded assistance and themes |

## Approved capabilities · release timing open

| Operation | Layout | Behavior |
|---|---|---|
| Consolidate with Copy (R17) | Many locations → one computer, several output folders | Keep each source in its own folder by default. Allow editable mappings, aggregate storage checks and independent recovery. |
| Scan for duplicates (R18) | Across selected sources and existing output | Optional content-based scan with potential savings and explicit skip choices. |
| Move to multiple destinations (R19) | One source → several required destinations | Verify every required copy before removing the corresponding originals. |

Additional organization proposals include merging by relative path, grouping by type or date and custom naming rules. Many-to-many jobs remain exploratory. See [copy strategy](COPY-STRATEGY.md).

## Required layouts · R21 and R22

| Operation | One to one | One to many | Many to one |
|---|---|---|---|
| Copy | Duplicate files | Independent outputs | Separate folders per input |
| Move | Verified relocation | Verify every required destination | Verify each source mapping before removal |
| Sync | Two-way pair | Shared hub with conflict review | Separate two-way folder pairs at one hub |

Every Move requires the typed checkpoint. These requirements apply when each operation ships. Release timing remains subject to owner approval.

## Connector contract

Test every supported connector in both roles. Record list/read/write, rename, delete, range read, multipart resume, change feed, hash, available quota, case rules and server-side copy. Unsupported operations stay disabled with a reason. An SMB or NFS mount inherits OS access and failure behavior. A cloud placeholder may need hydration before reading.

Candidates include Google Drive, OneDrive, Dropbox, S3-compatible providers, Azure Blob, Google Cloud Storage and Nextcloud. Provider-specific authorization, quotas, name mapping and costs require individual testing. No provider is certified yet.
