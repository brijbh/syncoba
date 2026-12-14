# Copy algorithms · design discussion

The planner chooses a strategy per file and route. A job can use several strategies. These candidates need measurements before defaults are frozen.

## 1. Decide what work is necessary

Enumerate incrementally. Build an on-disk manifest with stable source identifiers, versions, relative paths, sizes and planned output keys. Apply each target’s case and normalization rules before reserving paths. Keep source identity separate from the display name. A missing scan result means unknown.

For duplicate analysis group candidates by length first. Hash equal-length candidates only when needed. Compare reliable full-content digests or read back the content. Expose duplicates by group and keep intended folder placements by default. Identical names alone prove nothing. Count savings only for a proposed omitted write, never subtract from source selection totals. Do not apply duplicate skipping to Move without a verified receipt for each required destination.

## 2. Pick how to copy

| Workload | Candidate | Decision rule |
|---|---|---|
| New local file | Native copy into a temporary sibling | Prefer when it preserves required metadata and cancellation semantics. Benchmark against buffered streaming. |
| Many small files | Pipelined enumeration and bounded file workers | Limit by physical destination and cap open handles. Reduce concurrency if queue latency rises. |
| Large sequential files | Buffered streaming with durable range checkpoints | Record completed ranges only when durable. Resume only after confirming the source version and staged data. |
| Existing similar remote file | Rolling checksum plus strong block matching | Use only if remote signatures and reconstruction are available and saved traffic justifies both scans. Verify reconstructed content. |
| Provider upload | Provider multipart or resumable session | Persist session IDs and confirmed parts. Reconcile remote state after interruption. |
| Same provider | Server-side copy | Check account boundaries, version guarantees and verification support first. |

## 3. Schedule by bottleneck

For several inputs feeding one disk, use independent readers with a common byte budget and a shared writer limit. Rotate fairly among ready inputs. Begin conservatively and measure throughput, queue delay and memory before increasing parallel work. If a source stalls, let other sources consume its unused budget.

For one input feeding several outputs, share immutable chunks while consumers keep pace. Bound each queue. Let a slow destination resume by reopening the same stable version or use an explicitly budgeted spool. If neither is possible, apply backpressure and explain why. Never buffer an entire large file to accommodate a slow branch.

## 4. Publish and verify

Flush and verify staged output, publish under the planned identity, confirm final version and persist a receipt. Track copied bytes, verified bytes and source removals separately. Apply the [Move rules](DATA-INTEGRITY.md) even when a native fast path is available. A hash computed only while reading the source cannot prove that the destination stored the bytes correctly.

## 5. Benchmark before choosing defaults

Compare native and buffered copying on the same hardware using identical durability and verification settings. Sweep 1, 2, 4 and 8 workers and 1, 4 and 16 MiB buffers under a fixed global budget. Include one large file, many tiny files, mixed sizes, a changed large file and a throttled cloud destination. Measure wall time through verification, useful bytes per second, memory, CPU, retries and bytes replayed after a forced restart. Disqualify any strategy that fails integrity, cancellation or recovery tests. See [performance fixtures](PERFORMANCE.md).

### Technical references

- [Windows CopyFile2](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-copyfile2)
- [The rsync algorithm](https://rsync.samba.org/tech_report/)
- [Amazon S3 multipart uploads](https://docs.aws.amazon.com/AmazonS3/latest/userguide/mpuoverview.html)

## Automatic route evaluation · R20

Agreed goal: evaluate the best available transfer rate when the task and locations are selected. The following mechanics are proposals.

1. **During setup** inspect endpoint capabilities, physical drive relationships where known, workload mix, network state and recent measurements for the same route. Invalidate results when endpoint identity, path, operation, policy or connection changes. Show “Estimating” or “Measure at start” when evidence is missing. Never invent a rate from advertised link speed.
2. **Before Start** offer an explicit Test now for a fresh measurement. Disclose temporary storage, traffic, cloud cost and cleanup. Use only job-owned, uniquely created scratch paths where supported. Treat cached or short samples as estimates. Never overwrite existing names, move originals or silently upload user content. For Compare and Verify use read-only checks. If probes are prohibited, use estimates and normal work.
3. **After authorization** start with conservative resource limits. Measure useful committed bytes per second and files per second on real work, separately from hashing, retries and metadata overhead. Use representative work already in the job. Skip dedicated tests for short jobs. Compare like-sized batches, one tuning variable at a time.
4. **While running** select the least resource-intensive configuration near the best sustained performance. Back off on latency, provider throttling, errors or memory pressure. Re-evaluate after reconnect and workload changes. Limit combined activity at shared disks and links. Track service per leg so a slow destination cannot starve another.
5. **Report** actual rates, elapsed time through verification, selected profile, effective bottleneck if known and whether a limit was active. Never use a benchmark result as a hard ceiling or a promise.

Proposed Options: Auto (default), Maximum, Background and Custom. Custom can limit aggregate bytes per second, per-target bandwidth and concurrent work. Explicit caps, memory budgets, integrity checks and removal gates apply to every mode. Preserve read-only operation semantics.

Reference: [FastCopy manual](https://fastcopy.jp/help/fastcopy_eng.htm), especially device selection, I/O settings and speed control. Treat implementation parameters as benchmark candidates.
