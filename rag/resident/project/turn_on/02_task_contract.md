# 02 – Task-Vertrag: TaskResolver, ValueBuilder, plan_error, BatchProbe

**Ziel:** Konkrete Implementierungen der Pflichtteile von `EngineBuilder::start()` für Embedding und Similarity,
mit festgelegten Typen für `D, T, E, V, R, OE` und einem Op-I/O-Vertrag, an den sich `04`/`05` halten.

**Voraussetzungen:** keine (parallel zu 01/03).

**Kontext:**
- Verträge: `h/task_resolver.rs`, `j/value_builder.rs`, `d/plan_error_fn.rs`, `k/batch_probe.rs`
- Datentypen: `g/task_spec.rs`, `d/embedding_task.rs`, `f/similarity_spec.rs`, `e/similarity_params.rs`,
  `g/chain_input.rs`, `f/step_output.rs`, `d/ram_data.rs`, `l/engine_step.rs`, `j/engine_payload.rs`,
  `l/late_sink.rs`, `b/task_context.rs`, `i/step_payload.rs`, `g/operation_node.rs`
- Vorlage (Testdouble): `r/test/impl_engine_builder_workers/impl_value_builder_for_engine_values.rs`,
  `…/impl_task_resolver_for_fixed_resolver_engine.rs`, `…/base_engine.rs`
- Expander: `j/impl_expander_for_standard_expander/a/expand/expand.rs`

---

## Stufe 2a – Typen festlegen

```text
Lege die Typparameter für den Produktivbetrieb fest und dokumentiere sie in einer Typ-Alias-Datei
(z. B. t/resident_engine_types.rs):

- D  = ResidentTask (neues enum, Clone):
       Embed  { texts: Vec<String>, mode: EmbeddingMode, model: ModelId, target: Option<IndexWriteRequest> }
       Search { query: Vec<f32>, index: IndexId, model: ModelId, top_k: usize, scoring: Scoring }
  IndexWriteRequest { index: IndexId, entries: Vec<(EntryId, Vec<u8> /* meta */)> }  // len == texts.len()
- T  = StepOutput   (fest durch EnginePayload)
- E  = ResidentTaskError (neues enum, Clone + Debug + Display; Varianten Plan(String), Op{kind, device, reason},
       Index(String), Cancelled). Clone ist Pflicht (StepPayload::fail).
- V  = EngineStep<ResidentTask, ResidentTaskError>   (erfüllt `V: From<EngineStep<D, E>>` trivial)
- R  = (), OE = ()   (wie im Testdouble; begründen, falls abweichend nötig)

Prüfe gegen die Where-Klauseln von Engine/EngineBuilder/EngineSink, dass diese Wahl kompiliert, und halte das
mit einem Kompiliertest (Unit-Test, der EngineBuilder::<…>::new() instanziiert) fest.
```

## Stufe 2b – Op-I/O-Vertrag

```text
Lege den Ein-/Ausgabevertrag je OperationKind als Dokumentkommentar am Typ `ResidentTask` (oder einer eigenen
Datei t/op_contract.rs mit Konstanten/Hilfsfunktionen) fest. Ausgangspunkt (vor Festlegung gegen bestehende
Tests von CpuContext/encode, run_similarity und materialize_flag prüfen):

| Op              | Eingabe                                   | Ausgabe                                        |
|-----------------|-------------------------------------------|------------------------------------------------|
| Tokenization    | Ram(TextList)                             | Ram(TokenSequences) (Präfix aus OperationConfig)|
| Embedding       | Ram(TokenSequences)                       | Device(..) wenn !materialize, sonst Ram(Floats) rows×seq×dim |
| Pooling         | Embedding-Ausgabe                         | rows×dim                                        |
| L2Normalization | Pooling-Ausgabe                           | rows×dim, normiert                              |
| DeviceToRam     | Device(..)                                | Ram(Floats)                                     |
| IndexWrite      | Ram(Floats) rows×dim                      | Ram(HitList) mit (EntryId, 0.0) je Zeile        |
| Similarity      | Ram(Floats) dim (eine Query)              | Ram(HitList) Kandidaten                         |
| TopK            | Ram(HitList)                              | Ram(HitList) sortiert, gekürzt auf top_k        |

Die Zeilenzahl (rows) und dim werden aus OperationParams (dimension) und der Eingabe abgeleitet, nicht geraten.
Hilfsfunktionen zum Lesen/Schreiben dieser Formate (z. B. floats_to_rows, rows_to_floats) mit Unit-Tests.
Abschließend: Abbildung des End-Outputs auf TaskResult (Embeddings/EntryRefs/Hits) als Funktion
`fn task_result(kind, StepOutput) -> Result<TaskResult, ResidentTaskError>` mit Tests.
```

## Stufe 2c – TaskResolver und WritePlanRegistry

```text
Implementiere `ResidentResolver: TaskResolver<ResidentTask, StepOutput, ResidentTaskError>`:
- Embed  → TaskSpec::Embedding { task: EmbeddingTask { input: Many(texts), model, mode, precision: Default,
           target: None, extensions: Default }, target_index: target.map(|t| t.index) }
- Search → TaskSpec::Similarity(SimilaritySpec { params: SimilarityParams { index, top_k, scope: Scope::All,
           scoring, precision: Default, extensions: Default }, model, scorer: ScorerChoice::Vector(scoring) })
- TaskId: fortlaufender AtomicU64 im Resolver (eindeutig je Engine).

Implementiere `WritePlanRegistry` (Arc, Mutex<HashMap<TaskId, IndexWriteRequest>>) mit `insert`, `take`,
`discard`. Der ValueBuilder legt dort den Write-Plan ab (die Task-Daten D gehen im build() in den Besitz des
ValueBuilders; OperationConfig hat keinen Erweiterungsslot, daher dieser Weg). Der IndexWrite-Executor (04/05)
holt ihn per `take(task_id)`. `discard` wird bei Fehlern aufgerufen (Leak-Schutz; Test dafür).

Tests: Resolver-Mapping beider Varianten inkl. top_k = 0 (Expander liefert dann ZeroTopK → plan_error-Pfad),
Registry insert/take/discard, Längeninvariante entries.len() == texts.len() wird vor dem Submit geprüft.
```

## Stufe 2d – ValueBuilder, plan_error, BatchProbe

```text
Implementiere `ResidentValues: ValueBuilder<ResidentTask, StepOutput, ResidentTaskError, EngineStep<…>>` nach dem
Muster des Testdoubles EngineValues, aber produktiv:
- Erstes ChainInput aus D: Embed → Data(Ram(TextList(texts))), Search → Data(Ram(Floats(query))).
- Knoten je PlanStep mit OperationNode::new(id, step.planned.clone(), input, step.meta.materialize, task.clone()),
  Verkettung über ChainInput::Upstream(node.output_handle()), TaskContext::new(id, priority, 1).
- sink: LateSink<ResidentTask, ResidentTaskError>, nach start() an engine.sink() gebunden (06).
- Write-Plan in die Registry legen, wenn target gesetzt.
- BatchInfo für Tokenization/Embedding aus den Textlängen (Batching über LaneResource), sonst None.

plan_error: `Arc<dyn Fn(&PlanError) -> ResidentTaskError>` → ResidentTaskError::Plan(e.to_string()).
BatchProbe: setzt OpMeta::batch für Folgeschritte aus dem Payload (TokenSequences-Längen), damit Embedding-Ops
batchbar sind. Falls das für den ersten Lauf nicht nötig ist, bewusst weglassen und begründen.

Tests (Unit, ohne Engine): build() erzeugt Ketten der erwarteten Länge für Embed mit/ohne target und für Search;
erster Input korrekt; Registry-Eintrag nur mit target.
```

**Abnahme (gesamt):** Alle neuen Unit-Tests und alle bestehenden Tests grün; ein Kompiliertest zeigt, dass
`EngineBuilder<ResidentTask, StepOutput, ResidentTaskError, EngineStep<…>, (), ()>` mit Resolver, ValueBuilder und
plan_error `start()` bis zur Subengine-Prüfung durchläuft (ohne Subengine: definierter Fehler oder Start ohne
Ausführung; Verhalten dokumentieren).

## Nicht-Ziele

Cross-Encoder, Multi-Vector/MaxSim, Scopes außer `All`.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)