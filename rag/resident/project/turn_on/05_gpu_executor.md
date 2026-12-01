# 05 – GPU-Executor: Ops auf der GPU-Subengine ausführen

**Ziel:** Die GPU-Subengine (GTX 1660 SUPER, SM 7.5, CUDA 13.3, JIT `sm_75`) führt Embedding/Pooling/L2 und
Similarity/TopK aus. Sie wird über ein eigenes `SubengineHandle` mit `GpuRunner` (launch + collect) eingehängt.
Der Einsatz wird über Zähler belegt.

**Voraussetzungen:** 02, 03; 04 als Referenz für Struktur und Ergebnisvergleich.

**Kontext:**
- Gerät/Backend: `g/impl_gpu_backend_backend_for_cuda_backend/` (`CudaBackend`), `f/gpu_backend_backend.rs`,
  `h/gpu_backend_gpu.rs`, `i/impl_gpu_backend_gpu_new/`, `r/impl_gpu_device_manager_new.rs`,
  `f/gpu_device_manager_config.rs`, `g/impl_default_for_gpu_device_manager_config.rs`, `i/gpu_shared.rs`,
  `e/gpu_config.rs`, `f/impl_default_for_gpu_config/`
- Subengine: `p/gpu_subengine.rs`, `r/impl_gpu_subengine_new.rs`, `q/impl_gpu_subengine_register_model.rs`,
  `r/impl_gpu_subengine_request_model.rs`, `r/impl_gpu_subengine_load_model.rs`, `q/impl_gpu_subengine_compute_dtype.rs`,
  `q/impl_gpu_subengine_build_lane_resource/`, `q/impl_backend_factory_for_gpu_subengine/a/impl_gpu_subengine_attach_index/`,
  `r/impl_gpu_subengine_ensure_entries/`, `q/impl_subengine_for_gpu_subengine/`
- Encoder (Candle CUDA): `e/impl_loaded_encoder_*`, `l/impl_cpu_context_encode/c/impl_encoder_encode_async/`,
  `k/impl_gpu_backend_gpu_wrap_tensor/` (Candle-Device), Encoder-Bau in
  `r/impl_engine_builder_start/a/impl_model_registry_with_builtin/a/build_bert_encoder/`
- Scoring/Residenz: `n/impl_gpu_manager_ensure/`, `m/impl_communication_slot_complete/`, `m/impl_kernel_sync_submit/`,
  `m/inner_state`/`m/mirrored_index.rs`, Kernel-Registry und JIT (nvcc-Suche, Compute Capability)
- Lanes/Completion: `k/impl_resource_exec_for_lane_resource/b/impl_lane_resource_launch/…/impl_gpu_completion_submit/`,
  `k/impl_lane_resource_on_finished.rs`, `f/batch_runner.rs` (`run` → `Launch::Pending`, `collect`)
- Testvorlagen: `r/test/impl_gpu_subengine_request_model/` (Mock-Backend, Runner, Lanes mit eigenen Streams)
- Hygiene: `tests/api_hygiene.rs` (Tensor/CudaSlice/CUdeviceptr nur in den erlaubten Adapterdateien)

---

## Stufe 5a – Geräte-Smoke (belegt echte GPU-Nutzung)

```text
Schreibe einen Unit-Test (kein Mock), der:
1. CudaBackend erzeugt und GpuDeviceManager::new(..) mit Default-Konfiguration baut,
2. für Gerät 0 Compute Capability 7.5 und die abgeleitete JIT-Arch "sm_75" prüft,
3. das e5-Modell über request_model/load_model auf die GPU lädt und VRAM-Belegung > 0 meldet (vram()),
4. einen Kernel per JIT baut (nvcc über CUDA_HOME) und ausführt (vorhandenen Kernel-Test als Vorlage nehmen).
Fehlt das Gerät, scheitert der Test mit klarer Meldung (Entscheidung 1 im README).
```

**Abnahme:** Test grün auf der Zielmaschine. Damit ist belegt, dass der Build die GPU tatsächlich nutzt und nicht nur
kompiliert.

## Stufe 5b – Analyse und Entwurfsnotiz

```text
Beantworte in project/turn_on/notes/05_gpu_design.md:
1. Welcher vorhandene Pfad führt einen Encoder-Forward auf der GPU-Lane aus (LoadedEncoder + Candle-CUDA-Device,
   Stream der Lane)? Wie wird das Ergebnis als StepOutput::Device(DeviceResult) gehalten und per DeviceToRam
   materialisiert?
2. Welcher vorhandene Pfad scored eine Query gegen den VRAM-Mirror eines Index (GpuManager::ensure,
   CommunicationSlot::run_pass/resolve_hits, Kernel-Registry)? Ist er heute end-to-end aufrufbar? Wenn nicht: welche
   Lücke genau?
3. Wie wird ein Index an die GPU-Subengine gehängt (attach_index, MirroredIndex) und wie bleiben Index und Mirror
   über Stamps synchron, wenn IndexWrite auf der CPU läuft?
4. Wie läuft launch/collect: GpuCompletion, Event der Lane, FinishedRouter (owns_tag), on_finished?
Falls (2) nicht end-to-end verfügbar ist: Vorschlag, Similarity für den ersten Lauf GPU-seitig über einen
vorhandenen Score-Kernel auf einem einfachen Kandidatenpuffer auszuführen, oder Similarity bewusst auf der CPU zu
lassen (Planner-Capabilities). Vor der Umsetzung zur Entscheidung vorlegen.
```

**Abnahme:** Notiz und Entscheidung zu Similarity liegen vor.

## Stufe 5c – `GpuRunner` für Embedding, Pooling, L2, DeviceToRam

```text
Implementiere `GpuRunner: BatchRunner<EngineStep<…>>`:
- run(): Modell-Lease sicherstellen (request_model/load_model, nicht blockierend auf dem Feed-Thread: falls Laden
  nötig, über den vorgesehenen Init-Weg), Batch auf den Stream der Lane legen, Launch::Pending zurückgeben.
- collect(): nach Event-Abschluss Ausgaben setzen: materialize=false → StepOutput::Device, sonst Ram(Floats);
  jede Task des Batches per finish/fail abschließen; Fehler des Events → fail für alle Tasks des Batches.
- Pooling/L2 als Folgeschritte auf demselben Device (keine Rückkopie zwischen den Schritten).
- IndexWrite nach GPU-Kette: materialize_flag erzwingt RAM vor IndexWrite; IndexWrite läuft über die CPU-Logik
  aus 04 oder GPU-seitig mit Mirror-Bind (MirroredIndex) – laut Notiz 5b entscheiden.
Candle-Typen bleiben in den Adapterdateien, die api_hygiene erlaubt; öffentliche Signaturen tensorfrei.
DeviceCounters für Gpu(ordinal) inkrementieren.

Tests: gleicher Text auf CPU (04) und GPU → Kosinus ≥ 0.999 (F32) bzw. begründete Schwelle für F16
(compute_dtype: FP16 wenn verfügbar, nie BF16); Batch mit unterschiedlichen Längen; Event-Fehlerpfad über Mock.
```

## Stufe 5d – Similarity und TopK auf der GPU

```text
Umsetzen gemäß Entscheidung aus 5b. Mindestanforderung: Ergebnisgleichheit mit der CPU-Referenz (gleiche Top-k-IDs
bei eindeutigen Scores, Score-Abweichung innerhalb der Precision-Toleranz), Stale-Kennzeichnung wird durchgereicht
(HitResult.stale). Residenz über GpuManager::ensure vor dem Scoring.
Tests: Index mit 1000 synthetischen, normierten Vektoren; Query = Kopie eines Eintrags → dieser Eintrag Rang 1,
Score ≈ 1; Vergleich mit run_similarity.
```

## Stufe 5e – GPU-Handle-Factory

```text
Implementiere `gpu_handle_factory(ordinal, …) -> HandleFactory<…>` analog 04c:
GpuSubengine aus GpuDeviceManager (eine Subengine je Gerät, Name = Subengine::name()), Modell registrieren,
Indexe anhängen, LaneResourceConfig mit completion: Some(wiring.completion), device: DeviceHandle::Gpu(ordinal),
build_lane_resource(cfg, Arc::new(GpuRunner)), SubengineLoop als FeedFactory, FinishedRouter über
LaneResource::owns_tag/on_finished, SubengineHandle::new(…, DeviceKind::Gpu, …).

Tests: Engine nur mit GPU-Handle (+ CPU-Handle für Tokenization, die CpuOnly ist!) → Embed + Search end-to-end;
DeviceCounters: Embedding/Pooling/L2 auf Gpu(0) > 0, Embedding auf Cpu == 0 (Encoder-Capability der CPU in diesem
Modus nicht anbieten oder per ExecutionEnvironment ausschließen – vorhandenen Mechanismus nutzen).
```

**Abnahme:** Alle GPU-Tests grün auf der Zielmaschine; Zähler belegen die GPU-Ausführung; `api_hygiene` grün.

## Risiken

- Tokenization ist immer `CpuOnly` → GPU-Modus braucht trotzdem eine CPU-Subengine (mit eingeschränkten Offers).
- VRAM der 1660 SUPER (6 GiB): Arena-Kapazitäten und Headroom aus `GpuConfig` prüfen, bevor große Indexe gespiegelt
  werden.
- JIT-Erstlauf ist langsam; Timeouts in Tests großzügig, aber begrenzt.

[include](/home/user/xyan/xy.ai.workbench/rag/resident/project/turn_on/README.md)