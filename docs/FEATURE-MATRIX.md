# Proposed delivery sequence

All entries describe plans. No release scope is frozen.

| Area | First testable slice | Subsequent capability |
|---|---|---|
| Operations | Preview, Copy, Back up, Compare, Verify | Move, Mirror and two-way Sync after destructive-action tests |
| Locations | Local folders, external drives, mounted shares, SFTP | WebDAV, native network connectors, cloud accounts |
| Selection | Files, folders, multiple selections and destination picker | Saved sets, favorites and filter presets |
| Topology | One source to one or several independent destinations | Remote relay and provider-side copy, then evaluate many-source mappings |
| Automation | Manual, immediate, continuous watch and reconciliation | Schedules, on-connect and sleep controls |
| Recovery | Durable queue, file-level restart, content verification | Verified chunk checkpoints and remote delta algorithms |
| Reports | Local history, Desktop HTML report, CSV and JSON | PDF, opt-in email and scheduled summaries |
| Platforms | Windows desktop with Linux SFTP test endpoint | Native macOS and Linux clients, optional paired companion |
| Interaction | Approved home, contextual help, progress, errors, history | Floating monitor, tray controls, expanded assistance and themes |

## Connector contract

Test every supported connector in both roles. Record list/read/write, rename, delete, range read, multipart resume, change feed, hash, available quota, case rules and server-side copy. Unsupported operations stay disabled with a reason. An SMB or NFS mount inherits OS access and failure behavior. A cloud placeholder may need hydration before reading.

Candidates include Google Drive, OneDrive, Dropbox, S3-compatible providers, Azure Blob, Google Cloud Storage and Nextcloud. Provider-specific authorization, quotas, name mapping and costs require individual testing. No provider is certified yet.
