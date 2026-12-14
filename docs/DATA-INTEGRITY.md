# Data integrity and recovery

## Invariants

1. Never infer a deletion from a failed listing, missing mount, changed drive identity or inaccessible source. Recheck identity before publishing or deleting.
2. Keep the last good destination until replacement is ready. Prefer atomic publication. For providers without atomic replacement, retain a recovery version or block the operation if the requested guarantee cannot be met.
3. Bind checkpoints to source identity, size, version and destination upload ID. Recheck before resume and after read. Discard invalid ranges and requeue changed files. Distinguish unstable input from corruption.
4. A Move requires content verification, a durable destination commit and a final source identity check before removal. On uncertainty leave the original and report partial completion.
5. Backup retains destination-only items. Preserve independent target edits or raise a conflict. For two-way sync use a last-common baseline. Missing baseline requires a fresh comparison. Never guess which side deleted a file.
6. After a crash between publish and journal commit, inspect final content before retransmission. Only clean up temporary files proven to belong to the job.

## Verification proposals

| Level | Evidence | Report |
|---|---|---|
| Basic | Transfer response and size | Delivered, size checked |
| Standard | Size, available metadata and compatible provider checksums | List checks actually completed |
| Full | Compare content digests over the same bytes on both sides | Verified, mismatch or unavailable |
| Audit | Independently enumerate the selected scope, then verify contents | Missing, extra, changed, unreadable and excluded entries |

A timestamp or multipart identifier alone cannot establish content equality. A requested full check that cannot run stays incomplete. Offer explicit read-back with cost disclosure. Limit mismatch retries and isolate persistent failures.

## Restore

Keep history outside watched roots. Index original path, run, destination, time and available digest. Preview restore to an alternate path by default. Check capacity and verify restored content before offering replacement. Retention duration and size budgets await approval. Preserve history during failed runs and show which versions would expire before changing retention.
