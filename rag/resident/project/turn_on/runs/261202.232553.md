# Übergabe: Turn-on Stufe 05 (GPU-Executor) – weiter mit 5c

Projekt: `/home/user/xyan/xy.ai.workbench/rag/resident` (Rust, Projektsprache Englisch).
Konzept: `README.md` (Abschnitt „Core concepts“ ist verbindlich). Plan: `project/turn_on/05_gpu_executor.md` u. a.
Entwurfsnotiz (aktuell, maßgeblich): design note (angehängt).

## Stand
- Stufen 01–04 sind umgesetzt (Schichten `t`, `u`: Fassade, Task-Vertrag `ResidentTask`, `IndexStore` auf
  `EntryStore`, CPU-Handle mit Runnern, `DeviceCounters`).
- **5a fertig und grün:** `src/t/gpu_shared_for.rs` baut `GpuShared` produktiv (echter `NvccCompilerNvcc` +
  `DriverLoaderDriver` + `ModelRegistry::with_builtin`). Die Tests liegen in `src/t/test/gpu_shared_for/`:
  - `real_gpu()`: scheitert laut, wenn kein Gerät da ist.
  - CC 7.5 / `sm_75`.
  - e5 lädt über `request_model`/`load_model` auf CUDA und rechnet einen Forward.
  - Ein JIT-Kernel über `KernelRegister` läuft auf einer Lane.
- **5b fertig:** Die Notiz liegt vor, die Entscheidungen sind getroffen (siehe unten).
- Testbasis: `runTests` → **2830 bestanden, 3 ignoriert**. Keine Stufe darf mit weniger enden.

## Entscheidungen des Nutzers (verbindlich)
1. **Genauigkeit:** Der Aufrufer gibt pro Task einen Wunsch mit (schnell ↔ präzise). Jede Subengine wählt das
   nächstliegende eigene Profil.
   - Profile kommen aus der Kalibrierung: Messung → Pareto-Front aus Laufzeit/Abweichung (`derive_profiles`)
     → `PrecisionProfile { position, config }` → `ProfileSelector::select`.
   - **Typ:** `f64` ist überdimensioniert, es gibt praktisch maximal 5 Profile. Einen kompakten Typ einführen,
     Empfehlung: Newtype über `u8`.
   - Das Engine-eigene `a/precision.rs` (`enum Precision {F32,F16,Bf16,Int8}` in `EmbeddingTask`/`SimilarityParams`)
     passt nicht zum Konzept und darf umgebaut bzw. ersetzt werden. **Verträge dürfen umgebaut werden, wenn etwas
     nicht passt.**
   - Die öffentliche Fassade bekommt den Parameter: `Resident::index_tree(index, root, precision)` und
     `Resident::search(index, query, top_k, precision)`. `tests/turn_on_api.rs` entsprechend anpassen.
   - Der Wunsch wandert im `ResidentTask` (Payload) bis zum Runner.
2. **Kalibrierung:** Läuft blockierend beim Start und wird persistiert. Dafür `CalibrationStore` mit
   `MissingPolicy::ExplicitCalibrate`, dann `request_calibration` und auf den `JobFuture` warten. Bei passendem
   Fingerprint wird der Record wiederverwendet. Vorschlag für den Ablageort: `<index_dir>/calibration`.
   Produktiv baut bisher niemand einen `CalibrationStore`.
3. **Similarity/TopK der GPU-Subengine laufen auf der GPU**, über den VRAM-Mirror. Die CPU-Similarity gehört nur
   zur CPU-Subengine.
4. **IndexWrite geht in den Index:** Die RAM-Instanz ist primär, VRAM ist der Spiegel, der Index synchronisiert
   selbst über Stamps.
   - Weg: `write_embeddings_gpu` schreibt in einen Slot, den `GpuManager` reserviert hat
     (`InnerState::reserve` → `SegmentWriter::reserve`).
   - Dann `GpuManager::write_back(&[MirrorItem { id, vector, meta, placed: Some(slot) }])`: schreibt über den
     `IndexWriter` in den RAM-Index und bindet den Slot mit dem neuen Stamp.
5. GPU-Pflicht in Tests: Fehlt die GPU, schlägt der Test fehl.

## Vorhandene Bausteine (nicht neu bauen)
- **Encoder:** `GpuSubengine::register_model` / `request_model` (blockiert nie) / `load_model`.
  - `TransformerModel::encode` liefert heute **Host**-Floats (`to_vec1`) → **einzige Lücke im Device-Pfad:** eine
    Forward-Variante, die den Hidden-Tensor auf dem Device zurückgibt.
  - Mean-Pooling mit Maske in Candle auf dem Device.
  - Candle läuft auf eigenem Stream im selben Primary Context: vor dem Schreibkernel auf dem Lane-Stream ordnen
    (Event + Wait oder Candle-Stream synchronisieren).
  - Fundstellen: `r/impl_engine_builder_start/a/impl_model_registry_with_builtin/a/build_bert_encoder/…/impl_transformer_model_load.rs`
    (`open_gpu` nutzt fest Ordinal 0), `l/impl_cpu_context_encode/c/impl_encoder_encode_async/a/impl_transformer_model_encode.rs`.
- **Device-Speicher → Candle:** `k/impl_gpu_backend_gpu_wrap_tensor/a/wrap_region/wrap_region.rs`
  (`wrap_device_memory`, `DeviceBlock`). `DeviceResult { RegionHandle, TensorRef }` ist die Ausgabe für
  `StepOutput::Device`; `DeviceToRam` liest die Region.
- **Schreibkernel:** `i/write_embeddings_gpu/` (JIT, dtype-Konvertierung, optional L2, gibt ein `GpuWriteTicket`
  mit Lane-Event zurück).
- **Index/Mirror:**
  - `IndexManager::attach(Arc<dyn Index>)` (der `EntryStore` passt).
  - `GpuSubengine::attach_index` (braucht reservierte Arenen) baut `GpuManager` + `IndexOperations`;
    `IndexSpec.dtype == Index::dtype()`.
  - Abgleich: `GpuManager::ensure`, `IndexOperations::publish_drained`, `reconcile_iteration`, `signal_pending`,
    `run_gap`; `MirroredIndex` sorgt für `note_write`.
- **GPU-Scoring:** `GpuManager::sync_to_vram(lane)` schreibt die Segmenttabelle. Dazu `i/register_gpu_kernels/`
  (`dense_dot`, `KernelParams`: Slot-Ring, Segmenttabelle, Queries, Ausgabe, Completion-Zähler) und
  `GpuKernels::run`/`dense_dot` (`i/impl_gpu_kernels_run/`).
  - Bisher nutzen das nur `GpuMeasurer` (`j/impl_measure_for_gpu_measurer/`) und Tests
    (`n/impl_gpu_manager_sync_to_vram/a/test/segment_entry/`).
  - Slot → Entry: `entry_at_global_slot`, `global_slot_of`.
  - `stale` aus ausstehenden Updates/Stamps.
- **Präzision:**
  - `h/impl_calibration_store_resolve/` (resolve, request_calibration, derive_profiles)
  - `d/impl_profile_selector_select/`
  - `g/impl_path_policy_for_fp16_first_policy.rs` (Dtype-Wahl der GPU, `ComputePath`)
  - `CalibrationBackend` über `MeasureBackend`, mit `CpuMeasurer`/`GpuMeasurer`
  - Der Dtype des Encoders kommt heute aus `ModelDescriptor::compute_dtypes.gpu` (e5: F32) → künftig aus dem
    gewählten Profil.
- **launch/collect:**
  - `GpuSubengine::build_lane_resource`: `worker_lanes` Lanes mit eigenen Streams, braucht `completion`.
  - `run` → `Launch::Pending` → `park` (Event, Tag, `GpuCompletion::submit`)
    → `WorkerLoop::process_results` → Router der Handles → `LaneResource::on_finished` (`owns_tag`) → `collect`.
  - Vorlage: `r/test/impl_gpu_subengine_request_model/a_batch_runs_on_real_streams_and_finishes_through_the_stream_callback.rs`.
- **Lücken in der Verdrahtung:** Produktiv werden nicht gebaut:
  - `CalibrationStore`
  - `ResidencyController`
  - `CommunicationSlot` (für Dense-Scoring nicht nötig)
  - `GpuKernels`
  - `register_gpu_kernels`/`register_score_kernels`-Aufrufe
- **Arenen:** `ArenaCapacities::default()` ist komplett 0 → Größen explizit setzen (IndexSegments, Workspace,
  MappedHost, Weights klein). Candles Gewichte und Aktivierungen liegen außerhalb dieses Budgets
  (6 GiB Karte, `DEFAULT_HEADROOM` = 512 MiB).
- **CPU-Muster aus 04 zum Spiegeln:** `t/build_cpu_handle.rs`, `t/cpu_handle_factory.rs`, `t/cpu_setup.rs`,
  `t/cpu_op_accepted.rs`.
  - Tokenization ist `CpuOnly` → der GPU-Modus braucht ein CPU-Handle ohne Encoder-Angebot.
  - Ops mit `Any` landen zuerst in der Shared-Queue (`l/impl_planner_queue_for/a/impl_view_assign/`).
    Welche Subengine sie zieht, entscheidet der `PullFilter` des `SubengineLoop`.

## Nächste Schritte
- **5c:** `GpuRunner: BatchRunner<ResidentStep>` für Embedding/Pooling/L2/DeviceToRam und IndexWrite (wie oben).
  - Genauigkeitswunsch → Profil → Dtype.
  - DeviceCounters für `Gpu(ordinal)` hochzählen.
  - Tests: CPU vs. GPU, Kosinus ≥ 0.999 bei F32 bzw. kalibrierte Schwelle bei F16; unterschiedliche Längen;
    Event-Fehler über einen Mock.
- **5d:** Similarity/TopK auf der GPU über den Mirror.
  - Testaufbau: 1000 normierte Vektoren; Query = Kopie eines Eintrags → Rang 1 mit Score ≈ 1.
  - Ergebnisgleichheit mit `run_similarity`; `HitResult.stale` durchreichen.
- **5e:** `gpu_handle_factory`:
  - Kalibrierung blockierend beim Start, Arenen setzen, Indexe anhängen.
  - `LaneResourceConfig` mit `completion`, `FinishedRouter` über `owns_tag`/`on_finished`,
    `SubengineHandle::new(…, DeviceKind::Gpu, …)`.
  - End-to-End-Test mit Zählerbeleg.

## Regeln (Kurzfassung)
- Ein Typ pro Datei, eine Impl-Methode pro Datei (`impl_<type>_<method>.rs`), Hilfen in `impl_…/a/`.
- Tests in `<layer>/test/<stem>/<case>.rs`, angebunden mit `#[cfg(test)] #[path = "test/<stem>.rs"] mod tests;`.
- Kein `mod.rs` in neuen Dateien; Non-leaf-Module enthalten nur Deklarationen und Re-Exports.
- Direkte `use`-Pfade, keine Alias-Ketten; keine Compile-Time-Assertions.
- Kommentare minimal und ohne Plan-Referenzen.
- Belege über Rückgabewerte und Zähler, nie über Logs.
- `api_hygiene`: kein `Tensor`/`CudaSlice`/`CUdeviceptr`/Rohzeiger in `pub fn` (geprüft wird nur `pub fn`).
- Abhängigkeitsrichtung: nur eigene oder niedrigere Schicht importieren (`tests/dependency_direction.rs`).
- Keine neuen Crates oder Features ohne Rückfrage.
- Build/Test: `run_command` mit `runTests`; Ausgabeverzeichnis ist `./.bin`.
- Vor dem Umsetzen erst im Code und im README recherchieren: Speicher-Manager, Präzisionsprofile und
  Index-Sync sind vollständig vorhanden.

## Werkzeug-Hinweise
- `ast_retrieve.read` ohne IDs liefert nur die Gliederung. Ganze Dateien liest `find` mit `regexp: "[\\s\\S]"`.
- Die Suche ist ERE: kein `(?i)`, für Groß-/Kleinschreibung `[Pp]areto` o. ä. verwenden.
- Mit `dir_exclude_mask: ["**/test/**"]` lässt sich nach produktiven Aufrufern suchen.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/notes/05_gpu_design.md)

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/index.md)