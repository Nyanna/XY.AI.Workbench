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
| 10–12 | Learned sparse, static embeddings, dense bi-encoder | Encoder runs | Planned |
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


## 5. Why this is generic

The design is corpus-agnostic, model-agnostic, method-agnostic, tool-agnostic and hardware-agnostic. Any file type that some layer can read takes part, and the rest still appear through the text layers. Lexical, structural, sparse, dense and multi-vector methods sit side by side, and CPU-only and GPU layers run under one timebox concept. The two-stage filter applies to any tool output, including external APIs.