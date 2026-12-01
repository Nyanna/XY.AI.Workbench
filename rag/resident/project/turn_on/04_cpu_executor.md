# 04 – CPU-Executor: Ops auf der CPU-Subengine ausführen

**Ziel:** Die CPU-Subengine führt alle Ops der Embedding- und Similarity-Kette aus. Dazu wird sie als
`SubengineHandle` (Feeds + Lane-Routing) an die Engine gehängt. Das ist die fehlende Ausführungsschicht aus Befund B1.

**Voraussetzungen:** 02 (Typen, Op-Vertrag, WritePlanRegistry), 03 (Meta-/Vektor-Codec).

**Kontext:**
- Handle: `j/subengine_handle.rs`, `k/impl_subengine_handle_new.rs`, `i/feed_factory.rs`, `g/finished_router.rs`,
  `o/handle_factory.rs`, `r/impl_engine_builder_handle_with.rs` (privat → `pub(crate)`),
  `r/impl_engine_builder_start/a/impl_subengine_handle_feeds_for_worker.rs`, `…/impl_subengine_handle_on_finished.rs`
- Feed-Schleife: `g/subengine_loop.rs`, `h/impl_subengine_loop_new.rs`, `i/impl_feed_step_for_arc/`,
  `h/feed_step.rs`, `e/resource_exec.rs`
- Lanes/Batching: `h/lane_resource.rs`, `h/lane_resource_config.rs`, `k/impl_resource_exec_for_lane_resource/`,
  `k/impl_cpu_subengine_lane_resource/`, `b/batch_payload.rs`, `b/batch_meta.rs`, `i/impl_batch_meta_for_op_meta.rs`
- Runner: `f/batch_runner.rs`, `k/cpu_runner.rs`, `m/impl_batch_runner_for_cpu_runner/`, `l/cpu_payload.rs`
- Rechenbausteine: `l/impl_cpu_context_tokenizer.rs`, `l/impl_cpu_context_preprocess/`,
  `l/impl_cpu_context_encode/`, `l/impl_cpu_context_score/`, `l/impl_cpu_context_index.rs`,
  `f/run_similarity/` (Referenz: `run_similarity`, `CandidateSource`)
- Subengine: `j/cpu_subengine.rs`, `l/impl_cpu_subengine_new/`, `l/impl_cpu_subengine_new/a/cpu_deps.rs`,
  `d/cpu_subengine_config.rs`, `d/impl_cpu_topology_single_socket/`, `k/impl_cpu_subengine_register_model/`,
  `j/impl_cpu_manager_attach/`
- Abschluss eines Schritts: `j/impl_step_payload_finish/` (`finish(output, sink)`),
  `m/impl_follow_up_sink_for_engine_sink/b/impl_step_payload_fail/` (`fail(error, withdraw)`)
- Testvorlagen: `r/impl_engine_builder_start/a/test/impl_subengine_handle_subengine/fixture_subengine.rs`,
  `r/impl_engine_builder_start/a/test/impl_worker_loop_new/`, `…/impl_notification_topology_new/test/…score_job.rs`
  (ScoreJob als CpuPayload-Beispiel)

---

## Stufe 4a – Analyse und Entwurfsnotiz (kein Produktivcode)

```text
Lies die Kontextdateien und beantworte in project/turn_on/notes/04_cpu_design.md knapp:
1. Wie wird ein Eintrag aus der Engine-CPU-Queue (Queue<OpMeta, V, R, OE> aus EngineWiring::ops_queue) von einer
   SubengineLoop/LaneResource geclaimt? Passen die Typen (`Queue<M, P, (), ()>` mit P = EngineStep) zu R = OE = ()?
2. Wie greifen feeds_for_worker, FinishedRouter und GpuCompletion ineinander (CPU: synchron, kein collect)?
3. Welche Ops darf die CPU laut Planner ziehen (capabilities/offers der CpuSubengine, ExecutionEnvironment)?
4. Wie lädt CpuContext Tokenizer/Encoder für eine ModelId (register_model, CpuDeps.models/registrations)?
5. Wie erreicht der Executor den Index für IndexWrite/Similarity (CpuManager::attach + CpuContext::index)?
6. Liefert der Expander bei CPU-only `materialize = true` für alle Schritte (materialize_flag)?
Liste Widersprüche zum Op-Vertrag aus 02 und schlage Korrekturen vor. Bei einer nötigen Vertragsänderung: stoppen
und nachfragen.
```

**Abnahme:** Notiz liegt vor, offene Fragen sind beantwortet oder eskaliert.

## Stufe 4b – `CpuPayload` für `EngineStep`

```text
Implementiere BatchPayload und CpuPayload für EngineStep<ResidentTask, ResidentTaskError> (bzw. einen Newtype,
falls Orphan-/Kohärenzregeln oder die BatchMeta-Kopplung das erfordern; begründen).

execute_batch(batch, ctx) verteilt nach step.node.operation.descriptor-Kind:
- Tokenization: ctx.tokenizer(model) + Präfix aus OperationConfig.prefix, max_seq_len kürzen → TokenSequences
- Embedding: ctx.encode(model, input, output, rows, seq_len) über die vorhandenen TensorRef-Wege
- Pooling (laut descriptor.pooling, für e5: Mean mit Attention-Maske), L2Normalization
- IndexWrite: WritePlanRegistry::take(task_id) → encode_vector(dtype) + ChunkMeta-Bytes → Index::write_many
  → HitList (EntryId, 0.0); fehlt der Plan → Op-Fehler
- Similarity: Kandidaten aus dem Index (CandidateSource über ctx.index) + Scoring (ctx.score oder run_similarity)
- TopK: sortieren (rank_order wie run_similarity), kürzen
- DeviceToRam: auf CPU nicht erwartet → Op-Fehler
Jeder Schritt endet mit payload.finish(output, &*sink) oder payload.fail(err, withdraw); Panics werden pro Task
abgefangen und als Fehler gemeldet (kein Verlust anderer Tasks im Batch).

Batching: batch_key() nur für Tokenization/Embedding (gleiche ModelId + Op), sonst None; sequences() liefert die
Tokenfolgen für Embedding, sonst leer. Konsistenz mit OpMeta::seq_lengths (BatchMeta) sicherstellen.

Zähler: ein gemeinsamer `DeviceCounters` (AtomicU64 je (DeviceClass, OperationKind)), den Executoren
inkrementieren; Quelle für Resident::stats().

Unit-Tests pro Op mit kleinen synthetischen Eingaben (Tokenization und Embedding mit dem echten Modell unter
model/multilingual-e5-small, Pfad über CARGO_MANIFEST_DIR): Embedding von "passage: Hallo" ergibt dim=384,
L2-Norm 1 ± 1e-4; IndexWrite schreibt meta; Similarity/TopK auf einem ReferenceIndex mit bekannten Vektoren.
```

## Stufe 4c – CPU-Handle-Factory

```text
Mache EngineBuilder::handle_with (und falls nötig subengine_handle, batch_probe) `pub(crate)` – sonst keine
Änderung am Builder.

Implementiere `cpu_handle_factory(cfg: CpuSetup, deps: …) -> HandleFactory<…>`, die beim start():
1. CpuSubengine::new(CpuSubengineConfig { name: "cpu", topology: CpuTopology::single_socket(cores, lanes) … },
   CpuDeps { models, registrations }) baut und das Modell registriert;
2. die Indexe (IndexStore aus 03) per CpuManager::attach bekannt macht;
3. aus wiring.ops_queue(Cpu) und (shared) Queue eine LaneResourceConfig baut
   (completion: None, device: DeviceHandle::Cpu, kind passend, limit/notifier aus wiring);
4. CpuSubengine::lane_resource(cfg, Arc::new(CpuRunner::<EngineStep<…>>::new(…))) erzeugt;
5. eine SubengineLoop je Ressource baut und als FeedFactory (`Arc<dyn Fn() -> Vec<Box<dyn FeedStep>>>`) liefert;
6. FinishedRouter: CPU hat keine ausstehenden Lanes → Lane zurückgeben (Err(lane)), außer der Code zeigt anderes;
7. SubengineHandle::new(subengine, DeviceKind::Cpu, feeds, router) zurückgibt.
Der Name muss Subengine::name() entsprechen (sonst bricht start() ab).

Tests: Engine mit nur CPU-Handle starten und eine Embed-Task (ohne target) bis zum Ergebnis laufen lassen
(block_on(task.wait()) mit Timeout-Schutz, z. B. eigener Watchdog-Thread, der den Test nach 120 s scheitern lässt);
Ergebnis 384-dim, normiert. Zweiter Test: Embed mit target → Index enthält Einträge mit meta. Dritter: Search
auf diesen Index liefert den passenden Eintrag auf Rang 1. Shutdown sauber (keine hängenden Threads).
```

**Abnahme:** End-to-end-Unit-Tests der CPU-Kette grün; `DeviceCounters` zeigt Ops nur auf `Cpu`; bestehende
Tests unverändert grün.

## Risiken

- Typkopplung `Queue<M, P, (), ()>` vs. `Queue<OpMeta, V, R, OE>`: falls R/OE ≠ () nötig sind, in 02 nachziehen.
- Encoder-Lauf auf der CPU ist langsam; Tests mit wenigen kurzen Texten.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)