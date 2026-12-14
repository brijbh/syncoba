# Product vision

**A person who can describe a transfer should be able to set it up and understand its consequences.** Syncoba is intended for large collections, long-running jobs and unreliable connections. A photographer copying a shoot to two drives and a developer watching a project folder should both see what is safe to disconnect, what remains and what needs attention.

## Reference journeys

- **Continuous backup** — Back up a Windows development folder to an Ubuntu host whenever files change. Include unsaved-to-Git work already written to disk. Removing a local file retains the backup. Git pull, commit and push remain under the developer's control.
- **Large archive** — Copy a shoot to an external SSD and a remote archive. Unplugging the SSD pauses that destination. The archive continues. Reconnect the correct SSD, resume, verify and export the result.
- **Two working copies** — Preview changes on both computers. Demonstrate deletion propagation before first sync. Preserve conflicting versions until the user resolves them.
- **Remote migration** — Show whether the data passes through this machine, what permissions are needed and whether network usage could incur provider charges.

## Measures of success

A first-time user can predict what happens to a deleted file, select the intended locations and recognize the final result without opening documentation. A returning user can identify the last successful run and the next recovery action from Activity. A failed destination never invalidates a completed one. A large job keeps the desktop usable.

Syncoba Desktop uses [GPL-3.0-only](../LICENSE). Support policy and the initial platform matrix remain open. See [decisions](DECISIONS.md).
