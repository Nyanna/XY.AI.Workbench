# Übergabe: 04 CPU-Executor – Stufen 4b und 4c umsetzen

Projekt: `/home/user/xyan/xy.ai.workbench/rag/resident` (Rust, Ausgabe `./.bin`, Tests über MCPC `runTests`).
Stufe 4a ist erledigt; Entwurf und Befunde: `project/turn_on/notes/04_cpu_design.md` (zuerst lesen). Plan:
`04_cpu_executor.md` (Ziel, Stufen, Abnahme) – wo er vom Entwurf abweicht, gilt der Entwurf (W1–W6 unten).
Ausgangslage Tests: 2723 bestanden, 3 ignoriert; in 4a wurde kein Code geändert.

- Dokumente wurden angefügt

## Ziel

Die CPU-Subengine führt alle Ops der Embedding- und Similarity-Kette für `ResidentStep =
EngineStep<ResidentTask, ResidentTaskError>` aus und hängt als `SubengineHandle` (Name `"cpu"`) an der Engine.
Abnahme: End-to-end-Unit-Tests der CPU-Kette grün, `DeviceCounters` zeigt Ops nur auf `Cpu`, bestehende Tests
unverändert grün.

## Vom Nutzer bestätigter Entwurf: eine Ressource je Ressourcenart

Die Ressourcen ziehen Operationen selbst aus den Queues; batchfähige Ressourcen ziehen gleichartige nach. Je Art
eine `LaneResource<OpMeta, ResidentStep>` mit eigenem Runner und eigener Batch-Regel, alle in **einer**
`SubengineLoop` über `own = wiring.ops_queue(QueueKind::Cpu)` und `shared = Some(wiring.ops_queue(QueueKind::Shared))`.

Der **Resolver** ist das Feld `SubengineLoop::resolver` (`f/resource_resolver.rs`,
`Arc<dyn Fn(&ResourceRequirements) -> Option<ResourceKey>>`); die Schleife ruft ihn je Queue-Eintrag auf, der Schlüssel
wählt die Ressource aus ihrer `ResourceRegistry`; `None` lässt den Eintrag liegen (für andere Subengines).

| Schlüssel | Requirement (`kind`, `model`, `index`) | Ops | `BatchLimit` | Runner hält |
|---|---|---|---|---|
| `tok:<model>` | Tokenizer/Normalizer + model | Tokenization | `Tasks(n)` | `Arc<CpuSubengine>`, Zähler |
| `enc:<model>` | Encoder + model | Embedding; Pooling (Identität); L2Normalization (idempotent nachnormieren) | `Tokens { token_budget, max_seq_len, pad_token_id }` | `Arc<CpuSubengine>`, Zähler |
| `index:<index>` | Index + index | IndexWrite | `Tasks(1)` | `Arc<IndexStore>`, `WritePlanRegistry`, Zähler |
| `scorer:<index>` | Scorer + index | Similarity, TopK | `Tasks(1)` | `Arc<IndexStore>`, Zähler |

Je Schlüssel: `ResourceSlot { key, requirements }` und ein `ResourceLoader`, der bei **jedem** `load()` die
`LaneResource` neu baut (`CpuSubengine::lane_resource(cfg, runner)` → `Arc::try_unwrap`), weil `run_iteration`
`evict_expired` aufruft (RAM-TTL 30 s) – ein Einmal-Loader wie im Test würde danach nie wieder laden.
`InitStarter`: Ticket inline ausführen (`ticket.run(Instant::now())`).

## Abweichungen vom Plan (begründet, Nutzer informiert)

- W1: kein `CpuPayload`/`CpuRunner` für `EngineStep`. `CpuPayload::execute_batch(batch, ctx)` ist statisch und
  erreicht weder `WritePlanRegistry` noch `IndexStore` noch Zähler. Stattdessen eigene Runner je Art, die den
  bestehenden Vertrag `BatchRunner<ResidentStep>` (`f/batch_runner.rs`) implementieren: `run` rechnet synchron,
  schließt jede Task ab und gibt `Launch::Finished`; `collect` ist unerreichbar (nichts tun). `CpuContext::new(&sub,
  lane)` (`m/impl_batch_runner_for_cpu_runner/a/impl_cpu_context_new.rs`) dort, wo Tokenizer/Encoder gebraucht werden.
- W2: kein `CpuManager::attach` – öffnet nur die Parquet-Datei als eigenen `FileLazyIndex` (kein Overlay, scheitert
  ohne Datei). Index-/Scorer-Runner halten den `Arc<IndexStore>` aus 03 (`t/index_store.rs`).
- W3: IndexWrite über `IndexStore::upsert(id, vector, &ChunkMeta)` (`t/impl_index_store_upsert.rs`, inkl.
  `check_entry_owner`), **nicht** `Index::write_many`: `Index::write` auf `EntryStore` behält das alte Meta
  (`MetaSource::Keep`) und panict per `assert_eq!` bei falscher Vektorlänge.
- W5: eine `LaneResourceConfig` je Schlüssel statt einer gemeinsamen.
- W6: Similarity über `run_similarity` (`f/run_similarity/run_similarity.rs`) mit eigener `CandidateSource`
  über `IndexStore`, nicht `ctx.score` (nur F16 + attach).
- Offen W4 (nicht ändern ohne Rückfrage): `t/batch_info_for.rs` liefert für Tokenization Zeichenlängen, `BatchMeta`
  verlangt die Zeilen von `sequences()` (bei Tokenization leer) → nur Warn-Log je nachgezogenem Tokenization-Claim.

## Stufe 4b – BatchPayload, Runner, Zähler

1. `impl BatchPayload for EngineStep<ResidentTask, ResidentTaskError>` (`b/batch_payload.rs`; Orphan-Regel ok, alles
   crate-lokal): `batch_key()` = `batch_key_for(&self.step.node.operation)` (`t/batch_key_for.rs`); `sequences()` =
   bei Embedding die `RamData::TokenSequences` aus `ChainInput::Upstream(handle).get()` bzw. `ChainInput::Data`,
   sonst `&[]`. Konsistent zu `batch_info_for`/`OpMeta::seq_lengths`.
2. `DeviceCounters` (Schicht `t`): `AtomicU64` je `(DeviceClass, OperationKind)` (DeviceClass enthält `Gpu(u32)` →
   z. B. `Mutex<HashMap<DeviceClass, [AtomicU64; 9]>>` oder vorab angelegte Geräte), `add(device, kind, n)`,
   `snapshot() -> DeviceStats` (`t/device_stats.rs`, `OpClass` ↔ `OperationKind` 1:1). Geteilt (Arc) zwischen allen
   Runnern (später auch GPU, 05) – Quelle für `Resident::stats()`.
3. Gemeinsamer Abschluss je Task (Hilfsfunktion, z. B. in `impl_…/a/`):
   - Eingabe: `step.step.node.input` – `ChainInput::Data(StepOutput)` oder `Upstream(OutputHandle)` (`.get()`).
   - Erfolg: `step.step.finish(StepOutput::Ram(..), &*step.sink)`; `Err(StepError)` → wie Fehler behandeln.
   - Fehler: `step.step.fail(ResidentTaskError::Op { kind, device: DeviceKind::Cpu, reason }, withdraw)` mit
     `withdraw = || withdraw_pending(&own, |m: &OpMeta| m.task_id == id) + dasselbe für shared`
     (`f/withdraw_pending.rs`; `EngineSink::withdraw` ist über `dyn FollowUpSink` nicht erreichbar). Runner brauchen
     dafür `own`/`shared`-Queues als Felder.
   - Panics je Task mit `catch_unwind(AssertUnwindSafe(..))` abfangen → Op-Fehler; andere Tasks des Batches laufen weiter.
   - Zähler je erfolgreich ausgeführter Op auf `DeviceClass::Cpu` erhöhen.
4. Op-Vertrag (Doc-Tabelle an `ResidentTask`, `t/resident_task.rs`) – unverändert einhalten:
   - Tokenization: `TextList` → `TokenSequences`. Je Text: `prefix` aus `OperationConfig` voranstellen (Engine setzt
     ihn, B2), `ctx.preprocess(model, ..)`, `ctx.tokenizer(model)?.handle().tokenizer().encode(text, true)`, auf
     `max_seq_len` kürzen (Vorlage für Spezialtoken/Kürzung: `f/encode_and_batch/b/encode_texts/`). Lease freigeben.
   - Embedding: `ExecBatch::batches` (bei `Tokens`-Limit `Some`): je `Batch { rows, seq_len, input_ids,
     attention_mask, positions }` Eingabe `[2, rows, seq_len]` U32 (erst ids, dann Maske, LE) und Ausgabe
     `[rows, dim]` F16 als `TensorRef::new(AccessRegion::new(Arc::new(HostBuffer::new(bytes))), Layout::contiguous(&shape,
     dtype))` (`a/host_buffer.rs`, `g/materialize/a/impl_host_buffer_new.rs`, `b/layout.rs`, `c/access_region.rs`),
     `ctx.encode(model, &input, &output, rows, seq_len)`, F16 lesen, Zeilen über `positions` in die konkatenierte
     Reihenfolge, per `ExecBatch::spans` auf Tasks verteilen → `Floats` rows×dim (dim = `encoder.output_dim()` bzw.
     `OperationParams::dimension`). Encoder poolt+normiert bereits (`PoolNorm`). Vorlage:
     `r/impl_engine_builder_start/a/impl_notification_topology_new/test/impl_notification_topology_new/embed.rs`.
   - Pooling: Identität auf rows×dim. L2Normalization: zeilenweise auf Länge 1 (idempotent).
   - IndexWrite: `WritePlanRegistry::take(task_id)` (`t/impl_write_plan_registry_take.rs`); fehlt → Op-Fehler;
     Zeilenzahl ≠ Einträge → `Contract`; je Zeile `encode_vector(store.index().dtype(), row)` + `ChunkMeta::decode(meta)`
     → `IndexStore::upsert` → `HitList` mit `(EntryId, 0.0)`.
   - Similarity: Query = `Floats` (dim). `CandidateSource` über `IndexStore`: `Scope::All` → `stamps()` → `read(id)` →
     `decode_vector(dtype, &payload.vector)` (`t/decode_vector.rs`), leere Vektoren überspringen; andere Scopes →
     Op-Fehler. `run_similarity(&source, &[query], &SimilarityParams { index, top_k: usize::MAX, scope, scoring,
     precision, extensions })` (`e/similarity_params.rs`); `scoring` aus `OperationConfig::scorer` (Expander schreibt
     `format!("{scoring:?}")` → `"Cosine" | "DotProduct" | "NegEuclidean"`, `a/scoring.rs`) → `HitList` (alle Kandidaten,
     Rangfolge `rank_orderSimilarity`).
   - TopK: `HitList` nach `rank_orderSimilarity` sortieren, auf `OperationParams::top_k` kürzen.
   - DeviceToRam, Inference und unpassende Op/Ressource-Kombinationen → Op-Fehler.
5. Unit-Tests je Runner/Op (kleine synthetische Eingaben; Modell über
   `Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small")`, Vorlage `…/e5_dir.rs`): Embedding von
   `"passage: Hallo"` → dim 384, L2-Norm 1 ± 1e-4; IndexWrite schreibt meta (über `IndexStore`, `ChunkMeta::decode`);
   Similarity/TopK auf bekannten Vektoren; fehlender Write-Plan → Fehler; Panic einer Task lässt andere durch.
   Schritte/Tasks bauen: Vorlagen `t/test/resident_fixtures/`, `t/test/impl_value_builder_for_resident_values/`.

## Stufe 4c – CPU-Handle-Factory

1. `r/impl_engine_builder_handle_with.rs` und `r/impl_engine_builder_subengine_handle.rs`: `fn` → `pub(crate) fn`
   (`batch_probe` ist schon `pub(crate)`). Sonst keine Builder-Änderung.
2. `cpu_handle_factory(cfg: CpuSetup, deps: …) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError,
   ResidentStep, (), ()>` (`o/handle_factory.rs`). `CpuSetup`: cores, lanes, token_budget, Modell (`ModelId`,
   `ModelSetup`/`ModelDescriptor`), Indexe `Vec<Arc<IndexStore>>`, `WritePlanRegistry`, `Arc<DeviceCounters>`,
   `Arc<ModelRegistry>`, `Arc<QueueRegistrations>` (Engine liefert keine; Montage erzeugt sie, geteilt mit GPU).
   Ablauf im Closure (`&EngineWiring`):
   - `CpuSubengine::new(CpuSubengineConfig::new("cpu", CpuTopology::single_socket(cores, lanes)?), CpuDeps { models,
     registrations })`, dann `register_model(model, setup)`.
   - `notifier = wiring.topology.notifier(i)` mit `i` = Position von `"cpu"` in `wiring.names`.
   - Je Schlüssel `LaneResourceConfig { own, shared, filter, completion: None, limit, notifier, kind, device:
     DeviceHandle::Cpu }`; `filter` = Op-Art passt zur Ressource (z. B. `enc:` nimmt Embedding/Pooling/L2).
   - `ResourceRegistry::new(lifecycle)`, `register(key, MemoryClass::Ram, loader)`; `SubengineLoop::new(own, shared,
     registry, slots, resolver, filter, init)`.
   - `feeds: FeedFactory = Arc::new(move || vec![Box::new(Arc::clone(&loop_)) as Box<dyn FeedStep>])`.
   - `router: FinishedRouter = Arc::new(Err)` (CPU parkt nichts in `in_flight`).
   - `Ok(SubengineHandle::new(subengine, DeviceKind::Cpu, feeds, router))`; Name muss `Subengine::name()` sein.
   `pad_token_id`: `LoadedTokenizer::pad_token_id()`; `max_seq_len`: `ModelDescriptor::max_seq_len`.
   Vorlage Registry+Loader+execute: `…/impl_notification_topology_new/lane_resource_has_one_lane_per_topology_lane_and_runs_claims.rs`.
3. Tests (Engine nur mit CPU-Handle; Engine-Aufbau mit Resident-Teilen: Vorlage
   `t/test/resident_engine_types/engine_starts_with_resident_parts_and_without_sub_engine.rs`; Index über
   `EngineBuilder::index(id, store.index())`, Model über `ModelDescriptor::e5_small_repo_default(..)`):
   - Embed ohne target → `futures::executor::block_on(task.wait())`, eigener Watchdog-Thread lässt den Test nach 120 s
     scheitern → 384-dim, normiert.
   - Embed mit target → Index enthält Einträge mit meta.
   - Search auf diesen Index → passender Eintrag auf Rang 1.
   - `DeviceCounters` nur `Cpu`; Shutdown sauber (keine hängenden Threads).

## Projektregeln (gelten unverändert)

- Neue Dateien in Schicht `t` (darf nur `a`–`t` importieren; `tests/dependency_direction.rs`), Deklaration in `src/t.rs`.
- Ein Typ pro Datei (`<type_snake>.rs`), eine Impl-Methode pro Datei (`impl_<type>_<method>.rs`), Hilfsfunktionen in
  `impl_…/a/`, Tests in `t/test/<impl_stem>/<case>.rs` via `#[cfg(test)] #[path = "test/<impl_stem>.rs"] mod tests;`.
  Keine `mod.rs`/generischen Namen in neuen Dateien; Non-leaf-Module nur Deklarationen und Re-Exports.
- Englisch in Code/Kommentaren; Kommentare minimal, keine Planverweise. Direkte `use`-Pfade, keine Alias-Ketten/-Importe.
- Keine const/static assertions; Verträge nie über Logausgaben prüfen; Belege über Rückgabewerte und Zähler.
- Keine neuen Crates/Features ohne Rückfrage. Bestehende Verträge implementieren, nicht umbauen; nötige
  Vertragsänderung vorher als Frage melden.
- Fragen an den Nutzer eigenständig formulieren (er hat nicht deinen Kontext): Hintergrund, Optionen, Empfehlung.
- Jede Stufe endet mit grünem `runTests`, nicht weniger grünen Tests als vorher.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/notes/04_cpu_design.md)

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/04_cpu_executor.md)