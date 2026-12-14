# Workers: file-based chunk queue

Wave 5. Implementation: `crates/rm-distributed/src/queue.rs`
over the existing render-plan/chunk-manifest contract
(`docs/GITHUB_ACTIONS.md` covers the plan/assemble proof
pipeline; this queue is the small trusted render-pool version
of the same idea).

## Layout

```text
queue/
  plans/<plan_hash>.json     sealed plans, copied on submit
  jobs/<job_id>.json         one job per plan chunk
  workers/<worker_id>.json   registrations + heartbeats
  locks/<job_id>.lock/       claim mutex (atomic mkdir)
```

Job ids are deterministic: `job-<plan_hash[..12]>-chunk-<n>`.
All records are pretty JSON, written atomically (temp +
rename), so the queue directory is inspectable with `cat` and
safe to put on a shared filesystem that honours atomic
`mkdir`/rename.

## Flow

```sh
rustmotion plan projects/examples/three-scene-story \
  --frames 0-59 --chunk-size 20 --quality draft \
  --output output/plan.json
rustmotion queue submit --queue output/queue \
  --plan output/plan.json \
  --project projects/examples/three-scene-story
rustmotion worker register --queue output/queue \
  --id worker-a --capabilities render --adapter llvmpipe
rustmotion worker run-once --queue output/queue --id worker-a \
  --chunks output/chunks --force-fallback-adapter
rustmotion queue status --queue output/queue
rustmotion assemble projects/examples/three-scene-story \
  --plan output/plan.json --chunks output/chunks \
  --output output/film.mp4
```

- `queue submit` copies the sealed plan into the queue and
  creates one pending job per chunk. Resubmitting the same
  plan is idempotent: existing jobs (including completed
  ones) are returned unchanged.
- `worker register` records id, capability tags, adapter
  description, and `last_seen`; `worker heartbeat` refreshes
  `last_seen` (unregistered workers error, so typos surface).
  Capability tags are recorded for operators; the queue does
  not route on them yet.
- `worker claim` leases the next claimable job (lowest chunk
  first) without rendering — an ops/lease-proof tool.
- `worker run-once` claims one chunk, renders it through the
  existing `render-chunk` path into `<chunks>/chunk-<n>`, and
  commits the chunk manifest's SHA-256. No claimable job
  exits 0 with a `worker.idle` event (polling-friendly). A
  render failure records the failure (below) and exits with
  the render error.
- `queue expire-lease --job <id>|--chunk <n>` forces a lease
  to expire (simulate a dead worker); `queue reclaim` sweeps
  every expired lease back to pending/failed. Claims also
  reclaim expired leases lazily.

## Semantics

- **At-least-once execution.** A claim is a lease with an
  expiry. If a worker dies or overruns, another worker
  reclaims and re-renders the chunk. Rendering is
  deterministic per frame, so a duplicate render is wasted
  work, not corruption. Leases can be renewed by the holder.
- **Exactly-once commit.** Completing a job records the chunk
  manifest digest. Re-completing with the same digest is an
  idempotent no-op (even from the worker that originally held
  the lease); a different digest is a conflict error and never
  overwrites the first commit. A late completion after lease
  expiry is accepted if nobody else committed first — first
  commit wins is the rule, leases only bound duplicate work.
  Assembly still verifies every frame's size/hash/dimensions
  against the plan, so a lying digest cannot smuggle frames.
- **Best-effort signals.** Drain signals, progress
  permille, heartbeats and operator logs may be lost,
  throttled or stale without corrupting job state. A
  stale or corrupt drain signal never drains a worker;
  a lost heartbeat only costs the lease, which expiry
  then fences. Nothing best-effort is load-bearing for
  a terminal fact. (Phase H, RM-1800: this section is
  the delivery-semantics statement for both the
  directory queue and the `host worker` coordinator.)
- **Retries are bounded.** Each claim is one attempt
  (`--max-attempts`, default 3). A recorded failure returns
  the job to pending with exponential backoff (5 s, 10 s,
  20 s, … capped at 300 s); hitting the ceiling marks it
  terminally `failed`. Expired leases follow the same ceiling
  on reclaim.
- **Claim atomicity** is `mkdir` on a per-job lock directory;
  inside the lock the job is re-read and rewritten. A lock
  older than 30 s is broken on the assumption its holder died
  mid-claim (critical sections are milliseconds). Losing a
  lock race moves on to the next job instead of failing.

## Limits, stated plainly

This is a directory, not a service: no authentication, no
cross-machine clock agreement (lease expiry compares the
caller's clock — keep worker clocks roughly in sync), no
routing on capability tags, and throughput bounded by the
filesystem. Workers must resolve the submitted project path
relative to their own checkout/cwd and must have the project
assets; the queue carries the plan, not the project. It fits
a small trusted render pool sharing a directory. The
production renderer remains the user's own GPU machine; CI
workers are llvmpipe proof renders, never a render farm.

## Host worker (`rustmotion host worker`, Phase H)

`host worker run --coordinator <loopback> --worker-id <id>
--journal <path> [--executor <kinds>]` runs against the
loopback coordinator (remote refused: no TLS/auth yet).
`--executor` selects the kinds this worker advertises and
executes (`echo` default, `render_chunk` renders through
the real project renderer and commits a per-frame SHA-256
manifest; kinds with no host handler refuse startup).
`host worker drain --journal <path> --worker-id <id>`
journals the request and writes the live drain signal
file beside the journal; the running worker polls it
between slices, finishes current work, and claims
nothing new (same-host only). `host worker status`
counts come from the live coordinator storage restored
over the journal, so a restarted coordinator resumes
queued/leased/completed/cancelled exactly as journaled.
