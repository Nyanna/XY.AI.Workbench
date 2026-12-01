# Turn-on: erster produktiver Lauf der Resident Engine

Ziel: Einen Verzeichnisbaum mit der vollen Resident Engine (duale CPU/GPU-Subengine) indizieren, persistieren und
eine Suchanfrage beantworten. Der Lauf wird von außen über eine schmale öffentliche Fassade geprüft (`./tests`), und
der GPU-Einsatz wird über Zähler belegt, nicht über Logging.

Jede Datei `NN_*.md` ist ein mehrstufiger Prompt für genau eine Komponente. Die Stufen werden in Reihenfolge
abgearbeitet; jede Stufe endet mit einem grünen Testlauf und einer Abnahme.

## Befunde aus der Code-Analyse (ergänzen/korrigieren die Ausgangsanalyse)

| # | Befund | Fundstelle | Folge für den Plan |
|---|--------|-----------|--------------------|
| B1 | **Es gibt keine produktive Op-Ausführung.** `SubengineHandle::new` wird nur in Tests aufgerufen; es gibt keine produktive `FeedFactory`/`FinishedRouter`, kein `CpuPayload` für `EngineStep` und keinen GPU-`BatchRunner`. Kein Produktivcode matcht auf `OperationKind`. Ohne Handle (`routes` leer) expandieren die Worker Tasks, aber niemand führt die Ops aus: Tasks werden nie fertig. | `k/impl_subengine_handle_new.rs`, `r/impl_engine_builder_start/…start.rs` (`build_worker_loop(&routes, …)`), `m/impl_batch_runner_for_cpu_runner`, `l/cpu_payload.rs` | Größtes Arbeitspaket: `04_cpu_executor.md`, `05_gpu_executor.md` |
| B2 | **Präfixe setzt die Engine selbst.** `expand_embedding` wählt `query_prefix`/`passage_prefix` nach `EmbeddingMode` und gibt sie der Tokenization-Op als `OperationConfig::prefix` mit. | `j/impl_expander_for_standard_expander/a/expand/expand.rs` | Ingest/Query setzen **kein** Präfix manuell, sondern `EmbeddingMode::Passage`/`Query`. Sonst entsteht `passage: passage: …`. |
| B3 | **Similarity encodiert die Query nicht.** Die Vektor-Kette ist nur `Similarity → TopK`; Eingabe ist ein Vektor. | `expand_similarity` (gleiche Datei) | Suche = zwei Tasks: Embedding (`Query`, ohne `target_index`) → Vektor → Similarity mit `RamData::Floats`. |
| B4 | `EngineBuilder::handle_with`, `subengine_handle`, `batch_probe` sind privat (`fn` ohne `pub(crate)`). | `r/impl_engine_builder_handle_with.rs` u. a. | Minimal auf `pub(crate)` heben (`04`). |
| B5 | Index-Einträge tragen neben dem Vektor ein `meta: &[u8]`. | `a/payload_ref.rs`, `b/payload_index.rs` | Pfad, Byte-/Zeilenbereich und Chunk-Nr. werden im Index selbst gespeichert und mitpersistiert; keine Sidecar-Datei. |
| B6 | Persistenz ist vorhanden: `EntryStore` (implementiert `Index`, Overlay + optionale `LazyIndexFile`), `StoreSource` (`SnapshotSource`), `IndexSaver::save()`. | `e/entry_store.rs`, `g/impl_store_source_new.rs`, `g/impl_index_saver_save/` | `03_index_store.md` |
| B7 | `TaskInner.payload` (`D`) wird vom `ValueBuilder` übernommen; `OperationConfig` hat keinen Erweiterungsslot. | `e/task_inner.rs`, `e/operation_config.rs` | Entry-IDs + Meta für `IndexWrite` laufen über eine `WritePlanRegistry` (Schlüssel `TaskId`), siehe `02`. |
| B8 | `Task::wait` ist `async`. | `h/impl_task_wait/impl_task_wait.rs` | Fassade ist synchron und blockiert mit `futures::executor::block_on` (keine neue Abhängigkeit). |
| B9 | Echte GPU-Bausteine existieren: `CudaBackend: GpuBackendBackend`, `GpuDeviceManager::new`, `GpuSubengine::build_lane_resource`, `request_model`/`load_model`, `GpuManager::ensure`, `CommunicationSlot::run_pass`. | `g/impl_gpu_backend_backend_for_cuda_backend/`, `r/impl_gpu_device_manager_new.rs`, `q/impl_gpu_subengine_build_lane_resource/` | `05` verdrahtet diese Bausteine, statt sie neu zu bauen. |

## Zielarchitektur der Anbindung

```text
tests/turn_on_*.rs ──► xy_ai_rag::{Resident, ResidentConfig, SearchHit, …}   (pub, lib.rs nur pub use)
                          │
         ┌────────────────┼──────────────────────┐
     ingest (07)      query (08)          save/shutdown/stats
         │                │
         └──── ResidentCore::open (06) ── EngineBuilder
                 ├─ model: ModelDescriptor::e5_small_repo_default(..)
                 ├─ task_resolver / value_builder / plan_error / batch_probe (02)
                 ├─ index(id, EntryStore)  + IndexSaver (03)
                 ├─ handle_with("cpu",  CPU-Handle: SubengineLoop + LaneResource + CpuRunner<EngineStep>) (04)
                 └─ handle_with("gpu:0", GPU-Handle: GpuSubengine + LaneResource + GpuRunner) (05)
```

Vorgeschlagene Schichten (maßgeblich ist `tests/dependency_direction.rs`: nur eigene oder niedrigere Schicht
importieren, neue Schichten lückenlos fortsetzen und in `lib.rs` deklarieren):

| Schicht | Inhalt |
|---------|--------|
| `t` | öffentliche Datentypen (`ResidentConfig`, `SearchHit`, `IndexReport`, `ResidentError`, `DeviceStats`), Task-Vertrag (02), Index-Store (03), CPU-/GPU-Executor (04/05) |
| `u` | Engine-Montage `ResidentCore` (06) |
| `v` | Ingest (07), Query (08), Fassade `Resident` |

Wenn ein Import eine andere Verteilung erzwingt, wird die Tabelle angepasst, nicht die Regel.

## Reihenfolge und Abhängigkeiten

```text
01 Fassade (Vertrag) ─┐
02 Task-Vertrag ──────┼─► 04 CPU-Executor ─► 06 Montage ─► 07 Ingest ─► 08 Query ─► 09 Tests ─► 10 Produktivlauf
03 Index-Store ───────┘   05 GPU-Executor ─┘
```

`04` und `05` können nach `02`/`03` parallel laufen; `06` braucht zuerst nur `04` (CPU-only) und nimmt `05` in einer
eigenen Stufe dazu. So gibt es früh einen durchgehenden CPU-Lauf als Referenz für den GPU-Lauf.

## Globale Regeln für alle Prompts

- Build und Tests: `runTests` (MCPC) bzw. `CARGO_TARGET_DIR=./.bin CUDA_HOME=/usr/local/cuda-13.3 cargo test`.
  Ausgangslage: 2723 bestanden, 3 ignoriert. Keine Stufe endet mit weniger grünen Tests.
- Hygiene-Tests gelten unverändert: `dependency_direction`, `alias_chain_hygiene`, `api_hygiene` (keine `Tensor`,
  `CudaSlice`, `CUdeviceptr`, Rohzeiger in `pub fn`), `module_layout_hygiene` (keine `mod.rs`/generischen Namen in
  **neuen** Dateien, Non-leaf-Module nur Deklarationen und Re-Exports, keine Compile-Time-Assertions).
- Konventionen des Baums: ein Typ pro Datei (`<type_snake>.rs`), eine Impl-Methode pro Datei
  (`impl_<type>_<method>.rs`), Hilfsfunktionen in Unterordnern `impl_…/a/`, Unit-Tests in
  `<layer>/test/<impl_stem>/<case>.rs`, angebunden über
  `#[cfg(test)] #[path = "test/<impl_stem>.rs"] mod tests;`.
- Code, Bezeichner und Kommentare auf Englisch; Kommentare nur für nicht offensichtliche Gründe.
- Keine neuen Crates oder Crate-Features ohne Rückfrage (vorhanden: `tokenizers`, `futures`, `serde_json`, `parquet`,
  `proptest`, `regex`).
- Bestehende Verträge (`TaskResolver`, `ValueBuilder`, `Index`, `BatchRunner`, `CpuPayload`, `Subengine`) werden
  implementiert, nicht umgebaut. Eine nötige Änderung an einem Vertrag wird vor der Umsetzung als offene Frage gemeldet.
- Belege über Rückgabewerte und Zähler, nicht über Logausgaben.

## Entscheidungen (vom Nutzer bestätigen oder ändern)

1. **GPU-Pflicht in Tests:** Der GPU-Smoke-Test schlägt fehl, wenn kein Gerät gefunden wird (Zielumgebung hat eine
   GPU). Alternative: `#[ignore]` + manueller Lauf. A: Ja GPU ist Pflicht, Fehlschlag bei Absenz.
2. **Entry-IDs:** stabiler 64-Bit-Hash (FNV-1a, lokal implementiert) über `(index, relativer Pfad, Chunk-Nr.)`;
   `std::hash::DefaultHasher` ist nicht stabil über Rust-Versionen und scheidet aus. A: Scheidet nicht aus. Redindexing bei Rust Versionsänderung ist akzeptabel.
3. **Erster Lauf = Vollindizierung.** Inkrementelles Re-Indexing ist eine optionale Stufe in `07`.

## Definition of Done (gesamt)

- `tests/turn_on_cpu.rs`: Temp-Baum indizieren → `search` liefert den erwarteten Pfad auf Rang 1 → speichern →
  neu öffnen → gleiche Treffer ohne erneuten Ingest.
- `tests/turn_on_gpu.rs`: gleicher Ablauf mit `DeviceSelection::GpuOnly`; `DeviceStats` zeigt
  `Embedding`- und `Similarity`-Ops auf der GPU (> 0) und keine Encoder-Ops auf der CPU.
- `tests/turn_on_dual.rs`: `DeviceSelection::Dual`; Ergebnis entspricht dem CPU-Lauf (gleicher Top-1, Scores innerhalb
  einer Toleranz, die aus der Precision-Kalibrierung begründet ist).
- Ein Example `examples/turn_on.rs` indiziert einen echten Baum und beantwortet eine Anfrage (`10`).
- Alle bestehenden Tests bleiben grün.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/index.md)