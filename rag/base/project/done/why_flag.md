Finde heraus was `require_complete: false` macht.
[include](/home/user/xyan/xy.ai.workbench/rag/base/project/index.md)
Result Stats: id=1524028449, total: 1369, in: 1254, out: 115, total: 0
Tool:
```yaml
id: call_c2347c282b3142338e1c47147f2c1a53
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/base
    pattern: require_complete
    file_include_mask:
    - '*.rs'
    - '*.toml'
    - '*.md'
    - '*.yaml'
    - '*.yml'
    - '*.json'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - .bin
    - target
    - .git
    - node_modules
    limit: 40
  reason: "Vorkommen von require_complete in Implementierung, Konfiguration und Tests finden."
```
/call call_c2347c282b3142338e1c47147f2c1a53
ToolResult:
```yaml
id: call_c2347c282b3142338e1c47147f2c1a53
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/base
```
Result Stats: id=14199242, total: 1580, in: 157, out: 172, read: 1251, total: 0
Tool:
```yaml
id: call_a84c99aaaf3f4724a23a787e8dfb69aa
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/base
    pattern: require.complete|RequireComplete|requireComplete
    file_exclude_mask:
    - '*.min.js'
    - '*.lock'
    dir_exclude_mask:
    - .bin
    - target
    - .git
    - node_modules
    limit: 40
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/base
    pattern: "\\[package\\]|\\[workspace\\]"
    file_include_mask:
    - Cargo.toml
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - .bin
    - target
    - .git
    - node_modules
    limit: 10
  reason: "Alternative Schreibweisen prüfen und feststellen, ob die Projektsuche das Cargo-Manifest erreicht."
```
/call call_a84c99aaaf3f4724a23a787e8dfb69aa
ToolResult:
```yaml
id: call_a84c99aaaf3f4724a23a787e8dfb69aa
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/base
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/base
```
Result Stats: id=2098392706, total: 1782, in: 231, out: 146, read: 1405, total: 0
Tool:
```yaml
id: call_4ae58a7eb8554eb99a6ff73e108db493
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/rag/base/Cargo.toml
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag
    pattern: require_complete
    file_include_mask:
    - '*.rs'
    - '*.toml'
    - '*.md'
    - '*.yaml'
    - '*.yml'
    - '*.json'
    - '*.py'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - .bin
    - target
    - .git
    - node_modules
    limit: 40
  reason: Das Manifest direkt auf Erreichbarkeit prüfen und nach einer Definition im übergeordneten RAG-Verzeichnis suchen.
```
/call call_4ae58a7eb8554eb99a6ff73e108db493
ToolResult:
```yaml
id: call_4ae58a7eb8554eb99a6ff73e108db493
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag
      matches:
      - path: resident/src/j/gpu_setup.rs
        matches:
        - "pub(crate) require_complete: bool,"
      - path: resident/src/p/gpu_score_runner.rs
        matches:
        - "pub(crate) require_complete: bool,"
      - path: resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs
        matches:
        - if runner.require_complete
      - path: resident/src/r/gpu_handle_factory_with_scoring/a/build_gpu_handle/build_gpu_handle.rs
        matches:
        - scorer.require_complete = cfg.require_complete;
      - path: resident/src/r/gpu_handle_factory_with_scoring/a/build_gpu_handle/a/gpu_score_runner_for/gpu_score_runner_for.rs
        matches:
        - "require_complete: false,"
      - path: resident/src/r/impl_resident_index_file/test/file_index.rs
        matches:
        - gpu.require_complete = true;
      - path: resident/src/s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
        matches:
        - let require_complete = index.is_some();
        - gpu.require_complete = require_complete;
        - "require_complete: false,"
      - path: resident/src/s/impl_resource_loader_for_gpu_lane_loader/a/load_gpu_encoder/test/load_gpu_encoder/gpu_engine.rs
        matches:
        - "require_complete: false,"
  outline:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/base/Cargo.toml
      nodes:
      - id: 4SHBwU|yWxg6V
        excert: "[package]"
```
Result Stats: id=1115559684, total: 2308, in: 502, out: 173, read: 1633, total: 0
Tool:
```yaml
id: call_2f71605ef9be478b9e8ef42b8859eea1
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs
    text: runner.require_complete
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
    text: require_complete
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/r/impl_resident_index_file/test/file_index.rs
    text: require_complete
  reason: "Den konkreten Kontrollfluss beim GPU-Scoring, die produktive Zuweisung und den einschlägigen Test lesen."
```
/call call_2f71605ef9be478b9e8ef42b8859eea1
ToolResult:
```yaml
id: call_2f71605ef9be478b9e8ef42b8859eea1
result:
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs
      nodes:
      - id: launch_score
        code: |
          /// Starts a Similarity step: the entries are made resident, the query is scored against every
          /// resident slot on `lane`. Contract errors are those of the CPU reference.
          pub(crate) fn launch_score(
              runner: &GpuScoreRunner,
              lane: &mut Lane,
              step: &ResidentStep,
          ) -> Result<ScoreLaunch, ResidentTaskError> {
              let device = runner.closer.device;
              let fail = |reason: String| op_error(device, Similarity, reason);
              let request = similarity_request(step, device, &runner.store.id())?;
              let (query, params) = (request.query, request.params);
              if query.is_empty() {
                  return Err(fail(EmptyQueryVector { query: 0 }.to_string()));
              }
              let source = |reason: String| {
                  fail(Source(SourceErrorSimilarity(reason)).to_string())
              };
              if params.index != runner.store.id() {
                  return Err(
                      source(format!("index {} is not index {}", params.index, runner.store.id())),
                  );
              }
              if params.scope != All {
                  return Err(source(format!("scope {:?} is not supported", params.scope)));
              }
              if query.len() != runner.dimension {
                  return Ok(
                      Settled(ScoredHitResult {
                          scored_count: 0,
                          dropped_count: 0,
                          hits: Vec::new(),
                      }),
                  );
              }
              let index = Arc::clone(&runner.store);
              let storage = index.dtype();
              let selection = if let Some(calibration) = &runner.calibration {
                  if storage != DTypeD::F16 {
                      return Err(
                          fail(
                              "dense CUDA calibration requires an FP16 document layout".to_string(),
                          ),
                      );
                  }
                  let active = calibration.cache.ready().map_err(&fail)?;
                  let profile = runner
                      .selector
                      .select(params.precision, &active.record.profiles)
                      .map_err(|error| fail(format!("GPU dense profile: {error:?}")))?;
                  if storage != DTypeD::F16 || !supports_dense_profile(profile) {
                      return Err(
                          fail(
                              "calibrated dense kernel does not support the index layout"
                                  .to_string(),
                          ),
                      );
                  }
                  Some((profile.position, active.status, active.record.profiles.len()))
              } else {
                  None
              };
              let dtype = if selection.is_some() {
                  DTypeD::F16
              } else {
                  scoring_dtype(&runner.selector, &runner.profiles, params.precision, storage)
              };
              if !GPU_DTYPES.contains(&dtype) {
                  return Err(fail(format!("no scoring kernel reads {dtype:?} documents")));
              }
              let mut in_flight = lock(&runner.in_flight);
              prepare_mirror(runner, *in_flight == 0).map_err(&fail)?;
              let ring = resident_ring(&runner.memory.gpu, &index.stamps());
              if runner.require_complete
                  && (ring.dropped != 0 || ring.entries.iter().any(|entry| entry.stale))
              {
                  return Err(
                      fail(format!("incomplete index residency: {} missing rows", ring.dropped)),
                  );
              }
              if ring.entries.is_empty() {
                  return Ok(
                      Settled(ScoredHitResult {
                          scored_count: 0,
                          dropped_count: ring.dropped,
                          hits: Vec::new(),
                      }),
                  );
              }
              let document_norms = if params.scoring == DotProduct {
                  Vec::new()
              } else {
                  runner.norms.squared_norms(&*index, storage, &ring.entries).map_err(&fail)?
              };
              let table = runner
                  .memory
                  .gpu
                  .sync_to_vram(lane)
                  .map_err(|e| fail(format!("segment table: {e}")))?;
              let enqueued = catch_unwind(
                      AssertUnwindSafe(|| {
                          enqueue_score(runner, lane, query, &ring.entries, table, dtype)
                      }),
                  )
                  .unwrap_or_else(|payload| Err(panic_reason(payload.as_ref())))
                  .map_err(&fail)?;
              if let Some((position, status, count)) = selection {
                  debug!(
                      "device={device:?} stage=similarity requested={} position={} profiles={count} status={status:?} kernel=dense_dot storage=F16 accumulation=F32",
                      params.precision.level(), position.level()
                  );
              }
              *in_flight += 1;
              Ok(
                  InFlight(PendingScore {
                      ring: ring.entries,
                      document_norms,
                      query: query.to_vec(),
                      scoring: params.scoring,
                      dropped: ring.dropped,
                      region: enqueued.region,
                      scores_at: enqueued.scores_at,
                      _event: enqueued.event,
                  }),
              )
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
      nodes:
      - id: impl_ResidentCore.start
        code: |2
              fn start(
                  descriptor: ModelDescriptor,
                  devices: DeviceSelection,
                  workers: Option<usize>,
                  indexes: Vec<Arc<IndexStore>>,
                  index: Option<Arc<dyn Index>>,
              ) -> Result<Self, ResidentError> {
                  let gpus = match devices {
                      CpuOnly => Vec::new(),
                      GpuOnly | Dual => gpu_ordinals()?,
                  };
                  let require_complete = index.is_some();
                  let mut registered: Vec<Arc<dyn Index>> = indexes
                      .iter()
                      .map(|store| Arc::clone(store) as Arc<dyn Index>)
                      .collect();
                  if let Some(index) = index {
                      registered.push(index);
                  }
                  let counters = Arc::new(DeviceCounters::new());
                  let plans = WritePlanRegistry::new();
                  let late = ResidentLateSink::new();
                  let cpu_encodes = devices != GpuOnly;
                  let mut cpu = resident_cpu_setup(
                      &descriptor,
                      cpu_encodes,
                      if cpu_encodes { registered.clone() } else { Vec::new() },
                      plans.clone(),
                      Arc::clone(&counters),
                  );
                  if devices == Dual {
                      cpu.token_budget = 1024;
                  }
                  let calibration_dir = calibration_root();
                  let deps = CpuDeps {
                      models: Arc::new(ModelRegistry::with_builtin()),
                      registrations: Arc::new(QueueRegistrations::new()),
                  };
                  let mut builder = ResidentEngineBuilder::new()
                      .model(descriptor.clone())
                      .task_resolver(Arc::new(ResidentResolver::new()))
                      .value_builder(
                          Arc::new(ResidentValues {
                              late: late.clone(),
                              plans: plans.clone(),
                          }),
                      )
                      .plan_error(resident_plan_error())
                      .batch_probe(resident_batch_probe());
                  for index in &registered {
                      builder = builder.index(index.id(), Arc::clone(index));
                  }
                  builder = builder
                      .handle_with(
                          CPU_SUBENGINE_NAME,
                          cpu_handle_factory_with_scoring(
                              cpu,
                              deps,
                              calibration_dir.join("cpu-cosine"),
                          ),
                      );
                  for ordinal in gpus {
                      let mut gpu = resident_gpu_setup(
                          ordinal,
                          &descriptor,
                          registered.clone(),
                          plans.clone(),
                          Arc::clone(&counters),
                      );
                      gpu.require_complete = require_complete;
                      builder = builder
                          .handle_with(
                              gpu_subengine_name(ordinal),
                              gpu_handle_factory_with_scoring(
                                  gpu,
                                  calibration_dir.join("gpu-dense"),
                              ),
                          );
                  }
                  if let Some(workers) = workers {
                      let workers = workers.max(1);
                      builder = builder
                          .workers(PoolConfig {
                              min_workers: workers,
                              max_workers: Some(workers),
                          });
                  } else if matches!(devices, CpuOnly | Dual) {
                      builder = builder.workers(PoolConfig::for_cpu_work());
                  }
                  let engine = builder
                      .start()
                      .map_err(|error| match error {
                          Subengine { name, reason } if name != CPU_SUBENGINE_NAME => {
                              Device(format!("{name}: {reason}"))
                          }
                          other => resident_engine_error(other),
                      })?;
                  if !late.bind(engine.sink()) {
                      return Err(
                          ResidentErrorEngine("the step sink was already bound".to_owned()),
                      );
                  }
                  Ok(Self {
                      engine,
                      indexes,
                      counters,
                      plans,
                      model: ModelId(descriptor.model_id.clone()),
                      dimension: descriptor.dimension,
                  })
              }
      - id: resident_gpu_setup
        code: |
          pub(crate) fn resident_gpu_setup(
              ordinal: u32,
              descriptor: &ModelDescriptor,
              indexes: Vec<Arc<dyn Index>>,
              plans: WritePlanRegistry,
              counters: Arc<DeviceCounters>,
          ) -> GpuSetup {
              let work_dir = temp_dir()
                  .join(
                      format!(
                          "xy-resident-nvcc-{}-{ordinal}-{}", process::id(), NEXT_WORK_DIR
                          .fetch_add(1, Ordering::Relaxed)
                      ),
                  );
              GpuSetup {
                  ordinal,
                  gpu: resident_gpu_config(128 << 20, 32 << 20),
                  work_dir,
                  token_budget: 4096,
                  model: ModelId(descriptor.model_id.clone()),
                  descriptor: Arc::new(descriptor.clone()),
                  encoder_dtypes: Vec::new(),
                  segment_rows: 4096,
                  indexes,
                  require_complete: false,
                  plans,
                  counters,
                  profiles: Vec::new(),
              }
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/r/impl_resident_index_file/test/file_index.rs
      nodes:
      - id: a_view_exceeding_gpu_residency_fails_instead_of_returning_partial_top_k
        code: |
          #[test]
          fn a_view_exceeding_gpu_residency_fails_instead_of_returning_partial_top_k() {
              let dir = Scratch::new();
              let rows = vec![[1.0, 0.0]; 6000];
              let first = wide_open(&dir.0, "first.parquet", &rows);
              let second = wide_open(&dir.0, "second.parquet", &rows);
              let view = FileIndex::compose("oversized", vec![first, second]).unwrap();
              assert!(view.index.stamps().len() * 384 * 2 > 8 * 1024 * 1024);
              let descriptor = ModelDescriptor::e5_small_default(&dir.0, F16);
              let model = ModelId(descriptor.model_id.clone());
              let counters = Arc::new(DeviceCounters::new());
              let plans = WritePlanRegistry::new();
              let late = LateSink::new();
              let cpu = resident_cpu_setup(
                  &descriptor,
                  false,
                  Vec::new(),
                  plans.clone(),
                  Arc::clone(&counters),
              );
              let mut gpu = resident_gpu_setup(
                  0,
                  &descriptor,
                  vec![Arc::clone(& view.index)],
                  plans.clone(),
                  Arc::clone(&counters),
              );
              gpu.gpu = resident_gpu_config(8 << 20, 8 << 20);
              gpu.segment_rows = 64;
              gpu.require_complete = true;
              let deps = CpuDeps {
                  models: Arc::new(ModelRegistry::with_builtin()),
                  registrations: Arc::new(QueueRegistrations::new()),
              };
              let engine = ResidentEngineBuilder::new()
                  .model(descriptor)
                  .task_resolver(Arc::new(ResidentResolver::new()))
                  .value_builder(
                      Arc::new(ResidentValues {
                          late: late.clone(),
                          plans: plans.clone(),
                      }),
                  )
                  .plan_error(resident_plan_error())
                  .batch_probe(resident_batch_probe())
                  .index(view.index.id(), Arc::clone(&view.index))
                  .handle_with(CPU_SUBENGINE_NAME, cpu_handle_factory(cpu, deps))
                  .handle_with(gpu_subengine_name(0), gpu_handle_factory(gpu))
                  .start()
                  .unwrap();
              assert!(late.bind(engine.sink()));
              let core = ResidentCore {
                  engine,
                  indexes: Vec::new(),
                  counters,
                  plans,
                  model,
                  dimension: 384,
              };
              let mut query = vec![0.0; 384];
              query[0] = 1.0;
              match core.similarity(query, &view.name(), 2, Precision::MOST_PRECISE) {
                  Err(error) => {
                      let message = error.to_string();
                      assert!(message.contains("residency"), "{message}");
                  }
                  Ok(_) => panic!("a partial resident view must not produce hits"),
              }
          }
```
Result Stats: id=762516980, total: 5701, in: 3439, out: 130, read: 2132, total: 0
Tool:
```yaml
id: call_0e48751d6bdb4a4099e8abafb731d3f0
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src
    pattern: fn (resident_ring|prepare_mirror|finish_score)|\.stale|Self::start\(
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - .bin
    - target
    - .git
    limit: 40
  reason: "Überprüfen, wie fehlende und veraltete GPU-Zeilen gezählt bzw. verarbeitet werden und welche Öffnungswege das Flag setzen."
```
/call call_0e48751d6bdb4a4099e8abafb731d3f0
ToolResult:
```yaml
id: call_0e48751d6bdb4a4099e8abafb731d3f0
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/resident/src
      matches:
      - path: bin/resident.rs
        matches:
        - ".display(), hit.line_range.start, hit.line_range.end, if hit.stale {"
      - path: c/impl_hash_for_hit_result.rs
        matches:
        - self.stale.hash(state);
      - path: c/impl_partial_eq_for_hit_result.rs
        matches:
        - '&& self.stale == other.stale'
      - path: i/impl_collector_chain_collect/a/build_report/build_report.rs
        matches:
        - "stale: h.stale,"
        - let stale_count = hits.iter().filter(|h| h.stale).count();
      - path: i/impl_collector_chain_collect/a/build_report/test/build_report/stale_counts_only_returned_hits.rs
        matches:
        - "assert_eq!(r.stale_count, 1);"
        - "assert!(r.hits[0].stale);"
        - "assert!(! r.hits[1].stale);"
      - path: i/impl_collector_chain_collect/a/build_report/test/build_report/top_k_zero_gives_empty_report.rs
        matches:
        - "assert_eq!(r.stale_count, 0);"
      - path: m/impl_task_planner_for_planner/a/impl_planner_plan_task/a/with_model/a/test/impl_model_id_new/rerank_job_keeps_stale_hits_and_handles_empty_report.rs
        matches:
        - "report.hits[0].stale = true;"
      - path: m/impl_task_planner_for_planner/a/impl_planner_plan_task/a/with_model/a/test/impl_model_id_new/rerank_job_matches_params_rerank.rs
        matches:
        - "h.stale }).collect()"
      - path: o/similarity_step_with/a/run_similarity_with.rs
        matches:
        - "stale: c.stale,"
      - path: o/similarity_step_with/b/run_similarity/test/run_similarity/ranking_ties_stale_and_dimension.rs
        matches:
        - "assert!(h[0].stale);"
      - path: q/impl_batch_runner_for_gpu_index_write_runner/c/impl_index_sync_pass/c/impl_communication_slot_complete/b/impl_communication_slot_run_pass/impl_communication_slot_run_pass.rs
        matches:
        - hit.stale = true;
        - report.hits_stale = hits.iter().filter(|h| h.stale).count();
      - path: q/impl_batch_runner_for_gpu_score_runner/a/settle_score/a/scored_hits.rs
        matches:
        - "stale: item.stale,"
      - path: q/impl_batch_runner_for_gpu_score_runner/a/settle_score/a/test/scored_hits/scores_follow_the_cpu_reference_formulas.rs
        matches:
        - "let flags: Vec<bool> = hits.iter().map(|hit| hit.stale).collect();"
      - path: q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs
        matches:
        - '&& (ring.dropped != 0 || ring.entries.iter().any(|entry| entry.stale))'
        - pub(crate) fn resident_ring(
      - path: q/impl_batch_runner_for_gpu_score_runner/b/launch_score/a/impl_norm_cache_squared_norms.rs
        matches:
        - "if !item.stale && index.stamp(item.entry) == Some(item.resident) {"
      - path: q/impl_batch_runner_for_gpu_score_runner/b/launch_score/a/prepare_mirror.rs
        matches:
        - "pub(crate) fn prepare_mirror(runner: &GpuScoreRunner, idle: bool) -> Result<(), String> {"
      - path: q/impl_resident_core_finish/a/task_result_fn/test/task_result_fn/hit_lists_become_entry_refs_and_hits.rs
        matches:
        - "let found: Vec<_> = found.iter().map(|h| (h.id, h.score, h.stale)).collect();"
      - path: r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_release_segment/a/test/impl_eviction_remove/complete_repeats_under_structure_lock.rs
        matches:
        - "assert!(out.hits[0].stale);"
      - path: r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_release_segment/a/test/impl_eviction_remove/current_batch_is_not_stale_and_does_not_reclaim.rs
        matches:
        - "assert!(! out.hits[0].stale);"
      - path: r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_release_segment/a/test/impl_eviction_remove/hits_are_filtered_flagged_and_keep_order.rs
        matches:
        - ".map(|h| (h.entry, h.score, h.stale))"
      - path: r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_release_segment/a/test/impl_eviction_remove/resolve_hits_counts_both_stages.rs
        matches:
        - assert!(r.hits.iter().all(| h | h.stale));
        - assert!(r.hits.iter().all(| h | ! h.stale));
      - path: r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_release_segment/a/test/impl_eviction_remove/transfer_moves_invalidated_entries.rs
        matches:
        - assert!(r.hits.iter().all(| h | h.stale));
      - path: r/impl_residency_backend_for_index_operations/b/impl_gpu_manager_release_segment/a/test/impl_eviction_remove/transfer_not_stale_for_current_generation.rs
        matches:
        - assert!(r.hits.iter().all(| h | ! h.stale));
      - path: r/impl_resident_index_file/file_indexer.rs
        matches:
        - "Self::start(config, \"identity\", None)"
        - Self::start(
      - path: r/impl_resident_search/b/resolve_search_hits/resolve_search_hits.rs
        matches:
        - "stale: hit.stale || snippet.is_none(),"
      - path: s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
        notice: 1 additional matches hidden
        matches:
        - "Self::start(descriptor, cfg.devices, cfg.workers, indexes, None)"
        - "Self::start(descriptor, devices, workers, Vec::new(), None)"
      - path: s/impl_resource_loader_for_gpu_lane_loader/a/load_gpu_encoder/test/load_gpu_encoder/a_scored_hit_result_keeps_its_counts_and_stale_flags.rs
        matches:
        - "let hits: Vec<_> = top.hits.iter().map(|h| (h.id, h.stale)).collect();"
      - path: s/impl_resource_loader_for_gpu_lane_loader/a/load_gpu_encoder/test/load_gpu_encoder/entries_the_mirror_lags_behind_are_marked_stale.rs
        notice: 1 additional matches hidden
        matches:
        - assert!(score(1).hits.iter().all(|hit| !hit.stale));
        - "let stale: Vec<_> = lagging.hits.iter().filter(|hit| hit.stale).map(|hit| hit.id).collect();"
      - path: s/impl_resource_loader_for_gpu_lane_loader/a/load_gpu_encoder/test/load_gpu_encoder/matches_the_cpu_reference.rs
        matches:
        - "assert!(gpu.hits.iter().all(| hit | ! hit.stale), \"{scoring:?}\");"
      - path: s/impl_resource_loader_for_gpu_lane_loader/a/load_gpu_encoder/test/load_gpu_encoder/resolves_the_location_and_counts_entries_deleted_since_scoring.rs
        matches:
        - assert!(hit.stale);
      - path: s/impl_resource_loader_for_gpu_lane_loader/a/load_gpu_encoder/test/load_gpu_encoder/top_k_on_the_gpu_scorer_keeps_the_flags.rs
        matches:
        - "let kept: Vec<_> = kept.hits.iter().map(|h| (h.id, h.score, h.stale)).collect();"
      warnings:
      - "Limit of 40 matches reached (total 42); narrow pattern, directory or the file/dir masks, or raise limit (max 50)."
```
Result Stats: id=852238246, total: 7565, in: 1776, out: 221, read: 5568, total: 0
Tool:
```yaml
id: call_56bd154578ec431ab5a6d1035a04293f
tool: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs
    name: resident_ring
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/a/prepare_mirror.rs
    name: prepare_mirror
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
    text: Some(index)
  - paths:
    - /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/a/settle_score/settle_score.rs
    text: dropped_count
  reason: Die Rückgabe bei partieller Residency und den Öffnungsweg mit explizitem Index präzisieren.
```
/call call_56bd154578ec431ab5a6d1035a04293f
ToolResult:
```yaml
id: call_56bd154578ec431ab5a6d1035a04293f
result:
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs
      nodes:
      - id: resident_ring
        code: |
          /// Slots of the entries of `stamps` (the RAM index) in the mirror of `gpu`; an entry the mirror
          /// does not hold counts as dropped, an entry whose slot holds an older stamp is marked stale.
          pub(crate) fn resident_ring(
              gpu: &GpuManager,
              stamps: &[(EntryId, Stamp)],
          ) -> ResidentRing {
              let mut entries = Vec::with_capacity(stamps.len());
              let mut dropped = 0;
              for &(entry, current) in stamps {
                  let resident = lock(gpu.inner.services.residency()).get(entry);
                  match (gpu.global_slot_of(entry), resident) {
                      (Some(slot), Some(resident)) => {
                          entries
                              .push(RingEntry {
                                  entry,
                                  slot,
                                  resident: resident.stamp,
                                  stale: resident.stamp != current,
                              });
                      }
                      _ => dropped += 1,
                  }
              }
              ResidentRing { entries, dropped }
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/a/prepare_mirror.rs
      nodes:
      - id: prepare_mirror
        code: |
          /// Makes the entries of the index resident and published before they are scored. While no
          /// scoring is in flight (`idle`) the mirror is also brought up to date with the RAM index and
          /// the queued binds are applied; otherwise it is left as it is, because a running kernel reads it.
          /// The change signal of the index only exists once a reconciliation ran, so the first one is
          /// unconditional.
          pub(crate) fn prepare_mirror(runner: &GpuScoreRunner, idle: bool) -> Result<(), String> {
              let ops = &runner.memory.ops;
              if idle && (!runner.watching.load(SeqCst) || ops.pending()) {
                  let outcome = ops.reconcile().map_err(|e| format!("reconcile: {e}"))?;
                  if outcome.is_none() {
                      return Err(format!("index {} no longer exists", runner.store.id()));
                  }
                  runner.watching.store(true, SeqCst);
              }
              ops.ensure(&All).map_err(|e| format!("residency: {e}"))?;
              if idle {
                  close_gap(runner);
              }
              Ok(())
          }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/s/impl_resident_open/a/impl_resident_core_open/impl_resident_core_open.rs
      nodes:
      - id: impl_ResidentCore.open_index
        code: |2
              /// Starts with the supplied ordinary index; no index directory is inspected.
              pub(crate) fn open_index(
                  descriptor: ModelDescriptor,
                  devices: DeviceSelection,
                  workers: Option<usize>,
                  index: Arc<dyn Index>,
              ) -> Result<Self, ResidentError> {
                  Self::start(descriptor, devices, workers, Vec::new(), Some(index))
              }
      - id: impl_ResidentCore.start
        code: |2
              fn start(
                  descriptor: ModelDescriptor,
                  devices: DeviceSelection,
                  workers: Option<usize>,
                  indexes: Vec<Arc<IndexStore>>,
                  index: Option<Arc<dyn Index>>,
              ) -> Result<Self, ResidentError> {
                  let gpus = match devices {
                      CpuOnly => Vec::new(),
                      GpuOnly | Dual => gpu_ordinals()?,
                  };
                  let require_complete = index.is_some();
                  let mut registered: Vec<Arc<dyn Index>> = indexes
                      .iter()
                      .map(|store| Arc::clone(store) as Arc<dyn Index>)
                      .collect();
                  if let Some(index) = index {
                      registered.push(index);
                  }
                  let counters = Arc::new(DeviceCounters::new());
                  let plans = WritePlanRegistry::new();
                  let late = ResidentLateSink::new();
                  let cpu_encodes = devices != GpuOnly;
                  let mut cpu = resident_cpu_setup(
                      &descriptor,
                      cpu_encodes,
                      if cpu_encodes { registered.clone() } else { Vec::new() },
                      plans.clone(),
                      Arc::clone(&counters),
                  );
                  if devices == Dual {
                      cpu.token_budget = 1024;
                  }
                  let calibration_dir = calibration_root();
                  let deps = CpuDeps {
                      models: Arc::new(ModelRegistry::with_builtin()),
                      registrations: Arc::new(QueueRegistrations::new()),
                  };
                  let mut builder = ResidentEngineBuilder::new()
                      .model(descriptor.clone())
                      .task_resolver(Arc::new(ResidentResolver::new()))
                      .value_builder(
                          Arc::new(ResidentValues {
                              late: late.clone(),
                              plans: plans.clone(),
                          }),
                      )
                      .plan_error(resident_plan_error())
                      .batch_probe(resident_batch_probe());
                  for index in &registered {
                      builder = builder.index(index.id(), Arc::clone(index));
                  }
                  builder = builder
                      .handle_with(
                          CPU_SUBENGINE_NAME,
                          cpu_handle_factory_with_scoring(
                              cpu,
                              deps,
                              calibration_dir.join("cpu-cosine"),
                          ),
                      );
                  for ordinal in gpus {
                      let mut gpu = resident_gpu_setup(
                          ordinal,
                          &descriptor,
                          registered.clone(),
                          plans.clone(),
                          Arc::clone(&counters),
                      );
                      gpu.require_complete = require_complete;
                      builder = builder
                          .handle_with(
                              gpu_subengine_name(ordinal),
                              gpu_handle_factory_with_scoring(
                                  gpu,
                                  calibration_dir.join("gpu-dense"),
                              ),
                          );
                  }
                  if let Some(workers) = workers {
                      let workers = workers.max(1);
                      builder = builder
                          .workers(PoolConfig {
                              min_workers: workers,
                              max_workers: Some(workers),
                          });
                  } else if matches!(devices, CpuOnly | Dual) {
                      builder = builder.workers(PoolConfig::for_cpu_work());
                  }
                  let engine = builder
                      .start()
                      .map_err(|error| match error {
                          Subengine { name, reason } if name != CPU_SUBENGINE_NAME => {
                              Device(format!("{name}: {reason}"))
                          }
                          other => resident_engine_error(other),
                      })?;
                  if !late.bind(engine.sink()) {
                      return Err(
                          ResidentErrorEngine("the step sink was already bound".to_owned()),
                      );
                  }
                  Ok(Self {
                      engine,
                      indexes,
                      counters,
                      plans,
                      model: ModelId(descriptor.model_id.clone()),
                      dimension: descriptor.dimension,
                  })
              }
    - path: /home/user/xyan/xy.ai.workbench/rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/a/settle_score/settle_score.rs
      nodes:
      - id: settle_score
        code: |
          /// Reads the scores of a completed launch, assigns the slots to their entries and ranks the hits.
          /// A slot that no longer holds the entry it was launched for has been reused in the meantime;
          /// its hit is dropped. The workspace region stays with the caller.
          pub(crate) fn settle_score(
              runner: &GpuScoreRunner,
              pending: &PendingScore,
          ) -> Result<ScoredHitResult, ResidentTaskError> {
              let fail = |reason: String| {
                  op_error(runner.closer.device, Similarity, reason)
              };
              let mut bytes = vec![0u8; pending.ring.len() * 4];
              runner
                  .workspace
                  .region
                  .read(pending.scores_at, &mut bytes)
                  .map_err(|e| fail(format!("scores: {e}")))?;
              let dots: Vec<f32> = bytes
                  .chunks_exact(4)
                  .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                  .collect();
              let scored = scored_hits(
                  pending.scoring,
                  &pending.query,
                  &pending.ring,
                  &dots,
                  &pending.document_norms,
              );
              let mut dropped = pending.dropped;
              let mut hits = Vec::with_capacity(scored.len());
              for (hit, item) in scored.into_iter().zip(&pending.ring) {
                  let holder = runner.memory.gpu.entry_at_global_slot(item.slot);
                  if holder.is_some_and(|holder| holder.entry == item.entry) {
                      hits.push(hit);
                  } else {
                      dropped += 1;
                  }
              }
              hits.sort_by(rank_orderSimilarity);
              Ok(ScoredHitResult {
                  scored_count: hits.len(),
                  dropped_count: dropped,
                  hits,
              })
          }
```
Result Stats: id=97253913, total: 10031, in: 2393, out: 297, read: 7341, total: 0
`require_complete: false` erlaubt **partielle Ergebnisse bei der GPU-Ähnlichkeitssuche**. Der GPU-Scorer versucht weiterhin, den Index auf der GPU bereitzustellen. Ist das GPU-Abbild beim Start des Scorings aber unvollständig oder veraltet, darf die Suche trotzdem fortfahren:

- **Fehlende Zeilen** werden übersprungen und in `dropped_count` gezählt.
- **Veraltete Zeilen** werden mit der auf der GPU vorhandenen Version bewertet. Treffer daraus sind als `stale` markiert.
- **Sind keine Zeilen verfügbar**, kann die Suche erfolgreich eine leere Trefferliste liefern.

Damit ist die Top‑k-Liste **nicht garantiert die Top‑k des vollständigen, aktuellen Index**. Das Flag löst keinen CPU-Fallback aus und unterdrückt keine anderen Fehler bei der GPU-Vorbereitung.

Mit `true` bricht der Scorer dagegen **vor dem GPU-Scoring** mit `incomplete index residency` ab, sobald mindestens eine Zeile fehlt oder veraltet ist. `false` ist der Standard in `resident_gpu_setup`; beim Öffnen über `ResidentCore::open_index` wird das Flag auf `true` gesetzt.

Die Prüfung steht in `rag/resident/src/q/impl_batch_runner_for_gpu_score_runner/b/launch_score/launch_score.rs`, also in `rag/resident`, nicht in `rag/base`.