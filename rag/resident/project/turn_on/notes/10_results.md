# Resident production run

## Expected hits (recorded before searching)

| ID | Query | Expected source location (relative to `src/`) | Match criterion |
| --- | --- | --- | --- |
| Q1 | `where is the GPU lane resource built` | [`build_lane_resource`](../../../src/s/impl_resource_loader_for_gpu_lane_loader/b/impl_gpu_subengine_build_lane_resource/impl_gpu_subengine_build_lane_resource.rs#L32) | Chunk covers line 32 (the function declaration). |
| Q2 | `Index speichern als Parquet` | [`IndexSaver::persist` / `write_tempIndex`](../../../src/h/impl_index_store_save/b/impl_index_saver_save/a/impl_index_saver_save_with/a/impl_index_saver_persist/impl_index_saver_persist.rs#L226) | Chunk in the file covers line 60 (save orchestration) or 226 (Parquet writer). |
| Q3 | `how are prefixes applied to passages` | [`expand_embedding`](../../../src/j/impl_expander_for_standard_expander/a/expand/expand.rs#L83) | Chunk in the file covers line 83 (passage prefix selection) or 103 (tokenization config). |

## Setup and method

- Run date: 2026-12-14. CPU: AMD Ryzen 7 1800X (8 cores, 16 logical CPUs). GPU: NVIDIA GeForce GTX 1660 SUPER (6,144 MiB, compute capability 7.5); observed driver `620.73.04`. CUDA toolkit: `13.3.73`; Rust: `1.99.0`.
- Root: `/home/user/xyan/xy.ai.workbench/rag/resident/src`; local model: `./model/multilingual-e5-small`. The example used the default source filter and chunking (256 tokens, 32-token overlap). Both single-device modes use a 4,096-token encoder batch budget. Dual uses 1,024 on CPU and 4,096 on GPU. Storage dtype is F16; search requests `Precision::MOST_PRECISE`.
- `cargo test` passed after reinstating the existing public facade exports (2,908 passed, 1 ignored). The first attempt failed to compile the external tests and example because the facade was not exported. No model, scoring, or chunking behavior was changed for the run. `cargo test` passed again after updating the CPU-only worker default.
- Build once and invoke the release example directly so Cargo build/launch overhead is not timed. Run each mode in isolation with a fresh index directory and the same index name. The order was dual, an interrupted CPU pilot, GPU, then a fresh CPU run with a four-hour timeout. Search each saved snapshot in a fresh process for each query. Do not flush OS caches.

```sh
export CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3
cargo build --release --example turn_on
.bin/release/examples/turn_on index "$index_dir" resident-src "$PWD/src" --devices "$mode" --sample-seconds 3
.bin/release/examples/turn_on search "$index_dir" resident-src "$query" --devices "$mode" --top-k 5 --repeat 6
```

Ingest uses `IndexReport.elapsed` (excludes `Resident::open` and `save`, includes file traversal, chunking, and task completion). Cold search is the first `Resident::search` call after `open`; warm is the median of calls 2–6 in the same process. These are API times, not startup or disk-cache benchmarks. Ranks are checked against the source lines above, using the example's half-open line intervals. DeviceStats are cumulative per invocation, so each search row covers all six calls.

VRAM is the sampled **whole-device** `memory.used` for GPU 0 (`nvidia-smi --loop-ms=50`), not per-process allocation. Baseline is the median immediately before each process, and peak covers the whole invocation (including `open` and shutdown). The desktop and other processes contribute to both; short spikes between samples may be missed.

Raw logs, 50 ms VRAM samples, and the separate persisted indexes from this run are in `./.bin/turn-on-10b-CGAiFB/` (local build output, not part of this report).

## Run status

The CPU pilot was stopped deliberately before its one-hour limit: 759 writes in 198 s (3.83 chunks/s). A second one-worker attempt was also stopped when the CPU-only default was changed. Neither attempt saved an index. They are excluded from the completed-mode tables. The CPU repeat uses 15 engine workers (16 logical CPUs minus one), with no GPU worker reservation. Dual already used the same pool size (one worker reserved for GPU work); GPU-only defaults are unchanged. The CPU repeat is on a new build and the same live source root, which now includes the small worker-default source changes. The runs do not overlap.

## Ingest results

| Mode | Files seen / indexed / skipped | Chunks / writes | Ingest (s) | Chunks/s | Open / save (ms) | VRAM baseline → peak (MiB) |
| --- | --- | --- | --- | --- | --- | --- |
| dual | 10,368 / 10,368 / 0 | 20,825 / 20,825 | 530.831 | 39.23 | 968.466 / 455.951 | 733 → 1562 |
| cpu | 10,368 / 10,368 / 0 | 20,825 / 20,825 | 1398.025 | 14.90 | 791.874 / 451.393 | 762 → 1380 |
| gpu | 10,368 / 10,368 / 0 | 20,825 / 20,825 | 652.640 | 31.91 | 979.131 / 448.046 | 825 → 1622 |

- Persisted Parquet size: dual 20,921,801 bytes; cpu 20,921,827 bytes; gpu 20,921,801 bytes.

- GPU-only ingest throughput was **2.14×** CPU-only; dual was **2.63×** CPU-only.

## Search results

| Mode | Query | Cold (ms) | Warm median (ms) | Warm min–max (ms) | Expected rank (cold / warm) | VRAM baseline → peak (MiB) |
| --- | --- | --- | --- | --- | --- | --- |
| dual | Q1 | 1232.628 | 183.548 | 159.794–202.457 | 1 / 1 | 825 → 1644 |
| dual | Q2 | 1297.694 | 149.215 | 135.955–163.689 | — / — | 825 → 1452 |
| dual | Q3 | 1255.728 | 172.302 | 163.548–186.739 | — / — | 825 → 1644 |
| cpu | Q1 | 1385.505 | 189.458 | 161.263–193.596 | 1 / 1 | 1000 → 1022 |
| cpu | Q2 | 1291.841 | 155.464 | 134.392–179.203 | — / — | 1000 → 1000 |
| cpu | Q3 | 1386.792 | 179.748 | 156.993–203.829 | — / — | 1000 → 1022 |
| gpu | Q1 | 1741.613 | 20.701 | 20.304–29.129 | 1 / 1 | 792 → 1611 |
| gpu | Q2 | 1756.366 | 21.389 | 20.694–27.384 | — / — | 788 → 1607 |
| gpu | Q3 | 1732.694 | 21.594 | 20.650–23.341 | — / — | 788 → 1606 |
| cpu (dual snapshot) | Q1 | 1224.246 | 127.642 | 122.564–130.056 | 1 / 1 | 788 → 788 |
| cpu (dual snapshot) | Q2 | 1212.775 | 132.543 | 128.846–137.536 | — / — | 788 → 788 |
| cpu (dual snapshot) | Q3 | 1223.668 | 137.826 | 128.446–138.865 | — / — | 788 → 788 |

`—` means the predeclared source location was not in the top five. When present, `cpu (dual snapshot)` is an additional CPU-only diagnostic using the completed dual snapshot; it is not the repeat on a CPU-built snapshot.

## DeviceStats

| Phase | Mode | Device | Operation counts |
| --- | --- | --- | --- |
| Ingest | dual | cpu | Tokenization 20,825, Embedding 6,622, Pooling 5,535, L2Normalization 5,519, IndexWrite 4,295 |
| Ingest | dual | gpu:0 | Embedding 14,203, Pooling 15,290, L2Normalization 15,306, IndexWrite 16,530 |
| Q1 | dual | cpu | Tokenization 6, Embedding 6, Pooling 6, L2Normalization 5, Similarity 6, TopK 6 |
| Q1 | dual | gpu:0 | L2Normalization 1 |
| Q2 | dual | cpu | Tokenization 6, Embedding 6, Pooling 5, L2Normalization 6, Similarity 6, TopK 6 |
| Q2 | dual | gpu:0 | Pooling 1 |
| Q3 | dual | cpu | Tokenization 6, Embedding 6, Pooling 6, L2Normalization 6, Similarity 6, TopK 6 |
| Ingest | cpu | cpu | Tokenization 20,825, Embedding 20,825, Pooling 20,825, L2Normalization 20,825, IndexWrite 20,825 |
| Q1, Q2, Q3 | cpu | cpu | Tokenization 6, Embedding 6, Pooling 6, L2Normalization 6, Similarity 6, TopK 6 |
| Ingest | gpu | cpu | Tokenization 20,825 |
| Ingest | gpu | gpu:0 | Embedding 20,825, Pooling 20,825, L2Normalization 20,825, IndexWrite 20,825 |
| Q1, Q2, Q3 | gpu | cpu | Tokenization 6 |
| Q1, Q2, Q3 | gpu | gpu:0 | Embedding 6, Pooling 6, L2Normalization 6, Similarity 6, TopK 6 |
| Q1, Q2, Q3 | cpu (dual snapshot) | cpu | Tokenization 6, Embedding 6, Pooling 6, L2Normalization 6, Similarity 6, TopK 6 |

Unlisted counters are zero. In GPU-only mode, CPU tokenization is expected; it does not count as CPU encoder work.

## Findings and follow-ups

- In dual ingest, GPU 0 ran 14,203 of 20,825 embeddings (68.2%); the CPU ran the rest. In the dual search sample, the CPU ran all embeddings and similarities even though the GPU handled some later steps.
- GPU-only ingest and search show GPU work in the operation counters, not just in VRAM usage. VRAM includes the desktop baseline and can vary between otherwise comparable search processes.
- **Q1:** The predeclared GPU lane builder chunk was rank 1 in all three modes, cold and warm.
- **Q2 (follow-up: chunking and language):** The dual run found the correct file at rank 5, but only its import/header chunk (lines `22–43`), not the `persist` or Parquet writer lines. Test a chunker that keeps function signatures and bodies together and compare German and English equivalents on the same corpus. Keep the current predeclared target as the relevance check.
- **Q3 (follow-up: chunking and prefixes):** In dual, tokenizer schema and prefix-validation fixtures outranked the production expander. The alternate `TokenizerSchema::prefix` helper was rank 5, not the predeclared production target. Compare function-aware chunks and a production-only corpus; verify that the passage prefix is applied exactly once and compare calibrated scoring profiles with the corpus held fixed. The ranking alone does not establish a prefix or precision bug.
- **Q2 top-100 diagnostic (dual snapshot):** First matching chunk at rank 11 (score 0.856944, lines `226–239`).
- **Q3 top-100 diagnostic (dual snapshot):** First matching chunk at rank 96 (score 0.822340, lines `80–105`).
- All three mode-specific measurements completed. Q2 and Q3 missed the strict top-five criterion in every mode, so switching devices alone did not resolve the ranking misses. The follow-ups above cover both queries.
