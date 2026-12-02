# 04 CPU executor: design note

The paths below are the actual module paths; the plan's layer letters are partly wrong.

## Answers

1. **Claiming.** `EngineWiring::ops_queue(kind)` returns `Arc<Queue<OpMeta, V, R, OE>>`. `ResidentEngine`
   fixes `V = ResidentStep` and `R = OE = ()`, so this already is the `Queue<M, P, (), ()>` that `LaneResource` and
   `SubengineLoop` expect. No type change is needed. `OpMeta` implements `BatchMeta` and
   `HasResourceRequirements`.

   Path, synchronous on the worker thread: `FeedStep for Arc<SubengineLoop>` → `run_iteration` (own, then shared)
   → `survey` (filter + resolver → resource keys) → `serve_key` → `ResourceRegistry::request_init(key)` →
   `LaneResource::execute(claim, lease)`. That runs `form_batch`: seed plus `scan` over own/shared with the same
   `BatchMeta::batch_key`, bounded by `BatchLimit`. Then `BatchRunner::run` → `Launch::Finished` → `conclude`.

   Queue choice (`impl_view_assign`): `CpuOnly` → Cpu; `Any` → Shared, Gpu, Cpu (first compatible). The CPU
   loop therefore pulls from `ops_queue(Cpu)` and `ops_queue(Shared)`.
2. **Feeds and routing.** `start()` calls the `HandleFactory` once, before `planner.start()`, and checks
   `Subengine::name() == name`. `feeds_for_worker()` runs once per worker; every call hands out `Arc` clones of the
   same loop. `GpuCompletion` only tracks launched GPU lanes. CPU: `completion: None`, `run` returns `Finished`,
   `collect` is never called, so the `FinishedRouter` always returns `Err(lane)`.
3. **Ops on the CPU.** `CpuSubengineConfig::new` offers Tokenizer, Normalizer, Encoder, Scorer and Index. The
   expander places the ops as follows:
   - Tokenization → Tokenizer/`CpuOnly`.
   - Embedding, Pooling, L2Normalization → Encoder/`Any`.
   - IndexWrite → Index/`Any`.
   - Similarity, TopK → Scorer/`Any`; every requirement carries the model, IndexWrite/Similarity/TopK also the index.

   `Inference` and `DeviceToRam` do not reach the CPU in the vector path; if they do, it is an op error.
4. **Models.** `CpuSubengine::register_model(model, ModelSetup)` registers `tok:<model>` and `enc:<model>` (RAM,
   lazy, TTL eviction). `CpuDeps.registrations` (`QueueRegistrations`) is not provided by the engine; the assembly
   creates it and shares it between the CPU and GPU sub-engines.

   The encoder fuses pooling and L2 (`PoolNorm` in `encode_async`). Input `[2, rows, seq]` U32 (ids, then mask),
   output `[rows, dim]` F16, both in `AccessRegion::new(Arc::new(HostBuffer::new(bytes)))`.
5. **Index.** `CpuManager::attach` only opens the parquet file as a separate `FileLazyIndex`: it sees no overlay
   writes and fails without a file. `CpuContext::score` also requires F16. `Index::write` on `EntryStore` keeps the
   old meta (`MetaSource::Keep`) and panics on a wrong length. Consequence: no attach; the index and scorer resources
   hold the `Arc<IndexStore>` from 03 directly.
6. **materialize.** `materialize_flag` returns false only if the op and its successor are both `GpuOnly`. On a
   CPU-only path every step has `materialize = true`.

## Design: one resource per resource kind

One `SubengineLoop` over own (Cpu) and shared (Shared) holds a `ResourceRegistry<LaneResource<OpMeta,
ResidentStep>>`. The **resolver** (`SubengineLoop::resolver`, `Fn(&ResourceRequirements) -> Option<ResourceKey>`)
maps the requirements to the following keys:

| Key | Requirement | Ops | BatchLimit | Runner holds |
|---|---|---|---|---|
| `tok:<model>` | Tokenizer/Normalizer + model | Tokenization | `Tasks(n)` | `Arc<CpuSubengine>` |
| `enc:<model>` | Encoder + model | Embedding (batched by token budget), Pooling (identity), L2Normalization (idempotent) | `Tokens { budget, max_seq_len, pad_token_id }` | `Arc<CpuSubengine>` |
| `index:<index>` | Index + index | IndexWrite | `Tasks(1)` | `Arc<IndexStore>`, `WritePlanRegistry` |
| `scorer:<index>` | Scorer + index | Similarity, TopK | `Tasks(1)` | `Arc<IndexStore>` |
| — | anything else | — | `None` (left for other sub-engines) | |

- Every key gets a `ResourceSlot` and a `ResourceLoader` that rebuilds its `LaneResource` on every `load()`
  (`CpuSubengine::lane_resource(cfg, runner)` + `Arc::try_unwrap`), so that a TTL eviction does not break it.
  The `InitStarter` runs the ticket inline.
- Runners implement the existing `BatchRunner<ResidentStep>` contract. Each one builds
  `CpuContext::new(&sub, lane)` where needed. Every runner shares a `DeviceCounters` instance.
  `CpuPayload`/`CpuRunner` are not used, because `execute_batch` is static and reaches neither the store nor the
  registry.
- `BatchPayload for ResidentStep`:
  - `batch_key` = `batch_key_for(&step.node.operation)`: Tokenization/Embedding with model, otherwise `None`.
  - `sequences()` = the `TokenSequences` of the upstream output for Embedding, otherwise `&[]`.

## Completing a step

- On success: `step.finish(output, &*sink)`. If it returns `Err(StepError)`, the step falls back to
  `fail(Contract)`.
- On failure: `step.fail(err, withdraw)`, where `withdraw` = `withdraw_pending` on own and shared filtered by
  `task_id` (`EngineSink::withdraw` is not reachable through `dyn FollowUpSink`).
- Panics are caught per task (`catch_unwind`) and reported as `ResidentTaskError::Op { device: Cpu }`.

## Deviations from the plan

| # | Plan | Instead | Reason |
|---|---|---|---|
| W1 | `CpuPayload` + `CpuRunner::<EngineStep>` | Separate runners per resource kind (`BatchRunner`) | `execute_batch` is static and cannot reach the registry, store or counters |
| W2 | Indexes via `CpuManager::attach` | `Arc<IndexStore>` in the index/scorer runner | attach only opens the file, without overlay and without new indexes |
| W3 | IndexWrite via `Index::write_many` | `IndexStore::upsert` | `write` does not store meta |
| W5 | One `LaneResourceConfig` | One `LaneResource` per key | Different batch rules per resource |
| W6 | `ctx.score` | `run_similarity` with a `CandidateSource` over `IndexStore` | `ctx.score` is F16- and attach-only |

Open (W4): `batch_info_for` (02) reports Tokenization lengths in characters, while `BatchMeta` requires the rows
of `sequences()` (empty for Tokenization). Only consequence: a warning log per joined Tokenization claim. A fix
would change 02 and needs approval; until then 02 stays unchanged.

The op I/O contract (doc table on `ResidentTask`) stays unchanged.
