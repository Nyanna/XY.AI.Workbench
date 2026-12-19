# Resident Engine

## What

Resident is a long-running engine for **embedding** and **similarity** against indexes. A RAG app starts it. It can be used as a server, library, service, or via the CLI. Two subengines (**CPU**, **GPU**) pull their own work from queues. After initialization the engine holds no resources. Models, kernels, and indexes are loaded lazily and unloaded again after a timeout.

Target environment: GTX 1660 SUPER (SM 7.5), CUDA 13.3, kernels compiled via JIT. First model: multilingual-e5-small (safetensors).

## Command line

Build from the repository root, then index a project and query the saved index:

```sh
export CUDA_HOME=/usr/local/cuda-13.3
export PATH="$CUDA_HOME/bin:$PATH"
cargo build --release --bin resident

.bin/release/resident index .bin/index/my-project /path/to/project
.bin/release/resident search .bin/index/my-project 'Where is the database connection opened?' --top-k 5
```

The binary loads `../../model/multilingual-e5-small` relative to its executable directory, so `.bin/release/resident` uses the repository's `model/multilingual-e5-small` regardless of the working directory. Keep the binary in the build output directory. Relative CLI arguments still resolve from the working directory.

Both commands take a single index path. `.bin/index/my-project` and `.bin/index/my-project.parquet` identify the same index file. `resident index` creates missing parent directories and saves the file, including for an empty source tree. `resident search` requires a saved index.

Indexing uses the built-in tree filter, not `.gitignore`. The filter skips `.git`, `target`, `.bin`, and `node_modules`, does not follow symlinks, and limits files to 1 MiB and supported text extensions. Keep the source files at their indexed paths for search snippets.

## Tests

Run `cargo test` from this directory. The test profile is optimized with debug assertions enabled, and builds go to `.bin`. The first run builds the test binaries; subsequent runs can reuse them.

To limit CPU contention between test workers and Rayon, run `RAYON_NUM_THREADS=2 cargo test`. Set `RUST_TEST_THREADS` to override the default of six test workers.

## Components

- **Engine:** facade. Configure, initialize, enqueue tasks.
- **Processor:** dispatch workers, a task queue, and three op queues (CPU, GPU, shared).
- **Planner:** assigns operations to queues.
  - **Expander:** breaks a task down into a chain of operations.
- **Subengine (CPU/GPU):** device, lanes, memory arenas, kernel registry, index manager.
- **Shared resources:** model description, tokenizer, normalizer, weights.
- **Task:** embedding or similarity. Gets expanded into operations.

## Flow

1. A task is enqueued.
2. The expander builds the op chain, e.g. tokenization → encoder → pooling + L2 → similarity → top-k.
3. The planner enqueues the ops and activates the subengines.
4. Free lanes pull matching ops, load the resources they need lazily, form batches, and run them.
5. The result can be fetched via notify.

## Staged file indexes

Use `Resident::open_files` for normalized text mirrors and `submit_file_index` to enqueue one file at a time without waiting. The index path is both the optional delta baseline and the destination. For a replacement, copy the published Parquet to a staging path on the same filesystem and pass only the staging path to Resident. If `complete_file_index` reports `IncompatibleFileIndex`, discard the copy and submit a full build. When a persisting task succeeds, the caller can atomically rename the staged file into place.

`IndexWrite` updates the store, not the Parquet file. A file task can request a save at completion. A caller can also save directly through a `FileIndex` handle; shutdown saves managed indexes after stopping the engine. An individual index can opt in to lazy persistence with `set_lazy_persistence`: a mutation may trigger a save more than 180 seconds after the last save. No timer is started.

## Core concepts

- **Queue:** a lock-free linked list in age order. States: queued → claimed → done, or cancelled.
- **Lane:** execution context that pulls ops (on the GPU with its own stream, events, and workspace).
- **Region/Layout:** memory handle (arena, offset, length, generation) and its shape.
- **Index:** entries with ID, stamp, and payload, stored as Parquet. The RAM instance is primary; VRAM only holds a mirror.
- **Manager:** part of the subengine. Maps entries to segments and slots, manages residency, and applies updates in the gaps between kernel batches.
- **Kernel:** knows only segments and offsets and returns address plus score.
- **Stamp:** version marker of an entry. Index and mirror stay in sync by comparing stamps.
- **Precision:** a task states a wish between 0 (fast) and 1 (precise). Each subengine picks the closest of its own profiles. Profiles come from a one-time calibration per machine (Pareto front of runtime and deviation).

## Task precision and calibration

A task has one precision wish from 0 to 255. Both `Resident::search` and `Resident::index_tree` take `TaskOptions`. `TaskOptions::default()` sets the wish to `Precision::FASTEST` (`0`); callers can set `precision` explicitly. A search passes that same wish to query encoding and similarity scoring. Ingest passes it to document encoding. The `resident` CLI accepts `--precision` for both commands. The scale is relative, not a datatype, a latency guarantee, or an accuracy level comparable between devices.

Each executing subengine selects from the measured Pareto profiles for that resource, model and device. Encoder calibration includes the forward pass and fused pooling and normalization. CPU encoding currently has one registered FP32 path; CUDA encoding measures FP32 and hardware-supported FP16. CPU cosine scoring measures ordinary and compensated FP32 accumulation; CUDA dense scoring has one FP16-document, FP32-accumulation path. Only eligible measured configurations become profiles. Tokenization, ranking, and format conversion do not gain artificial alternatives.

Cache checks at startup use metadata. A missing or incompatible entry triggers bounded, blocking calibration the first time that resource loads. A usable record is reused. Records live under `xy-ai-resident` in `$XDG_CACHE_HOME` or `$HOME/.cache`, outside the index format. The wish does not change queue admission, device selection, chunking, or document storage.

## Future

Inference, multiple models at once, fused MaxSim kernel, persistent kernel mode, additional access methods (centroid, prefix, subtree, range).

## Dual ingest

Dual is the production default. Ingest queues all chunks from an admitted file as independent tasks; devices form batches when they pull. After CPU tokenization, both encoders can pull compatible work from the Shared queue. In GPU-only and dual mode, one Processor pool worker exclusively drains GPU completions and feeds GPU subengines. At least one other worker handles task expansion and CPU work, including tokenization. GPU capacity hints can prioritize expansion but do not change which devices can claim a task. In CPU-only and dual mode, the default pool uses the available logical CPU count minus one (minimum one). In CPU-only mode, no worker is reserved for GPU work.

`resident index` prints a status line every 5 seconds after opening the engine. Chunk throughput is the number of confirmed writes divided by the elapsed ingest time. The ETA divides remaining source bytes by the average rate of processed source bytes since ingest started. Source bytes count on confirmed writes without double-counting chunk overlap. The ETA is unknown before file discovery completes, before any bytes are processed if work remains, and during the final save. CPU-only and GPU-only are diagnostic controls.
