# Performance and stability plan

These are proposed test budgets, with measurements pending. Record OS, build, filesystem, CPU, memory, storage, network, concurrency, encryption and cache state. Run each workload three times. Report median throughput and worst observed resource use.

| Fixture | Measure | Proposed pass criterion |
|---|---|---|
| 1 million small files | Peak worker memory and UI responsiveness | At most 512 MiB worker memory on the reference host, no unbounded event queue |
| 100 GiB single file and 1 TiB mixed collection | Sustained speed and restart cost | At least 75% of equivalent native copy baseline for large sequential local transfers |
| 10,000 changes in a burst | Queue pressure, scans and missed changes | One writer per path, final inventory correct after reconciliation |
| Fast SSD plus throttled remote | Per-leg throughput and memory | Healthy leg completes while the other is stalled |
| Eight-hour interrupted run | Handles, memory, logs and retry rate | Resources stabilize, retries remain bounded, no lost confirmed work |
| Keyboard interaction during scan | Input-to-feedback latency | p95 below 150 ms, pause acknowledged within one second |

Start with conservative concurrency and a shared resource budget. Bound buffers, log sizes, open handles and UI updates. Apply backpressure before starting work. Reduce pressure on disk contention, thermal limits or provider throttling. Never claim speed improvements without a comparable baseline.

Run first on disposable fixtures. Stop the experiment on uncontrolled process growth, sustained desktop unresponsiveness or unexpected writes. Record unavailable hardware cases as untested.

## Calibration experiments

Include setup overhead in elapsed time. Compare Auto against conservative fixed settings and the best measured safe configuration on the same fixture. Log useful throughput, file rate, response latency, working set and verification time. Repeat with cold and warm caches, simultaneous destinations sharing one link, variable Wi-Fi, small files and cloud rate limiting. Check for oscillation, misleading burst rates and incorrect reuse of stale measurements. Report the cost of calibration separately.
