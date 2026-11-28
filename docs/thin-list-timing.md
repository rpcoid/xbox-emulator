<!-- coderabbit-ai-generated:v1 -->

# Measuring the thin-list translation tail on Windows

With thin lists, the title can close and submit a recording while a worker still translates its chunks. Another machine reportedly waited about 7.5 ms per frame; the typical blocking list there was about 1,500 calls. That is a hypothesis for this fork, not a measurement of it. The existing worker CPU total cannot say how long submission actually stalls.

## Collect the baseline

From PowerShell in the repository, build the diagnostic executable and use the same save, route, resolution and launcher settings as the slow run. Add these entries to your existing `-More` table:

```powershell
cargo build --locked --profile diag -p victory --features diagnostics
.\scripts\play.ps1 -Exe 'C:\path\to\game.exe' -More @{ VICTORY_THIN='1'; VICTORY_LIST_SPLIT='measure' }
```

Send the `thin list timing:` and FPS lines from the same warmed-up stretch. Each timing line covers the FPS reporting interval:

- **Late submissions/frame:** translation of at least one list ended after the submit call began. The tail is the time from submit to the last translation end, with p50 and p90 over late submissions only. Several tails can overlap.
- **Queue idle waiting for lists (ms/frame):** time the serving thread spent asleep after finding no runnable work and an untranslated list at a queue head. This excludes time it spent running other queues; other heads may also be waiting on fences or values. It includes wake-up latency.
- **Last to finish:** averaged across submissions, including on-time ones. Calls count the entire recording. Busy counts translation time after title close, including the portion of a chunk crossing close. Queued is the rest of the close-to-end interval, including handoff and bookkeeping. Biggest counts ties. Per-list and per-submission trace events carry the raw timestamps and totals; leave trace off for timing comparisons.

Only `measure` enables these counters. Translation is serial within each recording. Neither `verify` nor `1` enables parallel execution in this revision.

## Decision and stopping point

If queue idle and large-list tails reproduce, the design rule is: **we split at chunk boundaries with a scanned carried state, not by translating state ops serially, because that would serialize again**. Validate that scan against serial state for a full game run before enabling parallel segments. Potential differences to measure: empty per-segment host caches, an indirect-work budget per segment, and a possible repeat upload per segment.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:543b74220702abc411576e9855108d7b70eb8dc2e9f06edb9e00511ebfe650a8 -->

The Linux sandbox has no title or Windows D3D12 adapter. Baseline wait, verify count, picture differences and draw-matched FPS gain are unmeasured. No splitting is implemented at this gate.

Four focused regressions passed. On the empty implementation the close-overlap test got zero calls instead of 65, the submission-tail test got no sample, and the median test got 0 instead of 5 ms. Disabling idle attribution also made the blocked-head scheduler test fail. Windows application and GPU test sources type-checked. The native Linux release build failed in the Windows loader; the GPU suite stopped at the same five compile errors on this branch and on main. Verify checks executed: **0**. No parallel, visual or FPS acceptance result.

<!-- /coderabbit-ai-generated:v1 -->
