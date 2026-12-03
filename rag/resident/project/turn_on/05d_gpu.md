## Zusammenfassung der Session

In 5c sind Präzision, Write-Launcher und der GPU-Encoder-Pfad fertig. **Offen sind noch GPU-IndexWrite und die `Device`-Ausgabe.** Der letzte Testlauf war grün: **2851 bestanden, 3 ignoriert** (Start: 2830).

**Fertig:**
- **5c-1 Präzision:** `pub struct Precision(u8)` ersetzt das alte Enum (0 = schnellste, 255 = präziseste Stufe, Default 255) und dient auch als Profilposition. Die Kalibrierdatei speichert weiterhin einen Bruch in [0, 1]. Nach deiner Entscheidung gilt der Wunsch nur fürs Scoring und reist so: `ResidentTask::Search` → `SimilarityParams` → Expander → `OperationConfig.precision` → Runner. Die Fassade hat jetzt `search(…, precision)`; `index_tree` bleibt ohne Präzisionsparameter.
- **5c-2a Write-Kernel:** `embedding_write` hat jetzt einen Struct-Parameter wie die anderen Bibliothekskernel. Neu ist ein produktiver `DriverWriteLauncher`. Getestet auf der echten GPU: F32 bitgenau, F16 mit L2.
- **5c-2b Device-Pfad:** `forward_hidden` lässt den Hidden-Tensor auf der GPU, `pool_on_device` rechnet Mittelwert und L2 in Candle. Gegen die CPU-Referenz ergibt sich Kosinus ≥ 0,999, mit F32- wie mit F16-Encoder.
- **5c-2c `GpuEncodeRunner`:** `run` liefert `Pending`, `collect` holt die Ergebnisse. Getestet sind Zähler auf `Gpu(0)`, der Event-Fehlerpfad, ein nicht geladener Encoder sowie Pooling und L2.
- **Umbau `StepCloser`:** `CpuStepCloser` heißt jetzt `StepCloser` und hat ein Feld `device`, damit CPU und GPU denselben Abschluss nutzen.

**Abgebrochen auf deinen Wunsch:** Die Klärung zum GPU-IndexWrite, bevor etwas gebaut wurde. Es gibt wahrscheinlich schon einen Rückweg VRAM → RAM über den Kommunikationsslot. Den muss die nächste Session zuerst untersuchen.

## Übergabeprompt

# Übergabe: Turn-on Stufe 05 (GPU-Executor) – Fortsetzung 5c (IndexWrite/Device-Ausgabe), dann 5d/5e

Projekt: `/home/user/xyan/xy.ai.workbench/rag/resident` (Rust, Projektsprache Englisch).
Verbindlich: `README.md` („Core concepts“), `docs/abstract.md` (v. a. „Index, Manager, Synchronisation“,
„Materialisieren“, „Encoder“, „Speicher“), Plan `project/turn_on/05_gpu_executor.md`,
Notiz `project/turn_on/notes/05_gpu_design.md`.
Testbasis: `runTests` → **2851 bestanden, 3 ignoriert**. Keine Stufe darf mit weniger enden.
GPU-Pflicht in Tests (fehlt die GPU → Test schlägt fehl). Test-Fixtures: `t/test/resident_fixtures/`
(`real_gpu`, `gpu_lane`, `gpu_e5_subengine(load)`, `token_steps`, `padded_batch`, `cosine`, `cpu_pooled`).

## Erledigt (diese Session)
- **Präzision:** `a/precision.rs`: `pub struct Precision(u8)` (0 = schnellste, `u8::MAX` = präziseste,
  `Default` = `MOST_PRECISE`; `new`, `level`, `FASTEST`, `MOST_PRECISE` in `b/impl_precision_*`;
  crate-intern `fraction()`/`from_fraction()`). Ersetzt das alte Dtype-Enum. `PrecisionProfile.position`
  ist `Precision`; `ProfileSelector::select(wish: Precision, …)` (ganzzahliger Abstand, Gleichstand → präziser);
  `clamp_wish` und `SelectionError::InvalidPrecision` entfernt. Kalibrierdatei speichert weiter einen Bruch
  in [0,1]. `planScoring`/`dtype_for` nehmen jetzt `DType`.
- **Präzisionsmodell (Nutzerentscheidung):** Encoding-Präzision = **Index-Einstellung** (Speicher-Dtype des
  Index, heute `ModelDescriptor::storage_dtype` → `IndexHeader`). Der Wunsch pro Task gilt **nur fürs Scoring**.
  `EmbeddingTask`/`EntryMetadata`/`EmbeddingBackend`/`TextQuery` haben kein Präzisionsfeld mehr.
  Weg des Wunsches: `ResidentTask::Search { precision }` → `SimilarityParams.precision` → Expander →
  **`OperationConfig.precision`** (neues Feld) → Runner (die Payload erreicht Runner nicht, weil der
  `ValueBuilder` sie verbraucht). Fassade: `Resident::search(index, query, top_k, precision)`; `index_tree`
  ohne Präzision; `Precision` in `lib.rs` exportiert; `tests/turn_on_api.rs` erweitert. Konfigurierbare
  Index-Präzision pro Index → Montage-Stufe 06.
  GPU-Profile auf dem Mirror: nur Profile, deren Dokument-Dtype zum Index-Dtype passt (5d).
- **Write-Kernel:** `embedding_write(EmbeddingWriteParams p)` (Struct-Konvention wie alle Bibliothekskernel;
  Harness in `m/…/harness_embedding.rs` angepasst). Neu: `t/driver_write_launcher.rs` +
  `t/impl_write_kernel_launcher_for_driver_write_launcher.rs` (über `DriverLauncherDriver`),
  `t/write_kernel_params.rs`, `t/lib_tensor_device_addr.rs`, `t/order_after_candle.rs` (Event auf dem
  Candle-Stream + `cuStreamWaitEvent` auf dem Lane-Stream).
- **Device-Pfad:** `t/impl_transformer_model_forward_hidden.rs` (Hidden `[rows, seq, hidden]` F32 bleibt
  auf dem Device), Eingabeprüfung als `l/…/impl_encoder_encode_async/a/check_encode_input.rs` (auch von
  `encode` genutzt), `t/pool_on_device.rs` (Mean mit Maske + L2, Semantik wie CPU). GPU vs. CPU:
  Kosinus ≥ 0,999 mit F32- **und** F16-Encoder.
- **`GpuEncodeRunner`** (`t/gpu_encode_runner.rs`, `t/impl_batch_runner_for_gpu_encode_runner.rs`,
  `t/launch_encode.rs`, `t/pending_encode.rs`, `t/pooled_rows.rs`, `t/gpu_encoder_for.rs`):
  Embedding → Encoder-Lease nicht blockierend (`request_model`; nicht `Ready` → Batch scheitert, Ticket wird
  verworfen), Forward + Pooling je Token-Batch auf dem Candle-Stream, Lane danach geordnet, `Launch::Pending`;
  `collect` holt die Zeilen, ordnet sie den Tasks zu, Event-Fehler → alle Tasks scheitern. Encoder je Dtype:
  `encoders: Vec<(DType, ModelId)>`, Auswahl nach `op.config.dtype` (= Speicher-Dtype des Index), sonst
  der erste Eintrag. Pooling/L2 auf RAM-Zeilen synchron. Gemeinsame Task-Prüfung `t/embedding_outcome.rs`
  (auch CPU `embed_batch`).
- **`StepCloser`** (vorher `CpuStepCloser`) mit Feld `device: DeviceClass`; `close`, `close_output`
  (für `StepOutput`), `run_each`; `t/op_error.rs`.

## Entscheidungen des Nutzers (diese Session, verbindlich)
1. Index-Präzision ist Index-Einstellung; der Wunsch betrifft nur das Scoring (siehe oben).
2. **GPU-Zwischenergebnisse bleiben im VRAM** (`materialize == false` → `StepOutput::Device`), um unnötige
   Transfers zu vermeiden. Die materialisierende Folge-Op gibt die Workspace-Region frei. Bekannte Grenze:
   Abbruch zwischen zwei Schritten → Region bleibt bis zum Neustart belegt.
3. **GPU-IndexWrite:** Die GPU-Subengine schreibt in ihren **VRAM-Index**; der Manager synchronisiert
   **bidirektional** VRAM ↔ RAM über Stamps („wer auch immer in seinen Index schreibt, es wird synchronisiert“).
   **Nichts neu bauen, was schon existiert:** Erst klären, welcher vorhandene Pfad das leistet.

## Offen – als Erstes (Recherche, keine Implementierung vor Klärung mit dem Nutzer)
- Vorhandenen Weg „Kernel schreibt in Index-VRAM → Commit in den RAM-Index“ vollständig nachvollziehen:
  - `l/communication_slot.rs` (`deferred: Vec<EmbeddingWrite>`, `QueueConsumer`, `DeviceReadback`)
  - `m/impl_communication_slot_complete/` (`complete`, `try_complete`, `run_pass` → `process_write` liest den
    Slot zurück und schreibt in den `Index`)
  - `b/embedding_write.rs` (`{entry, segment, slot}`)
  - Wer befüllt die Write-Queue (Kernel? Host?), woher bekommt der Encoder seinen Ziel-Slot
    (Doku: „Der Manager vergibt den Slot vorab, der Encoder schreibt direkt hinein, das Gültigkeitsbit wird
    erst nach dem Event gesetzt“; „Indexaufbau durch Kernel“: Arena-Bereich vorab, Kernel schreibt per Cursor,
    Commit im Kommunikationsslot)
  - Bezug zu `IndexBuild`/`BumpSegment` (`h/index_build.rs`, `i/impl_index_build_reserve/`),
    `KernelSync` (`k/kernel_sync.rs`, `m/impl_kernel_sync_*`), `GpuManager::write_back`
    (`n/impl_gpu_manager_write_back/`), `InnerState::reserve`/`place`/`write_slot`/`commit`
    (`m/impl_inner_state_place/`), `publish_segment`.
  - Befund aus der Analyse: `write_back(placed: Some(SlotRef))` bindet nur Slots in veröffentlichten
    Segmenten; `InnerState::reserve` legt bevorzugt in unveröffentlichte Segmente; in `write_back` fehlt der
    `commit` eines per Kernel geschriebenen Slots. Prüfen, ob der Kommunikationsslot-Pfad das schon abdeckt.
  - Ergebnis dem Nutzer **auf Konzeptebene** (ohne Interna) vorlegen; der Nutzer kennt die internen Namen nicht.
- Danach: GPU-IndexWrite-Runner auf dem vorhandenen Weg (Eingabe ist RAM, `materialize_flag` erzwingt RAM vor
  IndexWrite; Write-Kernel über `write_embeddings_gpu` + `DriverWriteLauncher`).
- `StepOutput::Device` (Entscheidung 2): `device_base` liefert heute nur IndexSegments-Adressen
  (`g/impl_gpu_backend_backend_for_cuda_backend/` → auf Workspace erweitern); Workspace-Allokator über
  `VramManager::reserved()` → `ReservedVram.allocators`; Pooling/L2/DeviceToRam lesen die Region
  (`TensorRef.region().read`), geben sie frei und reichen sie bei `materialize == false` durch.
  Arenen brauchen Kapazitäten (`GpuConfig.arenas`, Default 0).

## Danach
- **5d:** Similarity/TopK auf der GPU über den Mirror (`GpuManager::ensure` + publish + `sync_to_vram`,
  `dense_dot` über `GpuKernels`, Slot → Entry, TopK, `stale`); Wunsch → `ProfileSelector` über Profile mit
  passendem Dokument-Dtype. Test: 100 normierte Vektoren, Query = Kopie eines Eintrags → Rang 1, Score ≈ 1;
  Vergleich mit `run_similarity`.
- **5e:** `gpu_handle_factory` (Kalibrierung blockierend beim Start mit `CalibrationStore` +
  `MissingPolicy::ExplicitCalibrate`, Ablage `<index_dir>/calibration`; Arenen setzen; Encoder je benötigtem
  Dtype registrieren und im Init-Weg laden, z. B. `ModelId("<m>@F16")` mit `compute_dtypes.gpu = F16`, nur wenn
  fp16 verfügbar; Indexe anhängen; `LaneResourceConfig` mit `completion`, `FinishedRouter` über
  `owns_tag`/`on_finished`, `SubengineHandle::new(…, DeviceKind::Gpu, …)`; CPU-Handle für Tokenization ohne
  Encoder-Angebot). End-to-End-Test mit Zählerbeleg.

## Regeln (unverändert)
- Englisch in Code/Bezeichnern/Kommentaren; Kommentare minimal, keine Plan-Referenzen.
- Ein Typ pro Datei, eine Impl-Methode pro Datei, Helfer in `impl_…/a/`, Tests in `<ebene>/test/<name>.rs`
  mit `#[cfg(test)] #[path = "test/<name>.rs"] mod tests;`. Non-leaf-Module nur Deklarationen.
- Direkte `use`-Pfade, keine Alias-Ketten; keine const/static assertions; keine Verifikation über Logging.
- Hygiene-Tests: `dependency_direction`, `alias_chain_hygiene`, `api_hygiene` (nur `pub fn` ohne
  Tensor/Zeiger), `module_layout_hygiene`.
- Keine neuen Crates ohne Rückfrage. Fragen an den Nutzer auf Konzeptebene stellen.
- Vordefinierte Kommandos: `runTests`, `read.Cargo.toml`.