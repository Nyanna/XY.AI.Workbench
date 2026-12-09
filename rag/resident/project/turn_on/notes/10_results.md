# Resident production run

## Corpus and expected locations

Corpus: `/home/user/xyan/xy.ai.workbench/rag/resident/src` (Rust sources). Model: `./model/multilingual-e5-small`. Default chunking: 256 tokens with 32 tokens of overlap. Search requests top 5 with `Precision::MOST_PRECISE`.

The following targets were selected from the source before searching. A hit matches if its file and line range cover the indicated code.

| Query | Expected file (relative to `src/`) | Target |
| --- | --- | --- |
| `where is the GPU lane resource built` | `q/impl_gpu_subengine_build_lane_resource/impl_gpu_subengine_build_lane_resource.rs` | `build_lane_resource` at line 32; construction at line 67 |
| `Index speichern als Parquet` | `g/impl_index_saver_save/b/impl_index_saver_save_with/a/impl_index_saver_persist/impl_index_saver_persist.rs` | `persist` at line 59; temporary write at line 74 / rename at line 87 |
| `how are prefixes applied to passages` | `j/impl_expander_for_standard_expander/a/expand/expand.rs` | prefix selection at line 93 or forwarding to tokenization at line 115 |

## Method

Use `CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3` and an independent, initially empty index directory for each mode, in order `dual`, `cpu`, `gpu`. Search reopens the saved index in a new process for each query. The first call is process-cold (filesystem caches are not flushed); the second call (`--repeat 2`) uses the same Resident and query. Open time is reported separately. Ingest duration comes from `IndexReport.elapsed` and excludes open and save. `DeviceStats` is cumulative per invocation (both calls for search); omitted device/operation pairs have no counted operations. Counts are operation executions, not chunks.

Machine: AMD Ryzen 7 1800X (16 logical CPUs), GTX 1660 SUPER (6,144 MiB, `sm_75`), CUDA 13.3 (`nvcc` 13.3.73); `nvidia-smi` reported driver 615.71.09. VRAM is device-wide `memory.used`, sampled every 250 ms; quoted baselines are single readings before each invocation. Peaks include other GPU use and can miss short spikes. Raw stdout, stderr, and samples are under `./.bin/turn_on_run.b7V63b/`.

## Ingest

| Mode | Files seen / indexed / skipped | Chunks / writes | Ingest (s) | Chunks/s | Open / save (ms) | VRAM baseline / peak (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dual | 10,246 / 10,246 / 0 | 19,668 / 19,668 | 599.838 | 32.79 | 899.226 / 433.234 | 826 / 1,525 |
| CPU | Stopped after 61 min; no final report or saved index | — | — | — | — | — |
| GPU | Not started | — | — | — | — | — |

The single-worker CPU-only run was stopped because it does not exercise CPU spillover while the GPU is busy. Before cancellation, a read-only observation reached file 5,757 of 10,246 in the sorted tree walk (41% of source bytes). That was traversal progress, not an embedding or throughput measurement. CPU/GPU-only search results and the GPU-only vs. CPU-only throughput comparison remain unmeasured.

## Search

`Miss` means the preselected location was absent from the returned top five, not that it was absent from the index. Ranges have exclusive ends.

| Mode | Query | Open (ms) | Cold (ms) | Warm (ms) | Expected rank cold / warm | VRAM baseline / peak (MiB) |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| Dual | GPU lane resource | 994.945 | 1,202.612 | 783.211 | 2 / 2 (lines 24–45) | 694 / 1,321 |
| Dual | Parquet persistence | 961.376 | 1,191.947 | 808.191 | Miss / Miss | 694 / 1,233 |
| Dual | Passage prefixes | 962.754 | 1,195.469 | 808.668 | Miss / Miss | 694 / 1,233 |

## DeviceStats

| Invocation | CPU | GPU 0 |
| --- | --- | --- |
| Dual ingest | Tokenization 615; Embedding 1 | Embedding 614; Pooling 615; L2Normalization 615; IndexWrite 615 |
| Dual search (each query, two calls) | Tokenization 2; Embedding 1; Similarity 1 | Embedding 1; Pooling 2; L2Normalization 2; Similarity 1; TopK 2 |

## Findings and follow-ups

- The scheduler checks GPU feeds before CPU feeds. Dual can use the CPU encoder, but the GPU ran 614 of 615 ingest Embedding operations (99.84%). One GPU utilization sample during ingest was 100%; it is not an average. The default engine pool starts one worker; available logical CPUs minus one is a ceiling, not the worker count. Ingest submits batches of 32 chunks and caps pending tasks at four. Use the completed default Dual run as the reference. On a fixed representative subset, compare GPU-only and Dual with enough queued work to keep the GPU busy. Vary `ResidentConfig.workers` first at the same in-flight cap, then vary the cap separately. Measure chunks/s and CPU/GPU Embedding counter deltas during sustained ingest, excluding startup. The target is sustained useful CPU spillover without reducing GPU throughput, not CPU utilization in isolation. Run the full corpus again only after choosing the comparison configuration.
- Dual search ranked the CPU lane builder just ahead of the expected GPU builder. The Parquet query favored index-open and snapshot/test code; the prefix query favored tokenizer/test snippets. Inspect where the expected chunks rank beyond top five, and compare the selected chunks across chunk sizes and overlaps. Check the E5 query/passage prefix path and compare ranks at calibrated precision profiles before attributing the misses to precision. The cold and warm runs both missed the same targets; changing or relaxing the expected targets would hide the failures.
- Release example built successfully. The predefined test run reported 2,933 passed and 3 ignored.

## Bounded correctness run (all modes)

The full-tree Dual run above proved that the engine can handle the real tree. To check the other modes without waiting for another full-tree ingest, a separate run used 24 unchanged Rust files (46,634 bytes), preserving their paths relative to `src/`. The sample contains the three expected files, three competing hits from the full-tree run, and the 18 lowest SHA-256 hashes of relative paths among the other Rust files between 512 and 4,096 bytes. The exact manifest and raw logs are in `./.bin/turn_on_smoke.L2ycSg/`. The same three queries, settings, and VRAM sampling method were used. A 240-second total timeout was set; all three ingests and nine search invocations finished in 93 seconds. Each mode wrote and reopened its own Parquet file. The index is disposable; these measurements demonstrate end-to-end operation, not sustained throughput or production ranking quality.

| Mode | Files indexed / skipped | Chunks / writes | Ingest (s) | Chunks/s | Open / save (ms) | VRAM baseline / peak (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dual | 24 / 0 | 94 / 94 | 16.085 | 5.84 | 982.759 / 3.593 | 779 / 1,598 |
| CPU | 24 / 0 | 94 / 94 | 38.546 | 2.44 | 806.761 / 2.782 | 753 / 807 |
| GPU | 24 / 0 | 94 / 94 | 4.222 | 22.27 | 923.634 / 3.569 | 805 / 1,504 |

GPU-only ingest was 9.1× as fast as CPU-only on this sample with the same default worker settings. CPU-only did no GPU work; its device-wide VRAM readings include unrelated use.

| Mode | Query | Open (ms) | Cold (ms) | Warm (ms) | Expected rank cold / warm | VRAM baseline / peak (MiB) |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| Dual | GPU lane resource | 898.198 | 1,105.225 | 616.683 | 2 / 2 (24–45) | 753 / 1,292 |
| Dual | Parquet persistence | 906.011 | 1,132.164 | 620.211 | Miss / Miss | 753 / 1,292 |
| Dual | Passage prefixes | 907.365 | 1,094.780 | 610.621 | 2 / 2 (92–118) | 753 / 1,292 |
| CPU | GPU lane resource | 733.286 | 1,109.852 | 101.270 | 2 / 2 (24–45) | 806 / 806 |
| CPU | Parquet persistence | 735.558 | 1,105.339 | 106.089 | Miss / Miss | 805 / 805 |
| CPU | Passage prefixes | 745.476 | 1,083.475 | 105.396 | 2 / 2 (92–118) | 805 / 805 |
| GPU | GPU lane resource | 892.676 | 1,404.538 | 10.571 | 2 / 2 (24–45) | 805 / 1,344 |
| GPU | Parquet persistence | 922.580 | 1,409.311 | 12.155 | Miss / Miss | 805 / 1,344 |
| GPU | Passage prefixes | 902.740 | 1,473.295 | 15.735 | 2 / 2 (92–118) | 805 / 1,344 |

| Invocation | CPU | GPU 0 |
| --- | --- | --- |
| Dual ingest | Tokenization 3; Embedding 1 | Embedding 2; Pooling 3; L2Normalization 3; IndexWrite 3 |
| CPU ingest | Tokenization 3; Embedding 3; Pooling 3; L2Normalization 3; IndexWrite 3 | — |
| GPU ingest | Tokenization 3 | Embedding 3; Pooling 3; L2Normalization 3; IndexWrite 3 |
| Dual search (GPU lane resource) | Tokenization 2; Embedding 1; Similarity 1 | Embedding 1; Pooling 2; L2Normalization 2; Similarity 1; TopK 2 |
| Dual search (each of the other queries) | Tokenization 2; Embedding 1; Similarity 1; TopK 1 | Embedding 1; Pooling 2; L2Normalization 2; Similarity 1; TopK 1 |
| CPU search (each query) | Tokenization 2; Embedding 2; Pooling 2; L2Normalization 2; Similarity 2; TopK 2 | — |
| GPU search (each query) | Tokenization 2 | Embedding 2; Pooling 2; L2Normalization 2; Similarity 2; TopK 2 |

All modes agreed on the top-1 path for every query and on the target ranks. The Parquet query did find the expected _file_ at rank 2 in all modes, but not the expected persistence code. A diagnostic GPU search with `--top-k 94` returned the `persist` and temporary-write chunk (lines 57–76) at rank 9 and the rename chunk (lines 73–102) at rank 10. The expected content survived save and reopen; the failure is the ranking of those chunks, not their absence from the index. Check chunking and query wording first; the cross-device agreement does not point to a device-specific precision issue. The prefix target returned at rank 2 on the sample but still missed the top five on the full tree.

## Dual ingest scheduling gap

Dual is the production default. CPU-only and GPU-only here are diagnostic controls. End-to-end correctness does not satisfy the Dual load-distribution requirement. On the full tree the GPU ran 614 of 615 Embedding operations; this demonstrates GPU use, not sustained CPU spillover.

Both sub-engines are wired to the Shared operation queue. The ingest producer, however, groups 32 chunks into one indivisible task and waits for the oldest pending task when four are outstanding. In addition, the default pool starts one worker, which runs CPU batches synchronously and cannot advance GPU feeds or task expansion while executing them. Thus a large corpus does not guarantee a backlog of independently claimable encoder operations. The exact contribution of each bottleneck was not measured. The Planner starts with an empty idle notification, and no production caller updates it; idle hints were not the cause in this run. The expander's ability to turn a single-device hint into a hard execution restriction is a separate mismatch with priority-only hint semantics.

Follow-up acceptance: make each file's chunks independently claimable on the Shared operation queue once dependencies are ready, form batches on the consuming sub-engine, and maintain a bounded backlog without waiting on the oldest task. Verify that CPU execution does not block expansion or GPU service. Use a short deterministic backlog test that checks GPU-first pull, CPU pull while the GPU lane is occupied, and continued GPU service while CPU work is active. Verify with state and counters, not logs; do not repeat the full-tree run merely to detect this scheduling regression.
