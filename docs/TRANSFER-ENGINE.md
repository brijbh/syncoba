# Transfer planning and execution

## Preflight

Resolve physical identities, normalize names according to the destination, detect case and Unicode collisions, unsupported metadata, reserved names, path limits, inaccessible items and overlapping roots. Treat links as leaves by default. Never traverse outside an authorized root. Check authentication, network reachability, write capability, quota and free space including staging and retained versions. Pure comparisons make no writes. Unknown capacity requires explicit disclosure. An incomplete scan blocks deletion.

See the [copy algorithm discussion](COPY-STRATEGY.md) for consolidation, multi-target verification and benchmark proposals.

## Route selection

Rank candidates first by required correctness and access constraints, then by expected completion time, cost and resource use.

| Situation | Preferred candidate | Fallback |
|---|---|---|
| Same host | Native copy with staged publication | Buffered stream |
| Supported provider pair | Authorized server-side copy | Disclosed relay via this device |
| Large remote file | Ranged or multipart resume with stable source identity | Restart affected file |
| Many small entries | Paged enumeration and bounded parallel batches | Reduce concurrency on latency or throttling |
| Modified large content | Delta transfer with trusted block signatures | Verified whole-file copy |
| Many sources, one volume | Fair per-source queues sharing a destination write limit | Serialize on contention |
| One source, many targets | Independent queues, optional bounded shared reads | Reopen the same stable source version per leg |

Use compression only when negotiated and beneficial. Show relay costs and staging requirements before approval. Revalidate if a fallback changes the user-approved route, cost or guarantees.

## Execution

Each leg moves through checking, planning, transferring, verifying when requested, and a terminal outcome. Paused, waiting for connection and needs attention retain checkpoints. A lease permits one writer per target item. Write to a job-owned temporary name, verify, recheck destination expectations, publish and journal. See [integrity rules](DATA-INTEGRITY.md).

Batch bursts with a maximum wait to avoid starvation. On watcher overflow schedule a full reconciliation. Collapse repeated schedule triggers into one pending pass. Use bounded exponential retry with jitter for transient failures. Stop automatic retries for changed identity, revoked credentials, unresolved conflicts or unsafe disk conditions.

Report unique selected bytes separately from destination work. For 100 GB copied to two empty targets, the source is 100 GB and the plan has 200 GB of destination writes. Retries affect traffic counters only. Show indeterminate progress while totals are unknown.
