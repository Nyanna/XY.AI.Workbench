# 06 – Engine-Montage: `ResidentCore::open`

**Ziel:** Aus `ResidentConfig` eine laufende Engine bauen: Modell, Task-Vertrag, Indexe, CPU-/GPU-Handles,
Worker-Pool, gebundener Sink, Zähler. Danach Shutdown und Speichern.

**Voraussetzungen:** 01, 02, 03, 04 (Stufe 6a), 05 (Stufe 6b).

**Kontext:** `r/impl_engine_builder_start/impl_engine_builder_start.rs`, `r/impl_engine_builder_*.rs`,
`q/engine_builder.rs`, `o/engine.rs`, `p/impl_engine_sink/`, `l/late_sink.rs` (+ Bind-Methode suchen),
`q/impl_engine_enqueue_embedding.rs` (first_kind = Tokenizer), `q/impl_engine_enqueue_similarity.rs`,
`p/impl_drop_for_engine/b/impl_engine_shutdown/`, `h/impl_task_wait/`, `a/pool_config.rs`,
`d/impl_model_descriptor_e5_small_repo_default/`, `d/impl_model_descriptor_validate/`.

---

## Stufe 6a – CPU-only-Montage

```text
Implementiere `ResidentCore` (pub(crate)) mit:
- open(cfg: &ResidentConfig) -> Result<ResidentCore, ResidentError>
  1. Descriptor: ModelDescriptor::e5_small_repo_default(dtype) mit Pfaden relativ zu cfg.model_dir; validate().
     model.safetensors, tokenizer.json, config.json, 1_Pooling/config.json müssen existieren → sonst
     ResidentError::Model mit Pfad.
  2. Indexe: noch keine beim Start registrieren? → Prüfen: Planner kennt Indexe nur aus start() (builder.index).
     Daher: beim open alle vorhandenen <index_dir>/*.parquet öffnen (IndexStore aus 03); neue Indexe benötigen
     einen Neustart der Engine ODER werden vorab über cfg (Liste der Indexnamen) angelegt. Entscheide anhand des
     Codes, ob Indexe nach start() hinzugefügt werden können; sonst `ResidentConfig.indexes: Vec<String>` ergänzen
     (Fassade 01 anpassen) und dokumentieren.
  3. EngineBuilder::new().model(..).task_resolver(..).value_builder(..).plan_error(..)[.batch_probe(..)]
     .index(id, store.index())*.handle_with("cpu", cpu_handle_factory(..)).workers(PoolConfig{..}).start()
  4. LateSink an engine.sink() binden, bevor die erste Task eingereicht wird.
- embed(texts, mode, target) -> Result<Vec<Vec<f32>> | Vec<EntryId>, ResidentError> und
  similarity(vector, index, top_k) -> Result<Vec<HitResult>, ResidentError>:
  enqueue_embedding/enqueue_similarity + futures::executor::block_on(task.wait()), Abbildung über task_result (02).
- save(index), stats(), shutdown(): Engine-Shutdown, danach alle IndexStores speichern (Reihenfolge begründen).
- Drop ohne shutdown(): Engine-Drop übernimmt; Speichern nur explizit.

Tests: open mit fehlendem Modell → Model-Fehler; open/shutdown ohne Task; embed eines Textes; embed mit target +
similarity; shutdown während laufender Tasks verliert keine akzeptierte Task (Muster aus
no_accepted_task_is_lost_during_shutdown).
```

**Abnahme:** CPU-only-Montage end-to-end grün; keine hängenden Worker nach shutdown().

## Stufe 6b – GPU und Dual

```text
Erweitere open() um DeviceSelection:
- CpuOnly: wie 6a.
- GpuOnly: GPU-Handle(s) aus 05 + CPU-Handle nur mit Tokenizer-Offer (Encoder/Scorer nicht anbieten).
- Dual: CPU-Handle voll + alle GPU-Handles; Planner verteilt nach Leerlauf (encoder_environment).
Fehlt im GpuOnly-/Dual-Modus ein Gerät → ResidentError::Device (kein stiller Fallback auf CPU).

Tests: GpuOnly end-to-end mit Zählerprüfung; Dual: 32 Embed-Tasks parallel einreichen → alle fertig, Summe der
Encoder-Ops = 32 Zeilen-Batches (bzw. erwartete Batchzahl), Verteilung dokumentieren (nicht hart prüfen).
```

## Stufe 6c – Fassade verdrahten

```text
Resident::open/save/stats/shutdown delegieren an ResidentCore. index_tree/search bleiben bis 07/08 beim
"not wired"-Fehler. tests/turn_on_api.rs auf echtes Verhalten anpassen (open mit fehlendem Modell → Model-Fehler).
```

**Abnahme:** Alle Tests grün; `Resident` ist von außen öffnen und schließen.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)