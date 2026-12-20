# xy.ai.rag: Layered Anytime Retrieval Engine

> A retrieval engine that delivers **signals, not answers**. Many independent layers, one shared contract, one agent that decides.

---

## 1. Purpose

The project is a multi-layer, incremental retrieval engine for agent-driven knowledge work. It serves mixed corpora (source code, papers, prose, tool outputs) through one interface.

The engine does one thing: it returns well-tagged evidence about **where** something is. Interpretation, ranking policy and the final conclusion belong to the calling agent. The agent has the most context at the latest possible moment.

## 2. Core ideas

| Principle | Meaning |
|---|---|
| Signals, not conclusions | The engine tags evidence. The agent weighs it. |
| Additive layers | A layer can only add information. A missing, partial or stale layer contributes less, never something wrong. |
| Understanding as late as possible | Interpretation moves toward query time and toward the agent. |
| Agnostic composition | Layers share only storage, orchestration and change detection. Chunking, models and index formats are private to each layer. |
| Usage-driven materialization | Expensive layers are built lazily, based on what the agent actually touches. |
| Caller-defined quality | The caller sets the timebox, target set size and recall/precision emphasis. |
| Cheap updates over fast lookups | Granular, abortable updates outrank index compression. |
| Lossless by reference | Full outputs stay cached. Reductions are views, never deletions. |

The reasoning behind them:

- Retrieval methods (lexical, sparse, dense, multi-vector, cross-encoder) are points on a continuum, not competing categories. They are therefore modeled as layers.
- A retriever is a weaker model than the agent that uses it. It should widen and order the field of view, not replace judgment.
- Cheap, deterministic, always-current layers come first. Expensive learned layers refine and extend them.
- Tool outputs follow a **two-stage pattern**. A filtered, ID-tagged view comes first, and details come only on request. This keeps the context small, which lowers latency and cost.

## 3. How it works

**Layers** are independent signal producers. Each one has its own granularity and index format.

- A layer decides whether it applies to a query.
- A layer either **generates** candidates from the whole scope or **refines** candidates it is given.
- A layer reports an explicit status for each call: ran, aborted or skipped. An empty result can therefore be told apart from "did not run".

**Signals** are names attached to hits, and the engine knows no semantics for them. Meaning comes from combinations, which the agent interprets through each layer's status:

- Text layers only: the passage states it literally.
- A derived layer only (summary, generated question): an abstraction or paraphrase. It points to where reading pays off.
- Both: the strongest evidence.

**Anytime behavior**: the fastest layer starts first. Each further layer adds, corrects or refines results until the timebox ends. Layers that need an index are built lazily in the background and are usable while partly built. Each unit is written atomically, so an abort loses at most the current unit.

**Change detection** is one shared mechanism. A central file index stores path, hash, size, mtime, a monotonic sequence number and a deleted flag. Each layer keeps its own cursor and asks for changes since its last update. The always-current text layers double as the change detector.

## 4. Layer catalogue and implementation status

The catalogue is ordered by total cost (build plus query).

| # | Layer | Concept | Status in `rag/base` |
|---|---|---|---|
| 1 | File names / glob | Always current, generates | **Implemented** (`GlobLayer`) |
| 2 | Exact / regex text | Always current, generates | **Implemented** (`GrepLayer`) |
| 3 | Text across formats (PDF, etc.) | Cached extraction | Planned |
| 4 | Fuzzy rescoring | Refines candidates | Planned |
| 5 | Structural search (ast-grep) | Parses at run time | Planned |
| 6 | Trigram index | Cheap build, generates | **Implemented** (`TrigramLayer`) |
| 7 | Word-level BM25 | Cheap build | Planned |
| 8 | Symbol / AST index | Per language | Planned |
| 9 | Formula structure | Specialized | Planned |
| 10–11 | Learned sparse, static embeddings | Encoder runs | Planned |
| 12 | Dense bi-encoder | Semantic search over embedded chunks | **Implemented** (`ResidentLayer`) |
| 13 | Derived views (summaries, generated questions) | LLM call per unit | Planned |
| 14–15 | Late interaction (exact MaxSim, sidecar token vectors) | Encoder run | Planned |
| – | Post-processing: merge duplicates | – | **Implemented** (`MergeLayer`) |

Beyond the ranking, cross-encoders, LLM rerankers and the agent itself form the final layers.

### Implemented today

**Engine and framework** (`src/core`)

- **Query**: a weakly typed field object. It carries the search text, directory, `maxResults` and similar fields, and layers read what they need.
- **ResultSet**: a thread-safe container that all layers write into.
- **Layer trait**: ID, stage, dependencies, applicability, `run` and optional background work.
- **Registry**: holds all layers by ID.
- **Topology**: builds a dependency graph (DAG) over the active layers and groups them into levels. Independent layers run in parallel, and cyclic dependencies are reported as errors.
- **Engine**: runs queries and controls background work (start, wait, cancel, shutdown).
- **CPU executor**: a shared rayon pool, so heavy work does not block the async runtime.
- **Persistence** under `.xyrag`: a central SQLite file index and a private store for each layer.
  - The file index has sequence numbers, deletion marks and a `changes_since` query.
  - Each layer store has key/value data, sidecar file paths and a cursor.

**Layers** (`src/layers`)

- **Glob**: finds files and directories by pattern.
- **Grep**: searches file contents with regular expressions. It rates search tokens by specificity and builds excerpts with marked matches.
- **Trigram**: a gated text search. It normalizes text (Unicode, accents, case, CamelCase splitting) and builds a per-file trigram signature.
  - Very frequent trigrams are pruned from the signature.
  - IDs come from a lazy, persistent vocabulary.
  - Signatures are stored in a compact radix-4 trie and expanded to a bitmask for fast matching.
  - Only files that pass the signature gate are read and searched. Files are re-indexed when their mtime changes. Deleted files are pruned, and very large files are skipped.
- **Merge**: folds duplicate entries for the same file into one and combines their matching lines.
- **Directory cache**: a shared helper with a bounded LRU cache of directory listings, validated by mtime. It also applies a global include/exclude filter set from the CLI.

**CLI** (`xyrag`): runs on demand with no daemon. It takes arguments or JSON queries and prints results and layer status as JSON or YAML.

#### Resident: semantic search

[`ResidentLayer`](src/layers/resident/layer.rs) is an opt-in dense embedding search layer backed by the [Resident engine](../resident/README.md). A non-blank `semanticQuery` enables it; supplying `query` as well runs lexical search alongside it. Setting a model path alone does not enable Resident.

- **Model:** The default is `multilingual-e5-small` in `../resident/model/multilingual-e5-small` relative to the build-time `rag/base` source directory. Use `--resident-model DIR` on the CLI or `residentModel` in an HTTP request to select a compatible local model directory. `--precision` / `precision` is an optional Resident task preference from 0 to 255, not a relevance threshold.
- **Scope and indexing:** Resident indexes eligible text files in the requested `directory` under `root` (the whole root by default), subject to include/exclude filters and a 5 MiB file size limit. It builds missing indexes and refreshes changed files during the query. A normalized `.text` mirror and an `.index.parquet` index are stored per source file under `<root>/.xyrag/layers/resident/mirror/<relative-file>/`. Compatible indexes for unchanged files are reused across process restarts. The search uses only available indexes from the current scope and filters.
- **Matches and scores:** `maxResults` (`--max-results`, default 50) limits the most similar chunks across the selected indexes before grouping by file. Each file result includes `File`, the original non-blank `Lines` covered by those chunks, and `ResidentScore` (the best finite score among those chunks, when available). Results are not ordered by `ResidentScore`.
- **Diagnostics:** The `resident` layer's `detail` includes `indexes_used`, `indexes_refreshed`, and `indexes_unavailable`. See `detail.error` or `detail.diagnostics` for model, indexing, or search problems.

CLI example:

```
xyrag --root /path/to/corpus --max-results 10 \
  'semanticQuery=how failed requests are retried'
```

Equivalent JSON body for `POST /query`:

```
{"root":"/path/to/corpus","json":{"semanticQuery":"how failed requests are retried"},"maxResults":10}
```

## 5. Why this is generic

The design is corpus-agnostic, model-agnostic, method-agnostic, tool-agnostic and hardware-agnostic. Any file type that some layer can read takes part, and the rest still appear through the text layers. Lexical, structural, sparse, dense and multi-vector methods sit side by side, and CPU-only and GPU layers run under one timebox concept. The two-stage filter applies to any tool output, including external APIs.
