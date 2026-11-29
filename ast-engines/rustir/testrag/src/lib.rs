#![allow(unused_imports)]

#[macro_use]
mod device_common;
#[cfg(test)]
#[macro_use]
mod fixture_or_skip;
mod abandoned;
#[cfg(test)]
mod all_batch;
#[cfg(test)]
mod all_kernel;
#[cfg(test)]
mod all_layout;
pub mod alloc_granule;
#[cfg(test)]
mod all_supported;
#[cfg(test)]
mod all_dtypes;
#[cfg(test)]
mod all_methods;
mod arena_count;
pub mod abort;
pub mod abort_cause;
pub mod access;
pub mod access_error;
pub mod access_kind;
pub mod access_method;
pub mod access_region;
pub mod access_sink;
pub mod adapter_error;
pub mod addon_error;
pub mod addon_output;
pub mod addr;
pub mod addr_layout;
pub mod addr_layout_error;
pub mod address_map;
pub mod advance_error;
pub mod advice;
pub mod advice_error;
pub mod advice_slot;
pub mod advice_target;
pub mod affinity;
mod after_write_fn;
pub mod alloc_error;
pub mod allocator;
pub mod allocator_error;
pub mod allocator_set;
pub mod allocator_set_error;
pub mod annotated;
pub mod arch_level;
pub mod arena;
pub mod arena_budget;
mod arena_buf;
pub mod arena_bytes;
pub mod arena_capacities;
pub mod arena_kind;
pub mod arena_offset;
pub mod arena_set;
mod arena_state;
pub mod assessment;
mod attached_index;
mod attempt_index;
mod attempt_manager;
pub mod axis_capability;
#[cfg(test)]
mod axis_policy;
#[cfg(test)]
mod b;
#[cfg(test)]
mod backoff;
#[cfg(test)]
mod base_vocab;
pub mod batch_rows_index;
mod batch_rows_index_save;
#[cfg(test)]
mod batch_rows_for_test;
mod bert_architecture;
pub mod bf16_compute;
pub mod block_threads;
pub mod buckets;
mod buffer_align;
pub mod backend_error_embedding;
pub mod backend_error_memory;
pub mod backend_factory;
pub mod background_pool;
mod backing;
pub mod batch;
pub mod batch_class;
pub mod batch_compute;
pub mod batch_config;
pub mod batch_error_batching;
pub mod batch_error_bench;
pub mod batch_error_kernel;
pub mod batch_executor;
pub mod batch_id;
pub mod batch_info;
pub mod batch_input;
pub mod batch_inputs;
pub mod batch_interface;
pub mod batch_kernel;
pub mod batch_key;
pub mod batch_limit;
pub mod batch_meta;
pub mod batch_mode;
pub mod batch_payload;
pub mod batch_probe;
pub mod batch_runner;
pub mod batch_spec;
mod batch_state;
pub mod batch_success;
pub mod bench_error;
pub mod binding;
mod bindings;
mod bit_iter;
mod block;
pub mod blocking_error;
pub mod bookkeeping;
#[cfg(test)]
mod boom;
mod bounds;
pub mod budget;
pub mod budget_error;
pub mod budget_status;
#[cfg(test)]
mod buffer;
mod build_result;
pub mod built_encoder;
pub mod built_index;
mod builtin_kernel;
pub mod bump_segment;
pub mod byte_range;
#[cfg(test)]
mod bytes;
mod cancelled;
#[cfg(test)]
mod cap;
#[cfg(test)]
mod capture;
pub mod cargo_manifest_path;
mod chunk_bits;
mod chunk_bytes;
mod claimed;
#[cfg(test)]
mod cls;
pub mod col_change_stamp;
pub mod col_char_end;
pub mod col_char_start;
pub mod col_checksum;
pub mod col_entry_id;
pub mod col_target_file;
pub mod col_vector;
mod completed;
pub mod constant_row_eps;
#[cfg(test)]
mod count;
#[cfg(test)]
mod counter_cpu;
#[cfg(test)]
mod counter_cuda;
#[cfg(test)]
mod counter_encoder;
#[cfg(test)]
mod counter_encoder_build;
#[cfg(test)]
mod counter_file;
#[cfg(test)]
mod counter_model;
#[cfg(test)]
mod counter_subengine;
#[cfg(test)]
mod counter_transformer;
#[cfg(test)]
mod counter_vram;
#[cfg(test)]
mod counter_weight;
pub mod cpu_docs;
mod cross_encoder_axis;
pub mod cuda_build;
pub mod cuda_release;
pub mod cuda_version;
pub mod calibration_backend;
pub mod calibration_config;
pub mod calibration_error;
pub mod calibration_record;
pub mod calibration_report;
pub mod calibration_request;
pub mod calibration_store;
#[cfg(test)]
mod call_embedding;
#[cfg(test)]
mod call_gpu;
#[cfg(test)]
mod call_index;
pub mod candidate_backpressure;
pub mod candidate_similarity;
pub mod candidate_source;
pub mod capability_config;
pub mod capability_error;
pub mod capability_set;
#[cfg(test)]
mod capture_struct;
#[cfg(test)]
mod capture_logger;
#[cfg(test)]
mod capturing_compiler;
pub mod cell_id;
pub mod cell_selector;
pub mod centroid_id;
pub mod centroid_resolver;
#[cfg(test)]
mod chain_builder;
pub mod chain_input;
pub mod chain_kind;
pub mod chain_node;
mod chain_plan;
pub mod chain_start;
pub mod change;
pub mod change_check;
pub mod change_error;
pub mod change_event;
pub mod change_handle;
pub mod change_kind;
pub mod change_status;
pub mod channel;
mod channels;
pub mod check_reason;
pub mod checksum_fn;
pub mod checksum_mismatch;
pub mod checksum_provider;
pub mod chunk_error;
pub mod chunk_outcome;
pub mod chunk_sizer;
pub mod claim_error_task;
pub mod claim_error_write;
mod claim_of;
pub mod claim_queue;
pub mod claim_write;
#[cfg(test)]
mod claims_kind;
pub mod class_deadline;
pub mod clock;
mod closed_gate;
pub mod code_image;
pub mod code_kind;
#[cfg(test)]
mod collect_sink;
pub mod collected_result;
pub mod collector_chain;
pub mod collector_load;
pub mod combination;
pub mod combination_error;
pub mod communication_slot;
pub mod compaction_plan;
pub mod compare_error;
pub mod compare_report;
#[cfg(test)]
mod compile_fn;
pub mod compile_request;
pub mod compiler_error;
pub mod complete_error;
pub mod completion_callback;
pub mod completion_error;
pub mod completion_event;
pub mod completion_notifier;
pub mod compute_capability;
pub mod compute_d_types;
pub mod compute_error;
pub mod compute_path;
pub mod config_error;
mod config_fields;
#[cfg(test)]
mod const_kernel;
pub mod content_check;
#[cfg(test)]
mod context;
pub mod continuation_handler;
mod copied_ranges;
mod copy_stream;
mod copy_stream_backend;
#[cfg(test)]
mod count_waker;
#[cfg(test)]
mod counter;
pub mod counters;
#[cfg(test)]
mod counting_advisor;
#[cfg(test)]
mod counting_factory;
#[cfg(test)]
mod counting_feed;
#[cfg(test)]
mod counting_index;
#[cfg(test)]
mod counting_loader;
#[cfg(test)]
mod counting_materialization;
#[cfg(test)]
mod counting_sink;
#[cfg(test)]
mod counting_warm_up;
#[cfg(test)]
mod counting_worker;
pub mod cpu_backend;
pub mod cpu_batch_compute;
pub mod cpu_compute_error;
pub mod cpu_config;
pub mod cpu_context;
pub mod cpu_deps;
pub mod cpu_error;
pub mod cpu_features;
pub mod cpu_index_spec;
mod cpu_kernel_key;
pub mod cpu_kernel_register;
pub mod cpu_lane_factory;
pub mod cpu_manager;
pub mod cpu_measurer;
#[cfg(test)]
mod cpu_ops;
pub mod cpu_path_policy;
pub mod cpu_payload;
mod cpu_region_access;
mod cpu_runner;
pub mod cpu_score_kernel;
pub mod cpu_score_request;
pub mod cpu_score_result;
pub mod cpu_scored;
mod cpu_state;
pub mod cpu_subengine;
pub mod cpu_subengine_config;
pub mod cpu_topology;
mod cu_event_cuda;
mod cu_event_gpu;
pub mod cuda_backend;
mod cuda_stream;
pub mod cycle_guard;
pub mod cycle_observer;
mod default_align;
pub mod default_alpha;
mod default_batch_sizes;
pub mod default_chunk_budget_ns;
pub mod default_density;
pub mod default_dim;
pub mod default_direct_map_max_bytes;
pub mod default_docs;
pub mod default_headroom;
pub mod default_max_len;
pub mod default_max_queries;
mod default_max_seq_len;
pub mod default_merge_threshold;
pub mod default_min_len;
pub mod default_normalization;
pub mod default_queries;
pub mod default_seed;
pub mod default_segment_bytes;
mod default_subscriber_buffer;
pub mod default_target;
mod default_tile_sizes;
mod default_time_budget;
pub mod default_top_k;
pub mod default_window_ns;
mod dense_dot_body;
#[cfg(test)]
pub mod device_origin;
#[cfg(test)]
mod dim_cpu;
#[cfg(test)]
mod dim_entry;
#[cfg(test)]
pub mod dim_fixture;
#[cfg(test)]
mod dim_index;
#[cfg(test)]
mod dim_max;
#[cfg(test)]
mod dim_parquet;
#[cfg(test)]
mod dirs_driver;
#[cfg(test)]
mod dirs_driver_loader;
#[cfg(test)]
mod dirs_nvcc;
mod done;
pub mod driver_version;
pub mod d_type;
#[cfg(test)]
mod data;
pub mod data_shape;
pub mod decode_error;
pub mod decoded_batch;
pub mod defer_reason;
mod deferred_eviction;
mod deferred_segment;
mod deferred_subengine;
#[cfg(test)]
mod delegating_expander;
#[cfg(test)]
mod dense_spec;
pub mod descriptor;
pub mod detect_error;
pub mod detected_capabilities;
#[cfg(test)]
mod dev_buf;
pub mod deviation;
pub mod deviation_config;
pub mod deviation_kind;
pub mod deviation_outcome;
pub mod device_addr;
pub mod device_block;
pub mod device_handle;
pub mod device_kind;
mod device_probe;
pub mod device_readback;
mod device_region;
mod device_regions;
pub mod device_result;
mod device_state;
pub mod device_transfer;
pub mod device_transfer_error;
#[cfg(test)]
mod dir_communication;
#[cfg(test)]
mod dir_hit;
mod direct_plan;
pub mod discard_reason;
pub mod dispersion;
pub mod doc_range_scorer;
pub mod doc_segment;
pub mod doc_source;
pub mod doorbell;
pub mod doorbell_cell;
pub mod doorbell_error;
pub mod drained;
#[cfg(test)]
mod driver_event;
pub mod driver_function_driver;
#[cfg(test)]
mod driver_function_gpu;
pub mod driver_info;
pub mod driver_launcher_driver;
#[cfg(test)]
mod driver_launcher_gpu;
pub mod driver_loader_driver;
#[cfg(test)]
mod driver_loader_gpu;
mod driver_query_cuda;
mod driver_query_gpu;
#[cfg(test)]
mod driver_stream;
#[cfg(test)]
mod drop_count;
pub mod e5_small_model_id;
pub mod e5_small_repo_dir;
pub mod ema_alpha;
#[cfg(test)]
mod enc;
pub mod encoder_init_cost;
mod encoder_kernel;
mod enqueued;
#[cfg(test)]
mod entries;
mod entry_dense_dot;
mod entry_fused_maxsim;
pub mod entry_score_dot;
pub mod entry_score_negl2;
mod expected_dtype;
mod expected_fingerprint;
mod expected_hash_algorithm;
mod expected_normalization;
mod expected_pooling;
mod expected_positive;
mod expected_string;
mod expected_task_kinds_expander;
mod expected_task_kinds_planner;
mod expected_u64;
mod expected_vector_dimension;
pub mod embed_mode;
pub mod embedding_backend;
pub mod embedding_error;
pub mod embedding_input;
pub mod embedding_mode;
pub mod embedding_target;
pub mod embedding_task;
pub mod embedding_write;
#[cfg(test)]
mod empty_expander;
pub mod encoded_sequence;
pub mod encoder;
pub mod encoder_build_error;
pub mod encoder_error;
pub mod encoder_factory;
mod encoder_loader;
pub mod encoder_resource;
pub mod encoding_error;
pub mod encoding_schema;
pub mod engine;
pub mod engine_builder;
pub mod engine_error;
pub mod engine_payload;
pub mod engine_sink;
mod engine_state;
pub mod engine_step;
#[cfg(test)]
mod engine_values;
mod engine_view;
pub mod engine_wiring;
mod engine_work;
pub mod enqueue;
pub mod enqueue_error;
pub mod ensure_report;
pub mod ensure_summary;
mod entries_type;
pub mod entry_address;
pub mod entry_data;
pub mod entry_error;
mod entry_extensions;
mod entry_gpu;
pub mod entry_id;
pub mod entry_identity;
mod entry_index;
mod entry_kernel;
pub mod entry_metadata;
mod entry_projection;
pub mod entry_ref;
pub mod entry_set;
pub mod entry_store;
mod entry_topk;
#[cfg(test)]
mod env_communication;
#[cfg(test)]
mod env_embedding;
#[cfg(test)]
mod env_kernel;
pub mod epoch;
mod error_slot;
pub mod estimator;
pub mod event;
pub mod event_error;
pub mod event_signal;
pub mod evict_key;
pub mod evict_reason;
pub mod eviction;
pub mod eviction_decision;
pub mod eviction_error;
pub mod eviction_outcome;
pub mod eviction_policy;
#[cfg(test)]
mod exec;
pub mod exec_batch;
pub mod exec_config;
pub mod exec_error;
pub mod execution_environment;
pub mod expand_error_expander;
pub mod expand_error_processor;
pub mod expand_step;
pub mod expander;
mod expansion;
pub mod expansion_context;
pub mod expansion_control;
pub mod export_error;
pub mod exported;
pub mod exported_entry;
pub mod extensions;
pub mod extent;
mod f32_bytes;
mod failed;
mod file_suffix;
mod fingerprint_hex_digits;
pub mod fnv_offset;
mod fnv_prime;
mod fused_maxsim_body;
mod factory_loader;
mod failed_sink;
#[cfg(test)]
mod failing_change;
#[cfg(test)]
mod failing_reference;
#[cfg(test)]
mod failing_similarity;
#[cfg(test)]
mod failing_text;
#[cfg(test)]
mod failing_text_encoding;
#[cfg(test)]
mod fake_driver;
#[cfg(test)]
mod fake_event_embedding;
#[cfg(test)]
mod fake_event_manifest;
#[cfg(test)]
mod fake_gpu_event;
#[cfg(test)]
mod fake_index_load;
#[cfg(test)]
mod fake_index_manager;
#[cfg(test)]
mod fake_index_manager_test;
#[cfg(test)]
mod fake_index_scope;
#[cfg(test)]
mod fake_probe;
#[cfg(test)]
mod fake_root;
#[cfg(test)]
mod fake_selector;
#[cfg(test)]
pub mod fake_services;
#[cfg(test)]
mod fake_sink;
#[cfg(test)]
mod fake_stream_device;
#[cfg(test)]
mod fake_stream_embedding;
#[cfg(test)]
mod fake_stream_manifest;
pub mod feed_factory;
pub mod feed_step;
mod fetch;
pub mod file_info;
pub mod file_lazy_index;
pub mod file_meta;
pub mod file_record;
#[cfg(test)]
mod file_row;
pub mod fingerprint;
pub mod finished_handler;
pub mod finished_lane;
pub mod finished_router;
#[cfg(test)]
mod first_call;
mod fit_state;
#[cfg(test)]
mod fixed_embedding;
#[cfg(test)]
pub mod fixed_index;
pub mod fixed_layout;
#[cfg(test)]
mod fixed_reference;
#[cfg(test)]
mod fixed_resolver_engine;
#[cfg(test)]
mod fixed_resolver_planner;
#[cfg(test)]
mod fixed_similarity;
#[cfg(test)]
mod fixed_source;
#[cfg(test)]
mod fixture_device;
#[cfg(test)]
mod fixture_encoder;
#[cfg(test)]
pub mod fixture_fixture;
#[cfg(test)]
mod fixture_gpu;
#[cfg(test)]
mod fixture_kernel;
#[cfg(test)]
mod fixture_library;
#[cfg(test)]
mod fixture_max;
#[cfg(test)]
mod fixture_model;
#[cfg(test)]
mod fixture_step;
#[cfg(test)]
mod fixture_subengine;
#[cfg(test)]
mod fixture_subengine_test;
#[cfg(test)]
mod fixture_table;
#[cfg(test)]
mod fixture_transformer;
#[cfg(test)]
mod fixture_worker;
#[cfg(test)]
mod flag_sink;
#[cfg(test)]
mod flaky;
#[cfg(test)]
mod flaky_index;
pub mod flight_completer;
mod flight_entry;
mod flight_kernel;
pub mod flight_load;
pub mod flight_role;
#[cfg(test)]
mod flights;
pub mod float_batch;
mod fnv1a64;
pub mod follow_up;
pub mod follow_up_sink;
#[cfg(test)]
mod foreign_function;
#[cfg(test)]
mod foreign_stream;
pub mod format_decoder;
pub mod format_error;
mod formed;
pub mod fp16_first_policy;
pub mod free_error;
#[cfg(test)]
pub mod fresh_index;
pub mod front_point;
#[cfg(test)]
mod func_embedding;
#[cfg(test)]
mod func_gpu;
#[cfg(test)]
mod func_gpu_measurer;
#[cfg(test)]
mod func_kernel;
#[cfg(test)]
mod func_kernel_scoring;
pub mod fused_io;
pub mod fused_max_sim;
#[cfg(test)]
mod fused_spec;
mod future_shared;
#[cfg(test)]
mod fx_eviction;
#[cfg(test)]
mod fx_gpu;
#[cfg(test)]
mod fx_lane;
#[cfg(test)]
mod g;
mod gpu_dtypes;
pub mod gpu_flush_bytes;
pub mod gpu_name;
pub mod gpu_warmup_ns;
mod graph_capture_disabled;
pub mod gap;
pub mod gap_context;
pub mod gap_guard;
pub mod gap_kind;
pub mod gap_report_consistency;
pub mod gap_report_types;
#[cfg(test)]
mod gate_calibration;
#[cfg(test)]
mod gate_embedding;
mod gate_guard;
#[cfg(test)]
mod gate_kernel;
#[cfg(test)]
mod gate_lane;
mod gate_measurement;
mod gate_residency;
#[cfg(test)]
mod gated;
#[cfg(test)]
mod gated_warm_up;
pub mod generation;
pub mod geometry_load_strategy;
mod geometry_max;
pub mod gpu_backend_backend;
pub mod gpu_backend_gpu;
pub mod gpu_batch_compute;
pub mod gpu_completion;
pub mod gpu_config;
pub mod gpu_device_info;
pub mod gpu_device_manager;
pub mod gpu_device_manager_config;
pub mod gpu_error;
pub mod gpu_event_backend;
pub mod gpu_index_stats;
pub mod gpu_kernel;
pub mod gpu_kernel_error;
pub mod gpu_kernels;
pub mod gpu_lane_factory;
pub mod gpu_launcher;
pub mod gpu_manager;
pub mod gpu_manager_config;
pub mod gpu_manager_error;
pub mod gpu_measurer;
pub mod gpu_probe;
pub mod gpu_rig;
#[cfg(test)]
mod gpu_run;
pub mod gpu_services;
pub mod gpu_shared;
mod gpu_state_device;
mod gpu_state_gpu;
pub mod gpu_subengine;
pub mod gpu_write_ticket;
#[cfg(test)]
mod guard_probe;
#[cfg(test)]
mod harness_embedding;
#[cfg(test)]
mod harness_write;
pub mod hash_algorithm;
pub mod hash_version;
#[cfg(test)]
mod heads_encoder;
#[cfg(test)]
mod heads_encoder_build;
#[cfg(test)]
mod heads_model;
#[cfg(test)]
mod heads_subengine;
#[cfg(test)]
mod heads_transformer;
#[cfg(test)]
mod hidden_encoder;
#[cfg(test)]
mod hidden_encoder_build;
#[cfg(test)]
mod hidden_model;
#[cfg(test)]
mod hidden_subengine;
#[cfg(test)]
mod hidden_transformer;
pub mod handle_factory;
pub mod has_operation_kind;
pub mod has_resource_requirements;
pub mod hash_algorithm_enum;
#[cfg(test)]
mod held;
mod hint_plan;
pub mod hit_location;
pub mod hit_producer;
pub mod hit_resolve_error;
pub mod hit_result;
pub mod hit_topk;
#[cfg(test)]
mod hole_source_max;
#[cfg(test)]
mod hole_source_topk;
pub mod hooks;
mod host_buffer;
mod host_region;
pub mod host_root_slot;
pub mod host_source;
#[cfg(test)]
mod huge;
pub mod index_format;
#[cfg(test)]
mod intermediate_encoder;
#[cfg(test)]
mod intermediate_encoder_build;
#[cfg(test)]
mod intermediate_model;
#[cfg(test)]
mod intermediate_subengine;
#[cfg(test)]
mod intermediate_transformer;
mod invalid_configuration;
pub mod invalid_offset;
pub mod identity_normalizer;
pub mod idle_notice;
pub mod idle_notification;
mod in_flight;
mod in_flight_guard;
mod in_flight_key;
pub mod index;
pub mod index_arena_source;
pub mod index_build;
pub mod index_build_error;
mod index_entry;
pub mod index_error;
pub mod index_header;
pub mod index_id;
pub mod index_load;
pub mod index_manager;
pub mod index_memory;
pub mod index_op_error;
pub mod index_operations;
pub mod index_residency;
#[cfg(test)]
mod index_rig;
pub mod index_saver;
pub mod index_segment;
mod index_services;
mod index_shared;
pub mod index_slot;
pub mod index_spec;
pub mod index_writer;
pub mod init_request;
pub mod init_starter;
mod inner_completion;
mod inner_cpu;
mod inner_device;
mod inner_index;
mod inner_resource;
mod inner_staging;
mod inner_state;
#[cfg(test)]
mod interleaved;
pub mod isa;
mod item;
mod iter_inner;
pub mod iteration_outcome;
mod iteration_state;
mod job_background;
#[cfg(test)]
mod job_cuda;
mod job_encoder_interface;
mod job_engine;
pub mod job_error;
pub mod job_future;
#[cfg(test)]
mod job_log;
#[cfg(test)]
mod job_meta;
#[cfg(test)]
mod job_subengine;
#[cfg(test)]
mod journal;
pub mod kernel_dense_dot;
mod kernel_entry_bytes;
pub mod kernel_fused_maxsim;
pub mod kernel_score_dot;
pub mod kernel_score_negl2;
pub mod key_compute_dtype;
pub mod key_dimension;
pub mod key_hash_algorithm;
pub mod key_hash_version;
pub mod key_max_seq_len;
pub mod key_max_stamp;
pub mod key_model_id;
pub mod key_model_revision;
pub mod key_normalization;
pub mod key_passage_prefix;
pub mod key_pooling;
pub mod key_preprocessing_id;
pub mod key_query_prefix;
pub mod key_schema_version;
pub mod key_storage_dtype;
pub mod key_tokenizer_fingerprint;
#[cfg(test)]
mod kib;
#[cfg(test)]
mod kinds;
pub mod kernel;
pub mod kernel_compiler;
pub mod kernel_error;
pub mod kernel_function;
mod kernel_handle;
pub mod kernel_hit;
pub mod kernel_key;
pub mod kernel_mode;
pub mod kernel_params;
pub mod kernel_provider;
pub mod kernel_register;
pub mod kernel_source;
mod kernel_state;
pub mod kernel_sync;
mod kind;
pub mod knee;
mod kv_reader;
#[cfg(test)]
mod layers_encoder;
#[cfg(test)]
mod layers_encoder_build;
#[cfg(test)]
mod layers_model;
#[cfg(test)]
mod layers_subengine;
#[cfg(test)]
mod layers_transformer;
mod len_bytes;
mod loading_poll;
mod load_chunk;
#[cfg(test)]
mod logger;
mod log_target_communication_slot;
mod log_target_hit;
#[cfg(test)]
mod long;
pub mod lane;
pub mod lane_config;
pub mod lane_error;
pub mod lane_factory;
pub mod lane_kind;
pub mod lane_resource;
pub mod lane_resource_config;
pub mod lane_set_error;
mod lane_slot;
mod lane_state;
pub mod late_sink;
pub mod launch;
pub mod launch_args;
pub mod launch_config;
pub mod launch_error;
pub mod launch_key;
pub mod launch_lane;
pub mod launch_mode;
pub mod launch_outcome;
pub mod launch_report;
pub mod launcher;
pub mod layout;
pub mod layout_error;
pub mod lazy_index;
pub mod lazy_index_file;
#[cfg(test)]
mod lcg_cpu;
#[cfg(test)]
mod lcg_cpu_subengine;
#[cfg(test)]
mod lcg_embedding;
#[cfg(test)]
mod lcg_float;
#[cfg(test)]
mod lcg_gpu;
pub mod lease_manifest;
pub mod lease_resource;
pub mod length_mismatch;
pub mod level;
pub mod lib_kernel_entry;
pub mod lib_kernel_fn;
pub mod lib_tensor;
pub mod library_kernel_source;
pub mod lifecycle_config;
pub mod lifecycle_error;
mod live;
mod live_kernel;
pub mod load_failure;
#[cfg(test)]
mod load_fn;
pub mod load_manager;
pub mod load_meter;
pub mod load_plan;
pub mod load_policy;
pub mod load_report;
pub mod load_reporting;
pub mod load_request;
pub mod load_ticket;
pub mod loaded_binding;
pub mod loaded_encoder;
pub mod loaded_entry;
mod loaded_index;
pub mod loaded_load;
pub mod loaded_queue;
pub mod loaded_segment_device_transfer;
pub mod loaded_segment_types;
pub mod loaded_tokenizer;
pub mod loaded_weights;
#[cfg(test)]
mod lock_probe;
#[cfg(test)]
mod log_chain;
#[cfg(test)]
mod log_communication;
#[cfg(test)]
mod log_embedding;
#[cfg(test)]
mod log_engine;
#[cfg(test)]
mod log_planner;
#[cfg(test)]
mod log_worker;
#[cfg(test)]
mod lowercaser;
mod lru_map;
mod mad_scale;
mod map_publish_attempts;
#[cfg(test)]
mod mask_encoding;
#[cfg(test)]
mod mask_text;
pub mod mask_value;
mod max_align_device_transfer;
pub mod max_align_memory;
mod max_alpha;
mod max_class_tokens;
mod max_consecutive_rejections;
pub mod max_load_retries;
#[cfg(test)]
mod max_pos_encoder;
#[cfg(test)]
mod max_pos_encoder_build;
#[cfg(test)]
mod max_pos_model;
#[cfg(test)]
mod max_pos_subengine;
#[cfg(test)]
mod max_pos_transformer;
mod max_preallocated_entries;
mod max_publish_attempts;
pub mod max_reps;
mod max_segment_bytes;
#[cfg(test)]
pub mod max_tokens_fixture;
mod max_tokens_segment;
mod max_warmup_groups;
mod metadata_key;
pub mod mib_arenas;
#[cfg(test)]
pub mod mib_fixture;
#[cfg(test)]
mod mib_index;
#[cfg(test)]
mod mib_beyond;
pub mod min_acquire_cc;
pub mod min_alignment;
mod min_alpha;
mod min_bytes;
pub mod min_dispersion_samples;
mod min_dp4_a_cc;
mod min_elapsed;
mod min_fp16_cc;
mod min_marker_prune;
pub mod min_reps;
mod min_runs_for_bitmap;
mod min_sample_ns;
mod min_segment_bytes;
mod min_std_dev;
mod missing;
#[cfg(test)]
mod model;
pub mod managed_index;
pub mod manager_error;
mod manager_mapping_source;
mod manager_segment_directory;
pub mod manager_status;
pub mod manifest;
pub mod manifest_error;
pub mod manifest_generation;
mod manifest_inner;
pub mod manifest_store;
pub mod map_error;
#[cfg(test)]
mod mapped_cell;
mod mapped_root;
pub mod mapping_change;
pub mod mapping_snapshot;
pub mod mapping_source;
pub mod mapping_store;
mod markers;
pub mod materialization;
pub mod materialize_error;
pub mod materialized;
pub mod max_sim_error;
pub mod max_sim_op;
pub mod measure;
pub mod measure_backend;
pub mod measure_config;
pub mod measure_error;
pub mod measurement;
pub mod measurement_result;
#[cfg(test)]
mod mem_backend_cpu;
#[cfg(test)]
mod mem_backend_embedding;
#[cfg(test)]
mod mem_backend_encoder;
#[cfg(test)]
mod mem_backend_memory;
#[cfg(test)]
mod mem_backend_weight;
#[cfg(test)]
mod mem_index_consistency;
#[cfg(test)]
mod mem_index_index;
#[cfg(test)]
mod mem_index_reconcile;
pub mod mem_info;
#[cfg(test)]
mod mem_region;
#[cfg(test)]
mod mem_source;
pub mod memory_backend;
pub mod memory_class;
pub mod memory_query;
#[cfg(test)]
mod meta_cuda;
pub mod meta_error;
pub mod meta_fields;
mod meta_source;
#[cfg(test)]
mod meta_subengine;
pub mod metric;
pub mod metrics;
pub mod mirror_item;
pub mod mirror_report;
mod mirrored_index;
pub mod mismatch;
#[cfg(test)]
pub mod missing_index;
pub mod missing_policy;
pub mod missing_resolution;
pub mod mmap_advisor;
#[cfg(test)]
mod mock_arenas;
#[cfg(test)]
mod mock_backend_calibration;
#[cfg(test)]
mod mock_backend_embedding;
#[cfg(test)]
pub mod mock_backend_fixture;
#[cfg(test)]
mod mock_backend_mutation;
#[cfg(test)]
mod mock_backend_residency;
#[cfg(test)]
mod mock_checksums;
#[cfg(test)]
mod mock_compiler_embedding;
#[cfg(test)]
mod mock_compiler_kernel;
#[cfg(test)]
mod mock_compiler_kernel_scoring;
#[cfg(test)]
mod mock_decoder;
#[cfg(test)]
mod mock_engine;
pub mod mock_event_control;
#[cfg(test)]
mod mock_event_gpu;
#[cfg(test)]
mod mock_event_gpu_measurer;
#[cfg(test)]
mod mock_event_lane;
#[cfg(test)]
mod mock_factory;
#[cfg(test)]
mod mock_function;
#[cfg(test)]
mod mock_index_cpu;
#[cfg(test)]
mod mock_index_index;
#[cfg(test)]
mod mock_index_load;
#[cfg(test)]
mod mock_index_open;
#[cfg(test)]
mod mock_io;
#[cfg(test)]
mod mock_launcher_embedding;
#[cfg(test)]
mod mock_launcher_gpu;
#[cfg(test)]
mod mock_launcher_gpu_measurer;
#[cfg(test)]
mod mock_loader_embedding;
#[cfg(test)]
mod mock_loader_gpu;
#[cfg(test)]
mod mock_loader_gpu_measurer;
#[cfg(test)]
mod mock_loader_kernel;
#[cfg(test)]
mod mock_loader_kernel_scoring;
#[cfg(test)]
mod mock_mapping;
#[cfg(test)]
mod mock_page;
#[cfg(test)]
mod mock_probe;
#[cfg(test)]
mod mock_query;
#[cfg(test)]
mod mock_queue;
#[cfg(test)]
mod mock_readback;
#[cfg(test)]
mod mock_rig;
#[cfg(test)]
mod mock_source;
mod mock_state;
mod mock_status;
#[cfg(test)]
mod mock_stream_fixture;
#[cfg(test)]
mod mock_stream_gpu;
#[cfg(test)]
mod mock_stream_gpu_measurer;
#[cfg(test)]
mod mock_stream_lane;
#[cfg(test)]
mod mock_stream_subengine;
#[cfg(test)]
mod mock_target;
#[cfg(test)]
mod mock_updates;
#[cfg(test)]
mod mode;
pub mod model_config_error;
pub mod model_descriptor;
pub mod model_descriptors;
mod model_entry;
pub mod model_id;
pub mod model_registry;
#[cfg(test)]
mod model_rig;
pub mod model_setup;
pub mod module_loader;
mod module_owner_driver;
#[cfg(test)]
mod module_owner_gpu;
pub mod monotonic_clock;
#[cfg(test)]
mod moved;
pub mod multi_vector_config;
pub mod multi_vector_schema;
pub mod mutation_error;
mod nanos_per_second;
mod next_job;
mod next_tag;
mod next_writer_id;
pub mod noise_floor;
pub mod norm_epsilon;
mod no_centroid;
pub mod no_overflow;
pub mod no_valid_token_score;
mod no_value;
pub mod name;
pub mod never_pending;
#[cfg(test)]
mod no_clone;
pub mod no_cycle_observer;
#[cfg(test)]
mod no_exec;
pub mod no_warm_up;
#[cfg(test)]
mod node_chain;
pub mod node_id;
#[cfg(test)]
mod node_operation;
mod node_queue;
#[cfg(test)]
mod node_step;
#[cfg(test)]
mod noop_runner;
pub mod normalization;
pub mod normalization_params;
pub mod normalize_error;
pub mod normalizer_loader;
#[cfg(test)]
mod not_clone;
mod notice_sets;
pub mod notification_topology;
mod notifier_queue;
pub mod notifier_worker;
#[cfg(test)]
mod notify;
#[cfg(test)]
mod notify_mode;
#[cfg(test)]
mod notify_stream;
#[cfg(test)]
mod null_compiler;
#[cfg(test)]
mod null_sink_fixture;
#[cfg(test)]
mod null_sink_launch;
#[cfg(test)]
mod null_sink_segment;
#[cfg(test)]
mod nvcc_compiler_gpu;
pub mod nvcc_compiler_nvcc;
#[cfg(test)]
mod out;
#[cfg(test)]
mod once_loader_cuda;
#[cfg(test)]
mod once_loader_lane;
#[cfg(test)]
mod op;
pub mod op_meta;
pub mod open_error;
pub mod open_options;
pub mod operation_config;
pub mod operation_descriptor;
pub mod operation_kind;
pub mod operation_node;
pub mod operation_params;
pub mod ops_queue;
#[cfg(test)]
mod out_enum;
pub mod outcome;
pub mod output_error;
pub mod output_handle;
pub mod owned_payload;
#[cfg(test)]
mod p;
#[cfg(test)]
mod pad_encoding;
#[cfg(test)]
mod pad_text;
mod pad_token_candidates;
mod params_size;
mod pending_gpu;
mod pending_queue;
mod persistent_disabled;
#[cfg(test)]
mod p_err;
mod phase_cancelled;
mod phase_pending;
mod phase_running;
#[cfg(test)]
mod poison;
mod pool_name;
#[cfg(test)]
mod pre;
#[cfg(test)]
mod probe_driver;
#[cfg(test)]
mod probe_nvcc;
#[cfg(test)]
mod proj_name;
#[cfg(test)]
mod proj_out;
mod publish_attempts;
mod pack_error;
mod packed_run;
pub mod page_range;
#[cfg(test)]
mod panic_exec;
#[cfg(test)]
mod panicky;
pub mod parquet_decoder;
mod parsed_config;
pub mod path_policy;
pub mod payload_checksums;
pub mod payload_index;
#[cfg(test)]
mod payload_planner;
pub mod payload_ref;
mod payload_staging;
#[cfg(test)]
mod payload_step;
mod pending;
pub mod pending_flag;
#[cfg(test)]
mod pending_from_cpu;
#[cfg(test)]
mod pending_from_gpu;
mod pending_slot;
pub mod pending_tasks;
pub mod persist_error;
mod phase_manager;
mod phase_vram;
mod phases;
pub mod pin;
pub mod pin_count;
pub mod pinned_buffer;
mod placed;
mod placement;
#[cfg(test)]
mod plain_stream;
mod plan;
pub mod plan_error;
pub mod plan_error_fn;
pub mod plan_step;
#[cfg(test)]
mod planned;
pub mod planned_node;
pub mod planned_op;
pub mod planned_operation;
pub mod planned_step;
pub mod planner;
pub mod planner_builder;
pub mod planner_config_error;
mod planner_handle;
pub mod pool_config;
pub mod pool_error;
pub mod pool_norm;
pub mod pool_norm_error;
pub mod pool_norm_output;
mod pool_shared;
pub mod pooling;
pub mod precision;
pub mod precision_error;
pub mod precision_profile;
pub mod preemption_gate;
pub mod prefix_resolver;
mod prepared_query;
pub mod priority;
#[cfg(test)]
mod probe;
#[cfg(test)]
mod probe_backend;
pub mod probe_error;
mod proc;
pub mod processor;
pub mod profile_error;
pub mod profile_selector;
pub mod progress_counter;
pub mod projection;
pub mod projection_error;
pub mod projection_layer;
pub mod ptr_cell;
mod publish_report;
mod published;
pub mod pull_filter;
pub mod push_error;
#[cfg(test)]
mod q_lane;
#[cfg(test)]
mod q_queue;
#[cfg(test)]
mod q_subengine;
pub mod query;
pub mod query_batch;
pub mod query_guard;
pub mod queue;
pub mod queue_consumer;
pub mod queue_error;
pub mod queue_kind;
pub mod queue_registrations;
#[cfg(test)]
mod queue_sink;
mod queue_state;
mod queues;
pub mod racy_window;
#[cfg(test)]
mod ram_ttl;
pub mod read_batch_rows;
mod read_block_size;
#[cfg(test)]
mod reclaimed;
pub mod reference_cc;
mod reservation_ttl;
pub mod resource_key;
#[cfg(test)]
mod rig_counter;
mod root_bytes;
#[cfg(test)]
mod root_change_stamp;
#[cfg(test)]
mod root_checksum;
#[cfg(test)]
mod root_entry_id;
pub mod root_sentinel;
#[cfg(test)]
mod root_target_file;
#[cfg(test)]
mod root_vector;
mod running;
pub mod ram_data;
pub mod ram_source;
#[cfg(test)]
mod ramp;
pub mod range_cursor;
pub mod range_full;
pub mod range_resolver;
pub mod range_scorer;
mod raw_buf;
mod raw_entry;
pub mod raw_entry_id;
mod raw_header;
pub mod readback_error;
pub mod reader_id;
mod reader_state;
pub mod readers;
pub mod reconcile_outcome;
pub mod reconcile_summary;
pub mod reconciler;
pub mod reconciliation;
mod record;
#[cfg(test)]
mod recorder;
#[cfg(test)]
mod recording_advisor;
#[cfg(test)]
mod recording_guard;
#[cfg(test)]
mod recording_lane;
#[cfg(test)]
mod recording_observer;
#[cfg(test)]
mod recording_sink;
mod reference_cache;
pub mod reference_index;
pub mod region_backend;
pub mod region_error;
pub mod region_handle;
pub mod registration;
mod registry;
pub mod registry_error;
#[cfg(test)]
mod release_on_drop;
pub mod release_outcome;
pub mod released_segment;
pub mod replacement_budget;
pub mod replacement_info;
#[cfg(test)]
mod reply;
pub mod report_config;
pub mod report_entry;
pub mod report_error;
pub mod report_hit;
pub mod report_options;
mod repr;
#[cfg(test)]
mod require_expander;
pub mod requirements;
pub mod rerank_policy;
#[cfg(test)]
mod res_cuda;
#[cfg(test)]
mod res_lane;
pub mod reservation;
mod reserve;
mod reserve_guard;
mod reserved_placement;
mod reserved_vram;
pub mod residency_backend;
pub mod residency_controller;
pub mod residency_directory;
pub mod residency_error_index;
pub mod residency_error_residency;
pub mod resident_load_strategy;
pub mod resident_reconcile;
pub mod resolution_calibration;
pub mod resolution_hit;
pub mod resolve_context;
pub mod resolve_error;
mod resolve_fn;
pub mod resolved_hit;
pub mod resolved_normalization;
mod resource;
pub mod resource_exec;
pub mod resource_key_type;
pub mod resource_kind;
pub mod resource_loader;
pub mod resource_registry;
pub mod resource_requirements;
pub mod resource_resolver;
pub mod resource_slot;
pub mod resource_state;
pub mod resource_status;
#[cfg(test)]
mod respond;
pub mod result_error_chain;
pub mod result_error_queue;
pub mod result_kind;
mod retire_queue;
mod retired_manifest;
mod retired_table;
#[cfg(test)]
mod rig_driver;
#[cfg(test)]
mod rig_gpu;
#[cfg(test)]
mod rig_index;
#[cfg(test)]
mod rig_index_ops;
#[cfg(test)]
mod rig_subengine;
mod ring;
mod ring_rx;
mod ring_tx;
#[cfg(test)]
mod rng_encoder;
#[cfg(test)]
mod rng_encoder_build;
#[cfg(test)]
mod rng_model;
#[cfg(test)]
mod rng_transformer;
mod role_kernel;
mod role_manager;
pub mod root_slot;
#[cfg(test)]
mod row;
mod row_lookup;
pub mod row_metrics;
pub mod row_span;
mod run;
#[cfg(test)]
mod run_log;
pub mod run_outcome;
mod runner;
mod runtime;
pub mod schema_version_calibration;
pub mod schema_version_index;
#[cfg(test)]
mod score;
mod score_block_rows;
mod score_dot_body;
mod score_dtypes;
mod score_negl2_body;
#[cfg(test)]
mod seg1_base;
#[cfg(test)]
mod seg2_base;
#[cfg(test)]
pub mod segments_base;
#[cfg(test)]
pub mod segment_bytes_fixture;
pub mod segment_bytes_table;
#[cfg(test)]
mod seg_max;
#[cfg(test)]
mod seg_reference;
#[cfg(test)]
mod seg_topk;
#[cfg(test)]
mod seg_work;
#[cfg(test)]
mod seg_len;
#[cfg(test)]
mod sentinel;
#[cfg(test)]
mod sep;
#[cfg(test)]
mod seq_encoder;
#[cfg(test)]
mod seq_encoder_build;
#[cfg(test)]
mod seq_model;
#[cfg(test)]
mod seq_subengine;
#[cfg(test)]
mod seq_transformer;
#[cfg(test)]
mod settle;
#[cfg(test)]
mod sink_error;
mod slots;
#[cfg(test)]
pub mod slots_per_segment;
#[cfg(test)]
mod slot_bytes_address;
#[cfg(test)]
mod slot_bytes_communication;
#[cfg(test)]
mod slot_bytes_eviction;
#[cfg(test)]
pub mod slot_bytes_fixture;
#[cfg(test)]
mod slot_bytes_hit;
#[cfg(test)]
mod slot_bytes_update;
#[cfg(test)]
mod spin_cycles;
#[cfg(test)]
mod spin_limit;
pub mod stable_max_spread;
pub mod state_size;
mod succeeded;
mod summary_overhead_bytes;
mod sweep_interval;
pub mod save_config;
pub mod save_error;
pub mod save_outcome;
pub mod scope;
pub mod scope_kind;
pub mod scope_resolver;
pub mod scope_resolver_registry;
#[cfg(test)]
mod score_job;
pub mod score_transform;
pub mod scored_hit_result;
pub mod scorer_choice;
pub mod scorer_error;
pub mod scoring;
pub mod scoring_plan;
mod scratch;
#[cfg(test)]
mod script_calibration;
#[cfg(test)]
mod script_embedding;
#[cfg(test)]
mod script_kernel;
#[cfg(test)]
mod scripted;
#[cfg(test)]
mod scripted_expand;
#[cfg(test)]
mod scripted_feed;
#[cfg(test)]
mod seg;
pub mod segment;
pub mod segment_arena;
pub mod segment_arena_config;
pub mod segment_arena_error;
pub mod segment_binding;
pub mod segment_desc;
pub mod segment_directory;
pub mod segment_entry;
mod segment_group;
pub mod segment_id;
pub mod segment_layout;
mod segment_sink_cuda;
pub mod segment_sink_device_transfer;
pub mod segment_spec;
mod segment_state;
pub mod segment_stats;
pub mod segment_table;
pub mod segment_view;
pub mod segment_writer;
pub mod selection_error;
#[cfg(test)]
mod self_stopper;
#[cfg(test)]
mod setup;
pub mod shape_class;
pub mod shape_error;
pub mod shape_source;
pub mod shared_bytes;
mod shared_completion;
pub mod shared_lane;
mod shared_load_aggregation;
#[cfg(all(test, feature = "gpu-tests"))]
mod shared_memory_sink;
pub mod shared_tokenizer;
mod shared_worker;
pub mod shutdown_report;
pub mod side;
mod signal_on_drop;
pub mod similarity_error;
pub mod similarity_job;
pub mod similarity_output;
pub mod similarity_params;
pub mod similarity_report;
pub mod similarity_spec;
pub mod single_flight;
pub mod sink_error_struct;
pub mod skip_reason;
mod slice_source;
pub mod slot_assignment;
mod slot_background;
mod slot_calibration;
mod slot_chain;
pub mod slot_class;
mod slot_completion;
mod slot_entry;
pub mod slot_error;
mod slot_gpu;
pub mod slot_id;
pub mod slot_info;
pub mod slot_kernel;
mod slot_kernel_register;
mod slot_lease;
#[cfg(test)]
mod slot_load;
mod slot_load_strategy;
pub mod slot_map;
pub mod slot_meta;
pub mod slot_move;
pub mod slot_output;
pub mod slot_ref;
pub mod slot_report;
mod slot_staging;
pub mod slot_state;
pub mod slot_states;
pub mod slot_updates;
pub mod snapshot;
pub mod snapshot_entry;
pub mod snapshot_source;
pub mod snapshot_token;
pub mod softmax;
pub mod source_error_query;
pub mod source_error_similarity;
pub mod source_ref;
mod span;
mod split_mix64;
pub mod stability;
pub mod stage_addons;
pub mod stage_calibration;
pub mod stage_worker;
pub mod staging_error;
pub mod staging_ring;
pub mod stamp;
pub mod stamp_counter;
pub mod stamp_error;
pub mod stamp_observer;
pub mod stamp_signal;
pub mod standard_expander;
mod state_arenas;
mod state_eviction;
mod state_load;
mod state_load_strategy;
mod state_manager;
mod state_planner;
pub mod state_queue;
mod state_segment;
pub mod state_snapshot;
mod state_state;
mod state_subengine;
#[cfg(test)]
mod step_clock_cpu;
#[cfg(test)]
mod step_clock_gpu;
#[cfg(test)]
mod step_engine;
pub mod step_error;
mod step_eviction;
pub mod step_factory;
pub mod step_output;
pub mod step_payload;
pub mod step_progress;
pub mod step_report;
pub mod step_sink;
pub mod step_worker;
pub mod stop_reason;
mod stop_state;
pub mod store_config;
pub mod store_source;
pub mod stream_backend;
#[cfg(test)]
mod stream_handle;
mod stream_owner_cuda;
mod stream_owner_gpu;
pub mod structure_guard;
pub mod structure_hold;
pub mod structure_lock;
#[cfg(test)]
mod stub_compiler_fixture;
#[cfg(test)]
mod stub_compiler_subengine;
#[cfg(test)]
mod stub_function;
#[cfg(test)]
mod stub_loader_fixture;
#[cfg(test)]
mod stub_loader_subengine;
#[cfg(test)]
mod stub_subengine;
pub mod subengine;
pub mod subengine_config;
pub mod subengine_core;
pub mod subengine_error;
pub mod subengine_factory;
pub mod subengine_handle;
pub mod subengine_loop;
pub mod subengine_notifier;
mod subengine_spec;
pub mod subscriber;
mod subscriber_slot;
pub mod subscription;
pub mod subtree_resolver;
pub mod summary_calibration;
pub mod summary_index;
#[cfg(test)]
pub mod switch_sink;
pub mod sync_error_kernel;
pub mod sync_error_manifest;
mod table_align;
pub mod table_header_bytes;
mod tail_bytes;
mod taken;
mod tensor_core_exclusions;
pub mod tensor_core_path;
pub mod tensor_library;
#[cfg(test)]
mod test_mib_device;
#[cfg(test)]
mod test_mib_gpu;
mod tmp_counter;
pub mod tokenizer_file_name;
pub mod tokenizer_fp_algorithm;
#[cfg(test)]
mod table;
pub mod table_guard;
pub mod table_publisher;
pub mod table_sink;
pub mod table_swap;
pub mod table_swap_error;
pub mod taken_via;
pub mod target_calibration;
pub mod target_env_error;
pub mod target_error;
mod target_placement;
pub mod task;
pub mod task_class;
pub mod task_context;
pub mod task_error;
pub mod task_id;
mod task_inner;
pub mod task_kind_tag;
pub mod task_meta;
pub mod task_outcome;
pub mod task_params;
pub mod task_planner;
pub mod task_queue;
pub mod task_receiver;
pub mod task_resolver;
pub mod task_result;
pub mod task_sender;
pub mod task_spec;
pub mod task_state;
#[cfg(test)]
mod temp_dir_calibration;
#[cfg(test)]
mod temp_dir_cpu;
#[cfg(test)]
mod temp_dir_index;
pub mod tensor_ref;
pub mod tensor_ref_error;
#[cfg(test)]
mod tensor_spec;
#[cfg(test)]
mod test_backend;
#[cfg(test)]
mod test_builder_engine;
#[cfg(test)]
mod test_builder_planner;
#[cfg(test)]
mod test_dir_encoder;
#[cfg(test)]
mod test_dir_encoder_build;
#[cfg(test)]
mod test_dir_model;
#[cfg(test)]
mod test_dir_subengine;
#[cfg(test)]
mod test_dir_transformer;
#[cfg(test)]
mod test_dir_vram;
#[cfg(test)]
mod test_engine;
#[cfg(test)]
mod test_factory;
#[cfg(test)]
mod test_handle;
#[cfg(test)]
mod test_lazy;
#[cfg(test)]
mod test_loader;
#[cfg(test)]
mod test_meta_lane;
#[cfg(test)]
mod test_meta_subengine;
#[cfg(test)]
mod test_op_chain;
#[cfg(test)]
mod test_op_operation;
#[cfg(test)]
mod test_op_step;
#[cfg(test)]
mod test_payload;
#[cfg(test)]
mod test_planner_planner;
#[cfg(test)]
mod test_planner_processor;
#[cfg(test)]
mod test_policy;
#[cfg(test)]
mod test_runner;
#[cfg(test)]
mod test_task_chain;
#[cfg(test)]
mod test_task_engine;
#[cfg(test)]
mod test_task_operation;
#[cfg(test)]
mod test_task_planner;
#[cfg(test)]
mod test_task_resource;
#[cfg(test)]
mod test_task_step;
#[cfg(test)]
mod test_task_task;
pub mod text_encoding_error;
pub mod text_normalizer;
pub mod text_preprocessor;
pub mod text_query;
pub mod text_query_outcome;
#[cfg(test)]
mod thread_waker;
pub mod ticket;
pub mod tier_budget;
pub mod tier_eviction;
pub mod tier_load_strategy;
pub mod tile_ops;
pub mod tile_scorer;
pub mod tiled_max_sim;
pub mod time_probe;
pub mod timing_mark;
#[cfg(test)]
mod tk;
pub mod tokenizer;
pub mod tokenizer_error;
pub mod tokenizer_fingerprint;
pub mod tokenizer_load_error;
pub mod tokenizer_loader;
pub mod tokenizer_schema;
mod tokenizer_source;
pub mod top_k;
pub mod top_k_error;
pub mod top_k_request;
pub mod tracing_cycle_observer;
pub mod track_spec;
mod tracked;
mod tracker;
pub mod transfer_config;
pub mod transfer_direction;
pub mod transfer_error;
pub mod transfer_report;
pub mod transformer_error;
pub mod transformer_model;
mod unknown;
pub mod unicode_form;
pub mod uniform_geometry;
mod unpublished;
pub mod update;
pub mod update_applier;
pub mod update_kind;
pub mod update_outcome;
pub mod update_queue;
#[cfg(test)]
mod upper_text;
#[cfg(test)]
mod upper_text_encoding;
pub mod used_range;
#[cfg(test)]
mod v;
#[cfg(test)]
mod vocab_encoder;
#[cfg(test)]
mod vocab_encoder_build;
#[cfg(test)]
mod vocab_encoding;
#[cfg(test)]
mod vocab_model;
#[cfg(test)]
mod vocab_subengine;
#[cfg(test)]
mod vocab_text;
#[cfg(test)]
mod vocab_transformer;
#[cfg(test)]
mod vram_ttl;
pub mod validity;
pub mod validity_kind;
pub mod value_builder;
pub mod value_capability;
#[cfg(test)]
mod value_policy;
pub mod variable_layout;
mod variable_repr;
pub mod variant;
#[cfg(test)]
mod vec_backend;
mod vector_column;
#[cfg(test)]
mod vectors;
pub mod verdict;
pub mod verify_error;
mod view;
pub mod vram_manager;
pub mod vram_table;
mod wait_slice;
#[cfg(test)]
mod warmup_launches;
mod warmup_pilot_slots;
pub mod warp_size;
#[cfg(test)]
mod w_bookkeeping;
pub mod weights_format;
pub mod weight_align;
mod words_per_chunk;
#[cfg(test)]
mod w_projection;
mod write_kernel_body;
mod write_kernel_dtypes;
mod write_kernel_entry;
pub mod write_kernel_name;
pub mod write_pointer_device_src;
#[cfg(test)]
mod write_values;
#[cfg(test)]
mod wait;
pub mod wake;
mod warm;
pub mod warm_up;
mod warming_ticket;
pub mod warning;
pub mod weight_error;
pub mod weight_file;
pub mod weight_info;
pub mod weight_set;
pub mod work_source;
pub mod worker_loop;
pub mod worker_pool;
pub mod worker_report;
pub mod workload;
pub mod workload_config;
pub mod workspace;
pub mod write_error;
pub mod write_kernel_args;
pub mod write_kernel_launcher;
pub mod write_pointer_region;
pub mod write_producer;
pub mod write_report;
pub mod write_result;
pub mod write_span;
pub mod write_state;
mod write_step;
mod writer_state;
#[cfg(test)]
mod wrong_len;
mod _object_safe_index;
mod _object_safe_manager;
#[cfg(test)]
mod a_backend_failure_releases_the_reserved_arenas_and_is_not_cached;
#[cfg(test)]
mod a_batch_runs_on_real_streams_and_finishes_through_the_stream_callback;
#[cfg(test)]
mod a_budget_failure_reserves_nothing_and_is_retried;
#[cfg(test)]
mod a_busy_residency_mutex_defers_the_bind_to_the_apply;
#[cfg(test)]
mod a_changed_segment_set_is_written;
#[cfg(test)]
mod a_configured_fp32_default_is_honoured;
#[cfg(test)]
mod a_copy_error_frees_the_extent_again;
#[cfg(test)]
mod a_failed_calibration_leaves_no_plan;
#[cfg(test)]
mod a_failed_load_reports_the_cause_and_backs_off;
#[cfg(test)]
mod a_failing_probe_keeps_the_plan;
#[cfg(test)]
mod a_failing_reservation_is_reported_by_stage_weights;
#[cfg(test)]
mod a_filled_slot_wins_over_opening;
#[cfg(test)]
mod a_missing_ordinal_retains_nothing;
#[cfg(test)]
mod a_moved_result_hides_the_slot_it_replaces;
#[cfg(test)]
mod a_registered_model_is_uninitialized_and_duplicates_are_rejected;
#[cfg(test)]
mod a_set_keeps_the_arena_reserved_while_it_lives;
#[cfg(test)]
mod a_set_without_the_index_segments_allocator_is_rejected;
#[cfg(test)]
mod a_stream_failure_fails_the_activation_and_a_retry_succeeds;
#[cfg(test)]
mod a_ticket_of_an_unregistered_model_is_dropped_unrun;
#[cfg(test)]
mod a_write_becomes_visible_and_its_event_completes;
#[cfg(test)]
mod abort_does_not_raise_floor;
#[cfg(test)]
mod abort_in_flight_abandons_claims_and_releases_leases;
#[cfg(test)]
mod abort_keeps_earlier_decisions_and_stops_processing;
#[cfg(test)]
mod abort_releases_and_double_release_is_stale;
#[cfg(test)]
mod abort_restore_prefers_newer_entry;
#[cfg(test)]
mod absent_entries_do_not_abort_the_others;
#[cfg(test)]
mod access_error_display;
#[cfg(test)]
mod access_region_addresses_its_own_bytes;
#[cfg(test)]
mod access_reports_stale_after_free;
#[cfg(test)]
mod access_shares_bytes_with_backend;
#[cfg(test)]
mod access_sink_fn;
#[cfg(test)]
mod access_sink_blocks_until_event_completes;
#[cfg(test)]
mod access_sink_publishes_through_table_swap;
#[cfg(test)]
mod access_sink_reports_failures;
#[cfg(test)]
mod access_sink_without_event_only_runs_flush;
#[cfg(test)]
mod access_sink_writes_and_waits_for_event;
#[cfg(test)]
mod access_to_freed_region_is_stale;
#[cfg(test)]
mod accessor_trait;
#[cfg(test)]
mod accessors;
#[cfg(test)]
mod accessors_match_only_own_variant;
pub mod accumulator;
#[cfg(test)]
mod ack_check_spans_both_kernels;
#[cfg(test)]
mod ack_error_precedes_kernel_fetch;
mod acquire;
#[cfg(test)]
mod acquire_blocks_until_complete;
#[cfg(test)]
mod acquire_pins_root_epoch_and_table;
#[cfg(test)]
mod acquire_still_reports_exhausted_when_all_occupied;
#[cfg(test)]
mod acquire_support;
#[cfg(test)]
mod acquire_wait_blocks_until_release;
#[cfg(test)]
mod acquire_wait_follows_a_slot_that_starts_a_transfer;
#[cfg(test)]
mod acquire_wait_reports_failed_event;
#[cfg(test)]
mod acquire_wait_serves_more_threads_than_slots;
#[cfg(test)]
mod acquire_without_table_fails;
#[cfg(test)]
mod activate_creates_each_lane_once_and_is_idempotent;
#[cfg(test)]
mod activate_once;
#[cfg(test)]
mod activation_failure_stops_at_the_first_failing_engine;
#[cfg(test)]
mod activation_is_idempotent_and_serialized;
#[cfg(test)]
mod activation_loads_no_model_kernel_or_index;
#[cfg(test)]
mod activation_never_registers_without_resources;
#[cfg(test)]
mod activation_reserves_real_arenas_and_creates_five_real_lanes;
#[cfg(test)]
mod activation_reserves_the_arenas_and_creates_five_lanes_with_streams;
#[cfg(test)]
mod add_and_query;
mod add_axis;
#[cfg(test)]
mod add_errors_in_order_and_unchanged;
#[cfg(test)]
mod add_keeps_order;
mod add_numeric_axes;
#[cfg(test)]
mod add_range_maps_scores_to_slot_offsets;
#[cfg(test)]
mod add_range_rejects_bad_range_and_keeps_state;
#[cfg(test)]
mod add_range_rejects_wrong_score_length_and_keeps_state;
#[cfg(test)]
mod addon_error_display_is_informative;
#[cfg(test)]
mod address_map_types_are_send_sync;
#[cfg(test)]
mod adjacent_allowed_and_sorted;
#[cfg(test)]
mod adoption_after_activation_registers_at_once_without_duplicates;
#[cfg(test)]
mod advance_chain_end_on_unclaimed_task_reports_error;
#[cfg(test)]
mod advance_invokes_handler_on_every_call;
#[cfg(test)]
mod advance_with_empty_handler_result_completes_task;
#[cfg(test)]
mod advance_with_follow_up_nodes_does_not_complete_task;
#[cfg(test)]
mod advance_without_handler_completes_task;
#[cfg(test)]
mod advance_without_output_fails_without_side_effects;
pub mod advise;
#[cfg(test)]
mod advise_forwards_once_and_skips_empty;
#[cfg(test)]
mod advise_passes_error_through;
#[cfg(test)]
mod aggregated_all_scope_loads_every_entry;
#[cfg(test)]
mod aggregated_calls_lookup_once_per_index;
#[cfg(test)]
mod aggregated_empty_input_yields_empty;
#[cfg(test)]
mod aggregated_empty_union_does_not_touch_index;
#[cfg(test)]
mod aggregated_marks_missing_entries_as_none;
#[cfg(test)]
mod aggregated_orders_results_by_first_appearance;
#[cfg(test)]
mod aggregated_propagates_thread_panics;
#[cfg(test)]
mod aggregated_resolve_failure_loads_nothing_for_that_index;
#[cfg(test)]
mod aggregated_runs_indexes_concurrently;
#[cfg(test)]
mod aggregated_unavailable_index_does_not_affect_others;
#[cfg(test)]
mod aggregated_unions_scopes_and_loads_each_entry_once;
mod align_up_device_transfer;
mod align_up_segment;
mod align_up_vram;
mod align_up_weight;
#[cfg(test)]
mod align_up_and_place;
#[cfg(test)]
mod all_ensure;
#[cfg(test)]
mod all_vram;
#[cfg(test)]
mod all_and_set_are_always_taken;
#[cfg(test)]
mod all_devices_are_used_in_ascending_order;
#[cfg(test)]
mod all_features;
#[cfg(test)]
mod all_handles_share_the_result;
#[cfg(test)]
mod all_lists_stamps_without_reading_and_needs_no_method;
#[cfg(test)]
mod all_offers;
#[cfg(test)]
mod all_on_empty_index_is_empty;
#[cfg(test)]
mod all_steps;
mod alloc_device;
mod alloc_mapped;
mod alloc_zeros;
#[cfg(test)]
mod allocate_and_available;
#[cfg(test)]
mod allocate_arena_not_created;
#[cfg(test)]
mod allocate_errors;
#[cfg(test)]
mod allocate_is_aligned_and_rounded;
#[cfg(test)]
mod allocate_overflow_is_exhausted;
#[cfg(test)]
mod allocate_prunes_freed_regions_before_planning_headroom;
#[cfg(test)]
mod allocate_reaps_completed;
#[cfg(test)]
mod allocate_reaps_completed_deferred_frees;
#[cfg(test)]
mod allocation_failure_keeps_state;
#[cfg(test)]
mod allocation_is_rounded_and_aligned;
#[cfg(test)]
mod allocation_rounds_and_validates;
#[cfg(test)]
mod allocator_errors_map_one_to_one;
#[cfg(test)]
mod allocator_set_fn;
#[cfg(test)]
mod allocator_types_are_send_sync;
#[cfg(test)]
mod allocators;
#[cfg(test)]
mod allow_flag;
#[cfg(test)]
mod alpha_is_clamped;
#[cfg(test)]
mod already_terminal_is_ready_immediately;
#[cfg(test)]
mod an_ack_that_is_behind_is_reported;
#[cfg(test)]
mod an_activation_failure_is_not_cached;
#[cfg(test)]
mod an_empty_selection_allocates_nothing;
#[cfg(test)]
mod an_exhausted_weights_arena_reports_out_of_memory_and_keeps_the_state;
#[cfg(test)]
mod an_explicit_device_that_fails_returns_the_error;
#[cfg(test)]
mod an_explicit_list_selects_and_deduplicates;
#[cfg(test)]
mod an_index_can_be_attached_only_once;
#[cfg(test)]
mod an_interrupted_warm_up_starts_over;
#[cfg(test)]
mod an_interruption_before_the_first_group_skips_the_flush;
#[cfg(test)]
mod an_invalid_spec_stores_nothing;
#[cfg(test)]
mod an_oversized_configuration_is_rejected_by_the_real_budget;
#[cfg(test)]
mod an_unreadable_file_is_an_error_and_leaves_the_slot_empty;
#[cfg(test)]
mod an_unretained_device_fails_every_write;
#[cfg(test)]
mod announce_only_records_deduplicated;
#[cfg(test)]
mod announces_everything_before_activating_each_engine_once;
#[cfg(test)]
mod anon_map;
mod any_ready;
mod append_f16_row;
#[cfg(test)]
mod apply_does_not_catch_panics;
#[cfg(test)]
mod apply_empty_text_passes_through;
#[cfg(test)]
mod apply_is_deterministic_and_keeps_input;
#[cfg(test)]
mod apply_never_performs_tokenizer_steps;
#[cfg(test)]
mod apply_profile_leaves_policy_on_missing_or_bad_value;
#[cfg(test)]
mod apply_profile_reads_permille;
#[cfg(test)]
mod apply_propagates_error_unchanged;
#[cfg(test)]
mod apply_publishes_copy_on_write;
#[cfg(test)]
mod apply_retries_stale_mapping_up_to_three_times;
#[cfg(test)]
mod apply_returns_external_result_exactly_once;
#[cfg(test)]
mod apply_validates_dimensions;
#[cfg(test)]
mod apply_with_identity_borrows_input;
#[cfg(test)]
mod apply_without_external_borrows_input;
#[cfg(test)]
mod applying_does_not_change_the_manifest_generation;
#[cfg(test)]
mod arbitrary_truncations_never_panic;
pub mod arch_level_for;
#[cfg(test)]
mod arch_mapping;
#[cfg(test)]
mod architectures_are_sorted_and_lookup_is_case_sensitive;
#[cfg(test)]
mod arena_cuda;
#[cfg(test)]
mod arena_embedding;
#[cfg(test)]
mod arena_index;
#[cfg(test)]
mod arena_region;
#[cfg(test)]
mod arena_segment;
#[cfg(test)]
mod arena_bytes_len;
#[cfg(test)]
mod arena_contains;
#[cfg(test)]
mod arena_failure_releases_earlier_segments;
#[cfg(test)]
mod arenas_are_released_with_the_manager;
#[cfg(test)]
mod arenas_are_reserved_once_each;
#[cfg(test)]
mod args_follow_publish_from_next_launch;
#[cfg(test)]
mod arity_mismatch_for_every_kernel;
#[cfg(test)]
mod as_dyn;
#[cfg(test)]
mod assemble;
#[cfg(test)]
mod assert_close_cpu;
#[cfg(test)]
mod assert_close_cpu_subengine;
#[cfg(test)]
mod assert_close_gpu;
#[cfg(test)]
mod assert_copy;
#[cfg(test)]
mod assert_data;
#[cfg(test)]
mod assert_ended;
#[cfg(test)]
mod assert_error;
#[cfg(test)]
mod assert_hits;
#[cfg(test)]
mod assert_mask;
#[cfg(test)]
mod assert_reads_back;
#[cfg(test)]
mod assert_rejected;
#[cfg(test)]
mod assert_send_addons;
#[cfg(test)]
mod assert_send_gpu;
#[cfg(test)]
mod assert_send_sync_change;
#[cfg(test)]
mod assert_send_sync_device;
#[cfg(test)]
mod assert_send_sync_notification;
#[cfg(test)]
mod assert_send_sync_query;
#[cfg(test)]
mod assert_send_sync_reconcile;
#[cfg(test)]
mod assert_send_sync_region;
#[cfg(test)]
mod assert_send_sync_subengine;
#[cfg(test)]
mod assert_send_sync_types;
#[cfg(test)]
mod assert_static_embedding;
#[cfg(test)]
mod assert_static_index;
#[cfg(test)]
mod assert_sync;
#[cfg(test)]
mod assert_thread_safe;
#[cfg(test)]
mod assert_untouched;
pub mod assess;
#[cfg(test)]
mod assess_verdicts;
#[cfg(test)]
mod assignment_bind_error_order;
#[cfg(test)]
mod assignment_concurrent_bind;
#[cfg(test)]
mod assignment_decides_the_entry;
#[cfg(test)]
mod assignment_fixed_bind_lookup_unbind;
#[cfg(test)]
mod assignment_fixed_overflow;
#[cfg(test)]
mod assignment_fixed_zero_slots;
#[cfg(test)]
mod assignment_of;
#[cfg(test)]
mod assignment_survives_poisoned_lock;
#[cfg(test)]
mod assignment_variable;
#[cfg(test)]
mod assignment_variable_errors;
#[cfg(test)]
mod async_variants_run_in_blocking_pool;
#[cfg(test)]
mod at;
#[cfg(test)]
mod attach_after_activation_is_rejected_and_keeps_index;
#[cfg(test)]
mod attach_is_lazy_and_opens_on_first_access;
#[cfg(test)]
mod attach_once;
#[cfg(test)]
mod attach_stores_the_memory_and_loads_nothing;
#[cfg(test)]
mod attached_cpu;
#[cfg(test)]
mod attached_index_fn;
#[cfg(test)]
mod attaching_needs_the_reserved_arenas;
#[cfg(test)]
mod auto_dense_range_hints_whole_span;
#[cfg(test)]
mod auto_maps_entries_to_byte_ranges;
#[cfg(test)]
mod auto_range_containment_is_exclusive_at_end;
#[cfg(test)]
mod auto_range_lookup_error_reads_without_hint;
#[cfg(test)]
mod auto_traits_change;
#[cfg(test)]
mod auto_traits_completion;
#[cfg(test)]
mod auto_without_range_method_reads_without_hint;
#[cfg(test)]
mod available_does_not_reap;
#[cfg(test)]
mod available_tracks_one_arena;
mod backend_batch;
#[cfg(test)]
mod backend_calibration;
#[cfg(test)]
mod backend_calibration_adapter;
#[cfg(test)]
mod backend_cpu;
#[cfg(test)]
mod backend_device;
#[cfg(test)]
mod backend_gpu;
#[cfg(test)]
mod backend_table;
#[cfg(test)]
mod backend_count_mismatch;
#[cfg(test)]
mod backend_ensure_errors_become_text;
#[cfg(test)]
mod backend_ensure_failure_maps_to_backend_error;
#[cfg(test)]
mod backend_ensure_reports_the_list_lengths;
#[cfg(test)]
mod backend_error_is_send_sync;
#[cfg(test)]
mod backend_error_skips_target;
#[cfg(test)]
mod backend_errors_pass_through_unchanged;
#[cfg(test)]
mod backend_reconcile_reports_a_summary;
#[cfg(test)]
mod backend_residency_follows_the_applied_bindings;
#[cfg(test)]
mod backend_run_gap_publishes_first;
#[cfg(test)]
mod backend_shutdown_releases_every_segment;
#[cfg(test)]
mod bad_vectors_fail_only_their_entry;
#[cfg(test)]
mod bare;
#[cfg(test)]
mod base_engine;
#[cfg(test)]
mod base_resource;
#[cfg(test)]
mod base_tokenizer;
#[cfg(test)]
mod batch_encoder;
#[cfg(test)]
mod batch_reference;
#[cfg(test)]
mod batch_work;
#[cfg(test)]
mod batch_accessors;
mod batch_error;
#[cfg(test)]
mod batch_from_queries;
#[cfg(test)]
mod batch_from_queries_stops_at_first_error;
#[cfg(test)]
mod batch_matches_single_and_preserves_order;
#[cfg(test)]
mod batch_new_is_empty;
#[cfg(test)]
mod batch_new_validates_length;
#[cfg(test)]
mod batch_out_of_range_is_none;
#[cfg(test)]
mod batch_push_keeps_order_and_indexes;
#[cfg(test)]
mod batch_push_rejects_dim_mismatch_and_stays_unchanged;
#[cfg(test)]
mod batch_size_batching;
pub mod batch_size_capability;
pub mod batch_size_for;
#[cfg(test)]
mod batches_cover_every_input_index_exactly_once;
#[cfg(test)]
mod batches_decode_once;
#[cfg(test)]
mod begin_errors_leave_nothing_allocated;
#[cfg(test)]
mod begin_ids_and_validation;
#[cfg(test)]
mod begin_replace_checks_swap_need;
#[cfg(test)]
mod begin_replace_of_unknown_is_stale;
#[cfg(test)]
mod begun;
#[cfg(test)]
mod bert_prefix_gives_same_result;
#[cfg(test)]
mod bf16_conversion;
#[cfg(test)]
mod bf16_is_never_chosen;
#[cfg(test)]
mod bf16_is_unsupported_and_nothing_is_fetched;
#[cfg(test)]
mod bf16_known_values;
#[cfg(test)]
mod bf16_matches_reference;
#[cfg(test)]
mod bf16_matches_reference_on_random_inputs;
#[cfg(test)]
mod bf16_rounding;
#[cfg(test)]
mod bf16_to_f32_embedding;
mod bf16_to_f32_projection;
#[cfg(test)]
mod bias_errors_name_the_bias_tensor;
#[cfg(test)]
mod bias_names;
pub mod bias_tensor_name;
#[cfg(test)]
mod bind;
#[cfg(test)]
mod bind_binds_and_records_stamp;
#[cfg(test)]
mod bind_does_not_change_valid_bits;
#[cfg(test)]
mod bind_moves_entry_across_segments;
#[cfg(test)]
mod bind_moves_entry_within_segment;
#[cfg(test)]
mod bind_occupied_is_rejected_and_old_binding_stays_released;
#[cfg(test)]
mod bind_out_of_range_is_rejected;
#[cfg(test)]
mod bind_same_slot_rebinds;
#[cfg(test)]
mod bind_unmapped_segment_changes_nothing;
#[cfg(test)]
mod binding_accepts_identical_and_ignores_stamp_and_compute;
#[cfg(test)]
mod binding_detects_single_deviation;
#[cfg(test)]
mod binding_reports_each_deviating_key_in_order;
#[cfg(test)]
mod binds_apply_in_ascending_entry_order;
#[cfg(test)]
mod bitmap_equals_ranges;
mod bitmap_runs;
#[cfg(test)]
mod bitmap_runs_cross_boundaries;
mod bitmap_worthwhile;
#[cfg(test)]
mod block_on;
#[cfg(test)]
mod blocked_fixture;
#[cfg(test)]
mod both_registers_are_providers;
#[cfg(test)]
mod br;
#[cfg(test)]
mod bt;
#[cfg(test)]
mod budget_arenas;
#[cfg(test)]
mod budget_eviction;
#[cfg(test)]
mod budget_fixture;
#[cfg(test)]
mod budget_and_stats_follow_bookkeeping;
#[cfg(test)]
mod budget_exhaustion_keeps_order;
#[cfg(test)]
mod budget_for_vram_uses_index_arena_and_generation_reserve;
#[cfg(test)]
mod budget_from_query;
#[cfg(test)]
mod budget_tracks_allocations;
#[cfg(test)]
mod budget_usable;
#[cfg(test)]
mod budget_usable_saturates;
#[cfg(test)]
mod budget_utilization;
#[cfg(test)]
mod buffers_are_aligned_and_zeroed;
#[cfg(test)]
mod build_device;
#[cfg(test)]
pub mod build_fixture;
#[cfg(test)]
mod build_lane;
mod build_projection;
#[cfg(test)]
mod build_subengine;
mod build_batch;
pub mod build_batches;
mod build_bert_encoder;
mod build_bitmap;
#[cfg(test)]
mod build_does_not_modify_the_descriptor;
pub mod build_encoder;
mod build_front;
#[cfg(test)]
mod build_gpu_run;
#[cfg(test)]
mod build_is_deterministic_and_normalized;
mod build_node;
#[cfg(test)]
mod build_rejects_invalid_and_non_unique;
pub mod build_report;
#[cfg(test)]
mod build_ring;
mod build_segment;
mod build_source;
#[cfg(test)]
mod build_starts_nothing_and_start_follows_configuration_order;
#[cfg(test)]
mod build_table;
#[cfg(test)]
mod build_with;
mod build_worker_loop;
#[cfg(test)]
mod builder;
#[cfg(test)]
mod builder_creates_nothing_before_start;
#[cfg(test)]
mod builder_order_and_merge;
#[cfg(test)]
mod builds_are_disjoint_and_error_displays;
#[cfg(test)]
mod built_encoder_shares_model_and_projection_with_encoder;
#[cfg(test)]
mod builtin_bert_loads_on_cpu;
#[cfg(test)]
mod builtin_bert_rejects_cls_pooling;
#[cfg(test)]
mod builtin_bert_reports_missing_weights;
pub mod builtin_catalog;
#[cfg(test)]
mod builtin_catalog_contents;
#[cfg(test)]
mod builtin_kernels_match_the_reference_for_many_dimensions;
#[cfg(test)]
mod bump_segment_claims;
#[cfg(test)]
mod busy_key_is_skipped_in_shared_queue_but_others_continue;
#[cfg(test)]
mod busy_lane_makes_execute_wait;
#[cfg(test)]
mod busy_when_payload_locked;
#[cfg(test)]
mod bytes_fn;
#[cfg(test)]
mod bytes_f32;
#[cfg(test)]
mod bytes_of;
pub mod bytes_to_elems;
pub mod calibrate_record;
#[cfg(test)]
mod calibrate_record_maps_errors;
#[cfg(test)]
mod calibrate_record_runs_calibration;
#[cfg(test)]
mod calibration_errors_and_panics_reach_the_future;
#[cfg(test)]
mod calibration_runs_on_the_low_priority_pool_and_does_not_block;
#[cfg(test)]
mod callback_and_poll_race_hands_over_exactly_once;
#[cfg(test)]
mod callback_hands_over_lane;
#[cfg(test)]
mod cancel_after_claim_fails;
#[cfg(test)]
mod cancel_flow;
#[cfg(test)]
mod cancelled_never_completes;
#[cfg(test)]
mod cancelled_task_is_not_expanded;
#[cfg(test)]
mod cand_backpressure;
#[cfg(test)]
mod cand_similarity;
#[cfg(test)]
mod candidate_offset_absent_in_reference;
mod candidate_queues;
#[cfg(test)]
mod capabilities_are_the_detected_ones_without_bf16;
#[cfg(test)]
mod capabilities_are_unions_per_queue_and_overall;
#[cfg(test)]
mod capabilities_exact;
#[cfg(test)]
mod capabilities_list_own_and_shared;
#[cfg(test)]
mod capability_conversion;
#[cfg(test)]
mod capability_matches_the_device;
#[cfg(test)]
mod capability_only_on_gpu_device;
#[cfg(test)]
mod capability_types_are_thread_safe;
#[cfg(test)]
mod capacity_is_replaced_and_untouched_by_record;
#[cfg(test)]
mod caps_arenas;
#[cfg(test)]
mod caps_calibration;
#[cfg(test)]
mod caps_calibration_store;
#[cfg(test)]
mod caps_cpu;
#[cfg(test)]
mod caps_gpu;
#[cfg(test)]
mod caps_policy;
#[cfg(test)]
mod capture_installed;
mod capture_stamps;
#[cfg(test)]
mod captured;
#[cfg(test)]
mod captured_source;
pub mod cascade;
#[cfg(test)]
mod cascade_iterates_until_next_returns_none;
#[cfg(test)]
mod cascade_stops_immediately_and_reports_enqueue_errors;
#[cfg(test)]
mod centroid_check_order;
#[cfg(test)]
mod centroid_dedups_in_order_and_truncates_to_count;
#[cfg(test)]
mod centroid_missing_cell_fails_without_partial_result;
#[cfg(test)]
mod centroid_passes_absent_radius_unchanged;
#[cfg(test)]
mod centroid_selector_error_is_wrapped;
#[cfg(test)]
mod centroid_truncation_does_not_touch_surplus_cells;
#[cfg(test)]
mod centroid_unions_cells_of_selector;
#[cfg(test)]
mod centroid_zero_count_skips_selector;
#[cfg(test)]
mod cfg_batching;
#[cfg(test)]
mod cfg_calibration;
#[cfg(test)]
mod cfg_worker;
#[cfg(test)]
mod chain_communication;
#[cfg(test)]
mod chain_hit;
#[cfg(test)]
mod chain_step;
#[cfg(test)]
mod chain_metas;
#[cfg(test)]
mod chain_middle_with_empty_handler_result_leaves_task_untouched;
#[cfg(test)]
mod chain_middle_with_follow_up_nodes_returns_them_without_completing;
#[cfg(test)]
mod chain_middle_without_handler_leaves_task_untouched;
#[cfg(test)]
mod chain_types_are_thread_safe;
mod change_events;
#[cfg(test)]
mod changed_entries_move_to_a_new_slot;
pub mod channel_fn;
pub mod check;
pub mod check_column_schema;
#[cfg(test)]
mod check_column_schema_accepts_expected;
#[cfg(test)]
mod check_column_schema_detects_deviations;
#[cfg(test)]
mod check_column_schema_detects_order_and_count;
#[cfg(test)]
mod check_column_schema_ignores_metadata_and_child_name;
mod check_config;
#[cfg(test)]
mod check_contents;
#[cfg(test)]
mod check_current_stale_gone;
#[cfg(test)]
mod check_does_not_modify_index;
mod check_entry;
pub mod check_file;
mod check_fit;
#[cfg(test)]
mod check_in_order;
mod check_len;
mod check_lengths;
pub mod check_many;
#[cfg(test)]
mod check_many_order_duplicates_and_empty;
pub mod check_name;
mod check_operands;
#[cfg(test)]
mod check_order_kind_then_model_then_top_k_then_scorer;
mod check_pair;
mod check_prefix;
pub mod check_range_page;
#[cfg(test)]
mod check_range_parquet;
#[cfg(test)]
mod check_range_cases;
mod check_same_shape;
pub mod check_slot_range;
#[cfg(test)]
mod check_slot_range_accepts_valid_ranges;
#[cfg(test)]
mod check_slot_range_rejects_invalid_ranges;
#[cfg(test)]
mod check_slot_range_unknown_segment_only_empty_zero;
mod check_supported;
mod check_tensor;
mod checked_add;
mod checked_elem_count;
#[cfg(test)]
mod checksum_error_text_is_formatted;
#[cfg(test)]
mod checksum_failure_changes_nothing;
#[cfg(test)]
mod checksum_of;
pub mod choose_layout;
#[cfg(test)]
mod choose_rules;
#[cfg(test)]
mod chunk;
#[cfg(test)]
mod chunk_error_is_immediate_and_not_observed;
mod chunk_ranges;
#[cfg(test)]
mod claim_complete_flow;
#[cfg(test)]
mod claim_filling_capacity_exactly_succeeds;
#[cfg(test)]
mod claim_moves_data_once;
#[cfg(test)]
mod claimed_and_cancelled_tasks_are_rejected;
#[cfg(test)]
mod claimed_includes_calls_without_progress_and_with_progress;
#[cfg(test)]
mod claimed_task_chain;
#[cfg(test)]
mod claimed_task_operation;
#[cfg(test)]
mod claimed_task_resource;
#[cfg(test)]
mod clamp_behaviour;
pub mod clamp_wish;
#[cfg(test)]
mod class_constants_and_custom;
#[cfg(test)]
mod clear_drops_entries_and_recompiles;
#[cfg(test)]
mod clone_shares_values_independent_maps;
#[cfg(test)]
mod clones_of_single_flight_share_state;
#[cfg(test)]
mod clones_share_normalizer_and_work_concurrently;
#[cfg(test)]
mod clones_share_the_same_slot;
#[cfg(test)]
mod close_batch;
#[cfg(test)]
mod close_similarity;
#[cfg(test)]
mod close_cancels_pending_and_rejects_submit;
#[cfg(test)]
mod close_then_new_poll;
#[cfg(test)]
mod closure_factory_receives_descriptor_and_class;
#[cfg(test)]
mod cls_pooling_is_incompatible;
mod coalesce;
#[cfg(test)]
mod coalesced_gap;
#[cfg(test)]
mod coefficient_of_variation_value;
#[cfg(test)]
mod collect_panic_abandons_claims_and_frees_lane;
#[cfg(test)]
mod collect_takes_the_result_once;
mod collect_top_k;
#[cfg(test)]
mod collector_concurrent_pushes_are_neither_lost_nor_duplicated;
#[cfg(test)]
mod collector_counts_and_drains_in_order;
#[cfg(test)]
mod collector_default_is_empty;
mod column;
#[cfg(test)]
mod column_chunks_outside_the_file_are_rejected;
pub mod column_schema;
#[cfg(test)]
mod column_schema_layout;
#[cfg(test)]
mod column_schema_rejects_invalid_dimension;
#[cfg(test)]
mod columns;
#[cfg(test)]
mod comb;
#[cfg(test)]
mod combo_calibration;
#[cfg(test)]
mod combo_cpu;
#[cfg(test)]
mod combo_gpu;
#[cfg(test)]
mod commit_makes_slot_visible_with_metadata;
#[cfg(test)]
mod commit_not_ready_and_event_error_keep_reservation;
#[cfg(test)]
mod compaction_plan_packs_valid_slots;
pub mod compare_content;
#[cfg(test)]
mod compare_content_results;
pub mod compare_hits;
pub mod compare_scorers;
#[cfg(test)]
mod compatibility_form_uses_nfkd_for_accent_stripping;
#[cfg(test)]
mod compile_cache_and_identity;
#[cfg(test)]
mod compile_failure_carries_log_without_fallback;
#[cfg(test)]
mod compiler;
#[cfg(test)]
mod compiler_unavailable_uses_precompiled;
#[cfg(test)]
mod complete_repeats_under_structure_lock;
#[cfg(test)]
mod complete_without_claim_fails;
#[cfg(test)]
mod completed_marker_is_not_stored;
#[cfg(test)]
mod completes_without_stop;
#[cfg(test)]
mod completion;
#[cfg(test)]
mod compressed_files_are_accepted;
pub mod compute_checksum;
pub mod compute_checksum_parts;
#[cfg(test)]
mod compute_dtype_follows_descriptor;
#[cfg(test)]
mod compute_dtype_is_fp16_when_available_and_never_bf16;
#[cfg(test)]
mod compute_dtypes_are_independent;
pub mod compute_metrics;
#[cfg(test)]
mod compute_types_are_send_sync;
#[cfg(test)]
mod concurrent_acquirers_get_distinct_slots;
#[cfg(test)]
mod concurrent_activations_are_serialized;
#[cfg(test)]
mod concurrent_apply;
#[cfg(test)]
mod concurrent_attach_single_winner;
#[cfg(test)]
mod concurrent_callers_produce_exactly_one_starter;
#[cfg(test)]
mod concurrent_calls_agree_expander;
#[cfg(test)]
mod concurrent_calls_agree_max;
#[cfg(test)]
mod concurrent_calls_are_independent;
#[cfg(test)]
mod concurrent_calls_get_distinct_batch_numbers;
#[cfg(test)]
mod concurrent_calls_place_an_entry_once;
#[cfg(test)]
mod concurrent_calls_reserve_every_arena_exactly_once;
#[cfg(test)]
mod concurrent_calls_see_a_failure_and_a_later_retry_succeeds;
#[cfg(test)]
mod concurrent_calls_share_encoder_and_lane;
#[cfg(test)]
mod concurrent_claim_and_cancel_are_exclusive;
#[cfg(test)]
mod concurrent_claims_have_one_winner;
#[cfg(test)]
mod concurrent_collect_has_exactly_one_winner;
#[cfg(test)]
mod concurrent_completion_single_winner;
#[cfg(test)]
mod concurrent_deferred_free_of_same_region_succeeds_once;
#[cfg(test)]
mod concurrent_disjoint_writes_do_not_interfere;
#[cfg(test)]
mod concurrent_empty_selects_all_fail_and_latch;
#[cfg(test)]
mod concurrent_ensure_creates_once;
#[cfg(test)]
mod concurrent_ensure_creates_one_backend;
#[cfg(test)]
mod concurrent_execution_completes_each_entry_once;
#[cfg(test)]
mod concurrent_expansions_share_one_planner;
#[cfg(test)]
mod concurrent_fail_single_winner;
#[cfg(test)]
mod concurrent_failure_shared;
#[cfg(test)]
mod concurrent_first_access_decodes_once;
#[cfg(test)]
mod concurrent_first_access_loads_once;
#[cfg(test)]
mod concurrent_first_access_shares_one_index_instance;
#[cfg(test)]
mod concurrent_first_callers_share_one_instance;
#[cfg(test)]
mod concurrent_first_launches_have_exactly_one_non_productive;
#[cfg(test)]
mod concurrent_loading_creates_no_double_state;
#[cfg(test)]
mod concurrent_loads_are_not_serialized_or_shared;
#[cfg(test)]
mod concurrent_loads_get_distinct_slots;
#[cfg(test)]
mod concurrent_loads_publish_every_segment_once;
#[cfg(test)]
mod concurrent_next_is_unique_and_gapless;
#[cfg(test)]
mod concurrent_no_duplicates_no_loss;
#[cfg(test)]
mod concurrent_no_overlap_and_single_free;
#[cfg(test)]
mod concurrent_notifications_are_not_lost;
#[cfg(test)]
mod concurrent_pins_do_not_lose_updates;
#[cfg(test)]
mod concurrent_publish_same_generation_one_wins;
#[cfg(test)]
mod concurrent_push_and_apply_apply_each_update_once;
#[cfg(test)]
mod concurrent_readers_see_complete_manifests;
#[cfg(test)]
mod concurrent_reads_are_supported;
#[cfg(test)]
mod concurrent_reap_frees_each_region_once;
#[cfg(test)]
mod concurrent_reclaim_delivers_each_region_once;
#[cfg(test)]
mod concurrent_records_all_count;
#[cfg(test)]
mod concurrent_requests_single_flight;
#[cfg(test)]
mod concurrent_requests_yield_exactly_one_started;
#[cfg(test)]
mod concurrent_reservations_get_distinct_slots;
#[cfg(test)]
mod concurrent_run_is_busy;
#[cfg(test)]
mod concurrent_runs_are_independent;
#[cfg(test)]
mod concurrent_runs_on_one_instance;
#[cfg(test)]
mod concurrent_saves_are_serialized;
#[cfg(test)]
mod concurrent_saves_never_corrupt;
#[cfg(test)]
mod concurrent_set_output_has_single_winner;
#[cfg(test)]
mod concurrent_sets_get_disjoint_extents;
#[cfg(test)]
mod concurrent_shutdowns_all_succeed;
#[cfg(test)]
mod concurrent_stop;
#[cfg(test)]
mod concurrent_swaps_each_get_replaced_value;
#[cfg(test)]
mod concurrent_transfers_are_covered_by_their_events;
#[cfg(test)]
mod concurrent_use_from_many_threads;
#[cfg(test)]
mod concurrent_use_keeps_state_consistent;
#[cfg(test)]
mod concurrent_use_keeps_table_map_and_tracking_consistent;
#[cfg(test)]
mod concurrent_workers_claim_each_entry_exactly_once;
#[cfg(test)]
mod concurrent_wrapping;
#[cfg(test)]
mod concurrent_writers_end_in_consistent_state;
#[cfg(test)]
mod concurrent_writers_get_unique_stamps;
#[cfg(test)]
mod concurrent_writes_get_unique_stamps;
#[cfg(test)]
mod config;
#[cfg(test)]
mod config_calibration;
#[cfg(test)]
mod config_cpu;
#[cfg(test)]
mod config_driver;
#[cfg(test)]
pub mod config_fixture;
#[cfg(test)]
pub mod config_fixture_test;
#[cfg(test)]
mod config_resource;
#[cfg(test)]
mod config_subengine;
#[cfg(test)]
mod config_text;
#[cfg(test)]
mod config_defaults;
#[cfg(test)]
mod config_err;
#[cfg(test)]
mod config_error_fn;
#[cfg(test)]
mod config_json_encoder;
#[cfg(test)]
mod config_json_model;
#[cfg(test)]
mod config_json_transformer;
#[cfg(test)]
mod config_rejects_duplicates_and_invalid_models;
#[cfg(test)]
mod config_requires_vram_ttl_longer_than_ram_ttl;
#[cfg(test)]
mod config_validation_device;
#[cfg(test)]
mod config_validation_segment;
#[cfg(test)]
mod config_with;
#[cfg(test)]
mod consistency_types_are_send_sync;
#[cfg(test)]
mod constant_memory_for_ranges;
#[cfg(test)]
mod constants;
#[cfg(test)]
mod constants_match_contract;
#[cfg(test)]
mod construction_and_len;
#[cfg(test)]
mod construction_checks_lane_dimension_and_config;
#[cfg(test)]
mod construction_checks_the_configuration;
#[cfg(test)]
mod construction_is_validated;
#[cfg(test)]
mod construction_loads_nothing_and_reserves_no_memory;
#[cfg(test)]
mod construction_neither_loads_nor_allocates;
#[cfg(test)]
mod construction_rules;
#[cfg(test)]
mod constructors_do_no_work;
pub mod content_hash;
#[cfg(test)]
mod content_hash_known_vectors;
pub mod content_hash_reader;
#[cfg(test)]
mod content_is_written_before_root_is_stored;
#[cfg(test)]
mod context_fn;
#[cfg(test)]
mod context_stays_usable_after_a_launch;
mod contiguous_strides;
#[cfg(test)]
mod contiguous_strides_examples;
#[cfg(test)]
mod copied_ranges_reject_ranges_beyond_the_source;
#[cfg(test)]
mod copied_ranges_serve_only_copied_bytes;
#[cfg(test)]
mod copy_aligned_and_verbatim;
#[cfg(test)]
mod copy_between_arenas;
#[cfg(test)]
mod copy_errors_and_empty_selection;
#[cfg(test)]
mod copy_has_its_own_memory;
mod copy_into;
#[cfg(test)]
mod copy_lane;
#[cfg(test)]
mod copy_on_write_isolation;
#[cfg(test)]
mod copy_rejects_sub_regions_and_uses_memmove_semantics;
#[cfg(test)]
mod copy_to_same_region_is_noop;
#[cfg(test)]
mod copy_with_smaller_destination_is_rejected;
#[cfg(test)]
mod copy_with_stale_region_is_rejected;
#[cfg(test)]
mod copy_within_arena_and_leaves_tail;
#[cfg(test)]
mod core_axes_multiply_groups;
#[cfg(test)]
mod core_types_are_send_sync;
#[cfg(test)]
mod corrupt_chunk;
pub mod cosine_deviation;
#[cfg(test)]
mod count_fn;
#[cfg(test)]
mod count_mismatch;
#[cfg(test)]
mod count_mismatch_comes_last;
#[cfg(test)]
mod counter_fn;
#[cfg(test)]
mod counter_resumes_above_stored_max;
#[cfg(test)]
mod counter_resumes_from_stored_max;
#[cfg(test)]
mod counters_wrap;
#[cfg(test)]
mod counting_completion;
#[cfg(test)]
mod counting_model;
#[cfg(test)]
mod counts;
#[cfg(test)]
mod cow_extra_is_added;
#[cfg(test)]
mod cpu_add_and_mul;
#[cfg(test)]
mod cpu_backend_is_send_sync;
pub mod cpu_capabilities;
#[cfg(test)]
mod cpu_default_features_has_fp32_only;
#[cfg(test)]
mod cpu_detection_is_deterministic_and_valid;
#[cfg(test)]
mod cpu_device_is_unavailable;
#[cfg(test)]
mod cpu_event_signal;
#[cfg(test)]
mod cpu_event_signal_and_wait;
#[cfg(test)]
mod cpu_f32;
#[cfg(test)]
mod cpu_feature_dependent_values;
mod cpu_features_text;
#[cfg(test)]
mod cpu_features_text_uses_fixed_order;
#[cfg(test)]
mod cpu_feed_stage_uses_cpu_feeds_in_order;
#[cfg(test)]
mod cpu_full_features_within_reference_ignoring_threads;
#[cfg(test)]
mod cpu_fx;
#[cfg(test)]
mod cpu_idle;
#[cfg(test)]
mod cpu_kernel_register_is_send_sync;
#[cfg(test)]
mod cpu_lane_cpu;
#[cfg(test)]
mod cpu_lane_lane;
mod cpu_matmul;
#[cfg(test)]
mod cpu_matmul_rectangular;
#[cfg(test)]
mod cpu_matmul_result_shape;
mod cpu_precision;
pub mod cpu_reference;
#[cfg(test)]
mod cpu_register;
#[cfg(test)]
mod cpu_rig;
pub mod cpu_runner_fn;
mod cpu_softmax;
#[cfg(test)]
mod cpu_softmax_matches_formula;
#[cfg(test)]
mod cpu_softmax_rows_sum_to_one;
#[cfg(test)]
mod cpu_types_are_send_sync;
#[cfg(test)]
mod cpu_u32;
pub mod create_default;
#[cfg(test)]
mod creates_requested_handles;
#[cfg(test)]
mod creation_reports_layout_and_zeroed_state;
#[cfg(test)]
mod cross_encoder_caps;
#[cfg(test)]
mod cross_encoder_chain;
#[cfg(test)]
mod cross_encoder_chain_is_planned_when_capable;
#[cfg(test)]
mod cross_encoder_requires_the_dedicated_axis;
#[cfg(test)]
mod cross_encoder_unavailable;
#[cfg(test)]
mod cross_thread_wait;
#[cfg(test)]
mod ctime_option_comparison;
#[cfg(test)]
mod ctx;
#[cfg(test)]
mod cubin_fallback_failure_is_load_error_and_not_cached;
#[cfg(test)]
mod cubin_image_is_an_elf_file;
#[cfg(test)]
mod cubin_loads_and_resolves_the_entry;
#[cfg(test)]
mod cuda_backend_is_send_sync;
#[cfg(test)]
mod current_batch_is_not_stale_and_does_not_reclaim;
#[cfg(test)]
mod current_location_prefers_newest_valid;
#[cfg(test)]
mod current_location_ties_and_missing_bindings;
#[cfg(test)]
mod cursor_advance;
#[cfg(test)]
mod custom_descriptor;
#[cfg(test)]
mod custom_resolver_is_dispatched_after_registration;
mod cut;
#[cfg(test)]
mod cut_without_special_last_token_keeps_first_tokens;
#[cfg(test)]
mod cycle_body_runs_between_observer_enter_and_exit;
#[cfg(test)]
mod cycle_span_closes_when_closure_panics;
#[cfg(test)]
mod d2d_copies_and_zero_length_returns_event;
#[cfg(test)]
mod data_of;
mod data_type_text;
mod data_types_match;
mod deadline;
#[cfg(test)]
mod debug_shows_target_presence_only;
#[cfg(test)]
mod decision_reports_size_floor_of_one_and_tracked_bytes;
mod decode;
mod decode_annotated;
#[cfg(test)]
mod decode_is_lenient;
pub mod decode_meta;
mod decode_pairs;
mod decode_profile;
pub mod decode_record;
#[cfg(test)]
mod decode_rejects_malformed_input;
mod decode_rows;
#[cfg(test)]
mod decode_rows_copies_only_overlapping_row_groups;
#[cfg(test)]
mod decode_rows_empty_and_invalid_ranges;
#[cfg(test)]
mod decode_rows_is_bit_exact;
#[cfg(test)]
mod decode_rows_metas_cover_default_and_unicode_sources;
#[cfg(test)]
mod decode_rows_never_reads_other_chunks;
#[cfg(test)]
mod decode_rows_ranges;
#[cfg(test)]
mod decode_rows_rejects_other_dimension;
#[cfg(test)]
mod decode_rows_spans_many_batches;
#[cfg(test)]
mod decode_without_known_keys_is_none;
#[cfg(test)]
mod decoder;
#[cfg(test)]
mod decoder_is_deterministic_and_parallel;
#[cfg(test)]
mod default_capacities_zero;
#[cfg(test)]
mod default_checksum_is_fnv_over_32_zero_bytes;
#[cfg(test)]
mod default_config_is_valid;
#[cfg(test)]
mod default_encodes_to_empty;
#[cfg(test)]
mod default_headroom_value;
#[cfg(test)]
mod default_hooks_never_interrupt;
mod default_kernel_names;
#[cfg(test)]
mod default_kernel_names_map_the_scorer_only;
#[cfg(test)]
mod default_matches_gpu_availability;
pub mod default_max_workers;
#[cfg(test)]
mod default_normalization_leaves_tokenizer_untouched;
#[cfg(test)]
mod default_registry_has_standard_resolvers;
#[cfg(test)]
mod default_source_is_empty;
#[cfg(test)]
mod default_values;
#[cfg(test)]
mod defaulted_fingerprint_fields_count_as_stale;
#[cfg(test)]
mod defaults;
#[cfg(test)]
mod defaults_are_unsupported;
#[cfg(test)]
mod defaults_are_valid_and_fp16_first;
#[cfg(test)]
mod defaults_follow_the_constants;
#[cfg(test)]
mod deferred_commit_needs_drain_and_completed_event;
#[cfg(test)]
mod deferred_free_keeps_region_live_until_event_completes;
#[cfg(test)]
mod deferred_free_of_dead_region_is_stale;
#[cfg(test)]
mod deferred_free_waits_for_event_allocator;
#[cfg(test)]
mod deferred_free_waits_for_event_cpu;
#[cfg(test)]
mod deferred_free_with_completed_event_frees_immediately;
#[cfg(test)]
mod deferred_regions_are_reclaimed_without_the_structure_lock;
#[cfg(test)]
mod deferred_subengine_forwards_after_binding_only;
mod degenerate;
#[cfg(test)]
mod delete_present_and_absent;
#[cfg(test)]
mod deleted_and_recreated_is_stale;
#[cfg(test)]
mod deleted_entries_are_unbound_and_hidden_in_the_gap;
#[cfg(test)]
mod deleting_a_changed_entry_replaces_its_pending_bind;
mod demands_fp32_only;
#[cfg(test)]
mod dense_segment_loads_whole_and_sparse_gathers;
pub mod density;
#[cfg(test)]
mod density_boundary_is_inclusive;
#[cfg(test)]
mod deps;
#[cfg(test)]
mod depth_tracking;
pub mod derive_extensions;
#[cfg(test)]
mod derive_extensions_shares_values_and_isolates_changes;
pub mod derive_params;
#[cfg(test)]
mod derive_params_leaves_base_unchanged;
pub mod derive_profiles;
#[cfg(test)]
mod derived_values;
mod describe;
#[cfg(test)]
mod descriptor_engine;
#[cfg(test)]
mod descriptor_expander;
#[cfg(test)]
mod descriptor_index;
#[cfg(test)]
mod descriptor_planner;
#[cfg(test)]
mod descriptor_subengine;
#[cfg(test)]
mod descriptor_and_fixed_layout;
#[cfg(test)]
mod descriptor_is_key;
mod descriptor_tokenizer_path;
#[cfg(test)]
mod descriptor_values_reach_operation_configs;
#[cfg(test)]
mod descriptor_zero_seq_len_is_invalid;
#[cfg(test)]
mod descriptors_are_usable_as_keys;
pub mod detect_capabilities;
#[cfg(any (target_arch = "x86" , target_arch = "x86_64"))]
pub mod detect_cpu_features_capability;
#[cfg(not (any (target_arch = "x86" , target_arch = "x86_64")))]
pub mod detect_cpu_features_capability_detection;
#[cfg(test)]
mod detect_error_display;
#[cfg(test)]
mod detect_fingerprint_cpu_ignores_driver;
#[cfg(test)]
mod detect_fingerprint_gpu_uses_driver_and_unknown;
mod detect_gpu;
#[cfg(test)]
mod detected_isa_matches_the_naive_sums;
#[cfg(test)]
mod deviating_columns_fail;
#[cfg(test)]
mod deviating_dimension_yields_exactly_its_mismatch;
#[cfg(test)]
mod deviation_above_max_is_discarded;
#[cfg(test)]
mod deviation_error;
#[cfg(test)]
mod deviation_is_never_interrupted;
#[cfg(test)]
mod deviation_judges_the_read_back_scores;
#[cfg(test)]
mod deviation_of_fp32_is_measured_and_zero;
#[cfg(test)]
mod deviation_of_matching_scores_is_measured;
#[cfg(test)]
pub mod device_fixture;
#[cfg(test)]
mod device_materialization;
#[cfg(test)]
mod device_addresses_follow_the_region_offsets;
#[cfg(test)]
mod device_arenas_are_real_zeroed_vram;
#[cfg(test)]
mod device_budget_check_and_retry;
#[cfg(test)]
mod device_bytes;
#[cfg(test)]
mod device_classification;
#[cfg(test)]
mod device_handle_basics;
#[cfg(test)]
mod device_manager_config_defaults_to_all_devices;
#[cfg(test)]
mod device_manager_is_send_sync;
#[cfg(test)]
mod device_need_ignores_host_and_saturates;
#[cfg(test)]
mod device_output;
#[cfg(test)]
mod device_output_is_handed_over_unchanged;
mod device_rank;
mod device_region_fn;
#[cfg(test)]
mod device_result_is_not_materialized;
#[cfg(test)]
mod device_source_compiles_and_claims_correctly_on_gpu;
#[cfg(test)]
mod device_source_has_no_shared_memory_and_one_pointer_atomic_per_warp;
#[cfg(test)]
mod device_transfer_is_send_sync;
#[cfg(test)]
mod different_generation_gives_different_key;
#[cfg(test)]
mod different_ids_run_in_parallel_threads;
#[cfg(test)]
mod different_indexes_run_in_parallel;
#[cfg(test)]
mod different_keys_are_independent;
#[cfg(test)]
mod differing_scorers_report_but_succeed;
mod dimension_error;
#[cfg(test)]
mod dimension_overflow_is_reported;
#[cfg(test)]
mod direct_copy_of_dense_range;
#[cfg(test)]
mod direct_plan_accepts_dense_aligned_range;
#[cfg(test)]
mod direct_plan_rejections;
#[cfg(test)]
mod directory_accepts_slot_refs;
#[cfg(test)]
mod directory_insert_replace_remove;
#[cfg(test)]
mod directory_iter_is_sorted_snapshot;
#[cfg(test)]
mod directory_set_known_stamp_keeps_slot;
#[cfg(test)]
mod directory_survives_poisoned_lock;
#[cfg(test)]
mod directory_sync_failure_keeps_new_file_but_reports_error;
#[cfg(test)]
mod disabled_resource_is_unavailable_and_keeps_state;
#[cfg(test)]
mod disabled_uninitialized_does_not_change_state;
#[cfg(test)]
mod discard_replacement_frees_copy;
mod discard_text;
#[cfg(test)]
mod discarded_unpublished_manifest_returns_new_regions;
pub mod dispersion_fn;
#[cfg(test)]
mod dispersion_too_few_or_nonpositive;
#[cfg(test)]
mod display_contents;
#[cfg(test)]
mod display_format;
#[cfg(test)]
mod display_mentions_path_and_name;
#[cfg(test)]
mod display_names_all_details;
#[cfg(test)]
mod display_of_load_error_without_path;
#[cfg(test)]
mod display_texts_allocator;
#[cfg(test)]
mod display_texts_error;
#[cfg(test)]
mod display_texts_manifest;
#[cfg(test)]
mod display_texts_memory;
#[cfg(test)]
mod document_is_cut_but_not_padded;
#[cfg(test)]
mod document_removes_pad_tokens_before_cutting;
#[cfg(test)]
mod done_fn;
#[cfg(test)]
mod done_event;
#[cfg(test)]
mod done_slot_makes_no_event_query;
#[cfg(test)]
mod doorbell_stress_f16;
#[cfg(test)]
mod doorbell_stress_f32;
#[cfg(test)]
mod doorbell_with_gap;
pub mod dot_cpu;
#[cfg(target_arch = "x86_64")]
mod dot_cpu_compute;
#[cfg(target_arch = "aarch64")]
mod dot_cpu_compute_a;
#[cfg(test)]
mod dot_basic_and_empty;
#[cfg(test)]
mod dot_len_mismatch_panics;
#[cfg(test)]
mod dot_ref_cpu;
#[cfg(test)]
mod dot_ref_cpu_subengine;
pub mod dot_with;
#[cfg(test)]
mod dot_with_len_mismatch_panics;
#[cfg(test)]
mod drain_discards_failed_events_and_continues;
#[cfg(test)]
mod drain_empty_is_default;
#[cfg(test)]
mod drain_stops_at_incomplete_head;
mod draw_unique_set;
#[cfg(test)]
mod drop_cancels_pending_tasks;
#[cfg(test)]
mod drop_deregisters;
#[cfg(test)]
mod drop_runs_dropped_future_jobs;
#[cfg(test)]
mod dropped_callback_does_nothing;
#[cfg(test)]
mod dropped_claim_is_abandoned;
#[cfg(test)]
mod dropped_count_saturates;
#[cfg(test)]
mod dropped_receiver_is_ignored;
#[cfg(test)]
mod dropped_segment_without_markers_is_reclaimed;
#[cfg(test)]
mod dropped_subscriber_is_removed_silently;
#[cfg(test)]
mod dropped_ticket_returns_resource_to_uninitialized;
#[cfg(test)]
mod dropped_ticket_returns_to_uninitialized;
#[cfg(test)]
mod dropped_with_last_holder;
#[cfg(test)]
mod dropping_a_parked_completer_cancels_joiners;
#[cfg(test)]
mod dropping_a_wait_future_does_not_affect_the_flight;
#[cfg(test)]
mod dropping_one_waiter_does_not_affect_others;
#[cfg(test)]
mod dropping_open_gap_panics;
#[cfg(test)]
mod dropping_tensor_keeps_block_intact;
#[cfg(test)]
mod dropping_the_completer_cancels_and_removes_the_entry;
#[cfg(test)]
mod dropping_the_last_arc_frees_the_extent_for_reuse;
#[cfg(test)]
mod dtype_checks_precede_compilation;
pub mod dtype_for;
mod dtype_from_text;
mod dtype_name;
mod dtype_of;
#[cfg(test)]
mod dtype_round_trip_for_all_variants;
#[cfg(test)]
mod dtype_tables;
pub mod dtype_value;
#[cfg(test)]
mod dtype_values;
#[cfg(test)]
mod duplicate_ids_rejected_and_remembered;
#[cfg(test)]
mod duplicate_index_ids_fail_before_anything_is_created;
#[cfg(test)]
mod duplicate_keys_in_one_outcome_collapse;
#[cfg(test)]
mod duplicate_source_rejected;
#[cfg(test)]
mod duplicates_are_kept;
#[cfg(test)]
mod duplicates_may_repeat_below_k;
#[cfg(test)]
mod e5_dir;
#[cfg(test)]
mod each_bound_key_yields_exactly_its_mismatch;
#[cfg(test)]
mod each_event_wakes_once;
#[cfg(test)]
mod each_eviction_publishes_its_own_epoch;
#[cfg(test)]
mod eid_kernel;
#[cfg(test)]
mod eid_similarity;
#[cfg(test)]
mod elem;
pub mod elems_to_bytes;
#[cfg(test)]
mod embed;
#[cfg(test)]
mod embedding;
#[cfg(test)]
mod embedding_descriptor_carries_resource_and_mode;
#[cfg(test)]
mod embedding_full_chain_order_and_configs;
#[cfg(test)]
mod embedding_input_is_the_text_list;
#[cfg(test)]
mod embedding_input_may_be_empty;
#[cfg(test)]
mod embedding_kind;
#[cfg(test)]
mod embedding_minimal_chain_has_two_operations;
#[cfg(test)]
mod embedding_mode_query_in_descriptor;
#[cfg(test)]
mod embedding_modes_yield_distinct_descriptors;
#[cfg(test)]
mod embedding_prefers_the_shared_queue;
#[cfg(test)]
mod embedding_rejects_other_shapes;
#[cfg(test)]
mod embedding_resource_has_model_but_no_affinity_or_capabilities;
#[cfg(test)]
mod embedding_spec_engine;
#[cfg(test)]
mod embedding_spec_planner;
#[cfg(test)]
mod embedding_split_rejects_uneven_values;
#[cfg(test)]
mod embedding_split_rejects_zero_texts;
#[cfg(test)]
mod embedding_unknown_model_id_conversion_is_verbatim;
#[cfg(test)]
mod embedding_with_empty_values_gives_empty_vectors;
#[cfg(test)]
mod embedding_without_normalization_skips_l2;
#[cfg(test)]
mod embedding_without_pooling_keeps_token_vectors;
#[cfg(test)]
mod embedding_without_target_index_has_no_write;
#[cfg(test)]
mod embeddings_are_split_in_order;
#[cfg(test)]
mod empty_and_non_finite_give_empty;
#[cfg(test)]
mod empty_architecture_is_unsupported;
#[cfg(test)]
mod empty_batch;
#[cfg(test)]
mod empty_batch_needs_no_segments;
#[cfg(test)]
mod empty_batches_are_accepted;
#[cfg(test)]
mod empty_batches_are_valid;
#[cfg(test)]
mod empty_batches_return_empty_vectors;
#[cfg(test)]
mod empty_chain_has_no_first_node_and_no_result;
#[cfg(test)]
mod empty_directory_gives_a_clean_reconciliation;
#[cfg(test)]
mod empty_entry_scores_mask_value_without_library_call;
#[cfg(test)]
mod empty_expander_result_is_an_error;
#[cfg(test)]
mod empty_feed_set_is_allowed;
#[cfg(test)]
mod empty_group_changes_nothing;
#[cfg(test)]
mod empty_handle_and_overflow;
#[cfg(test)]
mod empty_header_is_valid;
#[cfg(test)]
mod empty_idle_without_hit_changes_nothing;
#[cfg(test)]
mod empty_input_and_large_top_k;
#[cfg(test)]
mod empty_input_is_error;
#[cfg(test)]
mod empty_input_skips_backend_and_target;
#[cfg(test)]
mod empty_latches_and_unlock_releases;
#[cfg(test)]
mod empty_layout_wraps_without_device_access;
#[cfg(test)]
mod empty_list_does_nothing;
#[cfg(test)]
mod empty_lists_of_different_kinds_differ;
#[cfg(test)]
mod empty_manager_reports_nothing;
#[cfg(test)]
mod empty_manager_writes_nothing;
#[cfg(test)]
mod empty_manifest;
#[cfg(test)]
mod empty_marker_adds_no_lead;
#[cfg(test)]
mod empty_marker_adds_nothing;
#[cfg(test)]
mod empty_numeric_axes_are_not_created;
#[cfg(test)]
mod empty_poll_returns_nothing;
#[cfg(test)]
mod empty_queries_ok;
#[cfg(test)]
mod empty_query_scores_zero;
#[cfg(test)]
mod empty_query_vector_errors_before_source;
#[cfg(test)]
mod empty_queue;
#[cfg(test)]
mod empty_queues_still_apply_updates;
#[cfg(test)]
mod empty_range_runs_nothing;
#[cfg(test)]
mod empty_registry_rejects_without_fallback;
mod empty_result;
#[cfg(test)]
mod empty_set;
#[cfg(test)]
mod empty_set_yields_no_plans;
#[cfg(test)]
mod empty_shared_capabilities_are_omitted;
#[cfg(test)]
mod empty_snapshot_gives_header_only_file;
#[cfg(test)]
mod empty_string_is_passed_to_backend;
#[cfg(test)]
mod empty_table_roundtrip;
#[cfg(test)]
mod empty_tensor_in_empty_region;
#[cfg(test)]
mod empty_tensor_valid_when_offset_within_region;
#[cfg(test)]
mod empty_text_yields_only_special_tokens;
#[cfg(test)]
mod empty_weight_paths_and_bad_files_are_load_errors;
#[cfg(test)]
mod empty_worker_is_idle;
#[cfg(test)]
mod empty_workspace_and_zero_queries;
#[cfg(test)]
mod empty_workspaces_skip_scorers;
#[cfg(test)]
mod encode;
#[cfg(test)]
mod encode_adds_special_tokens_and_is_deterministic;
pub mod encode_and_batch;
#[cfg(test)]
mod encode_error_order;
#[cfg(test)]
mod encode_f32_keeps_bits;
#[cfg(test)]
mod encode_f32_rows_and_padding;
pub mod encode_f32_slice;
#[cfg(test)]
mod encode_has_specified_layout;
#[cfg(test)]
mod encode_is_deterministic;
#[cfg(test)]
mod encode_is_little_endian_and_sized;
#[cfg(test)]
mod encode_layout_and_roundtrip;
pub mod encode_meta;
pub mod encode_meta_parts;
mod encode_pairs;
#[cfg(test)]
mod encode_parts_equals_encode;
pub mod encode_record;
#[cfg(test)]
mod encode_rejects_unsupported_dtypes;
#[cfg(test)]
mod encode_reports_precheck_violations_without_running;
pub mod encode_segment_table;
pub mod encode_slot;
pub mod encode_texts;
#[cfg(test)]
mod encode_validates_first_in_both_modes;
#[cfg(test)]
mod encode_zero_tokens_is_all_padding;
mod encoder_environment;
#[cfg(test)]
mod encoder_environment_follows_idle_devices;
pub mod encoder_key;
mod encoder_key_of;
#[cfg(test)]
mod encoders_are_owned_registered_and_replaced_in_place;
#[cfg(test)]
mod encoding_and_scoring_work_end_to_end_with_the_real_model;
mod encoding_failed;
#[cfg(test)]
mod encoding_is_deterministic_and_thread_safe;
#[cfg(test)]
mod end_without_finishing_reports_unused;
#[cfg(test)]
mod endpoints_survive_peer_drop;
#[cfg(test)]
mod ends_chain_defaults_to_true_and_can_be_changed;
#[cfg(test)]
mod engine_is_send_sync;
pub mod enqueue_all;
#[cfg(test)]
mod enqueue_all_keeps_order_and_handles_empty;
#[cfg(test)]
mod enqueue_all_stops_at_first_error;
#[cfg(test)]
mod enqueue_returns_enqueued_tasks_and_records_first_kind;
#[cfg(test)]
mod enqueued_task_is_expanded_by_a_worker;
#[cfg(test)]
mod ensure_accepts_other_scopes;
#[cfg(test)]
mod ensure_creates_backend_once_and_loads;
#[cfg(test)]
mod ensure_does_not_publish;
mod ensure_driver;
#[cfg(test)]
mod ensure_entries_checks_the_index_and_skips_empty_requests;
#[cfg(test)]
mod entries_engine;
#[cfg(test)]
mod entries_nvcc;
#[cfg(test)]
mod entries_planner;
#[cfg(test)]
mod entries_subengine;
#[cfg(test)]
mod entries_worker;
#[cfg(test)]
mod entries_are_loaded_in_batches_in_first_occurrence_order;
#[cfg(test)]
mod entries_are_placed_in_ascending_slots_and_reported;
#[cfg(test)]
mod entries_missing_in_the_index_are_reported;
#[cfg(test)]
mod entries_waiting_for_publication_count_as_present;
#[cfg(test)]
mod entries_with_a_pending_bind_count_as_present;
#[cfg(test)]
mod entries_with_a_pending_update_are_skipped;
#[cfg(test)]
mod entries_without_a_slot_get_no_bind;
#[cfg(test)]
mod entry_calibration;
#[cfg(test)]
mod entry_communication;
#[cfg(test)]
mod entry_hit;
#[cfg(test)]
mod entry_index_fn;
#[cfg(test)]
mod entry_lane;
#[cfg(test)]
mod entry_at_address;
#[cfg(test)]
mod entry_at_eviction;
#[cfg(test)]
mod entry_default_checksum_is_not_zero;
#[cfg(test)]
mod entry_from_bytes;
#[cfg(test)]
mod entry_id_converts_to_and_from_the_raw_id;
#[cfg(test)]
mod entry_is_removed_before_waiters_see_the_result;
#[cfg(test)]
mod entry_new_is_consistent;
#[cfg(test)]
mod entry_range_and_slot_at;
#[cfg(test)]
mod entry_range_at_arena_end;
mod entry_ref_fn;
#[cfg(test)]
mod entry_store_is_send_sync;
#[cfg(test)]
mod entry_store_reads_without_hints_in_auto_mode;
#[cfg(test)]
mod entry_store_serves_single_and_direct_reads;
#[cfg(test)]
mod entry_store_with;
#[cfg(test)]
mod entry_with;
#[cfg(test)]
mod enumeration_errors_are_backend_errors;
#[cfg(test)]
mod env_embedding_fn;
#[cfg(test)]
mod env_kernel_fn;
#[cfg(test)]
mod env_with_embedding;
#[cfg(test)]
mod env_with_kernel;
#[cfg(test)]
mod environment_accepts;
#[cfg(test)]
mod epoch_rises_by_one_and_previous_region_is_retired;
#[cfg(test)]
mod epoch_rules;
#[cfg(test)]
mod equal_call_sequences_give_equal_slots;
#[cfg(test)]
mod equal_candidate_does_not_displace;
#[cfg(test)]
mod equal_inputs_give_equal_keys;
#[cfg(test)]
mod equal_inputs_give_equal_meta_chains;
#[cfg(test)]
mod equal_inputs_give_equal_registrations;
#[cfg(test)]
mod equal_positions_keep_file_order;
#[cfg(test)]
mod equal_positions_take_first;
#[cfg(test)]
mod equal_stamp_alone_is_not_enough;
#[cfg(test)]
mod equality_is_shared_identity;
#[cfg(test)]
mod eref_segment;
#[cfg(test)]
mod eref_slot;
#[cfg(test)]
mod eref_update;
#[cfg(test)]
mod error_display_arenas;
#[cfg(test)]
mod error_display_communication;
#[cfg(test)]
mod error_display_hit;
#[cfg(test)]
mod error_display_kernel;
#[cfg(test)]
mod error_display_pooling;
#[cfg(test)]
mod error_display_region;
#[cfg(test)]
mod error_display_segment;
#[cfg(test)]
mod error_display_and_conversions;
#[cfg(test)]
mod error_display_and_source_mutation;
#[cfg(test)]
mod error_display_and_source_segment;
#[cfg(test)]
mod error_display_and_source_slot;
#[cfg(test)]
mod error_display_and_trait;
#[cfg(test)]
mod error_display_and_traits;
#[cfg(test)]
mod error_display_is_descriptive_index;
#[cfg(test)]
mod error_display_is_descriptive_scope;
#[cfg(test)]
mod error_display_is_informative;
#[cfg(test)]
mod error_display_is_nonempty_batch;
#[cfg(test)]
mod error_display_is_nonempty_similarity;
#[cfg(test)]
mod error_display_strings_encoder;
#[cfg(test)]
mod error_display_strings_encoder_build;
#[cfg(test)]
mod error_display_strings_model;
#[cfg(test)]
mod error_display_strings_transformer;
#[cfg(test)]
mod error_display_texts_cpu;
#[cfg(test)]
mod error_display_texts_device;
#[cfg(test)]
mod error_display_texts_encoding;
#[cfg(test)]
mod error_display_texts_gpu;
#[cfg(test)]
mod error_display_texts_text;
#[cfg(test)]
mod error_display_texts_tokenizer;
#[cfg(test)]
mod error_is_send_sync;
#[cfg(test)]
mod error_messages_engine;
#[cfg(test)]
mod error_messages_planner;
#[cfg(test)]
mod error_messages_are_stable;
#[cfg(test)]
mod error_messages_match_the_contract;
#[cfg(test)]
mod error_sources;
#[cfg(test)]
mod error_texts_and_trait_error_mapping;
#[cfg(test)]
mod error_types_are_send_sync_static;
#[cfg(test)]
mod error_types_implement_error;
#[cfg(test)]
mod errors_are_forwarded;
#[cfg(test)]
mod errors_convert_and_display;
#[cfg(test)]
mod errors_display;
#[cfg(test)]
mod errors_display_and_are_configuration_errors;
#[cfg(test)]
mod errors_display_and_implement_error;
mod escape;
pub mod estimate;
#[cfg(test)]
mod evaluate_paths;
mod event_error_fn;
#[cfg(test)]
mod event_error_display;
#[cfg(test)]
mod event_is_returned;
#[cfg(test)]
mod events;
#[cfg(test)]
mod every_key_field_counts;
#[cfg(all(test, feature = "gpu-tests"))]
mod every_observed_root_points_at_a_complete_table;
#[cfg(test)]
mod every_proper_prefix_is_truncated;
#[cfg(test)]
mod every_subengine_carries_its_device_info;
#[cfg(test)]
mod every_write_is_accounted_for;
#[cfg(test)]
mod evict_frees_segments_in_lru_order;
#[cfg(test)]
mod evict_idle_boundary_is_inclusive_and_tier_specific;
#[cfg(test)]
mod evict_idle_does_not_raise_floor;
#[cfg(test)]
mod evict_idle_honours_custom_idle_policy;
#[cfg(test)]
mod evict_idle_selects_idle_eligible_entries_in_key_order;
#[cfg(test)]
mod evict_idle_with_earlier_now_does_not_panic;
#[cfg(test)]
mod evict_key_orders_ascending;
#[cfg(test)]
mod evict_prefers_vectors_then_summaries;
#[cfg(test)]
mod evict_zero_and_empty_free_nothing;
#[cfg(test)]
mod evicted_resource_reloads_on_next_request;
#[cfg(test)]
mod eviction_is_send_sync;
#[cfg(test)]
mod eviction_removes_segment_from_table_and_map_and_defers_region;
#[cfg(test)]
mod eviction_respects_ttl_per_class;
#[cfg(test)]
mod eviction_runs_on_early_end;
#[cfg(test)]
mod eviction_runs_once_at_end_without_probing;
mod execute;
pub mod execute_embedding_batch;
pub mod execute_plans;
#[cfg(test)]
mod execute_saturates;
#[cfg(test)]
mod execute_stops_at_first_error_and_returns_it;
#[cfg(test)]
mod execute_sums_in_order;
pub mod execution_failed;
#[cfg(test)]
mod execution_failures_are_outcomes_in_deviation_and_errors_in_probes;
#[cfg(test)]
mod executor_error_is_reported_first;
#[cfg(test)]
mod executor_error_keeps_state;
#[cfg(test)]
mod executor_panic_becomes_error;
#[cfg(test)]
mod exhausted_arena_reports_the_filled_segments_first;
#[cfg(test)]
mod exhausted_capacity_marks_busy_and_ends_early;
#[cfg(test)]
mod exhaustion_errors_keep_their_numbers;
#[cfg(test)]
mod exhaustion_is_stable;
#[cfg(test)]
mod exhaustion_makes_room_and_retries_once;
#[cfg(test)]
mod exhaustion_reports_out_of_memory;
#[cfg(test)]
mod existing_target_is_replaced;
pub mod expand;
#[cfg(test)]
mod expand_before_start_claims_nothing;
mod expand_embedding;
#[cfg(test)]
mod expand_empty_and_error;
#[cfg(test)]
mod expand_is_pure;
#[cfg(test)]
mod expand_routes_in_order;
mod expand_similarity;
#[cfg(test)]
mod expander_errors_are_wrapped;
#[cfg(test)]
mod expansion_error_completes_a_claimed_task;
#[cfg(test)]
mod expansion_parts;
#[cfg(test)]
mod expansion_prefers_tasks_of_underserved_resources;
#[cfg(test)]
mod expansion_skips_finished_tasks_and_cancels_unclaimed_failures;
#[cfg(test)]
mod expansion_takes_tasks_in_order_and_stops_when_closed_or_empty;
#[cfg(test)]
mod expansion_without_matching_task_falls_back_to_the_oldest;
#[cfg(test)]
mod expect;
#[cfg(test)]
mod expect_err_encoder;
#[cfg(test)]
mod expect_err_model;
mod expected_tensor_names;
#[cfg(test)]
mod expired_models_are_evicted_and_swapped_in_again;
#[cfg(test)]
mod export_errors_change_nothing;
#[cfg(test)]
mod export_is_none_when_clean;
#[cfg(test)]
mod export_merges_overlay_over_file;
#[cfg(test)]
mod export_skips_file_when_fully_overlaid;
#[cfg(test)]
mod export_without_file_is_sorted;
#[cfg(test)]
mod exposes_device_kind;
mod extend_normalizer;
mod extension_steps;
#[cfg(test)]
mod extension_steps_precede_existing_normalizer;
#[cfg(test)]
mod extensions_are_send_sync;
#[cfg(test)]
mod extents_errors;
#[cfg(test)]
mod extents_lookup_in_input_order;
#[cfg(test)]
mod external_preprocessor_runs_before_prefixing;
#[cfg(test)]
mod externally_cancelled_task_does_not_break_finish;
#[cfg(test)]
mod extra_and_shared_capabilities_are_merged_into_the_core;
#[cfg(test)]
mod extra_key_is_ignored;
#[cfg(test)]
mod extreme_inputs_stay_finite;
#[cfg(test)]
mod f16_bytes;
#[cfg(test)]
mod f16_conversion_is_exact_for_all_values;
#[cfg(test)]
mod f16_known_values_float;
#[cfg(test)]
mod f16_known_values_projection;
#[cfg(test)]
mod f16_known_values_slot;
#[cfg(test)]
mod f16_matches_reference_on_sampled_bits;
#[cfg(test)]
mod f16_matches_reference_on_ties_neighbours_and_random_inputs;
#[cfg(test)]
mod f16_round;
#[cfg(test)]
mod f16_round_trips_every_finite_value;
#[cfg(test)]
mod f16_rounding;
#[cfg(test)]
mod f16_table_embedding;
#[cfg(test)]
mod f16_table_float;
#[cfg(test)]
mod f16_to_f32_embedding;
#[cfg(test)]
mod f16_to_f32_float;
mod f16_to_f32_projection;
#[cfg(test)]
mod f16_vector;
#[cfg(test)]
mod f32_bytes_library;
#[cfg(test)]
mod f32_bytes_projection;
#[cfg(test)]
mod f32_model;
mod f32_to_bf16_bits_encoder_interface;
pub mod f32_to_bf16_bits_float;
mod f32_to_f16_bits_encoder_interface;
pub mod f32_to_f16_bits_float;
#[cfg(test)]
mod f32s;
#[cfg(test)]
mod factories_share_the_engine_queues;
#[cfg(test)]
mod factory_error_becomes_load_error;
#[cfg(test)]
mod factory_failure_is_not_cached;
#[cfg(test)]
mod factory_failures_are_reported;
#[cfg(test)]
mod factory_panic_is_not_caught;
#[cfg(test)]
mod fail_after_success_still_true;
pub mod fail_batch;
#[cfg(test)]
mod fail_batch_completes_every_task_with_error;
#[cfg(test)]
mod fail_batch_empty_returns_empty;
#[cfg(test)]
mod fail_batch_reports_cancelled_task;
#[cfg(test)]
mod fail_batch_reports_rejected_tasks_and_continues;
#[cfg(test)]
mod fail_counts_withdrawn_items;
#[cfg(test)]
mod fail_on_completed_task_does_not_panic;
#[cfg(test)]
mod failed_activation_registers_nothing;
#[cfg(test)]
mod failed_apply_does_not_queue_mapping_or_retry_other_errors;
#[cfg(test)]
mod failed_batch_is_remembered_others_usable;
#[cfg(test)]
mod failed_conversion_still_consumes_the_result;
#[cfg(test)]
mod failed_device_writes_leave_the_slot_unused_and_the_entry_loadable;
#[cfg(test)]
mod failed_event_keeps_region_pending;
#[cfg(test)]
mod failed_event_reaches_collect;
#[cfg(test)]
mod failed_event_reports_transfer_error;
#[cfg(test)]
mod failed_event_still_hands_over_lane;
#[cfg(test)]
mod failed_expansion_counts_as_consumed_and_loop_terminates;
#[cfg(test)]
mod failed_index_write_consumes_the_write;
#[cfg(test)]
mod failed_load_enters_backoff_and_retries_after_expiry;
#[cfg(test)]
mod failed_load_leads_to_backoff_skip;
#[cfg(test)]
mod failed_loads_report_the_cause_and_then_back_off;
#[cfg(test)]
mod failed_marker_never_releases;
#[cfg(test)]
mod failed_planner_start_aborts;
#[cfg(test)]
mod failed_publish_releases_the_segment_and_consumes_no_id;
#[cfg(test)]
mod failed_reloads_leave_the_directory_unchanged;
#[cfg(test)]
mod failed_reserve_keeps_cursor;
#[cfg(test)]
mod failed_result;
#[cfg(test)]
mod failed_run_keeps_old_file_and_frees_key;
#[cfg(test)]
mod failed_save_keeps_target_and_removes_temp_file;
#[cfg(test)]
mod failed_start_keeps_planner_stopped;
#[cfg(test)]
mod failed_stream_registration_keeps_event_query_path;
#[cfg(test)]
mod failed_warm_up_hands_over_to_waiting_launch;
#[cfg(test)]
mod failed_write_keeps_the_cache_and_is_retried;
#[cfg(test)]
mod failing_publications_are_all_tried_and_return_the_first_error;
#[cfg(test)]
mod failing_warm_up_removes_key_and_skips_lane;
#[cfg(test)]
mod failure_and_panic_do_not_stop_gap;
#[cfg(test)]
mod failure_is_not_cached;
#[cfg(test)]
mod failure_is_shared_without_cloning;
#[cfg(test)]
mod failure_then_retry;
#[cfg(test)]
mod fallback_numeric_precision_ties_take_first_and_empty_is_empty;
#[cfg(test)]
mod fallback_prefers_precision_and_first_value;
#[cfg(test)]
mod faster_lane_gets_more_work;
#[cfg(test)]
mod fatal_aborts_run;
#[cfg(test)]
mod fault_injection;
#[cfg(test)]
mod fb;
#[cfg(test)]
mod feed_stage_stops_after_first_entry_with_progress;
mod feed_until_progress;
#[cfg(test)]
mod feeds_for_worker_builds_a_fresh_set_per_call;
#[cfg(test)]
mod feeds_of_different_workers_share_the_same_underlying_state;
mod fetch_from_file;
mod fetch_from_header;
mod fetch_ranges;
#[cfg(test)]
mod fewer_candidates_than_k_and_empty;
#[cfg(test)]
mod fields;
#[cfg(test)]
mod fifo_and_event_signalled;
#[cfg(test)]
mod fifo_single_consumer;
#[cfg(test)]
mod fifo_with_wraparound;
#[cfg(test)]
mod file_entries_are_overlaid_and_removed;
#[cfg(test)]
mod file_meta_fn;
mod file_name;
#[cfg(test)]
mod file_name_is_not_normalized;
#[cfg(test)]
mod file_names_with_paths_are_rejected;
#[cfg(test)]
mod file_path_error_mapping;
mod fill_blocks;
#[cfg(test)]
mod fill_for;
#[cfg(test)]
mod fill_pressure_scenario;
#[cfg(test)]
mod filled_queue;
#[cfg(test)]
mod filled_slot_stays_unchanged_when_last_handler_runs_again;
#[cfg(test)]
mod filter_removes_slow_imprecise_neighbours;
pub mod find_current_location;
#[cfg(test)]
mod find_nvcc_embedding;
#[cfg(test)]
mod find_nvcc_gpu;
#[cfg(test)]
mod find_nvcc_write;
mod find_pad_token;
#[cfg(test)]
mod fingerprint_calibration;
#[cfg(test)]
mod fingerprint_index;
#[cfg(test)]
mod fingerprint_format_and_parse;
#[cfg(test)]
mod fingerprint_from_loaded_is_deterministic_and_discriminating;
#[cfg(test)]
mod finish;
mod finish_batch;
#[cfg(test)]
mod finish_keeps_segment_live_and_builds_handle;
#[cfg(test)]
mod finish_on_cancelled_context_discards_the_result;
#[cfg(test)]
mod finish_replace_errors_keep_replacement;
mod finish_setup;
#[cfg(test)]
mod finish_submits_planned_next_before_run_time_nodes;
#[cfg(test)]
mod finish_submits_run_time_nodes_after_registering_them;
#[cfg(test)]
mod finish_with_failing_advance_changes_no_counter;
#[cfg(test)]
mod finish_with_output_already_set_changes_nothing;
#[cfg(test)]
mod finished_lanes_are_returned_in_submit_order;
#[cfg(test)]
mod fire_works_on_another_thread;
#[cfg(test)]
mod first_batch_launches_and_writes_params;
#[cfg(test)]
mod first_configuration_error_wins;
#[cfg(test)]
mod first_fail_completes_the_task_and_drops_the_rest;
#[cfg(test)]
mod first_fit_and_errors;
#[cfg(test)]
mod first_get_opens_and_later_gets_return_the_same_instance;
#[cfg(test)]
mod first_launch_is_not_productive_then_productive;
#[cfg(test)]
mod first_missing_tensor_wins;
mod first_non_finite;
#[cfg(test)]
mod first_publish_sets_root_and_content;
#[cfg(test)]
mod first_request_starts_and_run_makes_ready;
#[cfg(test)]
mod first_resource_kind_matches_the_first_planned_operation;
#[cfg(test)]
mod first_sample_sets_throughput_then_smooths;
pub mod fit_check;
#[cfg(test)]
mod fit_check_boundaries;
pub mod fit_check_cow;
#[cfg(test)]
mod fit_check_headroom_exceeds_free;
#[cfg(test)]
mod fixed_communication;
#[cfg(test)]
mod fixed_embedding_fn;
#[cfg(test)]
mod fixed_hit;
#[cfg(test)]
mod fixed_work;
#[cfg(test)]
mod fixed_entry_of;
#[cfg(test)]
mod fixed_errors;
#[cfg(test)]
mod fixed_layout_matches_reference_on_subrange;
#[cfg(test)]
mod fixed_lookup;
mod fixed_slot;
#[cfg(test)]
mod fixture_device_fn;
#[cfg(test)]
mod fixture_gpu_fn;
#[cfg(test)]
mod fixture_gpu_measurer;
#[cfg(test)]
mod fixture_kernel_fn;
#[cfg(test)]
mod fixture_library_fn;
#[cfg(test)]
mod fixture_max_fn;
#[cfg(test)]
mod fixture_model_fn;
#[cfg(test)]
mod fixture_step_fn;
#[cfg(test)]
mod fixture_subengine_fn;
#[cfg(test)]
mod fixture_table_fn;
#[cfg(test)]
mod fixture_transformer_fn;
#[cfg(test)]
mod fixture_worker_fn;
#[cfg(test)]
mod fixture_on;
#[cfg(test)]
mod fixture_with_encoder;
#[cfg(test)]
mod fixture_with_gpu;
#[cfg(test)]
mod fixture_with_kernel;
#[cfg(test)]
mod fixture_with_transformer;
#[cfg(test)]
mod flag_interrupts_and_a_later_probe_succeeds;
#[cfg(test)]
mod flags;
#[cfg(test)]
mod flat;
#[cfg(test)]
mod flight_ids_are_monotonic;
#[cfg(test)]
mod float_equality_is_bitwise;
#[cfg(test)]
mod floats;
mod fnv1a64_fn;
pub mod fnv1a64_extend;
#[cfg(test)]
mod fnv1a64_known_vectors;
#[cfg(test)]
mod follow_up_is_built_from_the_actual_output;
pub mod follow_ups;
#[cfg(test)]
mod follow_ups_passes_ok_result_to_derive;
#[cfg(test)]
mod follow_ups_reaches_derive_for_failed_cancelled_and_empty;
#[cfg(test)]
mod foreign_functions_are_rejected;
#[cfg(test)]
mod foreign_lane_is_returned_unchanged;
#[cfg(test)]
mod foreign_region_is_stale;
#[cfg(test)]
mod foreign_reservation_is_rejected;
#[cfg(test)]
mod foreign_spec;
#[cfg(test)]
mod foreign_task_kind;
#[cfg(test)]
mod foreign_task_kind_is_an_expand_error_and_leaves_the_task_claimed;
#[cfg(test)]
mod forget_keeps_count_raised;
#[cfg(test)]
mod format_error_fn;
#[cfg(test)]
mod format_error_display_is_unchanged;
mod format_optional_time;
mod format_time;
pub mod fp16;
#[cfg(test)]
mod fp16_is_the_default_path;
pub mod fp16_storage_fp32_compute;
pub mod fp32;
#[cfg(test)]
mod fp32_only_requirements_get_fp32;
#[cfg(test)]
mod fragmentation_reports_total_free;
#[cfg(test)]
mod free_all;
#[cfg(test)]
mod free_foreign_region_is_stale;
#[cfg(test)]
mod free_memory_is_queried_from_the_driver;
#[cfg(test)]
mod free_slots_of_a_published_segment_are_filled_first;
#[cfg(test)]
mod fresh_blocks_are_zeroed;
#[cfg(test)]
mod fresh_meter_reports_initial_state;
#[cfg(test)]
mod from_bytes_f16_and_bf16;
#[cfg(test)]
mod from_bytes_f32_with_bias;
#[cfg(test)]
mod from_bytes_without_bias;
#[cfg(test)]
mod from_capability_rejects_invalid_names;
#[cfg(test)]
mod from_config_copies_values;
#[cfg(test)]
mod from_descriptor_collects_all_violations;
#[cfg(test)]
mod from_descriptor_derives_fields;
#[cfg(test)]
mod from_descriptor_keeps_prefixes_untrimmed_and_empty_preprocessing;
#[cfg(test)]
mod from_descriptor_rejects_cls_pooling;
#[cfg(test)]
mod from_descriptor_rejects_non_f16_storage;
#[cfg(test)]
mod from_descriptor_uses_config_directory_and_descriptor_values;
#[cfg(test)]
mod from_file_load_errors_carry_the_path;
#[cfg(test)]
mod from_file_matches_from_bytes;
#[cfg(test)]
mod from_kv_accepts_any_compute_dtype_text;
#[cfg(test)]
mod from_kv_collects_all_problems_in_key_order;
#[cfg(test)]
mod from_kv_ignores_unknown_keys_and_last_duplicate_wins;
#[cfg(test)]
mod from_kv_reports_every_missing_key;
#[cfg(test)]
mod from_kv_reports_invalid_fingerprint;
#[cfg(test)]
mod from_kv_reports_invalid_numbers;
#[cfg(test)]
mod from_kv_reports_unknown_enum_values_case_sensitive;
#[cfg(test)]
mod from_kv_reports_zero_dimension;
pub mod from_lib_dtype;
#[cfg(test)]
mod from_lib_is_owned_and_reports_metadata;
#[cfg(test)]
mod from_parts_keeps_existing_state_and_cursor;
#[cfg(test)]
mod from_parts_validates_arguments;
#[cfg(test)]
mod from_snapshot_builds_complete_and_partial_results;
#[cfg(test)]
mod from_stored_does_not_verify;
#[cfg(test)]
mod from_values_validates_and_keeps_order;
#[cfg(test)]
mod from_view_address_overflow;
#[cfg(test)]
mod from_view_matches_descriptor;
#[cfg(test)]
mod front;
#[cfg(test)]
mod front_basic_and_non_finite;
#[cfg(test)]
mod front_duplicates_keep_first;
#[cfg(test)]
mod full_buffer_drops_events_only_for_that_subscriber;
#[cfg(test)]
mod full_length_sequences_are_accepted;
#[cfg(test)]
mod full_mode_measures_whole_product;
#[cfg(test)]
mod full_region_access_is_allowed;
#[cfg(test)]
mod full_returns_item_and_keeps_queue;
#[cfg(test)]
mod full_segment_sweeps_so_rebuild_can_proceed;
#[cfg(test)]
mod full_segments_make_room_for_a_new_one;
#[cfg(test)]
mod fully_masked_row_is_finite;
#[cfg(test)]
mod function_outlives_the_loader;
#[cfg(test)]
mod fused;
#[cfg(test)]
mod fused_failures_release_regions;
#[cfg(test)]
mod fused_fixed_subrange;
#[cfg(test)]
mod fused_reference;
#[cfg(test)]
mod fused_unavailable_precisions;
#[cfg(test)]
mod fused_validates_and_short_circuits_before_io;
#[cfg(test)]
mod fused_variable_scores_whole_segment;
pub mod fusion;
#[cfg(test)]
mod gap_reclaims_only_after_readers_advance;
#[cfg(test)]
mod garbled_data_pages_are_reported_not_panicked;
#[cfg(test)]
mod garbled_files_never_panic;
#[cfg(test)]
mod gate_admits_one_caller_at_a_time;
#[cfg(test)]
mod gate_counts_guards;
#[cfg(test)]
mod gate_is_released_by_a_panicking_holder;
#[cfg(test)]
mod gated_fn;
#[cfg(test)]
mod gather_skips_removed_entries;
#[cfg(test)]
mod gather_when_no_range_access;
#[cfg(test)]
mod gather_with_oversized_entry_is_exhausted;
#[cfg(test)]
mod generation_reserve_values;
#[cfg(test)]
mod generation_semantics;
#[cfg(test)]
mod generations_and_liveness;
#[cfg(test)]
mod geo;
#[cfg(test)]
mod given_kernels_can_remove_fp32_on_cpu;
#[cfg(test)]
mod given_kernels_replace_catalog_including_numeric_axes;
#[cfg(test)]
mod global_slots_and_entries_are_exact_inverses;
#[cfg(test)]
mod global_slots_of_released_segments_are_never_reused;
#[cfg(test)]
mod gpu_kernel_fn;
#[cfg(test)]
mod gpu_policy;
#[cfg(test)]
mod gpu_batch_is_finished_by_on_finished;
#[cfg(test)]
mod gpu_built_entries_become_resident_with_their_own_stamp;
pub mod gpu_capabilities;
#[cfg(test)]
mod gpu_capabilities_by_cc;
#[cfg(test)]
mod gpu_compile_error_is_passed_through;
#[cfg(test)]
mod gpu_concurrent_runs;
#[cfg(test)]
mod gpu_cpu_device_register_reports_unavailable;
mod gpu_dtype;
#[cfg(test)]
mod gpu_dtype_codes;
#[cfg(test)]
mod gpu_empty_batches;
#[cfg(test)]
mod gpu_err;
mod gpu_error_fn;
#[cfg(test)]
mod gpu_error_is_send_sync;
#[cfg(test)]
mod gpu_errors;
#[cfg(test)]
mod gpu_errors_match_cpu;
#[cfg(test)]
mod gpu_event_errors_not_cached;
#[cfg(test)]
mod gpu_event_query_caches_complete;
#[cfg(test)]
mod gpu_fx;
#[cfg(test)]
mod gpu_idle;
#[cfg(test)]
mod gpu_idle_keeps_encoder_steps_on_the_device;
#[cfg(test)]
mod gpu_incompatible_dtype_comes_first;
#[cfg(test)]
mod gpu_inverted_slot_range_counts_as_too_small;
#[cfg(test)]
mod gpu_is_preferred_over_cpu_when_no_shared_engine_offers_the_kind;
#[cfg(test)]
mod gpu_kernel_is_built_once_per_dim;
#[cfg(test)]
mod gpu_kernels_are_send_sync;
#[cfg(test)]
mod gpu_lane;
#[cfg(test)]
mod gpu_lane_without_stream_fails_and_retries;
#[cfg(test)]
mod gpu_launch_failure_becomes_a_memory_error_without_event;
#[cfg(test)]
mod gpu_manager_is_send_sync;
#[cfg(test)]
mod gpu_matches_cpu_batch;
#[cfg(test)]
mod gpu_matches_cpu_transformer;
#[cfg(test)]
mod gpu_normalize_flag_follows_the_normalization;
#[cfg(test)]
mod gpu_or_skip;
#[cfg(test)]
mod gpu_probe_is_ignored_for_cpu;
#[cfg(test)]
mod gpu_record_failure_is_a_lane_error;
pub mod gpu_reference;
#[cfg(test)]
mod gpu_reference_device_default_catalog;
#[cfg(test)]
mod gpu_register;
#[cfg(test)]
mod gpu_result_must_be_f32_n_by_dim;
#[cfg(test)]
mod gpu_results_have_highest_priority_and_count_as_one_operation;
#[cfg(test)]
mod gpu_rig_fn;
#[cfg(test)]
mod gpu_run_fn;
#[cfg(test)]
mod gpu_slot_check_runs_before_the_kernel_request;
#[cfg(test)]
mod gpu_slot_size_is_checked_per_output_dtype;
#[cfg(test)]
mod gpu_success_launches_once_then_records_the_event;
#[cfg(test)]
mod gpu_unregistered_kernel_is_reported;
#[cfg(test)]
mod gpu_write_ticket_is_send_sync;
#[cfg(test)]
mod gpu_writes_from_many_threads_with_separate_lanes;
#[cfg(test)]
mod gpu_zero_dim_is_a_pool_norm_error;
#[cfg(test)]
mod gpu_zero_vectors_skip_the_launch_but_record_the_event;
#[cfg(test)]
mod graph_capture_is_rejected_without_side_effects;
#[cfg(test)]
mod group_after_overflow_fails_completely;
#[cfg(test)]
mod group_length_mismatch_leaves_state_unchanged;
#[cfg(test)]
mod group_overflowing_mid_group_keeps_leading_members_valid;
mod group_rows;
#[cfg(test)]
mod group_with_saturating_total_fails_without_panic;
#[cfg(test)]
mod group_within_capacity_gets_exclusive_prefix_offsets;
#[cfg(test)]
mod groups_sorted_with_padding;
#[cfg(test)]
mod guard_does_not_close_gap;
#[cfg(test)]
mod guard_drop_reports_epoch_and_ignores_unknown_reader;
#[cfg(test)]
mod guard_is_held_during_lane_call;
#[cfg(test)]
mod guard_keeps_its_table_unreclaimable;
#[cfg(test)]
mod guard_leaves_acked_unchanged_before_close;
mod guarded;
#[cfg(test)]
mod h;
mod h2d;
#[cfg(test)]
mod half_and_single;
#[cfg(test)]
mod handle_launch;
#[cfg(test)]
mod handle_materialization;
#[cfg(test)]
mod handle_write;
#[cfg(test)]
mod handle_is_send_and_sync;
#[cfg(test)]
mod handle_is_send_sync;
#[cfg(test)]
mod handler_operation;
#[cfg(test)]
mod handler_step;
#[cfg(test)]
mod handler_receives_lanes_in_submit_order_and_errors_unchanged;
#[cfg(test)]
mod handles_of_the_arena_are_current_generation_zero;
#[cfg(test)]
mod has;
pub mod has_scoring_kernel;
pub mod has_tensor_cores;
#[cfg(test)]
mod hash_algorithm_difference_is_a_binding_error;
mod hash_f32_slice;
pub mod hash_matches_header;
#[cfg(test)]
mod hash_of_combination;
#[cfg(test)]
mod hash_of_scopes;
#[cfg(test)]
mod header_change;
#[cfg(test)]
mod header_cpu;
#[cfg(test)]
mod header_entry;
#[cfg(test)]
mod header_file;
#[cfg(test)]
mod header_index;
#[cfg(test)]
mod header_index_save;
#[cfg(test)]
mod header_parquet;
#[cfg(test)]
mod header_column_schema_uses_dimension;
#[cfg(test)]
mod header_matching;
#[cfg(test)]
mod header_mismatch_is_reported_as_open_error;
#[cfg(test)]
mod header_round_trip_with_all_keys;
#[cfg(test)]
mod headroom_is_planned_for_the_new_segment;
#[cfg(test)]
mod heap_read_leaves_the_advice_slot_unbound;
mod hex_digit;
#[cfg(test)]
mod higher_scores_are_better_for_both_metrics;
#[cfg(test)]
mod higher_stage_is_rechecked_after_every_operation;
#[cfg(test)]
mod hit_backpressure;
#[cfg(test)]
mod hit_hit;
#[cfg(test)]
mod hit_hit_resolution;
#[cfg(test)]
mod hit_reference;
#[cfg(test)]
mod hit_similarity;
#[cfg(test)]
mod hit_clears_whole_kind_only;
#[cfg(test)]
mod hit_resolution_types_are_send_sync;
#[cfg(test)]
mod hits;
#[cfg(test)]
mod hits_are_filtered_flagged_and_keep_order;
#[cfg(test)]
mod hits_compare_and_hash;
#[cfg(test)]
mod hits_in_first_step;
#[cfg(test)]
mod host_arenas_are_pinned_memory;
#[cfg(test)]
mod host_arenas_skip_budget;
#[cfg(test)]
mod host_backend_error_is_passed_through;
#[cfg(test)]
mod host_buffer_read_your_writes;
#[cfg(test)]
mod host_degenerate_not_counted_without_normalization;
#[cfg(test)]
mod host_degenerate_vectors_are_counted_but_succeed;
#[cfg(test)]
mod host_empty_input_succeeds_without_write;
#[cfg(test)]
mod host_f32_without_normalization_is_copied_bitwise;
#[cfg(test)]
mod host_incompatible_dtype_touches_nothing;
#[cfg(test)]
mod host_l2_normalizes_in_place_and_writes_dense_vectors;
#[cfg(test)]
mod host_out_of_bounds_is_passed_through;
#[cfg(test)]
mod host_parallel_writes_to_disjoint_ranges;
#[cfg(test)]
mod host_shape_mismatch_is_a_pool_norm_error;
#[cfg(test)]
mod host_vector_i_sits_at_offset_plus_i_dim_elem;
#[cfg(test)]
mod host_writes_visible_after_ack;
#[cfg(test)]
mod host_zero_dim_is_a_pool_norm_error;
#[cfg(target_arch = "x86_64")]
mod hsum;
#[cfg(test)]
mod huge_capacity_fails_without_abort;
#[cfg(test)]
mod huge_declared_length_does_not_overflow;
#[cfg(test)]
mod huge_k_does_not_preallocate;
#[cfg(test)]
mod huge_shape_does_not_panic_or_allocate;
#[cfg(test)]
mod id;
#[cfg(test)]
mod id_device;
#[cfg(test)]
mod id_residency;
#[cfg(test)]
mod ident;
#[cfg(test)]
mod identical_lists_are_clean;
#[cfg(test)]
mod identical_scorers_are_clean;
#[cfg(test)]
mod identical_state_gives_identical_decisions;
#[cfg(test)]
mod identity;
#[cfg(test)]
mod identity_keeps_every_bit_pattern;
#[cfg(test)]
mod identity_of_reads_index_stamp;
#[cfg(test)]
mod idle_backpressure;
#[cfg(test)]
mod idle_expander;
#[cfg(test)]
mod idle_checks_all_stages_once_in_order;
#[cfg(test)]
mod idle_iteration_inserts_under_reported_kind;
#[cfg(test)]
mod idle_ranges_are_marked_cold_without_evicting_anything;
#[cfg(test)]
mod idle_reported_for_free_slot_without_hit;
#[cfg(test)]
mod idle_segments_are_evicted_and_cleaned_up;
#[cfg(test)]
mod idle_workers_park_until_notified;
#[cfg(test)]
mod ids;
#[cfg(test)]
mod ids_device;
#[cfg(test)]
mod ids_ensure;
#[cfg(test)]
mod ids_lifecycle;
#[cfg(test)]
mod ids_placement;
#[cfg(test)]
mod ids_tokenizer;
#[cfg(test)]
mod ids_and_list;
#[cfg(test)]
mod ids_and_stamps_are_returned_in_file_order;
#[cfg(test)]
mod ids_and_stamps_never_read_the_vector_chunks;
#[cfg(test)]
mod ids_row_count_must_match_info;
#[cfg(test)]
mod ids_with_nulls_or_missing_columns_are_data_errors;
#[cfg(test)]
mod image;
#[cfg(test)]
mod immediate_commit_overtakes_queue;
#[cfg(test)]
mod immediate_free;
#[cfg(test)]
mod immediate_stream_notification_is_not_lost;
mod incompatible_encoder;
mod incompatible_encoder_interface;
#[cfg(test)]
mod incompatible_index;
mod incompatible_measurement;
mod incompatible_model;
#[cfg(test)]
mod incompatible_result;
mod incompatible_transformer;
#[cfg(test)]
mod incompatible_combinations_touch_no_device;
#[cfg(test)]
mod incompatible_deviation_is_rejected;
#[cfg(test)]
mod incompatible_has_no_deviation;
#[cfg(test)]
mod incompatible_outcomes_always_carry_text;
#[cfg(test)]
mod incompatible_reason;
#[cfg(test)]
mod inconsistent;
#[cfg(test)]
mod independent_counters;
#[cfg(test)]
mod index_fn;
#[cfg(test)]
mod index_contract_basics;
#[cfg(test)]
mod index_dtype_must_match_the_configuration;
#[cfg(test)]
mod index_entries_arrive_in_the_vram_of_the_card;
#[cfg(test)]
mod index_operation_types_are_send_sync;
#[cfg(test)]
mod index_residency_is_send_sync;
#[cfg(test)]
mod index_rig_fn;
#[cfg(test)]
mod index_rig_with;
#[cfg(test)]
mod index_segments_are_owned_per_index_and_replaced_by_region;
#[cfg(test)]
mod index_spec_cuda;
#[cfg(test)]
mod index_spec_subengine;
#[cfg(test)]
mod indexes;
#[cfg(test)]
mod indexes_share_the_table_and_the_arena_but_nothing_else;
#[cfg(test)]
mod indivisible_heads_are_incompatible;
#[cfg(test)]
mod inference_floats_become_scores;
#[cfg(test)]
mod inference_input_is_the_text_pair_in_order;
#[cfg(test)]
mod inference_kind;
#[cfg(test)]
mod inference_rejects_other_shapes;
#[cfg(test)]
mod infinities_are_valid_and_signed_zeros_equal;
#[cfg(test)]
mod info_for;
#[cfg(test)]
mod init_image_and_snapshot_from_image_agree_with_new;
#[cfg(test)]
mod initial_state_manager;
#[cfg(test)]
mod initial_state_table;
#[cfg(test)]
mod inits_and_evictions_are_ignored;
#[cfg(test)]
mod inits_idle_and_evicted_alone_are_not_progress;
#[cfg(test)]
mod inject;
#[cfg(test)]
mod injected_conflicts_cause_retries_but_succeed;
#[cfg(test)]
mod injected_conflicts_stay_correct_against_stale;
#[cfg(test)]
mod injected_fault_maps_to_out_of_memory;
#[cfg(test)]
mod input;
#[cfg(test)]
mod input_accessors;
#[cfg(test)]
mod input_not_modified;
#[cfg(test)]
mod input_region;
#[cfg(test)]
mod inputs_kernel;
#[cfg(test)]
mod inputs_transformer;
#[cfg(test)]
mod inputs_are_unchanged;
#[cfg(test)]
mod insert;
#[cfg(test)]
mod insert_get_replace;
pub mod int8;
pub mod int8_dp4a;
pub mod int8_vnni;
#[cfg(test)]
mod interface_is_send_sync;
#[cfg(test)]
mod interrupted_probe_maps_to_interrupted;
#[cfg(test)]
mod interruption_is_checked_before_and_between_passes;
#[cfg(test)]
mod interruption_is_checked_before_the_first_and_between_groups;
#[cfg(test)]
mod into_encoder_keeps_the_assembled_encoder;
mod into_snapshot;
#[cfg(test)]
mod invalid_config;
#[cfg(test)]
mod invalid_gpu;
#[cfg(test)]
mod invalid_gpu_manager;
mod invalid_weight;
#[cfg(test)]
mod invalid_allocation_arguments;
#[cfg(test)]
mod invalid_batch_config_is_wrapped;
#[cfg(test)]
mod invalid_config_fn;
#[cfg(test)]
mod invalid_config_and_empty;
#[cfg(test)]
mod invalid_config_ends_without_reserving;
#[cfg(test)]
mod invalid_config_is_an_error_not_an_outcome;
#[cfg(test)]
mod invalid_config_is_degenerate;
#[cfg(test)]
mod invalid_configuration_is_rejected;
#[cfg(test)]
mod invalid_configuration_is_reported;
#[cfg(test)]
mod invalid_cubin_is_a_plain_load_failure;
#[cfg(test)]
mod invalid_descriptor_fails_before_the_factory;
#[cfg(test)]
mod invalid_descriptor_is_incompatible;
#[cfg(test)]
mod invalid_formats;
#[cfg(test)]
mod invalid_hits_are_dropped_and_counted;
#[cfg(test)]
mod invalid_inputs_are_encoding_errors;
#[cfg(test)]
mod invalid_json_and_missing_fields_are_load_errors;
#[cfg(test)]
mod invalid_length_leaves_state;
#[cfg(test)]
mod invalid_names_are_rejected;
#[cfg(test)]
mod invalid_params_are_rejected_before_any_fetch;
#[cfg(test)]
mod invalid_positions_do_not_latch;
#[cfg(test)]
mod invalid_ptx_is_rejected;
#[cfg(test)]
mod invalid_samples_are_rejected;
#[cfg(test)]
mod invalid_schema_is_reported_before_any_encoding;
#[cfg(test)]
mod invalid_snapshots_leave_target_untouched;
#[cfg(test)]
mod invalid_state_panics;
#[cfg(test)]
mod invalid_text;
#[cfg(test)]
mod invalid_threshold;
#[cfg(test)]
mod invalid_top_k_is_a_configuration_error;
#[cfg(test)]
mod invalid_utf8_is_rejected;
#[cfg(test)]
mod invalid_values_leave_cell_unchanged;
#[cfg(test)]
mod invalid_vector_length_keeps_signal;
#[cfg(test)]
mod invalid_vectors_fail_only_their_item;
#[cfg(test)]
mod invalidate;
mod io_err;
#[cfg(test)]
mod is_a_thread_safe_error;
#[cfg(test)]
mod is_bitmap;
#[cfg(test)]
mod is_complete_does_not_consume_error;
mod is_constant_row;
mod is_done;
mod is_escaped;
mod is_float;
#[cfg(test)]
mod is_loaded_follows_ownership_and_never_activates;
pub mod is_noise;
mod is_precision_axis;
#[cfg(test)]
mod is_send_sync;
#[cfg(test)]
mod is_send_sync_and_object_safe;
pub mod is_supported_output;
#[cfg(test)]
mod item_fn;
#[cfg(test)]
mod items;
#[cfg(test)]
mod iter_at_max;
#[cfg(test)]
mod iteration_wakes_only_with_progress;
#[cfg(test)]
mod jit_arch_strings;
#[cfg(test)]
mod jit_source_carries_dim_and_no_tile_embedding;
#[cfg(test)]
mod jit_source_carries_dim_and_no_tile_kernel;
#[cfg(test)]
mod jit_source_compiles_with_nvcc_when_available;
#[cfg(test)]
mod jit_sources_compile_with_nvcc_when_available;
#[cfg(test)]
mod jit_target;
pub mod jit_target_for;
#[cfg(test)]
mod job;
mod join_failed;
mod judge_consistency;
mod judge_measurement;
#[cfg(test)]
mod judge_maps_every_validity;
#[cfg(test)]
mod judge_matches_workload_evaluate;
#[cfg(test)]
mod keep_on_device_does_not_touch_backend;
#[cfg(test)]
mod keeps_only_best_k;
mod kernel_add;
#[cfg(test)]
mod kernel_bodies_use_only_the_prelude;
#[cfg(test)]
mod kernel_conversion_is_bit_exact_on_the_device;
#[cfg(test)]
mod kernel_integer_add;
mod kernel_matmul;
#[cfg(test)]
mod kernel_matmul_add_mul;
#[cfg(test)]
mod kernel_matmul_batched_and_rectangular;
mod kernel_mul;
#[cfg(test)]
mod kernel_names_and_arity;
#[cfg(test)]
mod kernel_normalization_matches_the_host_on_the_device;
#[cfg(test)]
mod kernel_operand_errors;
#[cfg(test)]
mod kernel_presence;
#[cfg(test)]
mod kernel_register_is_send_sync;
pub mod kernel_resource_key;
#[cfg(test)]
mod kernel_resource_key_names_kernel_and_dtype;
mod kernel_softmax_last_dim_library;
#[cfg(test)]
mod kernel_softmax_last_dim_library_adapter;
#[cfg(test)]
mod kernel_source_describes_the_write_kernel;
#[cfg(test)]
mod kernel_source_listing;
#[cfg(test)]
mod kernel_sources_are_dim_specific_and_static;
#[cfg(test)]
mod kernel_sources_compile_with_nvcc;
#[cfg(test)]
mod kernel_table_layout_variable;
#[cfg(test)]
mod kernel_tables_alternate_between_two_halves;
#[cfg(test)]
mod kernels;
#[cfg(test)]
mod kernels_come_only_from_the_register;
#[cfg(test)]
mod kernels_on_wrapped_operands_return_owned_results;
#[cfg(test)]
mod kernels_pass_nan_and_inf_through;
#[cfg(test)]
mod kernels_reject_inconsistent_shapes_with_nan;
#[cfg(test)]
mod kernels_run_concurrently;
#[cfg(test)]
mod key;
#[cfg(test)]
mod key_kernel;
#[cfg(test)]
mod key_and_ordering;
#[cfg(test)]
mod key_format_per_class;
#[cfg(test)]
mod key_of;
#[cfg(test)]
mod key_uses_shape_class_of_extent;
#[cfg(test)]
mod keys;
#[cfg(test)]
mod keys_are_not_mixed_and_filter_is_honoured;
#[cfg(test)]
mod keys_differ_by_class_and_architecture;
#[cfg(test)]
mod kind_and_names;
#[cfg(test)]
mod kinds_fn;
#[cfg(test)]
mod kinds_outside_the_offers_are_never_loaded_cpu;
#[cfg(test)]
mod kinds_outside_the_offers_are_never_loaded_subengine;
mod knee_fn;
#[cfg(test)]
mod knee_detects_largest_depth;
#[cfg(test)]
mod knee_needs_three_points;
#[cfg(test)]
mod knee_none_for_flat_or_convex_curves;
#[cfg(test)]
mod knee_tie_prefers_earlier_rank;
#[cfg(test)]
mod kv_roundtrip_is_lossless;
#[cfg(test)]
mod kv_value;
#[cfg(test)]
mod kv_with;
pub mod l2_normalize;
#[cfg(test)]
mod l2_normalize_cases;
#[cfg(test)]
mod l2_unit_norm_and_idempotent;
#[cfg(test)]
mod lane_encoder;
#[cfg(test)]
pub mod lane_fixture;
#[cfg(test)]
mod lane_gpu;
#[cfg(test)]
mod lane_gpu_completion;
#[cfg(test)]
mod lane_gpu_measurer;
#[cfg(test)]
mod lane_kernel;
#[cfg(test)]
mod lane_cfg;
mod lane_config_fn;
#[cfg(test)]
mod lane_creation_error_leaves_nothing_behind;
#[cfg(test)]
mod lane_error_becomes_kernel_error_without_retry;
#[cfg(test)]
mod lane_event_types_are_thread_safe;
#[cfg(test)]
mod lane_factory_and_path_policy;
#[cfg(test)]
mod lane_factory_creates_lanes_with_a_stream_of_the_device;
#[cfg(test)]
mod lane_factory_reports_stream_errors;
#[cfg(test)]
mod lane_is_offered_to_the_next_handle_after_rejection;
mod lane_key;
#[cfg(test)]
mod lane_may_hold_an_event_for_completion_tracking;
#[cfg(test)]
mod lane_presets_and_buffers;
#[cfg(test)]
mod lane_receives_same_item_and_reported_args;
#[cfg(test)]
mod lane_record_event;
#[cfg(test)]
mod lane_resource_errors_are_mapped;
#[cfg(test)]
mod lane_resource_has_one_lane_per_topology_lane_and_runs_claims;
#[cfg(test)]
mod lane_resource_is_send_sync;
#[cfg(test)]
mod lane_resources_get_streams_of_their_own;
#[cfg(test)]
mod lane_state_is_exclusive_and_survives_a_panic;
#[cfg(test)]
mod lane_with;
#[cfg(test)]
mod lane_with_tag;
#[cfg(test)]
mod lane_without_a_stream_is_rejected;
#[cfg(test)]
mod lane_without_stream_counts_the_batch;
#[cfg(test)]
mod lane_work_before_activation_fails_with_not_active;
#[cfg(test)]
mod lanes_and_batches_must_be_positive;
#[cfg(test)]
mod lanes_are_independent;
#[cfg(test)]
mod lanes_of_different_kinds_run_concurrently;
#[cfg(test)]
mod last_chunk_is_never_stopped;
#[cfg(test)]
mod last_completion_returns_true_once;
#[cfg(test)]
mod last_node_is_materialized_and_stores_the_result;
#[cfg(test)]
mod late_callback_after_take_is_harmless_but_notifies;
#[cfg(test)]
mod late_sink_binds_once;
#[cfg(test)]
mod later_completion_not_acked_early;
#[cfg(test)]
mod later_filled_slot_becomes_effective;
#[cfg(test)]
mod later_sets_follow_the_earlier_ones_and_stay_aligned;
#[cfg(test)]
mod latest_handler_wins;
#[cfg(test)]
mod latest_update_replaces_previous;
#[cfg(test)]
mod launch_config_follows_slot_total;
#[cfg(test)]
mod launch_does_not_wait_for_the_kernel;
#[cfg(test)]
mod launch_report_is_copy_and_comparable;
#[cfg(test)]
mod launcher_error_keeps_cause_and_counter;
#[cfg(test)]
mod launcher_is_send_and_sync;
#[cfg(test)]
mod launcher_reports_epoch_but_leaves_quiescence_to_caller;
#[cfg(test)]
mod launches_follow_the_ack_rule;
#[cfg(test)]
mod launches_run_in_order_within_the_lane;
#[cfg(test)]
mod layer_encoder;
#[cfg(test)]
mod layer_projection;
#[cfg(test)]
mod layout_fn;
#[cfg(test)]
mod layout_is_32_bytes_with_fixed_offsets;
#[cfg(test)]
mod layout_is_length_prefixed_little_endian;
#[cfg(test)]
mod lazy_creation_and_idempotence;
#[cfg(test)]
mod lazy_index_file_crosses_batch_boundaries;
#[cfg(test)]
mod lazy_index_file_is_send_sync;
#[cfg(test)]
mod lazy_index_file_reads_decoded_rows;
#[cfg(test)]
mod lazy_index_file_rejects_duplicate_ids_and_legacy_files;
#[cfg(test)]
mod lazy_index_file_reports_binding_failure;
#[cfg(test)]
mod lazy_index_file_resumes_stamps_above_both_maxima;
#[cfg(test)]
mod lazy_index_file_verify_reports_checksum_failure;
#[cfg(test)]
mod lazy_init_starts_once_and_entry_stays_pending;
mod le_u64;
#[cfg(test)]
mod lease_and_held_previous_keep_segment;
#[cfg(test)]
mod lease_counts_and_pins_manifest;
#[cfg(test)]
mod lease_from;
#[cfg(test)]
mod lease_releases_slot_unless_handed_over;
#[cfg(test)]
mod leftover_tmp_files;
#[cfg(test)]
mod legacy_file_lists_every_key_as_missing;
#[cfg(test)]
mod length_prefixes_disambiguate_concatenation;
#[cfg(test)]
mod lengths_empty_and_overflow;
#[cfg(test)]
mod lengths_offsets_and_lookup;
#[cfg(test)]
mod lib_;
mod lib_err;
#[cfg(test)]
mod library_fallback_and_unknown;
pub mod library_kernel_source_fn;
#[cfg(test)]
mod lifecycle_config_fn;
#[cfg(test)]
mod lifecycle_model;
#[cfg(test)]
mod live_lease_blocks_eviction_and_release_refreshes_last_used;
#[cfg(test)]
mod live_leases_and_kernels_in_use_are_not_evicted;
#[cfg(test)]
mod live_reservation_survives_default_ttl;
#[cfg(test)]
mod load;
#[cfg(test)]
mod load_backpressure;
#[cfg(test)]
mod load_tokenizer;
pub mod load_aggregated;
pub mod load_candidates;
#[cfg(test)]
mod load_candidates_visits_exactly_the_set_ascending;
#[cfg(test)]
mod load_candidates_with_empty_set_does_not_touch_index;
#[cfg(test)]
mod load_cpu;
#[cfg(test)]
mod load_encoder;
pub mod load_entry;
#[cfg(test)]
mod load_entry_gives_up_with_first_stamp;
#[cfg(test)]
mod load_entry_missing;
#[cfg(test)]
mod load_entry_missing_during_retry;
#[cfg(test)]
mod load_entry_real_index;
#[cfg(test)]
mod load_entry_retries_once;
#[cfg(test)]
mod load_entry_stable;
mod load_error_cpu;
mod load_error_encoder;
mod load_error_projection;
mod load_error_transformer;
#[cfg(test)]
mod load_exposes_descriptor_values;
#[cfg(test)]
mod load_failure_mapping;
mod load_file;
mod load_header;
mod load_index;
mod load_metadata;
#[cfg(test)]
mod load_model;
mod load_projection;
#[cfg(test)]
mod load_publishes_even_when_the_operation_fails;
#[cfg(test)]
mod load_publishes_the_reported_segments_on_success;
#[cfg(test)]
mod load_reports_unreadable_content;
#[cfg(test)]
mod load_returns_descriptor_class_and_encoder;
#[cfg(test)]
mod load_summaries_error_keeps_earlier_loads;
#[cfg(test)]
mod load_summaries_skips_held_nodes;
#[cfg(test)]
mod load_without_an_index_does_not_call_the_operation;
#[cfg(test)]
mod loaded_encoding;
#[cfg(test)]
mod loaded_index_fn;
#[cfg(test)]
mod loaded_text;
#[cfg(test)]
mod loaded_tokenizer_fn;
#[cfg(test)]
mod loaded_ids;
#[cfg(test)]
mod loaded_with;
#[cfg(test)]
mod loader;
#[cfg(test)]
mod loader_applies_normalization_source;
#[cfg(test)]
mod loader_builds_a_new_encoder_on_every_call;
#[cfg(test)]
mod loader_from_descriptor_reads_real_file_on_load;
#[cfg(test)]
mod loader_from_tokenizer_builds_independent_values;
#[cfg(test)]
mod loader_is_lazy_and_reports_load_errors;
#[cfg(test)]
mod loader_maps_errors_to_display_text;
#[cfg(test)]
mod loader_panic_is_caught_by_the_ticket;
#[cfg(test)]
mod loader_panic_is_treated_as_error;
#[cfg(test)]
mod loader_reports_normalization_source_error;
#[cfg(test)]
mod loader_returns_resolved_and_is_repeatable;
#[cfg(test)]
mod loader_without_external_returns_params;
#[cfg(test)]
mod loader_works_through_registry;
#[cfg(test)]
mod loading_and_backoff_are_never_evicted;
#[cfg(test)]
mod loc;
pub mod locate;
#[cfg(test)]
mod locate_empty_manifest_and_zero_slots;
#[cfg(test)]
mod locate_fixed_segment;
mod locate_hints;
#[cfg(test)]
mod locate_keeps_score_bits;
#[cfg(test)]
mod locate_near_address_limit;
#[cfg(test)]
mod locate_skips_variable_segment_without_binding;
#[cfg(test)]
mod locate_variable_segment;
pub mod lock;
#[cfg(test)]
mod lock_accepts_unsized_contents;
#[cfg(test)]
mod lock_is_not_held_during_index_calls;
#[cfg(test)]
mod lock_recovers_a_poisoned_mutex;
#[cfg(test)]
mod lock_returns_the_guard_of_a_healthy_mutex;
mod lock_slot;
pub mod logical_cores;
#[cfg(test)]
mod long_passes_are_split_into_gapless_slot_ranges;
#[cfg(test)]
mod long_passes_run_once_and_are_never_checked_between;
#[cfg(test)]
mod long_queries_are_cut_to_max_query_len;
#[cfg(test)]
mod lookup_and_get;
#[cfg(test)]
mod lookup_called_once_per_returned_hit_in_rank_order;
mod lookup_model;
#[cfg(target_os = "linux")]
mod lower_priority_background;
#[cfg(not (target_os = "linux"))]
mod lower_priority_background_pool;
#[cfg(test)]
mod lowercase_and_strip_accents_extend_normalizer;
#[cfg(test)]
mod m;
#[cfg(test)]
mod main_model_errors_are_mapped;
#[cfg(test)]
mod main_model_is_loaded_before_the_projection;
#[cfg(test)]
mod make;
#[cfg(test)]
mod make_allocator_consistency;
#[cfg(test)]
mod make_allocator_table;
#[cfg(test)]
mod make_allocators;
mod make_handler;
mod make_meta;
#[cfg(test)]
mod make_room_collects_until_bytes_reach_shortfall;
#[cfg(test)]
mod make_room_counts_deferred_bytes_until_reclaim;
#[cfg(test)]
mod make_room_evicts_just_enough_victims;
#[cfg(test)]
mod make_room_evicts_until_the_need_fits;
#[cfg(test)]
mod make_room_exhausted_changes_nothing;
#[cfg(test)]
mod make_room_is_noop_when_space_is_free;
#[cfg(test)]
mod make_room_with_need_zero_on_full_tier_is_noop;
#[cfg(test)]
mod make_room_without_need_changes_nothing;
#[cfg(test)]
mod make_specs;
#[cfg(test)]
mod make_swap;
#[cfg(test)]
mod make_table_allocator;
#[cfg(test)]
mod malformed_and_absent_entries_are_separated;
#[cfg(test)]
mod managed_index_follows_the_manager;
#[cfg(test)]
mod manager_manager;
#[cfg(test)]
mod manager_residency;
#[cfg(test)]
mod manager_vram;
#[cfg(test)]
mod manager_cfg;
#[cfg(test)]
mod manager_is_send_sync;
#[cfg(test)]
mod manager_loads_nothing_on_construction;
#[cfg(test)]
mod manager_survives_concurrent_mixed_use;
#[cfg(test)]
mod manager_with;
#[cfg(test)]
mod manifest_types_are_send_sync;
#[cfg(test)]
mod many_markers_are_pruned_but_pending_ones_kept;
#[cfg(test)]
mod many_preserves_order_and_duplicates;
mod map_allocator_error;
mod map_load_error;
mod map_model_error;
mod map_projection_error;
#[cfg(test)]
mod map_with;
#[cfg(test)]
mod mapped_access_checks_in_order;
#[cfg(test)]
mod mapped_file_binds_the_advice_slot;
#[cfg(test)]
mod mapped_load;
#[cfg(test)]
mod mapped_without_data_falls_back_to_gather;
#[cfg(test)]
mod mapping_panic_drops_queue_and_locks_recover;
#[cfg(test)]
mod mapping_sees_published_table;
#[cfg(test)]
mod mappings_run_only_in_gap_in_epoch_order;
#[cfg(test)]
mod mark_busy_removes_only_matching_key;
#[cfg(test)]
mod mark_idle_cold_drops_range_even_when_advisor_rejects;
#[cfg(test)]
mod mark_idle_cold_refreshes_on_reuse;
#[cfg(test)]
mod mark_idle_cold_respects_threshold;
#[cfg(test)]
mod mark_replaces_bytes_and_touch_ignores_unknown;
#[cfg(test)]
mod mark_saved_upto_never_lowers;
#[cfg(test)]
mod marker_registered_on_all_segments_and_repeatable;
#[cfg(test)]
mod mask_changes_result_for_valid_keys;
#[cfg(test)]
mod mask_padding_is_finite_and_nonzero_in_all_dtypes;
#[cfg(test)]
mod mask_value_fn;
#[cfg(test)]
mod masked_token_does_not_affect_valid_tokens;
#[cfg(test)]
mod matches_reference_for_sample_input;
#[cfg(test)]
mod materialization_types_are_send_sync;
pub mod materialize;
mod materialize_flag;
#[cfg(test)]
mod matmul_with_zero_inner_dimension_is_zero_matrix;
#[cfg(test)]
mod max_diff_encoder;
#[cfg(test)]
mod max_diff_transformer;
#[cfg(test)]
mod max_matches_last_issued;
#[cfg(test)]
mod max_ranges_exhausted_releases_everything;
pub mod max_sim;
mod max_sim_checked;
#[cfg(test)]
mod max_sim_values_and_errors;
#[cfg(test)]
mod max_similarity_types_are_send_sync;
#[cfg(test)]
mod mean_all_masked_is_zero;
#[cfg(test)]
mod mean_ignores_padding_even_nan;
#[cfg(test)]
mod mean_pooling_matches_reference;
#[cfg(test)]
mod mean_seq_zero;
#[cfg(test)]
mod measure_config_follows_the_calibration_config;
#[cfg(test)]
mod measure_errors_map_to_probe_errors;
#[cfg(test)]
mod measured_calibration;
#[cfg(test)]
mod measured_result;
#[cfg(test)]
mod measured_deviation_is_passed_through_with_the_sequence_lengths;
#[cfg(test)]
mod measurer;
#[cfg(test)]
mod measurer_is_send_sync_cpu;
#[cfg(test)]
mod measurer_is_send_sync_gpu;
pub mod median;
#[cfg(test)]
mod median_basic;
#[cfg(test)]
mod median_odd_and_even;
mod median_of_sorted_result;
mod median_of_sorted_statistics;
#[cfg(test)]
mod mem;
#[cfg(test)]
mod mem_with;
#[cfg(test)]
mod memory_backend_is_object_safe;
#[cfg(test)]
mod memory_query_matches_budget;
mod merge;
#[cfg(test)]
mod merge_combines_partial_results;
#[cfg(test)]
mod merge_keeps_own_k;
#[cfg(test)]
mod merge_rejects_mismatch_and_keeps_state;
mod merge_stamps;
#[cfg(test)]
mod meta_change;
#[cfg(test)]
mod meta_subengine_fn;
#[cfg(test)]
mod meta_carries_the_planned_values;
#[cfg(test)]
mod meta_of;
#[cfg(test)]
mod meta_round_trip_and_conversions;
#[cfg(test)]
mod metadata_entry_is_not_a_tensor;
#[cfg(test)]
mod meter;
pub mod method_name;
#[cfg(test)]
mod method_names;
#[cfg(test)]
mod metric_basics;
pub mod metric_for;
#[cfg(test)]
mod metric_kernel_names;
#[cfg(test)]
mod metrics_basic_statistics;
#[cfg(test)]
mod metrics_empty_is_none;
#[cfg(test)]
mod metrics_single_hit;
mod mib;
#[cfg(test)]
mod min_reader_epoch_without_readers_is_published;
pub mod minimum;
#[cfg(test)]
mod minimum_basic;
#[cfg(test)]
mod mismatch_text;
#[cfg(test)]
mod missed_callback_is_found_by_event_query;
#[cfg(test)]
mod missing_columns_are_data_errors;
#[cfg(test)]
mod missing_compiler_is_unavailable;
#[cfg(test)]
mod missing_file_gives_an_empty_index;
#[cfg(test)]
mod missing_file_is_load_error;
#[cfg(test)]
mod missing_file_is_load_error_with_full_path;
#[cfg(test)]
mod missing_file_is_unavailable;
#[cfg(test)]
mod missing_key_reports_not_present;
#[cfg(test)]
mod missing_model_setup;
#[cfg(test)]
mod missing_offset_skips_slot_without_panic;
#[cfg(test)]
mod missing_pad_token_is_error;
#[cfg(test)]
mod missing_params_fails_without_lookup;
#[cfg(test)]
mod missing_parent_directory_is_unavailable;
#[cfg(test)]
mod missing_path;
#[cfg(test)]
mod missing_projection_tensor_is_reported_by_name;
#[cfg(test)]
mod missing_queue_for_a_gpu_only_step_fails_without_side_effects;
#[cfg(test)]
mod missing_slot_offset_is_skipped;
#[cfg(test)]
mod missing_stamp_on_either_side_falls_through;
mod missing_tensor;
#[cfg(test)]
mod missing_tensor_is_reported_by_name;
#[cfg(test)]
mod missing_tensor_reports_prefixed_name;
#[cfg(test)]
mod missing_weight_is_name_mismatch;
#[cfg(test)]
mod mix;
#[cfg(test)]
mod mixed_dtypes_between_weight_and_bias;
#[cfg(test)]
mod mixed_subscribers_are_independent;
#[cfg(test)]
mod mmap_advisor_all_advice;
mod mock_error;
#[cfg(test)]
mod mock_event_lifecycle;
#[cfg(test)]
mod mock_fail_wakes_waiters;
#[cfg(test)]
mod mock_region;
#[cfg(test)]
mod mode_distinguishes_params;
#[cfg(test)]
mod model_calibration;
#[cfg(test)]
mod model_subengine;
#[cfg(test)]
mod model_cfg;
#[cfg(test)]
mod model_dir_tokenizer;
#[cfg(test)]
mod model_dir_tokenizer_loader;
#[cfg(test)]
mod model_is_always_the_default_model;
#[cfg(test)]
mod model_is_send_sync_static;
mod model_ready;
#[cfg(test)]
mod model_rig_fn;
#[cfg(test)]
mod models;
#[cfg(test)]
mod models_are_loaded_lazily_and_only_once;
#[cfg(test)]
mod models_in_backoff_are_not_evicted;
#[cfg(test)]
mod models_of_one_architecture_do_not_collide;
#[cfg(test)]
mod models_on_one_file_coexist;
#[cfg(test)]
mod models_with;
#[cfg(test)]
mod monotonic_clock_does_not_decrease;
#[cfg(test)]
mod more_concurrent_loads_than_slots_all_succeed;
mod most_precise_combination;
#[cfg(test)]
mod moved_fn;
#[cfg(test)]
mod mtime_comparison_is_exact;
#[cfg(test)]
mod multi;
#[cfg(test)]
mod multi_vector;
#[cfg(test)]
mod multi_vector_builds_with_projection_head;
#[cfg(test)]
mod multi_vector_dimension_must_match_projection_output;
#[cfg(test)]
mod multi_vector_ignores_cls_pooling;
#[cfg(test)]
mod multi_vector_not_validated;
#[cfg(test)]
mod multi_vector_uses_markers_and_pads_only_queries;
#[cfg(test)]
mod multi_vector_without_projection_is_incompatible;
#[cfg(test)]
mod multi_with_markers;
#[cfg(test)]
mod multiple_pins_all_must_drop;
#[cfg(test)]
mod multiple_ranges_and_segments_accumulate;
#[cfg(test)]
mod mutation_requires_recompute;
#[cfg(test)]
mod mv;
#[cfg(test)]
mod n;
#[cfg(test)]
mod naive_dot;
#[cfg(test)]
mod naive_sq_dist;
#[cfg(test)]
mod name_basics;
#[cfg(test)]
mod nan_is_discarded_without_state_change;
#[cfg(test)]
mod nan_last_and_top_k_zero;
#[cfg(test)]
mod nan_scores_are_dropped_in_ranges;
#[cfg(test)]
mod nan_vector_untouched;
mod nanos;
#[cfg(test)]
mod narrow_behavior;
#[cfg(test)]
mod narrow_layout_errors_are_wrapped;
#[cfg(test)]
mod narrow_moves_offset_by_start_stride;
#[cfg(test)]
mod narrow_offset;
#[cfg(test)]
mod narrow_offset_overflow_reports_max;
#[cfg(test)]
mod narrow_to_empty_at_end_is_valid;
#[cfg(test)]
mod narrow_views_address_the_same_bytes;
#[cfg(test)]
mod near_tie_chain_must_be_continuous;
#[cfg(test)]
mod near_tie_is_not_reported;
#[cfg(test)]
mod neg_l2sq;
#[cfg(test)]
mod neg_root_matches_euclidean_definition_and_keeps_order;
#[cfg(test)]
mod neg_root_restores_negative_distance;
#[cfg(test)]
mod negative_zero_ties_with_zero_by_id;
#[cfg(test)]
mod negl2_ref_cpu;
#[cfg(test)]
mod negl2_ref_cpu_subengine;
#[cfg(test)]
mod nested_gap_begin_is_noop_and_gap_end_reopens;
#[cfg(test)]
mod never_pending_is_false;
#[cfg(test)]
mod new_and_load_create_nothing;
#[cfg(test)]
mod new_and_start_create_nothing;
#[cfg(test)]
mod new_arenas_are_zeroed;
#[cfg(test)]
mod new_builds_a_cpu_core_and_loads_nothing;
#[cfg(test)]
mod new_builds_the_core_and_touches_no_device;
#[cfg(test)]
mod new_caller_after_finish_starts_a_new_flight_without_caching;
#[cfg(test)]
mod new_control_is_empty;
#[cfg(test)]
mod new_count_is_zero;
#[cfg(test)]
mod new_counter_is_empty_and_counts_from_one;
#[cfg(test)]
mod new_defaults;
#[cfg(test)]
mod new_generation_key_warms_up_again;
#[cfg(test)]
mod new_gpu_result_during_feed_preempts_lower_stages;
#[cfg(test)]
mod new_has_defaults;
#[cfg(test)]
mod new_in_checks;
#[cfg(test)]
mod new_is_empty;
#[cfg(test)]
mod new_log_engine;
#[cfg(test)]
mod new_log_planner;
#[cfg(test)]
mod new_log_worker;
#[cfg(test)]
mod new_logs_one_debug_record;
#[cfg(test)]
mod new_node_has_given_parts_and_empty_output;
#[cfg(test)]
mod new_overflow_and_empty;
#[cfg(test)]
mod new_rank_mismatch;
#[cfg(test)]
mod new_registry_is_empty_and_default_matches;
#[cfg(test)]
mod new_rejects_invalid_alignment;
#[cfg(test)]
mod new_reports_a_failed_capability_detection;
#[cfg(test)]
mod new_store;
#[cfg(test)]
mod new_task_operation;
#[cfg(test)]
mod new_task_planner;
#[cfg(test)]
mod new_task_task;
#[cfg(test)]
mod new_task_is_enqueued_without_result;
#[cfg(test)]
mod new_validates_arguments;
#[cfg(test)]
mod new_validates_before_it_touches_the_backend;
#[cfg(test)]
mod new_validates_configuration_first_error_wins;
#[cfg(test)]
mod new_with_empty_rest_keeps_the_flag;
#[cfg(test)]
mod new_with_rest_clears_chain_end_flag;
#[cfg(test)]
mod new_writer_is_empty;
#[cfg(test)]
mod new_writes_sentinel_to_root;
#[cfg(test)]
mod new_zero_dim;
#[cfg(test)]
mod next_of;
#[cfg(test)]
mod next_table_is_independent_copy_with_next_epoch;
#[cfg(test)]
mod no_accepted_task_is_lost_during_shutdown;
#[cfg(test)]
mod no_capability_blocks_jit_only;
#[cfg(test)]
mod no_decay_without_records;
#[cfg(test)]
mod no_deviation;
#[cfg(test)]
mod no_idle_report_when_nothing_visited;
#[cfg(test)]
mod no_lazy_init_without_matching_entry;
#[cfg(test)]
mod no_link;
#[cfg(test)]
mod no_log_without_overflow;
#[cfg(test)]
mod no_precision;
#[cfg(test)]
mod no_table_yields_sentinel_args;
#[cfg(test)]
mod no_time;
#[cfg(test)]
mod no_usable_device_is_an_error;
#[cfg(test)]
mod no_warm_up_still_reports_first_launch_as_non_productive;
#[cfg(test)]
mod node;
#[cfg(test)]
mod node_is_send_and_sync;
#[cfg(test)]
mod node_with;
#[cfg(test)]
mod non_contiguous_span_exceeding_region_fails;
#[cfg(test)]
mod non_contiguous_span_uses_strides;
#[cfg(test)]
mod non_final_steps_leave_the_slot_empty;
#[cfg(test)]
mod non_finite_and_negative_times_fail;
#[cfg(test)]
mod non_float_dtype_is_incompatible;
#[cfg(test)]
mod non_float_storage_dtype_is_incompatible;
#[cfg(test)]
mod non_monotonic_geometry_keeps_lists_sorted_and_disjoint;
#[cfg(test)]
mod non_resident_entries_without_a_slot_only_reach_the_index;
#[cfg(test)]
mod non_set_scopes_require_index;
#[cfg(test)]
mod none_pooling_copies_and_counts_padding;
#[cfg(test)]
mod nonzero_mask_values_count_as_valid;
mod norm;
#[cfg(test)]
mod normal_hits_flow;
#[cfg(test)]
mod normal_mode_selects_faster_candidate;
#[cfg(test)]
mod normalization_defaults_to_l2;
mod normalization_from_text;
#[cfg(test)]
mod normalization_none_is_accepted;
#[cfg(test)]
mod normalization_none_unchanged;
mod normalization_text;
mod normalize_device_transfer;
mod normalize_pareto;
#[cfg(test)]
mod normalize_sorts_and_dedups;
#[cfg(test)]
mod normalizer_failure_is_passed_through;
mod not_attached;
#[cfg(test)]
mod not_offered_kinds_are_rejected_or_owned_unregistered;
#[cfg(test)]
mod note;
#[cfg(test)]
mod nothing_is_chosen_for_the_cpu_or_for_unknown_kinds;
#[cfg(test)]
mod nothing_runs_without_gap;
#[cfg(test)]
mod notice;
#[cfg(test)]
mod notifications_added_changed_unchanged;
#[cfg(test)]
mod notifications_use_actual_predecessor_across_gap;
#[cfg(test)]
mod notifier_outlives_pool;
#[cfg(test)]
mod notify_before_first_poll_is_observed;
#[cfg(test)]
mod notify_before_subscribe_is_ignored;
#[cfg(test)]
mod notify_stream_fn;
#[cfg(test)]
mod num_item;
#[cfg(test)]
mod num_queue;
#[cfg(test)]
mod numeric_axes_filtering_and_dedup;
#[cfg(test)]
mod nums;
pub mod off_capability;
#[cfg(test)]
mod off_topk;
#[cfg(test)]
mod offers_are_unchanged_and_without_duplicates;
#[cfg(test)]
mod offers_only_grow_and_keep_early_additions;
#[cfg(test)]
mod offset_overflow_is_out_of_bounds;
#[cfg(test)]
mod offsets;
#[cfg(test)]
mod ok_change;
#[cfg(test)]
mod ok_image;
pub mod on;
#[cfg(test)]
mod one;
#[cfg(test)]
mod one_lane_is_never_used_twice_at_once;
#[cfg(test)]
mod one_primary_context_is_retained_per_device;
pub mod oneshot;
#[cfg(test)]
mod only_f16_and_f32_are_accepted_as_default_dtype;
#[cfg(test)]
mod only_one_caller_wins_the_log_slot;
#[cfg(test)]
mod only_one_kind_means_no_empty_plan;
#[cfg(test)]
mod only_one_of_two_tables_with_same_base_is_published;
#[cfg(test)]
mod only_removed_entries_produce_no_segment;
#[cfg(test)]
mod only_the_first_node_is_built_at_start;
#[cfg(test)]
mod only_the_first_weight_file_is_searched_for_the_projection;
#[cfg(test)]
mod only_the_last_of_three_nodes_completes_the_task;
#[cfg(test)]
mod only_two_axes_and_repeatable;
#[cfg(test)]
mod open_index;
#[cfg(test)]
mod open_index_save;
#[cfg(test)]
mod open_parquet;
#[cfg(test)]
mod open_and_raw_bytes;
mod open_context;
#[cfg(test)]
mod open_err;
#[cfg(test)]
mod open_failures_are_not_cached;
#[cfg(test)]
mod open_gap_during_unwind_does_not_ack_or_double_panic;
mod open_gpu;
mod open_reader;
pub mod operands;
#[cfg(test)]
mod optional_config_fields_use_defaults;
#[cfg(test)]
mod optional_methods_unsupported;
#[cfg(test)]
mod opts;
#[cfg(test)]
mod order_and_length_sensitive;
#[cfg(test)]
mod order_independence;
#[cfg(test)]
mod order_independent_and_bounded_count;
mod ordered_values;
#[cfg(test)]
mod ordering_rules;
#[cfg(test)]
mod orders_by_score_desc_then_offset_asc;
#[cfg(test)]
mod ordinals;
#[cfg(test)]
mod other_errors_become_transfer_with_the_cause_text;
#[cfg(test)]
mod other_keys_are_not_blocked_by_running_warm_up;
#[cfg(test)]
mod other_keys_run_independently;
mod out_of_bounds;
#[cfg(test)]
mod out_of_bounds_read_does_not_call_backend;
#[cfg(test)]
mod out_of_bounds_write_leaves_bytes_untouched;
#[cfg(test)]
mod out_of_range_access_changes_nothing;
#[cfg(test)]
mod outcome_fn;
#[cfg(test)]
mod outcome_merge_keeps_first_abort;
mod outcome_of;
#[cfg(test)]
mod output_dimension_is_not_checked_against_the_descriptor;
#[cfg(test)]
mod output_handle_debug_does_not_need_debug_on_output;
#[cfg(test)]
mod output_handle_follows_the_output_cell;
#[cfg(test)]
mod output_handle_outlives_the_node;
#[cfg(test)]
mod output_length_and_layout;
#[cfg(test)]
mod output_types_are_send_sync;
mod outside;
#[cfg(test)]
mod overflow_is_logged_exactly_once_per_state;
#[cfg(test)]
mod oversized_request_does_not_fit;
#[cfg(test)]
mod oversized_slot_is_rejected;
#[cfg(test)]
mod own_caps;
#[cfg(test)]
mod own_queue_before_shared_oldest_first;
#[cfg(test)]
mod own_queue_is_scanned_before_shared_queue;
#[cfg(test)]
mod owned;
#[cfg(test)]
mod owned_copy_is_independent;
#[cfg(test)]
mod owned_copy_of_offset_view_and_transpose;
#[cfg(test)]
mod owned_copy_of_scalar_and_empty;
#[cfg(test)]
mod owned_lane_is_handled;
#[cfg(test)]
mod owns_tag_follows_the_batch_in_flight;
#[cfg(test)]
mod pack;
#[cfg(test)]
mod pack_alignment_one_is_dense;
#[cfg(test)]
mod pack_empty_vector_takes_a_slot_but_no_space;
#[cfg(test)]
mod pack_entry_exactly_slot_size_fits;
#[cfg(test)]
mod pack_fills_slot_in_order_and_keeps_overflow_payload;
#[cfg(test)]
mod pack_first_entry_too_large_is_exhausted;
#[cfg(test)]
mod pack_only_empty_vectors_has_zero_length;
#[cfg(test)]
mod pack_only_removed_entries_has_no_data;
#[cfg(test)]
mod pack_removed_entry_behind_overflow_is_left_for_next_run;
mod pack_run;
#[cfg(test)]
mod pack_skips_removed_entries_without_space;
#[cfg(test)]
mod pack_zero_fills_padding_of_reused_slot;
#[cfg(test)]
mod pad_token_priority;
pub mod padded_len;
#[cfg(test)]
mod padded_len_examples;
#[cfg(test)]
mod padded_query_positions_stay_attended_in_batches;
#[cfg(test)]
mod pairs;
#[cfg(test)]
mod panic_in_run_once_keeps_worker_alive;
#[cfg(test)]
mod panic_in_start_propagates_and_cancels;
#[cfg(test)]
mod panic_is_caught_and_worker_survives;
pub mod panic_payload_text;
mod panic_text;
#[cfg(test)]
mod panicking_run_surfaces_on_future_and_frees_key;
#[cfg(test)]
mod panicking_warm_up_releases_waiting_launches;
#[cfg(test)]
mod panics_become_errors_and_do_not_wedge;
#[cfg(test)]
mod parallel_allocate_respects_budget;
#[cfg(test)]
mod parallel_apply_and_gap_apply_each_mapping_once;
#[cfg(test)]
mod parallel_builds_share_one_descriptor;
#[cfg(test)]
mod parallel_callers_are_serialized_cpu;
#[cfg(test)]
mod parallel_callers_are_serialized_gpu;
#[cfg(test)]
mod parallel_compiles_of_one_file_name_do_not_clash;
#[cfg(test)]
mod parallel_group_claims_are_disjoint;
#[cfg(test)]
mod parallel_launches_over_different_keys;
#[cfg(test)]
mod parallel_publish_has_one_winner_per_epoch;
#[cfg(test)]
mod parallel_reclaim_frees_each_entry_once;
#[cfg(test)]
mod parallel_release_succeeds_once;
#[cfg(test)]
mod parallel_single_claims_are_disjoint;
#[cfg(test)]
mod parallel_writers_strictly_monotonic;
#[cfg(test)]
mod param_layout;
#[cfg(test)]
mod params;
#[cfg(test)]
mod params_driver;
#[cfg(test)]
mod params_engine;
#[cfg(test)]
mod params_similarity;
#[cfg(test)]
mod params_similarity_report;
#[cfg(test)]
mod params_defaults_and_builders;
#[cfg(test)]
mod params_with_priority;
mod parent_dir;
pub mod pareto_front;
pub mod pareto_front_pairs;
mod pareto_winners;
#[cfg(test)]
mod park;
#[cfg(test)]
mod parquet_bytes;
#[cfg(test)]
mod parquet_decoder_is_send_sync;
mod parse_entry;
#[cfg(test)]
mod parse_errors;
mod parse_hidden_act;
#[cfg(test)]
mod parse_trims_pairs_and_splits_at_first_equals;
mod parse_u64;
#[cfg(test)]
mod partial;
#[cfg(test)]
mod partial_then_resume;
#[cfg(test)]
mod partials_resume_behind_processed_bytes;
#[cfg(test)]
mod parts_equal_struct_variant;
mod path_component;
#[cfg(test)]
mod path_for_encodes_model_id;
mod path_id;
#[cfg(test)]
mod paths_not_offered;
#[cfg(test)]
mod pattern;
#[cfg(test)]
mod payload;
#[cfg(test)]
mod payload_and_invalid_slot;
#[cfg(test)]
mod payload_checksums_fn;
#[cfg(test)]
mod payload_checksums_use_the_entry_checksum;
#[cfg(test)]
mod payload_follows_the_chain_wiring;
#[cfg(test)]
mod payload_text_covers_str_and_string;
#[cfg(test)]
mod pending_and_run_gap_do_not_wait_for_ensure;
#[cfg(test)]
mod pending_first_kinds;
#[cfg(test)]
mod pending_flag_clones_share_state;
#[cfg(test)]
mod pending_lane_is_not_reported_until_finished;
#[cfg(test)]
mod pending_lane_stays_tracked;
#[cfg(test)]
mod pending_marker_holds_region_until_complete;
#[cfg(test)]
mod pending_on_lane_without_stream_collects_with_error;
#[cfg(test)]
mod pending_reflects_backend;
#[cfg(test)]
mod pending_region_blocks_free_and_refree;
#[cfg(test)]
mod pending_segments_are_published_before_room_is_made;
#[cfg(test)]
mod pending_space_is_not_reused;
#[cfg(test)]
mod pending_without_tracker_is_finished_inline;
#[cfg(test)]
mod persistent_is_rejected_without_side_effects;
#[cfg(test)]
mod persistent_progress_is_monotonic_and_clamped;
#[cfg(test)]
mod persistent_run_finishes_without_event;
#[cfg(test)]
mod persistent_torn_read_yields_only_old_or_new_elements;
#[cfg(test)]
mod picks_closest_and_ties_to_more_precise;
#[cfg(test)]
mod pin_increments_and_drop_decrements;
#[cfg(test)]
mod pin_requires_tracked_key;
#[cfg(test)]
mod pin_survives_touch_and_blocks_all_eviction_paths;
#[cfg(test)]
mod pinned;
#[cfg(test)]
mod pinned_buffers_are_zeroed_and_sized;
#[cfg(test)]
mod pinned_content_matches_epoch_under_concurrent_publish_and_reclaim;
#[cfg(test)]
mod pinned_ring_slots_hold_zeroed_writable_payload;
mod place;
#[cfg(test)]
mod place_step_places_and_announces_without_activating;
#[cfg(test)]
mod placed_results_become_resident_with_the_stamp_of_their_write;
#[cfg(test)]
mod plain_cpu;
#[cfg(test)]
mod plain_encoder;
#[cfg(test)]
mod plain_drop_keeps_last_used;
#[cfg(test)]
mod plain_model_builds_without_projection;
mod plan_expander;
pub mod plan_scoring;
#[cfg(test)]
mod plan_adjacent_ranges_is_dense_over_span;
#[cfg(test)]
mod plan_below_half_coverage_is_scattered;
#[cfg(test)]
mod plan_combines_both_mappings;
#[cfg(test)]
mod plan_counts_overlaps_once;
mod plan_direct;
#[cfg(test)]
mod plan_err;
#[cfg(test)]
mod plan_follows_the_pass_time;
#[cfg(test)]
mod plan_half_coverage_is_dense;
mod plan_hints;
pub mod plan_loads;
#[cfg(test)]
mod plan_omits_resident_entries_in_gather_and_direct_map;
#[cfg(test)]
mod plan_omits_resident_segments;
#[cfg(test)]
mod plan_single_range_is_dense;
#[cfg(test)]
mod plan_without_ranges_is_none;
#[cfg(test)]
mod plan_without_resident_state_matches_plan_loads;
#[cfg(test)]
mod planned_chain_is_released_step_by_step;
#[cfg(test)]
mod planned_operation_fn;
#[cfg(test)]
mod planned_operation_provides_both_traits;
#[cfg(test)]
mod planned_victim_of_other_tier_is_not_evicted;
#[cfg(test)]
mod planned_victim_pinned_meanwhile_is_neither_evicted_nor_skipped;
#[cfg(test)]
mod planned_victim_removed_meanwhile_is_ignored;
#[cfg(test)]
mod planner_configuration_errors_are_wrapped;
#[cfg(test)]
mod planner_types_are_thread_safe;
#[cfg(test)]
mod planning_is_deterministic_and_covers_every_entry_once;
#[cfg(test)]
mod planning_saturates;
#[cfg(test)]
mod plans_are_kept_per_combination_and_query_count;
#[cfg(test)]
mod pn_embedding;
#[cfg(test)]
mod pn_pooling;
#[cfg(test)]
mod pointer_wrap_is_overflow_and_valid_len_stays_bounded;
#[cfg(test)]
mod poisoned_index_lock_is_recovered;
#[cfg(test)]
mod poisoned_lock_is_recovered_allocator;
#[cfg(test)]
mod poisoned_lock_is_recovered_backpressure;
#[cfg(test)]
mod poisoned_lock_is_recovered_load;
#[cfg(test)]
mod poisoned_lock_is_recovered_segment;
#[cfg(test)]
mod poisoned_lock_is_reused;
#[cfg(test)]
mod poisoned_locks_are_recovered;
#[cfg(test)]
mod poisoned_locks_are_taken_over_communication;
#[cfg(test)]
mod poisoned_locks_are_taken_over_eviction;
#[cfg(test)]
mod poisoned_payload_is_recovered;
#[cfg(test)]
mod poisoned_seen_lock_is_taken_over;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod policy_defaults_eviction;
#[cfg(test)]
mod policy_defaults_load;
#[cfg(test)]
mod poll_without_gap;
#[cfg(test)]
mod pool_and_future_are_send;
mod pooling_from_text;
mod pooling_text;
#[cfg(test)]
mod pooling_types_are_send_sync;
#[cfg(test)]
mod populate_mixed;
pub mod positions;
#[cfg(test)]
mod positions_edge_cases;
#[cfg(test)]
mod pr_consistency;
#[cfg(test)]
mod pr_index;
#[cfg(test)]
mod pr_reference;
#[cfg(test)]
mod pre_epoch_times_do_not_panic;
#[cfg(test)]
mod precheck_order_and_no_side_effects;
pub mod precision_capabilities;
#[cfg(test)]
mod precision_maps_to_dtype;
mod precision_rank;
#[cfg(test)]
mod precision_resolution;
#[cfg(test)]
mod precision_selects_the_document_dtype;
#[cfg(test)]
mod precisions_without_kernel_are_errors;
#[cfg(test)]
mod predicate_panic_keeps_item_pending;
#[cfg(test)]
mod preemption_stops_indexing_only;
pub mod prefetch;
#[cfg(test)]
mod prefetch_is_will_need;
#[cfg(test)]
mod prefix;
#[cfg(test)]
mod prefix_empty_matches_everything_and_long_matches_nothing;
#[cfg(test)]
mod prefix_full_length_is_single_id;
#[cfg(test)]
mod prefix_multi_byte;
#[cfg(test)]
mod prefix_requires_declared_method;
#[cfg(test)]
mod prefix_schema_keeps_pad_tokens_in_text;
#[cfg(test)]
mod prefix_schema_prepends_mode_prefix_and_keeps_tokens;
#[cfg(test)]
mod prefix_schema_prepends_prefix_by_mode;
#[cfg(test)]
mod prefix_schema_uses_general_truncation_only;
#[cfg(test)]
mod prefix_schema_with_empty_prefix_and_empty_text;
mod prefix_set;
#[cfg(test)]
mod prefix_single_byte;
#[cfg(test)]
mod prefix_top_byte_includes_u64_max;
mod preflight;
#[cfg(test)]
mod preflight_ignores_other_axes;
#[cfg(test)]
mod preflight_reports_the_first_failure;
mod prelude;
#[cfg(test)]
mod preprocessing_uses_the_model_normalizer;
#[cfg(test)]
mod pressure_counts_deferred_bytes_until_reclaim;
#[cfg(test)]
mod pressure_evicts_lowest_priority_until_low_watermark;
#[cfg(test)]
mod pressure_floor_is_monotonic;
#[cfg(test)]
mod pressure_is_best_effort_when_entries_are_not_eligible;
#[cfg(test)]
mod pressure_requires_strictly_more_than_high;
#[cfg(test)]
mod pressure_respects_policy_marks;
#[cfg(test)]
mod pressure_with_zero_usable_evicts_everything_eligible;
mod probe_error_fn;
#[cfg(test)]
mod probe_scales_to_the_window;
#[cfg(test)]
mod probe_scales_to_the_window_with_one_flush_per_probe;
#[cfg(test)]
mod probe_without_batch_axis_uses_the_default_query_count;
mod process_write;
#[cfg(test)]
mod processed_equal_to_input_gives_empty_input;
#[cfg(test)]
mod processing_error_is_distributed_once;
mod product;
#[cfg(test)]
mod prof;
#[cfg(test)]
mod profile;
#[cfg(test)]
mod progress_errors;
#[cfg(test)]
mod projection_fn;
#[cfg(test)]
mod projection_changes_output_dim;
#[cfg(test)]
mod projection_input_must_match_model_dimension;
#[cfg(test)]
mod projection_tensor_must_be_rank_two;
#[cfg(test)]
mod projection_without_pooling_in_f16_and_offset;
#[cfg(test)]
mod projection_without_weight_files_is_a_load_error;
#[cfg(test)]
mod provider_kernels_count_as_in_use_until_dropped;
#[cfg(test)]
mod provider_returns_cpu_kernels_and_ignores_the_variant;
mod prune_resident;
#[cfg(test)]
mod ptx_image_contains_the_entry;
#[cfg(test)]
mod ptx_loads_and_resolves_the_entry;
#[cfg(test)]
mod ptx_rejected_falls_back_to_cubin_for_real_cc;
#[cfg(test)]
mod public_types_are_send_sync;
#[cfg(test)]
mod publish;
#[cfg(test)]
mod publish_allows_generation_gap;
#[cfg(test)]
mod publish_assigns_ascending_ids_and_queues_the_binds;
#[cfg(test)]
mod publish_error_after_a_successful_operation_is_returned;
#[cfg(test)]
mod publish_error_does_not_hide_the_operation_error;
#[cfg(test)]
mod publish_failure_aborts_and_restores_entry;
#[cfg(test)]
mod publish_initial;
#[cfg(test)]
mod publish_map_retries_after_stale_mapping;
#[cfg(test)]
mod publish_map_stops_when_segment_already_gone;
#[cfg(test)]
mod publish_n;
#[cfg(test)]
mod publish_pending_of_an_empty_queue_is_zero;
#[cfg(test)]
mod publish_pending_publishes_in_queue_order_once;
#[cfg(test)]
mod publish_ready_drops_stale_and_continues;
#[cfg(test)]
mod publish_ready_releases_previous_segments;
#[cfg(test)]
mod publish_ready_stops_on_failed_event_and_retries;
#[cfg(test)]
mod publish_rejects_stale_and_equal;
#[cfg(test)]
mod publish_replaces_and_returns_previous;
#[cfg(test)]
mod publish_specs;
#[cfg(test)]
mod publish_survives_poisoned_locks;
#[cfg(test)]
mod publish_without_subscribers_succeeds;
#[cfg(test)]
mod publisher;
mod push_annotated;
#[cfg(test)]
mod push_does_not_touch_state;
mod push_element;
#[cfg(test)]
mod push_reports_admission_and_displacement;
mod push_unique;
mod put_calibration;
#[cfg(test)]
mod put_subengine;
#[cfg(test)]
mod q;
#[cfg(test)]
mod quantize;
#[cfg(test)]
mod queries;
pub mod query_count;
#[cfg(test)]
mod query_count_from_combo;
pub mod query_count_from_value;
#[cfg(test)]
mod query_count_rules;
#[cfg(test)]
mod query_error;
#[cfg(test)]
mod query_is_padded_even_when_general_truncation_is_shorter;
#[cfg(test)]
mod query_is_padded_with_mask_token_to_fixed_length;
#[cfg(test)]
mod query_keeps_data_unchanged;
#[cfg(test)]
mod query_longer_than_limit_is_cut_and_keeps_final_special_token;
#[cfg(test)]
mod query_padding_applies_after_truncation_up_to_query_len;
#[cfg(test)]
mod query_padding_equal_length_is_unchanged;
#[cfg(test)]
mod query_single_token;
#[cfg(test)]
mod query_validation_order;
#[cfg(test)]
mod query_with_exact_length_is_unchanged;
#[cfg(test)]
mod queue_capabilities_must_satisfy_the_requirements;
#[cfg(test)]
mod queue_drop_abandons_pending;
#[cfg(test)]
mod queue_endpoints_are_not_clone;
#[cfg(test)]
mod queue_endpoints_are_send;
#[cfg(test)]
mod queue_full_and_cancel_frees_slot;
#[cfg(test)]
mod queue_keeps_order_and_is_shared_between_clones;
mod queue_slot;
#[cfg(test)]
mod queued;
#[cfg(test)]
mod queued_updates_of_a_released_segment_fail_harmlessly;
#[cfg(test)]
mod queues_fn;
#[cfg(test)]
mod queues_are_independent;
#[cfg(test)]
mod quick_calibration;
#[cfg(test)]
mod quiescent_reader_counts_as_published;
#[cfg(test)]
mod quiescent_reader_does_not_block_reclaim;
#[cfg(test)]
mod r;
#[cfg(test)]
mod racy_boundaries;
#[cfg(test)]
mod racy_diagnostic_names_values;
#[cfg(test)]
mod racy_underflow_is_not_racy;
#[cfg(test)]
mod racy_uses_later_of_mtime_and_ctime;
#[cfg(test)]
mod racy_window_is_two_seconds;
#[cfg(test)]
mod ram;
#[cfg(test)]
mod ram_data_shapes;
#[cfg(test)]
mod ram_source_counts_and_unknown_segment;
#[cfg(test)]
mod ram_source_empty_segment;
#[cfg(test)]
mod ram_source_insert_rejects_bad_length_without_effect;
#[cfg(test)]
mod ram_source_insert_replaces_segment;
#[cfg(test)]
mod ram_source_new_rejects_zero_dim;
#[cfg(test)]
mod ram_source_offsets_are_prefix_sums_of_bytes;
#[cfg(test)]
mod ram_source_usable_as_trait_object_across_threads;
#[cfg(test)]
mod ram_source_vectors;
#[cfg(test)]
mod ramp_fn;
#[cfg(test)]
mod random_doc;
#[cfg(test)]
mod range;
#[cfg(test)]
mod range_empty_and_reversed_yield_empty;
#[cfg(test)]
mod range_is_half_open_and_unfiltered;
#[cfg(test)]
mod range_requires_declared_method;
#[cfg(test)]
mod rank_mismatch_reports_reference_rank;
mod rank_order_similarity;
mod rank_order_similarity_report;
#[cfg(test)]
mod rank_zero_span_is_element_size;
#[cfg(test)]
mod ranking_ties_stale_and_dimension;
#[cfg(test)]
mod rare_above_limit_falls_back_to_regular_planning;
#[cfg(test)]
mod rare_small_set_is_direct_map;
#[cfg(test)]
mod raw;
#[cfg(test)]
mod raw_file;
mod read_gpu;
mod read_planner;
#[cfg(test)]
mod read_all;
pub mod read_blocking;
#[cfg(test)]
mod read_blocking_panic_is_error;
#[cfg(test)]
mod read_blocking_runs_off_thread_and_returns_value;
mod read_config;
#[cfg(test)]
mod read_direct_reads_on_calling_thread;
#[cfg(test)]
mod read_direct_without_index_is_none;
#[cfg(test)]
mod read_entries_dense_pattern_hints_span_sequentially;
#[cfg(test)]
mod read_entries_empty_is_ok_even_when_not_attached;
#[cfg(test)]
mod read_entries_keeps_order_duplicates_and_missing;
#[cfg(test)]
mod read_entries_not_attached_fails;
#[cfg(test)]
mod read_entries_panicking_task_reports_abort;
#[cfg(test)]
mod read_entries_scattered_pattern_hints_each_range_randomly;
#[cfg(test)]
mod read_entries_without_ranges_sets_no_hint;
#[cfg(test)]
mod read_entry_copies_payload;
#[cfg(test)]
mod read_entry_hints_will_need_and_tracks;
#[cfg(test)]
mod read_entry_ignores_empty_hint;
#[cfg(test)]
mod read_entry_missing_is_empty_not_error;
#[cfg(test)]
mod read_entry_not_attached_fails;
#[cfg(test)]
mod read_entry_panicking_task_reports_abort;
#[cfg(test)]
mod read_entry_survives_advisor_failure;
#[cfg(test)]
mod read_event;
#[cfg(test)]
mod read_info_converts_schema_version;
#[cfg(test)]
mod read_info_for_zero_rows;
#[cfg(test)]
mod read_info_reports_counts;
mod read_pairs;
mod read_tokenizer;
mod read_u32;
mod read_u64_meta;
mod read_u64_table;
pub mod read_with_advice;
#[cfg(test)]
mod read_with_advice_default_and_order;
#[cfg(test)]
mod read_with_advice_runs_despite_failures_and_none;
#[cfg(test)]
mod read_your_writes_through_clone;
#[cfg(test)]
mod readback_error_defers_and_recovers_in_order;
#[cfg(test)]
mod reader;
mod reader_error;
#[cfg(test)]
mod reader_matches_slice_hash_across_blocks;
#[cfg(test)]
mod reader_propagates_other_errors;
#[cfg(test)]
mod reader_retries_on_interrupted;
#[cfg(test)]
mod reader_sees_only_old_or_new;
#[cfg(test)]
mod readers_see_an_entry_while_it_is_updated;
#[cfg(test)]
mod real;
#[cfg(test)]
mod real_encoder;
#[cfg(test)]
mod real_file_round_trip;
#[cfg(test)]
mod real_file_with_damaged_checksum_stays_detectable;
#[cfg(test)]
mod real_launch_f16;
#[cfg(test)]
mod real_launch_f32;
#[cfg(test)]
mod real_launch_model_dim_f16;
#[cfg(test)]
mod real_launch_model_dim_f32;
#[cfg(test)]
mod real_launch_odd_dim_f16;
#[cfg(test)]
mod real_manager;
#[cfg(test)]
mod real_model_is_ready;
#[cfg(test)]
mod real_store;
#[cfg(test)]
mod real_subengine;
#[cfg(test)]
mod reap_drops_entry_for_invalid_region_without_counting;
#[cfg(test)]
mod reason;
#[cfg(test)]
mod reason_and_error_display;
#[cfg(test)]
mod reason_of;
#[cfg(test)]
mod reasons;
#[cfg(test)]
mod rebuild_creates_reservations_and_leaves_old_writer_untouched;
#[cfg(test)]
mod rebuild_drops_replaced_table_and_keeps_centroids;
#[cfg(test)]
mod rebuild_forces_sweep_ignoring_interval;
#[cfg(test)]
mod rebuild_rejects_mismatching_targets;
#[cfg(test)]
mod rebuild_requires_no_pending_commits;
#[cfg(test)]
mod reclaim_drops_entries_of_unknown_arena;
#[cfg(test)]
mod reclaim_drops_entries_whose_release_fails;
#[cfg(test)]
mod reclaim_drops_stale_entries_without_counting_them;
#[cfg(test)]
mod reclaim_keeps_blocked_entries_and_orders_by_retirement;
#[cfg(test)]
mod reclaim_respects_min_reader_epoch_of_active_readers;
#[cfg(test)]
mod reclaim_respects_up_to_and_is_idempotent;
#[cfg(test)]
mod reclaim_without_entries_returns_zero;
#[cfg(test)]
mod reconcile_acknowledges_signal;
#[cfg(test)]
mod reconcile_classifies_entries;
#[cfg(test)]
mod reconcile_echo_suppression;
#[cfg(test)]
mod reconcile_empty_directory_is_clean;
#[cfg(test)]
mod reconcile_forwards_to_active_backend;
#[cfg(test)]
mod reconcile_iteration_publishes_and_returns_the_value;
#[cfg(test)]
mod reconcile_iteration_returns_the_operation_error_and_does_not_retry;
#[cfg(test)]
mod reconcile_iteration_returns_the_publish_error;
#[cfg(test)]
mod reconcile_none_when_index_dropped;
#[cfg(test)]
mod reconcile_ordering_and_disjointness;
#[cfg(test)]
mod reconcile_stale_stamp_in_index_reloads;
#[cfg(test)]
mod reconcile_without_backend_does_not_activate;
#[cfg(test)]
mod reconciler_holds_index_weakly;
#[cfg(test)]
mod record_calibration;
#[cfg(test)]
mod record_change;
pub mod record_from_report;
mod record_path;
#[cfg(test)]
mod reduce_keeps_unknown_axes_and_removes_unsupported_values;
#[cfg(test)]
mod reduce_removes_empty_axis_and_never_adds;
pub mod reduce_to_kernels;
#[cfg(test)]
mod reduced_precision_returns_f32_vectors;
#[cfg(test)]
mod ref_bf16;
#[cfg(test)]
mod ref_f16;
#[cfg(test)]
mod reference;
#[cfg(test)]
mod reference_cache_computes_once_per_query_count;
#[cfg(test)]
mod reference_fnv;
#[cfg(test)]
pub mod reference_index_fn;
#[cfg(test)]
mod reference_input;
#[cfg(test)]
mod reference_is_cached_per_query_count;
#[cfg(test)]
mod reference_matches_new;
#[cfg(test)]
mod reference_probe;
#[cfg(test)]
mod reference_sets;
#[cfg(test)]
mod reference_shapes_and_limits;
#[cfg(test)]
mod region_communication;
#[cfg(test)]
mod region_device;
#[cfg(test)]
mod region_encoder;
#[cfg(test)]
mod region_hit;
#[cfg(test)]
mod region_kernel;
#[cfg(test)]
mod region_library;
#[cfg(test)]
mod region_manifest;
#[cfg(test)]
mod region_max;
#[cfg(test)]
mod region_memory;
#[cfg(test)]
mod region_segment;
#[cfg(test)]
mod region_slot;
#[cfg(test)]
mod region_weight;
#[cfg(test)]
mod region_len_and_is_empty;
#[cfg(test)]
mod region_order_is_significant;
#[cfg(test)]
mod region_wraps_the_handle_unchanged_and_uses_its_length_as_capacity;
#[cfg(test)]
mod register_accepts_each_kind_once_on_empty_registry;
#[cfg(test)]
mod register_adds_two_sources_and_rejects_a_second_call;
pub mod register_gpu_kernels;
#[cfg(test)]
mod register_is_lazy;
#[cfg(test)]
mod register_model_loads_nothing_and_rejects_duplicates;
#[cfg(test)]
mod register_registers_requests_and_evicts;
#[cfg(test)]
mod register_rejects_duplicate;
#[cfg(test)]
mod register_rejects_duplicates_and_keeps_state;
#[cfg(test)]
mod register_rejects_invalid_spec;
pub mod register_resource;
pub mod register_score_kernels;
#[cfg(test)]
mod register_starts_uninitialized_and_loads_nothing;
#[cfg(test)]
mod register_twice_is_rejected;
pub mod register_write_kernel;
#[cfg(test)]
mod register_write_kernel_rejects_a_second_registration;
#[cfg(test)]
mod registered;
#[cfg(test)]
mod registered_lanes_are_the_cores_lanes;
#[cfg(test)]
mod registered_reader_starts_quiescent_at_published_epoch;
#[cfg(test)]
mod registration_does_not_call_the_factory;
#[cfg(test)]
mod registration_returns_replaced_factory;
#[cfg(test)]
mod registrations_outlive_the_core;
#[cfg(test)]
mod registry_fn;
#[cfg(test)]
mod registry_cpu;
#[cfg(test)]
mod registry_load;
#[cfg(test)]
mod registry_planner;
#[cfg(test)]
mod registry_subengine_test;
#[cfg(test)]
mod registry_is_shareable_across_threads;
#[cfg(test)]
mod registry_with;
#[cfg(test)]
mod registry_with_custom;
#[cfg(test)]
mod regular_never_direct_maps;
#[cfg(test)]
mod rejection_does_not_touch_unknown_reader;
#[cfg(test)]
mod rejects_capabilities_beyond_the_reference;
#[cfg(test)]
mod rejects_empty_name;
#[cfg(test)]
mod rejects_foreign_and_duplicate_lanes;
#[cfg(test)]
mod rejects_invalid_inputs;
#[cfg(test)]
mod rejects_shared_and_mismatching_own_queue;
#[cfg(test)]
mod rejects_shared_beyond_own;
pub mod relative_error;
#[cfg(test)]
mod release_acquire_message_passing;
#[cfg(test)]
mod release_acquire_publishes_structure;
mod release_all;
mod release_block;
#[cfg(test)]
mod release_channel_sees_reduced_count;
#[cfg(test)]
mod release_failure_does_not_change_the_error;
#[cfg(test)]
mod release_of_foreign_segment_is_stale;
#[cfg(test)]
mod release_of_pruned_segment_is_stale;
#[cfg(test)]
mod release_or_ignore_and_resolve;
#[cfg(test)]
mod release_removes_the_segment_everywhere;
#[cfg(test)]
mod release_rules;
#[cfg(test)]
mod reload_into_another_segment_hides_the_old_slot_in_the_gap;
#[cfg(test)]
mod remaining_is_bounded_by_budget;
#[cfg(test)]
mod remarking_moves_segment_to_newest_position;
#[cfg(test)]
mod remove_behaviour;
#[cfg(test)]
mod remove_hits_first_occurrence_and_keeps_order;
#[cfg(test)]
mod remove_of_missing_entry_changes_nothing;
#[cfg(test)]
mod remove_only_stops_tracking;
mod remove_temp;
#[cfg(test)]
mod remove_works;
#[cfg(test)]
mod rename_failure_removes_temp_and_keeps_target;
#[cfg(all(test, debug_assertions))]
mod repeated_chain_end_panics_in_debug_builds;
#[cfg(all(test, not (debug_assertions)))]
mod repeated_chain_end_reports_already_completed;
#[cfg(test)]
mod repeated_handler_calls_build_equivalent_nodes;
#[cfg(test)]
mod replace_and_reinsert_get_new_stamps;
#[cfg(test)]
mod replace_hits_first_occurrence_in_place;
#[cfg(test)]
mod replace_rest_returns_old_rest_and_updates_flag;
#[cfg(test)]
mod replacement_budget_math;
#[cfg(test)]
mod replacement_by_copy_and_reclaim;
#[cfg(test)]
mod repo_default_matches_dir_default;
#[cfg(test)]
mod report;
#[cfg(test)]
mod report_conversion_collects_annotations;
#[cfg(test)]
mod report_conversion_flags_unstable_in_verification_and_full;
#[cfg(test)]
mod report_counts_all_counters;
#[cfg(test)]
mod report_epoch_is_monotonic_and_bounded;
#[cfg(test)]
mod report_equals_its_clone_and_carries_params;
#[cfg(test)]
mod report_failure_enters_backoff_and_keeps_leases_valid;
#[cfg(test)]
mod report_failure_from_uninitialized_is_allowed;
#[cfg(test)]
mod report_is_deterministic;
#[cfg(test)]
mod report_metrics_follow_returned_hits_only;
#[cfg(test)]
mod report_of;
#[cfg(test)]
mod report_tracks_capacity_and_throughput;
#[cfg(test)]
mod report_without_front_yields_no_profiles;
#[cfg(test)]
mod reported_segments_are_closed_until_published;
#[cfg(test)]
mod reqs;
#[cfg(test)]
mod request_calibration;
#[cfg(test)]
mod request_cpu;
#[cfg(test)]
mod request_load;
#[cfg(test)]
mod request_nvcc;
#[cfg(test)]
mod request_init_refreshes_last_used;
#[cfg(test)]
mod request_uses_target_arch;
mod requested_model;
#[cfg(test)]
mod requested_sources;
pub mod require_bf16_compute;
pub mod require_tensor_core_path;
mod required;
#[cfg(test)]
mod required_fields_are_checked_in_order;
mod required_size;
#[cfg(test)]
mod requirement_types_are_send_sync;
#[cfg(test)]
mod requirements_fn;
mod requirements_expander;
#[cfg(test)]
mod requirements_that_accept_both_keep_fp16;
#[cfg(test)]
mod rerank_and_task_result;
pub mod rerank_job;
#[cfg(test)]
mod rerank_job_keeps_stale_hits_and_handles_empty_report;
#[cfg(test)]
mod rerank_job_matches_params_rerank;
#[cfg(test)]
mod reservation_fn;
#[cfg(test)]
mod reserve_assigns_ascending_unique_slots_and_stays_invisible;
#[cfg(test)]
mod reserve_error_order_and_no_side_effects;
#[cfg(test)]
mod reserve_is_never_granted;
#[cfg(test)]
mod reserve_sweeps_expired_reservations;
#[cfg(test)]
mod reset_makes_region_wait_again;
#[cfg(test)]
mod reset_restores_the_initial_state;
#[cfg(test)]
mod residency;
#[cfg(test)]
mod residency_error_displays_its_text;
#[cfg(test)]
mod residency_follows_compiled_slots;
#[cfg(test)]
mod residency_follows_live_kernels;
#[cfg(test)]
mod resident_entries_are_not_copied_again;
#[cfg(test)]
mod resident_entries_are_not_loaded_again;
#[cfg(test)]
mod resident_entries_get_the_stamp_of_their_write;
#[cfg(test)]
mod resolve_calibrated_starts_nothing;
#[cfg(test)]
mod resolve_does_not_enable_steps_missing_from_params;
pub mod resolve_hits;
#[cfg(test)]
mod resolve_hits_counts_both_stages;
#[cfg(test)]
mod resolve_is_deterministic_and_idempotent;
pub mod resolve_location;
#[cfg(test)]
mod resolve_location_cases;
#[cfg(test)]
mod resolve_location_picks_first_segment_of_generation;
#[cfg(test)]
mod resolve_missing_follows_policy_and_writes_nothing;
pub mod resolve_normalization;
#[cfg(test)]
mod resolve_removes_all_when_all_declared;
#[cfg(test)]
mod resolve_removes_declared_lowercase;
#[cfg(test)]
mod resolve_removes_declared_strip_accents;
#[cfg(test)]
mod resolve_removes_declared_unicode_form;
#[cfg(test)]
mod resolve_stale_recalibrates_in_background;
mod resolve_union;
#[cfg(test)]
mod resolve_unreadable_file_is_missing;
mod resolve_with_binding;
#[cfg(test)]
mod resolve_without_external_equals_params;
#[cfg(test)]
mod resolver;
#[cfg(test)]
mod resolvers_reject_foreign_scopes_regardless_of_index;
#[cfg(test)]
mod resolvers_report_kind_and_method;
#[cfg(test)]
mod resource_carries_key_cost_and_loads_nothing;
#[cfg(test)]
mod resource_for_unknown_architecture_fails_only_on_load;
#[cfg(test)]
mod resource_loads_through_the_lifecycle_registry;
#[cfg(test)]
mod resource_registration;
#[cfg(test)]
mod resource_status_reports_available_and_loaded;
#[cfg(test)]
mod result;
#[cfg(test)]
mod result_keeps_input_order_and_accepts_owned_strings;
#[cfg(test)]
mod result_lifecycle;
#[cfg(test)]
mod result_logs_a_device_reported_overflow_once;
#[cfg(test)]
mod result_of;
#[cfg(test)]
mod resume_empty_behaves_like_new;
#[cfg(test)]
mod resume_uses_larger_input;
#[cfg(test)]
mod retained;
#[cfg(test)]
mod retrack_keeps_live_pins;
#[cfg(test)]
mod retrack_replaces_entry_and_corrects_occupancy_across_tiers;
#[cfg(test)]
mod reused_space_keeps_old_bytes;
#[cfg(test)]
mod reversed_range_and_empty_inputs_are_valid;
#[cfg(test)]
mod rewrite_of_not_resident_entry_is_ignored;
#[cfg(test)]
mod rig;
#[cfg(test)]
mod rig_driver_fn;
#[cfg(test)]
mod rig_index_fn;
#[cfg(test)]
mod rig_index_ops_fn;
#[cfg(test)]
mod rig_subengine_fn;
#[cfg(test)]
mod rig_with;
mod ring_pair;
mod rollback;
mod root_indices;
#[cfg(test)]
mod round_robin_and_exhausted;
#[cfg(test)]
mod round_trip_through_text;
#[cfg(test)]
mod round_trips;
pub mod rounded_len;
#[cfg(test)]
mod rounded_len_handles_largest_valid_size;
#[cfg(test)]
mod rounded_len_rejects_invalid_requests;
#[cfg(test)]
mod rounded_len_rounds_up_to_granule;
#[cfg(test)]
mod roundtrip_with_special_characters;
#[cfg(test)]
mod row_groups_are_full_except_the_last;
#[cfg(test)]
mod row_groups_span_internal_batches;
mod row_score;
#[cfg(test)]
mod rows;
#[cfg(test)]
mod rows_are_decoded_for_every_supported_dtype;
#[cfg(test)]
mod rows_with_dim;
#[cfg(test)]
mod run_driver;
#[cfg(test)]
mod run_library;
#[cfg(test)]
mod run_load;
pub mod run_calibration;
mod run_callback;
#[cfg(test)]
mod run_chain;
pub mod run_chunks;
#[cfg(test)]
mod run_cycle_returns_value_without_activation;
#[cfg(test)]
mod run_dense;
#[cfg(test)]
mod run_embedding;
#[cfg(test)]
mod run_empty;
#[cfg(test)]
mod run_fused;
#[cfg(test)]
mod run_gap_sums_active_backends_only;
mod run_job_calibration;
mod run_job_encoder_interface;
#[cfg(test)]
mod run_kernel;
#[cfg(test)]
mod run_panic_abandons_claims_and_frees_lane;
pub mod run_similarity;
mod run_steps;
#[cfg(test)]
mod run_threads;
#[cfg(test)]
mod run_until_idle_ends_only_after_a_full_idle_pass;
#[cfg(test)]
mod run_without_ranges_needs_ranges;
#[cfg(test)]
mod runner_executes_the_whole_batch_synchronously_on_the_calling_thread;
#[cfg(test)]
mod running_replacement_is_not_pruned;
#[cfg(test)]
mod runs_job_and_returns_result;
#[cfg(test)]
mod runs_on_calling_thread_and_is_complete_on_return;
#[cfg(test)]
mod safetensors;
#[cfg(test)]
mod safetensors_bytes;
#[cfg(test)]
mod safetensors_roundtrip_and_errors;
#[cfg(test)]
mod same;
#[cfg(test)]
mod same_id_concurrently_is_busy;
#[cfg(test)]
mod same_instance_after_first_success;
#[cfg(test)]
mod same_key_launches_wait_for_running_warm_up;
#[cfg(test)]
mod same_key_replaces_and_other_keys_stay;
#[cfg(test)]
mod same_ram;
#[cfg(test)]
mod same_region_distinguishes_backends;
#[cfg(test)]
mod sample_encoder;
#[cfg(test)]
mod sample_weight;
#[cfg(test)]
mod sample_entry;
#[cfg(test)]
mod sample_header;
mod sample_ns;
#[cfg(test)]
mod sample_source;
#[cfg(test)]
mod samples_are_normalized_and_floored;
#[cfg(test)]
mod sanitized_clamps_marks;
#[cfg(test)]
mod sanitized_replaces_non_finite_by_tier_default;
#[cfg(test)]
mod satisfiability_ignores_affinity;
#[cfg(test)]
mod satisfies_rules;
#[cfg(test)]
mod save_fails_when_directory_is_a_file;
mod save_record;
#[cfg(test)]
mod save_then_load_roundtrips_and_creates_directories;
#[cfg(test)]
mod save_types_are_send_sync;
#[cfg(test)]
mod saver;
#[cfg(test)]
mod scalar;
#[cfg(test)]
mod scalar_kernels_match_the_naive_sums;
#[cfg(test)]
mod scan_errors;
#[cfg(test)]
mod scan_matches_max_sim;
#[cfg(test)]
mod scan_matches_the_serial_reference_for_any_thread_count;
mod scan_range;
pub mod scan_slots;
#[cfg(test)]
mod scenario;
#[cfg(test)]
mod schema;
#[cfg(test)]
mod schema_error_precedes_unavailable;
#[cfg(test)]
mod schema_errors_change_nothing;
mod schema_of;
#[cfg(test)]
mod schema_selects_prefix_by_mode;
mod schema_text;
#[cfg(test)]
mod schema_with;
#[cfg(test)]
mod scope_names_and_kinds;
#[cfg(test)]
mod scope_resolution_needs_the_index;
#[cfg(test)]
mod scopes_resolve_through_the_registry;
mod score_fn;
#[cfg(test)]
mod score_error_stops_with_prior_chunks_kept;
#[cfg(test)]
mod score_path;
pub mod score_range;
#[cfg(test)]
mod score_range_accumulates_all_chunks;
#[cfg(test)]
mod scorer;
#[cfg(test)]
mod scorer_is_available_when_registered_and_loaded_once_its_kernel_is_resident;
#[cfg(test)]
mod scorer_path;
#[cfg(test)]
mod scorer_registered_at_activation_in_both_queues;
#[cfg(test)]
mod scorer_req;
#[cfg(test)]
mod scorer_without_adoption_is_not_loaded_even_if_its_kernel_is_resident;
pub mod scoring_fn;
pub mod scoring_dtypes;
#[cfg(test)]
mod scoring_maps_to_metric_and_transform;
#[cfg(test)]
mod scoring_passes_nan_and_inf_of_the_index_through;
#[cfg(test)]
mod scoring_processes_more_rows_than_one_block;
#[cfg(test)]
mod scoring_reads_the_index_and_keeps_request_order;
#[cfg(test)]
mod scoring_validates_in_order;
#[cfg(test)]
mod scoring_variants;
#[cfg(test)]
mod scratch_dir;
#[cfg(test)]
mod scripted_embedding;
#[cfg(test)]
mod scripted_kernel;
#[cfg(test)]
mod second_batch_requires_ack;
#[cfg(all(test, not (debug_assertions)))]
mod second_completion_keeps_first_result;
#[cfg(all(test, debug_assertions))]
mod second_completion_panics_in_debug;
#[cfg(test)]
mod second_exhaustion_is_returned_without_a_third_attempt;
#[cfg(test)]
mod second_registration_fails;
#[cfg(test)]
mod secs;
#[cfg(test)]
mod secure_residency_hints_and_ignores_empty;
#[cfg(test)]
mod seed_over_budget_is_accepted_and_nothing_joins;
#[cfg(test)]
mod seed_without_payload_runs_nothing;
#[cfg(test)]
mod seg1;
#[cfg(test)]
mod seg_consistency;
#[cfg(test)]
mod seg_table;
#[cfg(test)]
mod segment_subengine;
#[cfg(test)]
mod segment_update;
#[cfg(test)]
mod segment_arena_on_shared_allocator_is_not_exhausted_after_eviction;
#[cfg(test)]
mod segment_bounds_and_bindings;
pub mod segment_bytes_for_budget;
#[cfg(test)]
mod segment_bytes_for_budget_examples;
#[cfg(test)]
mod segment_entry_bytes_follow_offsets;
#[cfg(test)]
mod segment_generation_change_keeps_state_region_change_replaces_it;
#[cfg(test)]
mod segment_handle;
#[cfg(test)]
mod segment_ids_order_by_value;
#[cfg(test)]
mod segment_of_exactly_one_slot_is_accepted;
#[cfg(test)]
mod segment_only_in_map_uses_published_epoch;
#[cfg(test)]
mod segment_only_in_table_leaves_map_untouched;
#[cfg(test)]
mod segment_shorter_than_a_slot_is_rejected;
#[cfg(test)]
mod segment_table_encoding_is_contiguous;
#[cfg(test)]
mod segment_types_are_send_sync;
#[cfg(test)]
mod segment_with_equal_bounds_for_empty_slot;
#[cfg(test)]
mod segment_without_device_address_is_released_again;
#[cfg(test)]
mod segment_writer_is_send_sync;
#[cfg(test)]
mod select_does_not_consume_notifications;
#[cfg(test)]
mod select_falls_back_to_oldest_when_nothing_matches;
#[cfg(test)]
mod select_on_empty_is_none;
#[cfg(test)]
mod select_path_checks_environment_before_the_policy;
#[cfg(test)]
mod select_prefers_first_underserved_candidate;
#[cfg(test)]
mod select_without_notifications_takes_oldest;
#[cfg(test)]
mod selectors_are_independent_and_sync;
#[cfg(test)]
mod send_sync_arenas;
#[cfg(test)]
mod send_sync_capability;
#[cfg(test)]
mod send_sync_layout;
#[cfg(test)]
mod send_sync_operation;
#[cfg(test)]
mod send_sync_reference;
#[cfg(test)]
mod send_sync_target;
#[cfg(test)]
mod sequence;
pub mod sequence_lengths;
#[cfg(test)]
mod sequence_lengths_cases;
#[cfg(test)]
mod serde_round_trip_and_errors;
#[cfg(test)]
mod serialization;
#[cfg(test)]
mod serialized_bytes_follow_offsets;
#[cfg(test)]
mod services;
#[cfg(test)]
mod services_forward_to_the_backend_with_their_ordinal;
#[cfg(test)]
pub mod set;
#[cfg(test)]
mod set_load;
#[cfg(test)]
mod set_load_strategy;
#[cfg(test)]
mod set_algebra_matches_reference;
mod set_bits;
#[cfg(test)]
mod set_budget_changes_usable_per_tier;
#[cfg(test)]
mod set_construction_and_lookup;
#[cfg(test)]
mod set_expiry;
#[cfg(test)]
mod set_idle_affects_only_later_expansions;
#[cfg(test)]
mod set_needs_neither_index_nor_resolver;
#[cfg(test)]
mod set_output_is_write_once;
#[cfg(test)]
mod set_policy_stores_sanitized_policy_per_tier;
#[cfg(test)]
mod set_rejects_duplicates_and_unknown_arena;
#[cfg(test)]
mod set_replaces_and_iterates_ascending;
mod settle_addons;
#[cfg(test)]
mod settle_gpu;
mod settle_index;
mod settle_report;
#[cfg(test)]
mod setup_allocator;
#[cfg(test)]
mod setup_bookkeeping;
#[cfg(test)]
mod setup_cpu;
#[cfg(test)]
mod setup_doorbell;
#[cfg(test)]
mod setup_launch;
#[cfg(test)]
mod setup_reconcile;
#[cfg(test)]
mod setup_residency;
mod setup_blocks;
#[cfg(test)]
mod setup_with;
#[cfg(test)]
mod several_differences_are_reported_together;
#[cfg(test)]
mod several_projection_layers_are_incompatible;
#[cfg(test)]
mod shape_class_is_smallest_power_of_two_not_below_extent;
#[cfg(test)]
mod shape_class_orders_by_size;
#[cfg(test)]
mod shape_class_small_values;
#[cfg(test)]
mod shape_class_upper_bound_saturates;
#[cfg(test)]
mod shape_errors;
#[cfg(test)]
mod shape_is_checked_before_dtype;
#[cfg(test)]
mod shape_mismatch_cases;
#[cfg(test)]
mod shape_mismatch_in_weights_is_a_load_error;
#[cfg(test)]
pub mod shared;
#[cfg(test)]
mod shared_bindings_across_epochs;
#[cfg(test)]
mod shared_caps;
#[cfg(test)]
mod shared_completion_hands_each_lane_to_exactly_one_worker;
#[cfg(test)]
mod shared_handler_can_serve_several_nodes_concurrently;
#[cfg(test)]
mod shared_is_the_instance_of_the_set;
#[cfg(test)]
pub mod shared_with;
#[cfg(test)]
mod short_and_huge_header;
#[cfg(test)]
mod short_entries_are_padded_with_the_mask_value;
#[cfg(test)]
mod short_inputs_never_panic;
#[cfg(test)]
mod shut_down_pool_rejects_requests;
#[cfg(test)]
mod shutdown_cancels_tasks_no_worker_took;
#[cfg(test)]
mod shutdown_drains_and_rejects;
#[cfg(test)]
mod shutdown_invalidates_everything_and_is_idempotent;
#[cfg(test)]
mod shutdown_is_idempotent_and_closes_the_engine;
#[cfg(test)]
mod signal_follows_the_index;
#[cfg(test)]
mod signal_is_monotonic_level;
#[cfg(test)]
mod signal_is_pending_while_a_reconcile_runs;
#[cfg(test)]
mod simd_and_scalar_paths_agree;
#[cfg(test)]
mod similarity;
#[cfg(test)]
mod similarity_hit_list_becomes_hits;
#[cfg(test)]
mod similarity_ignores_idle_notification;
#[cfg(test)]
mod similarity_kind;
#[cfg(test)]
mod similarity_queries_are_concatenated_in_order;
#[cfg(test)]
mod similarity_rejects_other_shapes;
#[cfg(test)]
mod similarity_scored_hits_become_a_ranked_report;
#[cfg(test)]
mod similarity_spec_engine;
#[cfg(test)]
mod similarity_spec_planner;
#[cfg(test)]
mod similarity_without_queries_gives_empty_floats;
#[cfg(test)]
mod single;
#[cfg(test)]
mod single_byte_changes_are_detected;
#[cfg(test)]
mod single_claims_form_a_gapless_prefix_until_overflow;
#[cfg(test)]
mod single_gap;
#[cfg(test)]
mod single_gets_middle_position;
#[cfg(test)]
mod single_only;
#[cfg(test)]
mod single_sample_is_unstable_with_infinite_uncertainty;
#[cfg(test)]
mod single_step_chain_materializes_first_node;
#[cfg(test)]
mod single_task_limit_runs_alone;
#[cfg(test)]
mod single_text_yields_list_of_one;
#[cfg(test)]
mod single_thread_preserves_order_and_names_thread;
#[cfg(test)]
mod sink_error_frees_region;
#[cfg(test)]
mod size_conversions;
#[cfg(test)]
mod size_conversions_are_inverse;
#[cfg(test)]
mod size_then_mtime_then_ctime_order;
#[cfg(test)]
mod sizer_defaults_and_limits;
#[cfg(test)]
mod sizer_observe_and_next_len;
#[cfg(test)]
mod sizer_zero_elapsed_saturates;
#[cfg(test)]
mod sizes_and_float;
#[cfg(test)]
mod sizing_is_clamped;
#[cfg(test)]
mod skipped_entry_does_not_block_later_entries;
mod slice_bits_eq;
#[cfg(test)]
mod slice_source_is_bounds_checked;
#[cfg(test)]
mod slot;
#[cfg(test)]
mod slot_bytes;
#[cfg(test)]
mod slot_can_move_between_threads;
#[cfg(test)]
mod slot_info_bounds_and_untouched_slots;
#[cfg(test)]
mod slot_layout_types_are_send_sync;
#[cfg(test)]
mod slot_map_resolution;
mod slot_of;
#[cfg(test)]
mod slot_refs_are_hashable;
#[cfg(test)]
mod slot_refs_order_by_segment_then_slot;
pub mod slot_size;
#[cfg(test)]
mod slot_size_values_and_errors;
#[cfg(test)]
mod slot_types_are_thread_safe;
#[cfg(test)]
mod slot_with;
#[cfg(test)]
mod slots_without_vectors_share_offset_and_are_not_special;
#[cfg(test)]
mod slow_loader_does_not_block_other_resources;
#[cfg(test)]
mod small_cfg;
#[cfg(test)]
mod small_file;
#[cfg(test)]
mod small_param_block_is_rejected;
#[cfg(test)]
mod small_workload;
#[cfg(test)]
mod snapshot_fn;
#[cfg(test)]
mod snapshot_from_image_reads_device_fields;
mod softmax_fn;
#[cfg(test)]
mod softmax_invalid_temperature_is_none;
#[cfg(test)]
mod softmax_is_stable_for_extreme_values;
#[cfg(test)]
mod softmax_sums_to_one_and_matches_formula;
#[cfg(test)]
mod softmax_uniform_entropy_is_ln_n;
mod sort_values;
#[cfg(test)]
mod sorted_capability;
#[cfg(test)]
mod sorted_topk;
mod sorted_copy;
#[cfg(test)]
mod sorted_keys;
mod sorted_valid;
#[cfg(test)]
mod sorts_descending_with_id_tiebreak_and_truncates;
#[cfg(test)]
mod source_kernel;
#[cfg(test)]
mod source_reference;
#[cfg(test)]
mod source_topk;
#[cfg(test)]
mod source_work;
#[cfg(test)]
mod source_error_is_checked_before_score_length;
#[cfg(test)]
mod source_error_propagates;
#[cfg(test)]
mod source_errors_are_reported_as_failures;
#[cfg(test)]
mod source_text_and_file_name;
mod span_bytes;
#[cfg(test)]
mod spans_are_aligned_disjoint_and_accounted;
#[cfg(test)]
mod spawn_launch;
#[cfg(test)]
mod spec_cpu;
#[cfg(test)]
mod spec_embedding;
#[cfg(test)]
mod spec_kernel;
#[cfg(test)]
mod spec_manifest;
#[cfg(test)]
mod spec_projection;
#[cfg(test)]
mod spec_residency;
#[cfg(test)]
mod split_covers_the_documents_exactly;
mod split_ranges;
#[cfg(test)]
mod splits_by_budget_and_oversize_single;
#[cfg(test)]
mod spread_follows_the_mad_rule;
#[cfg(test)]
mod spurious_wakeup_rechecks;
pub mod sq_dist_cpu;
#[cfg(target_arch = "x86_64")]
mod sq_dist_cpu_compute;
#[cfg(target_arch = "aarch64")]
mod sq_dist_cpu_compute_a;
#[cfg(test)]
mod sq_dist_basic_and_empty;
#[cfg(test)]
mod sq_dist_len_mismatch_panics;
pub mod sq_dist_with;
#[cfg(test)]
mod sq_dist_with_len_mismatch_panics;
#[cfg(test)]
mod src;
#[cfg(test)]
mod sref;
#[cfg(test)]
mod st;
#[cfg(test)]
mod stage_copy_enqueue_error_stages_nothing;
#[cfg(test)]
mod stage_copy_enqueues_records_and_stages;
#[cfg(test)]
mod stage_copy_record_error_stages_nothing;
#[cfg(test)]
mod stage_order_is_results_gpu_cpu_expand;
#[cfg(test)]
mod stage_publishes_in_order_when_complete;
#[cfg(test)]
mod staging_ring_is_send_sync;
#[cfg(test)]
mod stale_counts_only_returned_hits;
#[cfg(test)]
mod stale_generations_are_rejected;
#[cfg(test)]
mod stale_id_does_not_remove_a_newer_entry;
#[cfg(test)]
mod stale_mapping_display;
#[cfg(test)]
mod stale_mapping_is_reported_without_side_effects;
#[cfg(test)]
mod stale_publish_does_not_notify;
#[cfg(test)]
mod stale_resident_entries_are_left_to_reconcile;
#[cfg(test)]
mod stale_temp_file_is_overwritten;
#[cfg(test)]
mod stale_ticket_does_not_overwrite_reported_failure;
#[cfg(test)]
mod stale_when_held_stamp_is_numerically_larger;
#[cfg(test)]
mod stale_with_running_job_returns_no_second_future;
#[cfg(test)]
mod stamp_and_compute_dtype_differences_pass;
#[cfg(test)]
mod stamp_difference_wins_over_everything;
#[cfg(test)]
mod stamps_are_totally_ordered;
#[cfg(test)]
mod stamps_sorted_and_entry_set_matches;
#[cfg(test)]
mod stamps_sorted_without_decoding;
#[cfg(test)]
mod start;
pub mod start_chain;
#[cfg(test)]
mod start_creates_no_resources_and_registers_indexes;
#[cfg(test)]
mod start_error;
#[cfg(test)]
mod start_offers_and_announce_have_no_side_effects;
#[cfg(test)]
mod start_with;
#[cfg(test)]
mod started_planner;
#[cfg(test)]
mod started_subengine;
#[cfg(test)]
mod starter_calls_start_once_and_joiner_never;
#[cfg(test)]
mod state;
#[cfg(test)]
mod state_queries_do_not_wait_for_activation;
#[cfg(test)]
mod states_basic;
#[cfg(test)]
mod states_concurrent_same_word;
#[cfg(test)]
mod states_errors_and_empty;
#[cfg(test)]
mod states_snapshot_word_boundaries;
#[cfg(test)]
mod static_properties;
#[cfg(test)]
mod stats_and_budget_ignore_regions_freed_at_the_allocator;
#[cfg(test)]
mod stats_follow_the_published_segments;
#[cfg(test)]
mod stepping;
#[cfg(test)]
mod steps_chain;
#[cfg(test)]
mod steps_step;
mod stop_and_join;
#[cfg(test)]
mod stop_from_worker_does_not_deadlock;
#[cfg(test)]
mod stop_is_idempotent_and_final;
#[cfg(test)]
mod storage_dtype_comes_from_descriptor;
#[cfg(test)]
mod store_calibration;
#[cfg(test)]
mod store_chain;
#[cfg(test)]
mod store_manifest;
#[cfg(test)]
mod store_concurrent_publish_single_winner;
#[cfg(test)]
mod store_is_send_and_sync;
#[cfg(test)]
mod store_publish_flow;
#[cfg(test)]
mod store_publish_rejects_stale;
#[cfg(test)]
mod store_source_round_trip;
#[cfg(test)]
mod store_source_token_keeps_later_changes_dirty;
#[cfg(test)]
mod stored_checksum_is_kept_unchanged;
#[cfg(test)]
mod stored_checksums_in_file_order_without_binding;
#[cfg(test)]
mod stored_checksums_report_format_errors;
#[cfg(test)]
mod stream_notification_wakes_and_hands_over_lane;
mod stream_of;
#[cfg(test)]
mod stream_without_notification_support_registers_nothing;
#[cfg(test)]
mod streams_hide_their_type_unless_the_binding_opts_in;
#[cfg(test)]
mod streams_of_other_bindings_are_rejected;
#[cfg(test)]
mod streams_record_events_that_complete;
#[cfg(test)]
mod stress;
#[cfg(test)]
mod strict_free_errors;
#[cfg(test)]
mod structural_errors_are_load_errors;
#[cfg(test)]
mod stub;
#[cfg(test)]
mod sub;
#[cfg(test)]
mod sub_engines_share_one_registration_store;
#[cfg(test)]
mod sub_with;
#[cfg(test)]
pub mod subengine_fn;
#[cfg(test)]
mod subengine_is_the_wrapped_instance_and_forwarded_unchanged;
#[cfg(test)]
mod subengine_loop_is_send_sync;
#[cfg(test)]
mod subengine_types_are_send_sync;
#[cfg(test)]
pub mod subengine_with;
#[cfg(test)]
mod submit_gpu;
#[cfg(test)]
mod submit_worker;
#[cfg(test)]
mod submit_pushes_into_task_queue;
#[cfg(test)]
mod subscribe_starts_at_max_and_publishes;
#[cfg(test)]
mod subscriber_only_sees_later_publications;
#[cfg(test)]
mod subscription_outlives_notifier;
#[cfg(test)]
mod subtree_passes_index_errors_through;
#[cfg(test)]
mod subtree_requires_declared_method;
#[cfg(test)]
mod subtree_returns_children_without_root;
#[cfg(test)]
mod successor_generation_and_order;
#[cfg(test)]
mod successor_overflow;
#[cfg(test)]
mod successor_reads_predecessor_output_through_its_input;
#[cfg(test)]
mod successor_rejects_duplicates_first_one;
#[cfg(test)]
mod summary;
mod summary_bytes;
#[cfg(test)]
mod supported_output_dtypes;
#[cfg(test)]
mod swap_for;
#[cfg(test)]
mod swap_returns_old_and_load_returns_new;
#[cfg(test)]
mod sweep_does_not_touch_queued_commits;
#[cfg(test)]
mod sweep_keeps_young_reservations_and_respects_interval;
#[cfg(test)]
mod symbol_with_interior_nul_is_rejected;
mod sync_directory;
#[cfg(test)]
mod table_holds_one_record_per_segment;
#[cfg(test)]
mod table_swap_is_send_sync;
#[cfg(test)]
mod take_where_skips_without_touching;
#[cfg(test)]
mod target;
#[cfg(test)]
mod target_error_and_count_mismatch;
#[cfg(test)]
mod target_returns_entry_refs_with_metadata;
#[cfg(test)]
mod task_fn;
#[cfg(test)]
mod task_limit_joins_in_claim_order_and_reports_once;
#[cfg(test)]
mod task_queue_can_be_filtered_by_first_kind;
#[cfg(test)]
mod temp_file_entry;
#[cfg(test)]
mod temp_file_index;
#[cfg(test)]
mod temp_file_parquet;
#[cfg(test)]
mod temp_file_projection;
mod temp_path_index;
#[cfg(test)]
mod temp_path_weight;
#[cfg(test)]
mod tensor_cpu;
#[cfg(test)]
mod tensor_encoder;
#[cfg(test)]
mod tensor_clone_shares_region;
#[cfg(test)]
mod tensor_core_rules;
#[cfg(test)]
mod tensor_exceeding_region_is_rejected;
#[cfg(test)]
mod tensor_new_contiguous_fits_exactly;
#[cfg(test)]
mod tensor_of;
#[cfg(test)]
mod tensor_offset_overflow_reports_max;
#[cfg(test)]
mod tensor_ref_error_conversion_and_display;
#[cfg(test)]
mod tensor_shapes_encoder;
#[cfg(test)]
mod tensor_shapes_encoder_build;
#[cfg(test)]
mod tensor_shapes_model;
#[cfg(test)]
mod tensor_shapes_subengine;
#[cfg(test)]
mod tensor_shapes_transformer;
#[cfg(test)]
mod tensor_stride_overflow_reports_max;
#[cfg(test)]
mod tensor_with_offset_checks_end;
#[cfg(test)]
mod tensors_may_be_spread_over_several_files;
mod text_cuda;
mod text_driver;
mod text_gpu;
#[cfg(test)]
mod text_gpu_kernel;
#[cfg(test)]
mod text_is_sorted_and_independent_of_insertion_order;
pub mod text_query_fn;
#[cfg(test)]
mod text_query_maps_embedding_failures;
#[cfg(test)]
mod text_query_maps_similarity_and_rerank_failures;
#[cfg(test)]
mod text_query_policy_declining_yields_first_report;
#[cfg(test)]
mod text_query_runs_rerank_when_policy_decides;
#[cfg(test)]
mod text_query_with;
#[cfg(test)]
mod text_query_without_policy_skips_rerank;
#[cfg(test)]
mod text_queue;
#[cfg(test)]
mod the_adapter_reports_and_applies_the_queue;
#[cfg(test)]
mod the_configuration_is_validated_first;
#[cfg(test)]
mod the_core_obtains_cpu_kernels_from_the_cpu_register;
#[cfg(test)]
mod the_core_selects_fp16_for_scorers_and_nothing_for_encoders;
#[cfg(test)]
mod the_device_manager_builds_a_subengine_for_the_real_card;
#[cfg(test)]
mod the_directory_resolves_published_segments_only;
#[cfg(test)]
mod the_extent_is_rounded_up_to_the_alignment;
#[cfg(test)]
mod the_first_violation_wins;
#[cfg(test)]
mod the_headroom_is_part_of_the_fit_check;
#[cfg(test)]
mod the_iteration_never_loads_non_resident_entries;
#[cfg(test)]
mod the_kernel_name_comes_from_the_map;
#[cfg(test)]
mod the_kernel_table_goes_through_the_backend;
#[cfg(test)]
mod the_kernel_table_of_an_index_is_written_to_vram;
#[cfg(test)]
mod the_lane_resource_checks_device_and_completion;
#[cfg(test)]
mod the_lane_resource_gets_worker_lanes_with_their_own_streams;
#[cfg(test)]
mod the_mirrored_index_forwards_reads;
#[cfg(test)]
mod the_primary_context_is_retained_idempotently;
#[cfg(test)]
mod the_real_card_is_enumerated;
#[cfg(test)]
mod the_residency_factory_attaches_and_returns_the_operations;
#[cfg(test)]
mod the_root_slot_is_device_mapped_host_memory;
#[cfg(test)]
mod the_same_image_can_be_loaded_twice;
#[cfg(test)]
mod the_scorer_is_loaded_while_its_cpu_kernel_is_live;
#[cfg(test)]
mod the_scorer_is_registered_at_activation_but_not_loaded_without_its_kernel;
#[cfg(test)]
mod the_shared_structures_use_the_index_segments_allocator;
#[cfg(test)]
mod the_snapshot_holds_the_current_and_the_previous_manifest;
#[cfg(test)]
mod the_stream_calls_back_when_its_work_is_done;
#[cfg(test)]
mod the_structure_lock_blocks_structure_changes;
#[cfg(test)]
mod the_table_sink_writes_into_the_segment_arena;
#[cfg(test)]
mod the_type_is_a_lazy_index_object;
pub mod thread_count;
pub mod thread_counts;
#[cfg(test)]
mod thread_counts_examples;
#[cfg(test)]
mod thread_counts_extremes_do_not_panic;
#[cfg(test)]
mod thread_safety;
#[cfg(test)]
mod threaded_write_before_hit_order;
#[cfg(test)]
mod threads_and_debug;
#[cfg(test)]
mod tick_abort_in_ram_keeps_vram_decisions;
#[cfg(test)]
mod tick_runs_idle_then_pressure_for_vram_then_ram;
#[cfg(test)]
mod tick_stops_after_first_abort;
#[cfg(test)]
mod tick_without_work_is_empty;
#[cfg(test)]
mod ticket_drop_does_not_wait_for_a_completed_event;
#[cfg(test)]
mod ticket_drop_waits_for_an_incomplete_event;
#[cfg(test)]
mod ticket_event_clone_shares_the_state;
#[cfg(test)]
mod ticket_wait_wakes;
#[cfg(test)]
mod tie_on_score_prefers_lower_offset;
#[cfg(test)]
mod tiers_are_disjoint_between_summary_and_segment;
pub mod tile_size;
#[cfg(test)]
mod tiled;
#[cfg(test)]
mod time_errors_map_like_deviation_errors;
#[cfg(test)]
mod time_is_converted_from_nanoseconds;
#[cfg(test)]
mod timing_and_deviation_configuration_is_validated;
#[cfg(test)]
mod tmp_of;
#[cfg(test)]
mod to_host_bytes_all_dtypes;
#[cfg(test)]
mod to_host_copies_bytes_independently;
#[cfg(test)]
mod to_host_empty_does_not_read;
#[cfg(test)]
mod to_host_keeps_strides_and_gap_bytes;
#[cfg(test)]
mod to_host_propagates_backend_error;
#[cfg(test)]
mod to_kv_has_sixteen_pairs_in_key_order;
pub mod to_lib_dtype;
mod to_storage_bytes;
#[cfg(test)]
mod token_budget_rejection_does_not_end_scan;
#[cfg(test)]
mod tokenizer_encoding;
#[cfg(test)]
mod tokenizer_index;
#[cfg(test)]
mod tokenizer_is_send_sync;
mod tokenizer_key_of;
#[cfg(test)]
mod tokenizer_loads_lazily_once_and_is_evicted_after_the_ram_ttl;
#[cfg(test)]
mod tokens;
pub mod tolerance;
#[cfg(test)]
mod tolerances;
#[cfg(test)]
mod tombstone_does_not_touch_open_reservations;
#[cfg(test)]
mod tombstone_hides_entry_and_is_idempotent;
#[cfg(test)]
mod too_large_max_seq_len_is_incompatible;
#[cfg(test)]
mod top_k_is_clamped_to_u32;
pub mod top_k_overlap;
#[cfg(test)]
mod top_k_zero_gives_empty_report;
mod top_positions;
#[cfg(test)]
mod topk_errors_are_mapped;
#[cfg(test)]
mod topology_counts_and_validation;
#[cfg(test)]
mod total_bytes_saturates;
mod total_rows;
#[cfg(test)]
mod touch_counts_hits_and_recomputes_priority;
#[cfg(test)]
mod touch_postpones_idle_eviction;
#[cfg(test)]
mod touch_uses_current_floor;
#[cfg(test)]
mod track_after_floor_rise_starts_at_floor;
#[cfg(test)]
mod track_corrects_invalid_cost_and_zero_size;
#[cfg(test)]
mod track_sets_hits_priority_and_occupancy;
#[cfg(test)]
mod tracker_fn;
#[cfg(test)]
mod trailing_bytes_are_rejected;
#[cfg(test)]
mod trait_is_object_safe;
#[cfg(test)]
mod trait_methods_delegate_and_activation_only_creates_lanes;
#[cfg(test)]
mod trait_object_reports;
pub mod transfer;
#[cfg(test)]
mod transfer_discards_unknown_generation_and_empty_input;
#[cfg(test)]
mod transfer_error_ordering;
#[cfg(test)]
mod transfer_moves_invalidated_entries;
#[cfg(test)]
mod transfer_not_stale_for_current_generation;
mod transfer_one;
#[cfg(test)]
mod transfer_reclaim_and_order;
#[cfg(test)]
mod transfer_uses_previous_for_dropped_segments;
#[cfg(test)]
mod transpose_behavior;
#[cfg(test)]
mod transpose_keeps_offset_and_region;
#[cfg(test)]
mod transpose_layout_error_is_wrapped;
#[cfg(test)]
mod tree_index;
#[cfg(test)]
mod trimmed_range_drops_slowest_fifth;
#[cfg(test)]
mod trio_engine;
#[cfg(test)]
mod trio_planner;
#[cfg(test)]
mod trivial_requests_give_empty_lists;
mod trivial_result;
#[cfg(test)]
mod truncated_files_give_footer_errors;
#[cfg(test)]
mod truncated_reports_needed_length;
#[cfg(test)]
mod truncates;
#[cfg(test)]
mod truncation_applies_to_every_input;
#[cfg(test)]
mod truncation_keeps_trailing_special_token;
#[cfg(test)]
mod truncation_limits_to_max_seq_len;
#[cfg(test)]
mod try_get_yields_once;
#[cfg(test)]
mod try_new;
#[cfg(test)]
mod tuning_axes_are_not_bounded_by_the_reference;
#[cfg(test)]
mod two_indexes_share_one_segment_arena;
#[cfg(test)]
mod typed_entry_set_access_matches_the_raw_access;
#[cfg(test)]
mod types_are_send_and_sync_gpu;
#[cfg(test)]
mod types_are_send_and_sync_index;
#[cfg(test)]
mod types_are_send_and_sync_load;
#[cfg(test)]
mod types_are_send_and_sync_scope;
#[cfg(test)]
mod types_are_send_sync_addons;
#[cfg(test)]
mod types_are_send_sync_backpressure;
#[cfg(test)]
mod types_are_send_sync_calibration;
#[cfg(test)]
mod types_are_send_sync_change;
#[cfg(test)]
mod types_are_send_sync_device;
#[cfg(test)]
mod types_are_send_sync_doorbell;
#[cfg(test)]
mod types_are_send_sync_embedding;
#[cfg(test)]
mod types_are_send_sync_embedding_batch;
#[cfg(test)]
mod types_are_send_sync_encoder;
#[cfg(test)]
mod types_are_send_sync_encoder_build;
#[cfg(test)]
mod types_are_send_sync_encoding;
#[cfg(test)]
mod types_are_send_sync_expander;
#[cfg(test)]
mod types_are_send_sync_index;
#[cfg(test)]
mod types_are_send_sync_index_format;
#[cfg(test)]
mod types_are_send_sync_kernel;
#[cfg(test)]
mod types_are_send_sync_library;
#[cfg(test)]
mod types_are_send_sync_load;
#[cfg(test)]
mod types_are_send_sync_load_strategy;
#[cfg(test)]
mod types_are_send_sync_measurement;
#[cfg(test)]
mod types_are_send_sync_model;
#[cfg(test)]
mod types_are_send_sync_model_registry;
#[cfg(test)]
mod types_are_send_sync_mutation;
#[cfg(test)]
mod types_are_send_sync_notification;
#[cfg(test)]
mod types_are_send_sync_pareto;
#[cfg(test)]
mod types_are_send_sync_projection;
#[cfg(test)]
mod types_are_send_sync_query;
#[cfg(test)]
mod types_are_send_sync_reconcile;
#[cfg(test)]
mod types_are_send_sync_result;
#[cfg(test)]
mod types_are_send_sync_similarity;
#[cfg(test)]
mod types_are_send_sync_similarity_report;
#[cfg(test)]
mod types_are_send_sync_subengine;
#[cfg(test)]
mod types_are_send_sync_text;
#[cfg(test)]
mod types_are_send_sync_tokenizer;
#[cfg(test)]
mod types_are_send_sync_write;
#[cfg(test)]
mod types_are_send_sync_and_errors_are_errors;
#[cfg(test)]
mod types_are_send_sync_and_owned;
#[cfg(test)]
mod types_are_send_sync_static_entry;
#[cfg(test)]
mod types_are_send_sync_static_gpu;
#[cfg(test)]
mod types_are_send_sync_static_index;
#[cfg(test)]
mod types_are_shareable;
#[cfg(test)]
mod types_are_thread_safe;
#[cfg(test)]
mod u16_bytes;
#[cfg(test)]
mod u32_at;
#[cfg(test)]
mod u64_at;
mod unavailable_batch;
#[cfg(test)]
mod unavailable_entry;
mod unavailable_gpu;
mod unavailable_nvcc;
#[cfg(test)]
mod unavailable_cause;
#[cfg(test)]
mod unavailable_device_is_skipped;
#[cfg(test)]
mod unavailable_file_degrades_gracefully;
#[cfg(test)]
mod unavailable_index_changes_nothing;
#[cfg(test)]
mod unavailable_index_is_an_error;
#[cfg(test)]
mod unavailable_kernel_maps_to_kernel_error;
#[cfg(test)]
mod unavailable_without_index;
#[cfg(test)]
mod unbatchable_seed_runs_alone;
#[cfg(test)]
mod unbind_keeps_binding_of_other_entry;
#[cfg(test)]
mod unbind_removes_directory_and_binding;
#[cfg(test)]
mod unbind_unmapped_segment_warns_but_counts_and_removes;
#[cfg(test)]
mod unbinds_run_before_binds;
#[cfg(test)]
mod unbound_and_out_of_range_slots_are_skipped;
#[cfg(test)]
mod unchanged_requires_equal_meta_and_not_racy;
#[cfg(test)]
mod unchanged_segments_share_state_across_manifests;
#[cfg(test)]
mod unchanged_state_is_not_written_again;
#[cfg(test)]
mod unchanged_writes_nothing;
#[cfg(all(test, debug_assertions))]
mod underflow_panics_in_debug;
#[cfg(all(test, not (debug_assertions)))]
mod underflow_returns_false_in_release;
#[cfg(test)]
mod underserved_is_sorted_and_without_duplicates;
mod unescape;
#[cfg(test)]
mod unescape_keeps_invalid_sequences_literal;
#[cfg(test)]
mod uniform_geometry_basics;
#[cfg(test)]
mod uniform_geometry_for_policy;
mod union_into;
#[cfg(test)]
mod unknown_architecture_names_the_id;
#[cfg(test)]
mod unknown_batch_reports_first_error;
#[cfg(test)]
mod unknown_device_is_an_error;
#[cfg(test)]
mod unknown_dtype;
#[cfg(test)]
mod unknown_hidden_act_is_a_load_error;
#[cfg(test)]
mod unknown_id_does_not_decode;
#[cfg(test)]
mod unknown_index_errors;
#[cfg(test)]
mod unknown_key_errors;
#[cfg(test)]
mod unknown_model_for_embedding_and_similarity;
#[cfg(test)]
mod unknown_model_without_default_or_expander;
#[cfg(test)]
mod unknown_reader_is_reported;
#[cfg(test)]
mod unknown_reader_is_table_error_and_lane_is_skipped;
#[cfg(test)]
mod unknown_region_alone_publishes_nothing;
#[cfg(test)]
mod unknown_region_is_skipped_and_untracked;
#[cfg(test)]
mod unknown_segment_accepts_only_empty_range;
#[cfg(test)]
mod unknown_segments_cannot_be_released;
#[cfg(test)]
mod unknown_symbol_is_reported;
#[cfg(test)]
mod unknown_tag_is_rejected;
#[cfg(test)]
mod unmapped_address_defers_rest_but_hits_and_updates_still_run;
#[cfg(test)]
mod unmatched_announcements_are_not_an_error;
#[cfg(test)]
mod unread_tensors_are_ignored;
#[cfg(test)]
mod unreadable_config_is_a_load_error;
#[cfg(test)]
mod unreadable_first_weight_file_is_a_load_error;
#[cfg(test)]
mod unregister_failure_keeps_registration;
#[cfg(test)]
mod unregister_shuts_backend_down;
#[cfg(test)]
mod unregister_without_backend_returns_zero;
#[cfg(test)]
mod unregistered_reader_no_longer_holds_back_min;
#[cfg(test)]
mod unregistered_source_maps_to_kernel_error;
#[cfg(test)]
mod unresolved_and_unavailable_entries_stay_pending;
#[cfg(test)]
mod unsatisfiable_need_is_not_retried;
mod unsupported;
#[cfg(test)]
mod unsupported_combinations_are_incompatible;
#[cfg(test)]
mod unsupported_dtype_fails_before_scoring;
#[cfg(test)]
mod unsupported_dtype_is_rejected;
#[cfg(test)]
mod unsupported_err;
#[cfg(test)]
mod unsupported_index_error_is_passed_through;
#[cfg(test)]
mod unsupported_lib_dtypes_are_rejected;
#[cfg(test)]
mod unsupported_weight_dtype;
#[cfg(test)]
mod unusable_devices_are_skipped_when_all_devices_are_requested;
#[cfg(test)]
mod unusable_work_dir_is_unavailable;
#[cfg(test)]
mod update_hides_old_slot_but_keeps_it_resolvable;
#[cfg(test)]
mod update_queue_is_send_sync;
#[cfg(test)]
mod upload_download_roundtrip_pinned_and_pageable;
#[cfg(test)]
mod upsert;
#[cfg(test)]
mod upsert_without_file_issues_increasing_stamps;
#[cfg(test)]
mod usable_as_map_key;
#[cfg(test)]
mod usable_as_trait_object;
#[cfg(test)]
mod usable_concurrently_from_many_threads;
#[cfg(test)]
mod usable_through_trait_object;
#[cfg(test)]
mod val;
#[cfg(test)]
mod valid;
#[cfg(test)]
mod valid_len_is_the_minimum_of_the_three_values;
mod validate_index;
mod validate_max;
#[cfg(test)]
mod validate_accepts_exact_and_larger_region;
#[cfg(test)]
mod validate_address_overflow;
#[cfg(test)]
mod validate_dimension_first;
#[cfg(test)]
mod validate_empty_layout_only_checks_bounds;
#[cfg(test)]
mod validate_first_violation_wins;
#[cfg(test)]
mod validate_layout_exceeds_region;
#[cfg(test)]
mod validate_max_seq_len;
#[cfg(test)]
mod validate_misaligned;
#[cfg(test)]
mod validate_not_contiguous;
#[cfg(test)]
mod validate_out_of_bounds;
#[cfg(test)]
mod validate_prefixes;
#[cfg(test)]
mod validate_rejects_zero_lengths_naming_the_field;
#[cfg(test)]
mod validate_shape_overflow;
mod validate_wrap;
#[cfg(test)]
mod validation_comes_before_pooling_check;
#[cfg(test)]
mod validation_errors_in_order_and_before_library_calls;
#[cfg(test)]
mod validation_wins_over_unknown_architecture;
#[cfg(test)]
mod validity_fn;
#[cfg(test)]
mod value_mismatch;
#[cfg(test)]
mod value_order_numeric_before_text;
#[cfg(test)]
mod values_are_written_on_the_lane_stream;
#[cfg(test)]
mod vanished_index_ends_the_iteration;
#[cfg(test)]
mod variable;
#[cfg(test)]
mod variable_entry_of;
#[cfg(test)]
mod variable_layout_matches_reference_for_all_tile_sizes;
mod variable_slot;
#[cfg(test)]
mod variable_spec_fields;
#[cfg(test)]
mod variant_fn;
#[cfg(test)]
mod vec_of;
#[cfg(test)]
mod vector_cuda;
#[cfg(test)]
pub mod vector_fixture;
#[cfg(test)]
mod vector_bytes;
mod vector_leaf_path;
#[cfg(test)]
mod vector_similarity_chain;
#[cfg(test)]
mod vector_similarity_scorer_name_is_debug_name;
#[cfg(test)]
mod vector_spec;
#[cfg(test)]
mod vectors_are_validated_against_the_slot;
mod verdict_fn;
#[cfg(test)]
mod verify_accepts_consistent_file_and_ignores_overlay;
#[cfg(test)]
mod verify_accepts_stamp_equal_to_max_stamp;
#[cfg(test)]
mod verify_accepts_valid_file;
pub mod verify_checksum;
#[cfg(test)]
mod verify_checksum_reports_both_values;
#[cfg(test)]
mod verify_detects_checksum_deviations;
#[cfg(test)]
mod verify_error_fn;
#[cfg(test)]
mod verify_failure_and_skip;
#[cfg(test)]
mod verify_rejects_inconsistent_data;
#[cfg(test)]
mod verify_reports_decode_and_provider_failures;
#[cfg(test)]
mod verify_reports_first_failing_entry_ascending;
#[cfg(test)]
mod verify_without_file_is_ok;
#[cfg(test)]
mod victim_order_prefers_low_priority_over_age;
#[cfg(test)]
mod victim_order_ties_break_by_age_then_key;
#[cfg(test)]
mod victims;
#[cfg(test)]
mod view_segment;
#[cfg(test)]
mod view_slot;
#[cfg(test)]
mod view_construction_and_accessors;
#[cfg(test)]
mod view_encode_uses_view_parameters;
#[cfg(test)]
mod view_region_too_small_and_larger_ok;
#[cfg(test)]
mod view_slot_range;
#[cfg(test)]
mod view_with;
#[cfg(test)]
mod vram_deadline_must_be_at_least_twice_the_ram_deadline;
#[cfg(test)]
mod vram_ttl_must_be_at_least_twice_the_ram_ttl;
#[cfg(test)]
mod vram_types_are_send_sync;
#[cfg(test)]
mod wait_change_no_lost_wakeup;
#[cfg(test)]
mod wait_does_not_acknowledge;
#[cfg(test)]
mod wait_ends_when_index_dropped;
#[cfg(test)]
mod wait_failure_does_not_touch_cells;
#[cfg(test)]
mod wait_is_woken_by_cancel;
#[cfg(test)]
mod wait_is_woken_by_complete;
#[cfg(test)]
mod wait_newer_wakes_across_threads;
#[cfg(test)]
mod wait_newer_wakes_after_write;
#[cfg(test)]
mod wait_returns_immediately_when_terminal;
#[cfg(test)]
mod wait_timeout_returns_future_then_succeeds;
#[cfg(test)]
mod wait_until_engine;
#[cfg(test)]
mod wait_until_lane;
#[cfg(test)]
mod wait_until_worker;
#[cfg(test)]
mod wait_wakes_on_publish;
#[cfg(test)]
mod wait_with_completed_event_and_no_gap;
#[cfg(test)]
mod wait_with_pending_mock_event;
#[cfg(test)]
mod waiter_blocked_before_finish_is_woken;
#[cfg(test)]
mod waiters_share_result_and_status_does_not_block;
#[cfg(test)]
mod wakes_all_waiters_and_latest_waker;
#[cfg(test)]
mod wanted;
#[cfg(test)]
mod warm_fn;
#[cfg(test)]
mod warm_up_runs_exactly_once_per_key;
#[cfg(test)]
mod warm_up_runs_once_per_combination_and_query_count;
#[cfg(test)]
mod warm_up_runs_without_held_lock;
#[cfg(test)]
mod wcfg;
#[cfg(test)]
mod weight_error_wins_over_bias_error;
#[cfg(test)]
mod weight_types_are_send_sync;
#[cfg(test)]
mod weights_encoder;
#[cfg(test)]
mod weights_model;
#[cfg(test)]
mod weights_transformer;
#[cfg(test)]
mod weights_are_copied_into_vram_and_freed_with_the_set;
#[cfg(test)]
mod weights_are_copied_to_aligned_offsets;
#[cfg(test)]
mod weights_arena;
#[cfg(test)]
mod with_budget_uses_usable;
#[cfg(test)]
mod with_builtin_contains_only_bert;
#[cfg(test)]
mod with_decoder;
#[cfg(test)]
mod with_density_clamps_and_ignores_non_finite;
#[cfg(test)]
mod with_dtype;
#[cfg(test)]
mod with_file;
#[cfg(test)]
mod with_kv;
mod with_lengths;
mod with_model;
#[cfg(test)]
mod with_projection;
pub mod withdraw_pending;
#[cfg(test)]
mod withdraw_pending_removes_only_matching_pending_items;
pub mod withdraw_planned;
#[cfg(test)]
mod withdraw_planned_reduces_open_operations;
mod within;
mod within_reference;
#[cfg(test)]
mod within_references;
#[cfg(test)]
mod within_tolerance_is_equal;
#[cfg(test)]
mod without_advisor_nothing_happens;
#[cfg(test)]
mod without_any_float_operand_there_is_no_path;
#[cfg(test)]
mod without_fp16_the_path_falls_back_to_fp32;
#[cfg(test)]
mod without_index_nothing_happens;
#[cfg(test)]
mod word_level_text;
#[cfg(test)]
mod word_level_tokenizer;
#[cfg(test)]
mod work_dir;
#[cfg(test)]
mod work_files_are_removed_after_success_and_failure;
#[cfg(test)]
mod worked_loops_without_parking;
mod worker_loop_background;
mod worker_loop_worker;
#[cfg(test)]
mod worker_loop_is_send;
#[cfg(test)]
mod workspace_new_and_accessors;
#[cfg(test)]
mod workspace_repeated_split_is_gapless;
#[cfg(test)]
mod workspace_reversed_becomes_empty_at_start;
#[cfg(test)]
mod workspace_split_front_basic;
#[cfg(test)]
mod workspace_split_front_edges;
#[cfg(test)]
mod workspace_split_front_no_overflow_at_u32_max;
#[cfg(test)]
mod wrap_all_dtypes_read_raw_bytes;
mod wrap_device_memory;
#[cfg(test)]
mod wrap_reads_exact_subrange_at_offset;
pub mod wrap_region;
#[cfg(test)]
mod wrap_rejects_invalid_regions_before_device_access;
#[cfg(test)]
mod wrap_tensor_views_device_memory;
#[cfg(test)]
mod wrapped_errors_convert;
#[cfg(test)]
mod wrapped_errors_keep_the_text_of_their_cause;
mod write_gpu;
#[cfg(test)]
mod write_hit;
mod write_planner;
#[cfg(test)]
mod write_back_needs_the_index;
pub mod write_embeddings;
pub mod write_embeddings_gpu;
#[cfg(test)]
mod write_failure_frees_region_and_keeps_state;
#[cfg(test)]
mod write_file_parquet;
#[cfg(test)]
mod write_file_weight;
#[cfg(test)]
mod write_from_hits_only_the_subrange;
#[cfg(test)]
mod write_from_on_wrapped_view_leaves_neighbours;
#[cfg(test)]
mod write_from_rejects_mismatches;
#[cfg(test)]
mod write_from_rejects_other_device;
#[cfg(test)]
mod write_from_touches_only_the_view;
#[cfg(test)]
mod write_in_place_effects_and_errors;
#[cfg(test)]
mod write_index;
#[cfg(test)]
mod write_keeps_existing_meta;
pub mod write_kernel_source;
#[cfg(test)]
mod write_kv;
#[cfg(test)]
mod write_many_and_delete_follow_the_contract;
#[cfg(test)]
mod write_many_binds_gpu_built_entries;
#[cfg(test)]
mod write_many_stops_at_first_error;
#[cfg(test)]
mod write_model_encoder;
#[cfg(test)]
mod write_model_subengine;
#[cfg(test)]
mod write_numbers_follow_application_order;
#[cfg(test)]
mod write_parts;
#[cfg(test)]
mod write_read_delete;
#[cfg(test)]
mod write_read_replace;
#[cfg(test)]
mod write_read_roundtrip_with_offset;
#[cfg(test)]
mod write_safetensors_encoder;
#[cfg(test)]
mod write_safetensors_model;
#[cfg(test)]
mod write_safetensors_transformer;
mod write_slot;
mod write_temp_index;
#[cfg(test)]
mod write_temp_parquet;
#[cfg(test)]
mod write_then_read_roundtrip;
mod write_then_rename;
#[cfg(test)]
mod write_weights_cuda;
#[cfg(test)]
mod write_weights_vram;
#[cfg(test)]
mod write_with_wrong_length_panics_without_effect;
#[cfg(test)]
mod writer_embedding;
#[cfg(test)]
mod writer_segment;
#[cfg(test)]
mod writer_delete;
#[cfg(test)]
mod writer_passes_errors_through_and_keeps_state;
mod writer_properties;
#[cfg(test)]
mod writer_properties_are_applied;
#[cfg(test)]
mod writer_returns_identity_of_this_write;
#[cfg(test)]
mod writer_survives_poisoned_lock;
#[cfg(test)]
mod writer_write_many_in_input_order;
#[cfg(test)]
mod writes_are_read_back_and_upserted;
#[cfg(test)]
mod writes_snapshot_and_marks_saved_once;
#[cfg(test)]
mod wrong_architecture_is_incompatible;
#[cfg(test)]
mod wrong_dimension_in_schema_fails;
#[cfg(test)]
mod wrong_epochs_are_rejected_without_side_effects;
#[cfg(test)]
mod wrong_hidden_size_is_incompatible;
#[cfg(test)]
mod wrong_model_type_is_incompatible;
#[cfg(test)]
mod wrong_weight_shape;
#[cfg(test)]
mod z_score_none_for_constant_scores;
#[cfg(test)]
mod zero_budget_applies_nothing;
#[cfg(test)]
mod zero_budget_runs_one_chunk;
#[cfg(test)]
mod zero_budget_skips_everything;
#[cfg(test)]
mod zero_buffer_behaves_like_one;
#[cfg(test)]
mod zero_capacity;
#[cfg(test)]
mod zero_capacity_arena;
#[cfg(test)]
mod zero_capacity_arena_is_empty;
#[cfg(test)]
mod zero_capacity_becomes_one;
#[cfg(test)]
mod zero_capacity_load_clears_kind_and_positive_capacity_is_inert;
#[cfg(test)]
mod zero_density_loads_every_touched_segment;
#[cfg(test)]
mod zero_dimension_is_rejected;
#[cfg(test)]
mod zero_dimensions_follow_shape_rules;
#[cfg(test)]
mod zero_elapsed_is_ignored;
#[cfg(test)]
mod zero_entries_is_valid_sample;
#[cfg(test)]
mod zero_form_decodes_to_default;
#[cfg(test)]
mod zero_heads_are_a_load_error;
#[cfg(test)]
mod zero_k_and_empty_batch;
#[cfg(test)]
mod zero_k_scorer_yields_empty_lists;
#[cfg(test)]
mod zero_k_takes_nothing;
#[cfg(test)]
mod zero_length_access_is_noop;
#[cfg(test)]
mod zero_length_access_is_noop_without_backend_call;
#[cfg(test)]
mod zero_length_access_past_end_fails;
#[cfg(test)]
mod zero_length_claim_succeeds_while_pointer_is_within_capacity;
#[cfg(test)]
mod zero_max_len_is_invalid;
#[cfg(test)]
mod zero_max_seq_len_is_truncation_error;
#[cfg(test)]
mod zero_median_does_not_divide_by_zero;
#[cfg(test)]
mod zero_sample_first_still_seeds;
#[cfg(test)]
mod zero_subengines_still_wakes_on_push;
#[cfg(test)]
mod zero_threads_raised_to_one;
#[cfg(test)]
mod zero_threshold_merges_nothing;
#[cfg(test)]
mod zero_top_k_is_rejected_for_both_scorers;

pub use alloc_granule::ALLOC_GRANULE;
pub use abort::Abort;
pub use abort_cause::AbortCause;
pub use access::Access;
pub use access_error::AccessError;
pub use access_kind::AccessKind;
pub use access_method::AccessMethod;
pub use access_region::AccessRegion;
pub use access_sink::AccessSink;
pub use adapter_error::AdapterError;
pub use addon_error::AddonError;
pub use addon_output::AddonOutput;
pub use addr::Addr;
pub use addr_layout::AddrLayout;
pub use addr_layout_error::AddrLayoutError;
pub use address_map::AddressMap;
pub use advance_error::AdvanceError;
pub use advice::Advice;
pub use advice_error::AdviceError;
pub use advice_slot::AdviceSlot;
pub use advice_target::AdviceTarget;
pub use affinity::Affinity;
pub use alloc_error::AllocError;
pub use allocator::Allocator;
pub use allocator_error::AllocatorError;
pub use allocator_set::AllocatorSet;
pub use allocator_set_error::AllocatorSetError;
pub use annotated::Annotated;
pub use arch_level::ArchLevel;
pub use arena::Arena;
pub use arena_budget::ArenaBudget;
pub use arena_bytes::ArenaBytes;
pub use arena_capacities::ArenaCapacities;
pub use arena_kind::ArenaKind;
pub use arena_offset::ArenaOffset;
pub use arena_set::ArenaSet;
pub use assessment::Assessment;
pub use axis_capability::AxisCapability;
pub use batch_rows_index::BATCH_ROWSIndex;
pub use bf16_compute::BF16_COMPUTE;
pub use block_threads::BLOCK_THREADS;
pub use buckets::BUCKETS;
pub use backend_error_embedding::BackendErrorEmbedding;
pub use backend_error_memory::BackendErrorMemory;
pub use backend_factory::BackendFactory;
pub use background_pool::BackgroundPool;
pub use batch::Batch;
pub use batch_class::BatchClass;
pub use batch_compute::BatchCompute;
pub use batch_config::BatchConfig;
pub use batch_error_batching::BatchErrorBatching;
pub use batch_error_bench::BatchErrorBench;
pub use batch_error_kernel::BatchErrorKernel;
pub use batch_executor::BatchExecutor;
pub use batch_id::BatchId;
pub use batch_info::BatchInfo;
pub use batch_input::BatchInput;
pub use batch_inputs::BatchInputs;
pub use batch_interface::BatchInterface;
pub use batch_kernel::BatchKernel;
pub use batch_key::BatchKey;
pub use batch_limit::BatchLimit;
pub use batch_meta::BatchMeta;
pub use batch_mode::BatchMode;
pub use batch_payload::BatchPayload;
pub use batch_probe::BatchProbe;
pub use batch_runner::BatchRunner;
pub use batch_spec::BatchSpec;
pub use batch_success::BatchSuccess;
pub use bench_error::BenchError;
pub use binding::Binding;
pub use blocking_error::BlockingError;
pub use bookkeeping::Bookkeeping;
pub use budget::Budget;
pub use budget_error::BudgetError;
pub use budget_status::BudgetStatus;
pub use built_encoder::BuiltEncoder;
pub use built_index::BuiltIndex;
pub use bump_segment::BumpSegment;
pub use byte_range::ByteRange;
pub use cargo_manifest_path::CARGO_MANIFEST_PATH;
pub use col_change_stamp::COL_CHANGE_STAMP;
pub use col_char_end::COL_CHAR_END;
pub use col_char_start::COL_CHAR_START;
pub use col_checksum::COL_CHECKSUM;
pub use col_entry_id::COL_ENTRY_ID;
pub use col_target_file::COL_TARGET_FILE;
pub use col_vector::COL_VECTOR;
pub use constant_row_eps::CONSTANT_ROW_EPS;
pub use cpu_docs::CPU_DOCS;
pub use cuda_build::CUDA_BUILD;
pub use cuda_release::CUDA_RELEASE;
pub use cuda_version::CUDA_VERSION;
pub use calibration_backend::CalibrationBackend;
pub use calibration_config::CalibrationConfig;
pub use calibration_error::CalibrationError;
pub use calibration_record::CalibrationRecord;
pub use calibration_report::CalibrationReport;
pub use calibration_request::CalibrationRequest;
pub use calibration_store::CalibrationStore;
pub use candidate_backpressure::CandidateBackpressure;
pub use candidate_similarity::CandidateSimilarity;
pub use candidate_source::CandidateSource;
pub use capability_config::CapabilityConfig;
pub use capability_error::CapabilityError;
pub use capability_set::CapabilitySet;
pub use cell_id::CellId;
pub use cell_selector::CellSelector;
pub use centroid_id::CentroidId;
pub use centroid_resolver::CentroidResolver;
pub use chain_input::ChainInput;
pub use chain_kind::ChainKind;
pub use chain_node::ChainNode;
pub use chain_start::ChainStart;
pub use change::Change;
pub use change_check::ChangeCheck;
pub use change_error::ChangeError;
pub use change_event::ChangeEvent;
pub use change_handle::ChangeHandle;
pub use change_kind::ChangeKind;
pub use change_status::ChangeStatus;
pub use channel::Channel;
pub use check_reason::CheckReason;
pub use checksum_fn::ChecksumFn;
pub use checksum_mismatch::ChecksumMismatch;
pub use checksum_provider::ChecksumProvider;
pub use chunk_error::ChunkError;
pub use chunk_outcome::ChunkOutcome;
pub use chunk_sizer::ChunkSizer;
pub use claim_error_task::ClaimErrorTask;
pub use claim_error_write::ClaimErrorWrite;
pub use claim_queue::ClaimQueue;
pub use claim_write::ClaimWrite;
pub use class_deadline::ClassDeadline;
pub use clock::Clock;
pub use code_image::CodeImage;
pub use code_kind::CodeKind;
pub use collected_result::CollectedResult;
pub use collector_chain::CollectorChain;
pub use collector_load::CollectorLoad;
pub use combination::Combination;
pub use combination_error::CombinationError;
pub use communication_slot::CommunicationSlot;
pub use compaction_plan::CompactionPlan;
pub use compare_error::CompareError;
pub use compare_report::CompareReport;
pub use compile_request::CompileRequest;
pub use compiler_error::CompilerError;
pub use complete_error::CompleteError;
pub use completion_callback::CompletionCallback;
pub use completion_error::CompletionError;
pub use completion_event::CompletionEvent;
pub use completion_notifier::CompletionNotifier;
pub use compute_capability::ComputeCapability;
pub use compute_d_types::ComputeDTypes;
pub use compute_error::ComputeError;
pub use compute_path::ComputePath;
pub use config_error::ConfigError;
pub use content_check::ContentCheck;
pub use continuation_handler::ContinuationHandler;
pub use counters::Counters;
pub use cpu_backend::CpuBackend;
pub use cpu_batch_compute::CpuBatchCompute;
pub use cpu_compute_error::CpuComputeError;
pub use cpu_config::CpuConfig;
pub use cpu_context::CpuContext;
pub use cpu_deps::CpuDeps;
pub use cpu_error::CpuError;
pub use cpu_features::CpuFeatures;
pub use cpu_index_spec::CpuIndexSpec;
pub use cpu_kernel_register::CpuKernelRegister;
pub use cpu_lane_factory::CpuLaneFactory;
pub use cpu_manager::CpuManager;
pub use cpu_measurer::CpuMeasurer;
pub use cpu_path_policy::CpuPathPolicy;
pub use cpu_payload::CpuPayload;
pub use cpu_score_kernel::CpuScoreKernel;
pub use cpu_score_request::CpuScoreRequest;
pub use cpu_score_result::CpuScoreResult;
pub use cpu_scored::CpuScored;
pub use cpu_subengine::CpuSubengine;
pub use cpu_subengine_config::CpuSubengineConfig;
pub use cpu_topology::CpuTopology;
pub use cuda_backend::CudaBackend;
pub use cycle_guard::CycleGuard;
pub use cycle_observer::CycleObserver;
pub use default_alpha::DEFAULT_ALPHA;
pub use default_chunk_budget_ns::DEFAULT_CHUNK_BUDGET_NS;
pub use default_density::DEFAULT_DENSITY;
pub use default_dim::DEFAULT_DIM;
pub use default_direct_map_max_bytes::DEFAULT_DIRECT_MAP_MAX_BYTES;
pub use default_docs::DEFAULT_DOCS;
pub use default_headroom::DEFAULT_HEADROOM;
pub use default_max_len::DEFAULT_MAX_LEN;
pub use default_max_queries::DEFAULT_MAX_QUERIES;
pub use default_merge_threshold::DEFAULT_MERGE_THRESHOLD;
pub use default_min_len::DEFAULT_MIN_LEN;
pub use default_normalization::DEFAULT_NORMALIZATION;
pub use default_queries::DEFAULT_QUERIES;
pub use default_seed::DEFAULT_SEED;
pub use default_segment_bytes::DEFAULT_SEGMENT_BYTES;
pub use default_target::DEFAULT_TARGET;
pub use default_top_k::DEFAULT_TOP_K;
pub use default_window_ns::DEFAULT_WINDOW_NS;
#[cfg(test)]
pub use device_origin::DEVICE_ORIGIN;
#[cfg(test)]
pub use dim_fixture::DIMFixture;
pub use driver_version::DRIVER_VERSION;
pub use d_type::DType;
pub use data_shape::DataShape;
pub use decode_error::DecodeError;
pub use decoded_batch::DecodedBatch;
pub use defer_reason::DeferReason;
pub use descriptor::Descriptor;
pub use detect_error::DetectError;
pub use detected_capabilities::DetectedCapabilities;
pub use deviation::Deviation;
pub use deviation_config::DeviationConfig;
pub use deviation_kind::DeviationKind;
pub use deviation_outcome::DeviationOutcome;
pub use device_addr::DeviceAddr;
pub use device_block::DeviceBlock;
pub use device_handle::DeviceHandle;
pub use device_kind::DeviceKind;
pub use device_readback::DeviceReadback;
pub use device_result::DeviceResult;
pub use device_transfer::DeviceTransfer;
pub use device_transfer_error::DeviceTransferError;
pub use discard_reason::DiscardReason;
pub use dispersion::Dispersion;
pub use doc_range_scorer::DocRangeScorer;
pub use doc_segment::DocSegment;
pub use doc_source::DocSource;
pub use doorbell::Doorbell;
pub use doorbell_cell::DoorbellCell;
pub use doorbell_error::DoorbellError;
pub use drained::Drained;
pub use driver_function_driver::DriverFunctionDriver;
pub use driver_info::DriverInfo;
pub use driver_launcher_driver::DriverLauncherDriver;
pub use driver_loader_driver::DriverLoaderDriver;
pub use e5_small_model_id::E5_SMALL_MODEL_ID;
pub use e5_small_repo_dir::E5_SMALL_REPO_DIR;
pub use ema_alpha::EMA_ALPHA;
pub use encoder_init_cost::ENCODER_INIT_COST;
pub use entry_score_dot::ENTRY_SCORE_DOT;
pub use entry_score_negl2::ENTRY_SCORE_NEGL2;
pub use embed_mode::EmbedMode;
pub use embedding_backend::EmbeddingBackend;
pub use embedding_error::EmbeddingError;
pub use embedding_input::EmbeddingInput;
pub use embedding_mode::EmbeddingMode;
pub use embedding_target::EmbeddingTarget;
pub use embedding_task::EmbeddingTask;
pub use embedding_write::EmbeddingWrite;
pub use encoded_sequence::EncodedSequence;
pub use encoder::Encoder;
pub use encoder_build_error::EncoderBuildError;
pub use encoder_error::EncoderError;
pub use encoder_factory::EncoderFactory;
pub use encoder_resource::EncoderResource;
pub use encoding_error::EncodingError;
pub use encoding_schema::EncodingSchema;
pub use engine::Engine;
pub use engine_builder::EngineBuilder;
pub use engine_error::EngineError;
pub use engine_payload::EnginePayload;
pub use engine_sink::EngineSink;
pub use engine_step::EngineStep;
pub use engine_wiring::EngineWiring;
pub use enqueue::Enqueue;
pub use enqueue_error::EnqueueError;
pub use ensure_report::EnsureReport;
pub use ensure_summary::EnsureSummary;
pub use entry_address::EntryAddress;
pub use entry_data::EntryData;
pub use entry_error::EntryError;
pub use entry_id::EntryId;
pub use entry_identity::EntryIdentity;
pub use entry_metadata::EntryMetadata;
pub use entry_ref::EntryRef;
pub use entry_set::EntrySet;
pub use entry_store::EntryStore;
pub use epoch::Epoch;
pub use estimator::Estimator;
pub use event::Event;
pub use event_error::EventError;
pub use event_signal::EventSignal;
pub use evict_key::EvictKey;
pub use evict_reason::EvictReason;
pub use eviction::Eviction;
pub use eviction_decision::EvictionDecision;
pub use eviction_error::EvictionError;
pub use eviction_outcome::EvictionOutcome;
pub use eviction_policy::EvictionPolicy;
pub use exec_batch::ExecBatch;
pub use exec_config::ExecConfig;
pub use exec_error::ExecError;
pub use execution_environment::ExecutionEnvironment;
pub use expand_error_expander::ExpandErrorExpander;
pub use expand_error_processor::ExpandErrorProcessor;
pub use expand_step::ExpandStep;
pub use expander::Expander;
pub use expansion_context::ExpansionContext;
pub use expansion_control::ExpansionControl;
pub use export_error::ExportError;
pub use exported::Exported;
pub use exported_entry::ExportedEntry;
pub use extensions::Extensions;
pub use extent::Extent;
pub use fnv_offset::FNV_OFFSET;
#[cfg(test)]
pub use fake_services::FakeServices;
pub use feed_factory::FeedFactory;
pub use feed_step::FeedStep;
pub use file_info::FileInfo;
pub use file_lazy_index::FileLazyIndex;
pub use file_meta::FileMeta;
pub use file_record::FileRecord;
pub use fingerprint::Fingerprint;
pub use finished_handler::FinishedHandler;
pub use finished_lane::FinishedLane;
pub use finished_router::FinishedRouter;
#[cfg(test)]
pub use fixed_index::FixedIndex;
pub use fixed_layout::FixedLayout;
#[cfg(test)]
pub use fixture_fixture::FixtureFixture;
pub use flight_completer::FlightCompleter;
pub use flight_load::FlightLoad;
pub use flight_role::FlightRole;
pub use float_batch::FloatBatch;
pub use follow_up::FollowUp;
pub use follow_up_sink::FollowUpSink;
pub use format_decoder::FormatDecoder;
pub use format_error::FormatError;
pub use fp16_first_policy::Fp16FirstPolicy;
pub use free_error::FreeError;
#[cfg(test)]
pub use fresh_index::FreshIndex;
pub use front_point::FrontPoint;
pub use fused_io::FusedIo;
pub use fused_max_sim::FusedMaxSim;
pub use gpu_flush_bytes::GPU_FLUSH_BYTES;
pub use gpu_name::GPU_NAME;
pub use gpu_warmup_ns::GPU_WARMUP_NS;
pub use gap::Gap;
pub use gap_context::GapContext;
pub use gap_guard::GapGuard;
pub use gap_kind::GapKind;
pub use gap_report_consistency::GapReportConsistency;
pub use gap_report_types::GapReportTypes;
pub use generation::Generation;
pub use geometry_load_strategy::GeometryLoadStrategy;
pub use gpu_backend_backend::GpuBackendBackend;
pub use gpu_backend_gpu::GpuBackendGpu;
pub use gpu_batch_compute::GpuBatchCompute;
pub use gpu_completion::GpuCompletion;
pub use gpu_config::GpuConfig;
pub use gpu_device_info::GpuDeviceInfo;
pub use gpu_device_manager::GpuDeviceManager;
pub use gpu_device_manager_config::GpuDeviceManagerConfig;
pub use gpu_error::GpuError;
pub use gpu_event_backend::GpuEventBackend;
pub use gpu_index_stats::GpuIndexStats;
pub use gpu_kernel::GpuKernel;
pub use gpu_kernel_error::GpuKernelError;
pub use gpu_kernels::GpuKernels;
pub use gpu_lane_factory::GpuLaneFactory;
pub use gpu_launcher::GpuLauncher;
pub use gpu_manager::GpuManager;
pub use gpu_manager_config::GpuManagerConfig;
pub use gpu_manager_error::GpuManagerError;
pub use gpu_measurer::GpuMeasurer;
pub use gpu_probe::GpuProbe;
pub use gpu_rig::GpuRig;
pub use gpu_services::GpuServices;
pub use gpu_shared::GpuShared;
pub use gpu_subengine::GpuSubengine;
pub use gpu_write_ticket::GpuWriteTicket;
pub use hash_algorithm::HASH_ALGORITHM;
pub use hash_version::HASH_VERSION;
pub use handle_factory::HandleFactory;
pub use has_operation_kind::HasOperationKind;
pub use has_resource_requirements::HasResourceRequirements;
pub use hash_algorithm_enum::HashAlgorithm;
pub use hit_location::HitLocation;
pub use hit_producer::HitProducer;
pub use hit_resolve_error::HitResolveError;
pub use hit_result::HitResult;
pub use hit_topk::HitTopk;
pub use hooks::Hooks;
pub use host_root_slot::HostRootSlot;
pub use host_source::HostSource;
pub use index_format::INDEX_FORMAT;
pub use invalid_offset::INVALID_OFFSET;
pub use identity_normalizer::IdentityNormalizer;
pub use idle_notice::IdleNotice;
pub use idle_notification::IdleNotification;
pub use index::Index;
pub use index_arena_source::IndexArenaSource;
pub use index_build::IndexBuild;
pub use index_build_error::IndexBuildError;
pub use index_error::IndexError;
pub use index_header::IndexHeader;
pub use index_id::IndexId;
pub use index_load::IndexLoad;
pub use index_manager::IndexManager;
pub use index_memory::IndexMemory;
pub use index_op_error::IndexOpError;
pub use index_operations::IndexOperations;
pub use index_residency::IndexResidency;
pub use index_saver::IndexSaver;
pub use index_segment::IndexSegment;
pub use index_slot::IndexSlot;
pub use index_spec::IndexSpec;
pub use index_writer::IndexWriter;
pub use init_request::InitRequest;
pub use init_starter::InitStarter;
pub use isa::Isa;
pub use iteration_outcome::IterationOutcome;
pub use job_error::JobError;
pub use job_future::JobFuture;
pub use kernel_dense_dot::KERNEL_DENSE_DOT;
pub use kernel_fused_maxsim::KERNEL_FUSED_MAXSIM;
pub use kernel_score_dot::KERNEL_SCORE_DOT;
pub use kernel_score_negl2::KERNEL_SCORE_NEGL2;
pub use key_compute_dtype::KEY_COMPUTE_DTYPE;
pub use key_dimension::KEY_DIMENSION;
pub use key_hash_algorithm::KEY_HASH_ALGORITHM;
pub use key_hash_version::KEY_HASH_VERSION;
pub use key_max_seq_len::KEY_MAX_SEQ_LEN;
pub use key_max_stamp::KEY_MAX_STAMP;
pub use key_model_id::KEY_MODEL_ID;
pub use key_model_revision::KEY_MODEL_REVISION;
pub use key_normalization::KEY_NORMALIZATION;
pub use key_passage_prefix::KEY_PASSAGE_PREFIX;
pub use key_pooling::KEY_POOLING;
pub use key_preprocessing_id::KEY_PREPROCESSING_ID;
pub use key_query_prefix::KEY_QUERY_PREFIX;
pub use key_schema_version::KEY_SCHEMA_VERSION;
pub use key_storage_dtype::KEY_STORAGE_DTYPE;
pub use key_tokenizer_fingerprint::KEY_TOKENIZER_FINGERPRINT;
pub use kernel::Kernel;
pub use kernel_compiler::KernelCompiler;
pub use kernel_error::KernelError;
pub use kernel_function::KernelFunction;
pub use kernel_hit::KernelHit;
pub use kernel_key::KernelKey;
pub use kernel_mode::KernelMode;
pub use kernel_params::KernelParams;
pub use kernel_provider::KernelProvider;
pub use kernel_register::KernelRegister;
pub use kernel_source::KernelSource;
pub use kernel_sync::KernelSync;
pub use knee::Knee;
pub use lane::Lane;
pub use lane_config::LaneConfig;
pub use lane_error::LaneError;
pub use lane_factory::LaneFactory;
pub use lane_kind::LaneKind;
pub use lane_resource::LaneResource;
pub use lane_resource_config::LaneResourceConfig;
pub use lane_set_error::LaneSetError;
pub use late_sink::LateSink;
pub use launch::Launch;
pub use launch_args::LaunchArgs;
pub use launch_config::LaunchConfig;
pub use launch_error::LaunchError;
pub use launch_key::LaunchKey;
pub use launch_lane::LaunchLane;
pub use launch_mode::LaunchMode;
pub use launch_outcome::LaunchOutcome;
pub use launch_report::LaunchReport;
pub use launcher::Launcher;
pub use layout::Layout;
pub use layout_error::LayoutError;
pub use lazy_index::LazyIndex;
pub use lazy_index_file::LazyIndexFile;
pub use lease_manifest::LeaseManifest;
pub use lease_resource::LeaseResource;
pub use length_mismatch::LengthMismatch;
pub use level::Level;
pub use lib_kernel_entry::LibKernelEntry;
pub use lib_kernel_fn::LibKernelFn;
pub use lib_tensor::LibTensor;
pub use library_kernel_source::LibraryKernelSource;
pub use lifecycle_config::LifecycleConfig;
pub use lifecycle_error::LifecycleError;
pub use load_failure::LoadFailure;
pub use load_manager::LoadManager;
pub use load_meter::LoadMeter;
pub use load_plan::LoadPlan;
pub use load_policy::LoadPolicy;
pub use load_report::LoadReport;
pub use load_reporting::LoadReporting;
pub use load_request::LoadRequest;
pub use load_ticket::LoadTicket;
pub use loaded_binding::LoadedBinding;
pub use loaded_encoder::LoadedEncoder;
pub use loaded_entry::LoadedEntry;
pub use loaded_load::LoadedLoad;
pub use loaded_queue::LoadedQueue;
pub use loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
pub use loaded_segment_types::LoadedSegmentTypes;
pub use loaded_tokenizer::LoadedTokenizer;
pub use loaded_weights::LoadedWeights;
pub use mask_value::MASK_VALUE;
pub use max_align_memory::MAX_ALIGNMemory;
pub use max_load_retries::MAX_LOAD_RETRIES;
pub use max_reps::MAX_REPS;
#[cfg(test)]
pub use max_tokens_fixture::MAX_TOKENSFixture;
pub use mib_arenas::MIBArenas;
#[cfg(test)]
pub use mib_fixture::MIBFixture;
pub use min_acquire_cc::MIN_ACQUIRE_CC;
pub use min_alignment::MIN_ALIGNMENT;
pub use min_dispersion_samples::MIN_DISPERSION_SAMPLES;
pub use min_reps::MIN_REPS;
pub use managed_index::ManagedIndex;
pub use manager_error::ManagerError;
pub use manager_status::ManagerStatus;
pub use manifest::Manifest;
pub use manifest_error::ManifestError;
pub use manifest_generation::ManifestGeneration;
pub use manifest_store::ManifestStore;
pub use map_error::MapError;
pub use mapping_change::MappingChange;
pub use mapping_snapshot::MappingSnapshot;
pub use mapping_source::MappingSource;
pub use mapping_store::MappingStore;
pub use materialization::Materialization;
pub use materialize_error::MaterializeError;
pub use materialized::Materialized;
pub use max_sim_error::MaxSimError;
pub use max_sim_op::MaxSimOp;
pub use measure::Measure;
pub use measure_backend::MeasureBackend;
pub use measure_config::MeasureConfig;
pub use measure_error::MeasureError;
pub use measurement::Measurement;
pub use measurement_result::MeasurementResult;
pub use mem_info::MemInfo;
pub use memory_backend::MemoryBackend;
pub use memory_class::MemoryClass;
pub use memory_query::MemoryQuery;
pub use meta_error::MetaError;
pub use meta_fields::MetaFields;
pub use metric::Metric;
pub use metrics::Metrics;
pub use mirror_item::MirrorItem;
pub use mirror_report::MirrorReport;
pub use mismatch::Mismatch;
#[cfg(test)]
pub use missing_index::MissingIndex;
pub use missing_policy::MissingPolicy;
pub use missing_resolution::MissingResolution;
pub use mmap_advisor::MmapAdvisor;
#[cfg(test)]
pub use mock_backend_fixture::MockBackendFixture;
pub use mock_event_control::MockEventControl;
pub use model_config_error::ModelConfigError;
pub use model_descriptor::ModelDescriptor;
pub use model_descriptors::ModelDescriptors;
pub use model_id::ModelId;
pub use model_registry::ModelRegistry;
pub use model_setup::ModelSetup;
pub use module_loader::ModuleLoader;
pub use monotonic_clock::MonotonicClock;
pub use multi_vector_config::MultiVectorConfig;
pub use multi_vector_schema::MultiVectorSchema;
pub use mutation_error::MutationError;
pub use noise_floor::NOISE_FLOOR;
pub use norm_epsilon::NORM_EPSILON;
pub use no_overflow::NO_OVERFLOW;
pub use no_valid_token_score::NO_VALID_TOKEN_SCORE;
pub use name::Name;
pub use never_pending::NeverPending;
pub use no_cycle_observer::NoCycleObserver;
pub use no_warm_up::NoWarmUp;
pub use node_id::NodeId;
pub use normalization::Normalization;
pub use normalization_params::NormalizationParams;
pub use normalize_error::NormalizeError;
pub use normalizer_loader::NormalizerLoader;
pub use notification_topology::NotificationTopology;
pub use notifier_worker::NotifierWorker;
pub use nvcc_compiler_nvcc::NvccCompilerNvcc;
pub use op_meta::OpMeta;
pub use open_error::OpenError;
pub use open_options::OpenOptions;
pub use operation_config::OperationConfig;
pub use operation_descriptor::OperationDescriptor;
pub use operation_kind::OperationKind;
pub use operation_node::OperationNode;
pub use operation_params::OperationParams;
pub use ops_queue::OpsQueue;
pub use outcome::Outcome;
pub use output_error::OutputError;
pub use output_handle::OutputHandle;
pub use owned_payload::OwnedPayload;
pub use page_range::PageRange;
pub use parquet_decoder::ParquetDecoder;
pub use path_policy::PathPolicy;
pub use payload_checksums::PayloadChecksums;
pub use payload_index::PayloadIndex;
pub use payload_ref::PayloadRef;
pub use pending_flag::PendingFlag;
pub use pending_tasks::PendingTasks;
pub use persist_error::PersistError;
pub use pin::Pin;
pub use pin_count::PinCount;
pub use pinned_buffer::PinnedBuffer;
pub use plan_error::PlanError;
pub use plan_error_fn::PlanErrorFn;
pub use plan_step::PlanStep;
pub use planned_node::PlannedNode;
pub use planned_op::PlannedOp;
pub use planned_operation::PlannedOperation;
pub use planned_step::PlannedStep;
pub use planner::Planner;
pub use planner_builder::PlannerBuilder;
pub use planner_config_error::PlannerConfigError;
pub use pool_config::PoolConfig;
pub use pool_error::PoolError;
pub use pool_norm::PoolNorm;
pub use pool_norm_error::PoolNormError;
pub use pool_norm_output::PoolNormOutput;
pub use pooling::Pooling;
pub use precision::Precision;
pub use precision_error::PrecisionError;
pub use precision_profile::PrecisionProfile;
pub use preemption_gate::PreemptionGate;
pub use prefix_resolver::PrefixResolver;
pub use priority::Priority;
pub use probe_error::ProbeError;
pub use processor::Processor;
pub use profile_error::ProfileError;
pub use profile_selector::ProfileSelector;
pub use progress_counter::ProgressCounter;
pub use projection::Projection;
pub use projection_error::ProjectionError;
pub use projection_layer::ProjectionLayer;
pub use ptr_cell::PtrCell;
pub use pull_filter::PullFilter;
pub use push_error::PushError;
pub use query::Query;
pub use query_batch::QueryBatch;
pub use query_guard::QueryGuard;
pub use queue::Queue;
pub use queue_consumer::QueueConsumer;
pub use queue_error::QueueError;
pub use queue_kind::QueueKind;
pub use queue_registrations::QueueRegistrations;
pub use racy_window::RACY_WINDOW;
pub use read_batch_rows::READ_BATCH_ROWS;
pub use reference_cc::REFERENCE_CC;
pub use resource_key::RESOURCE_KEY;
pub use root_sentinel::ROOT_SENTINEL;
pub use ram_data::RamData;
pub use ram_source::RamSource;
pub use range_cursor::RangeCursor;
pub use range_full::RangeFull;
pub use range_resolver::RangeResolver;
pub use range_scorer::RangeScorer;
pub use raw_entry_id::RawEntryId;
pub use readback_error::ReadbackError;
pub use reader_id::ReaderId;
pub use readers::Readers;
pub use reconcile_outcome::ReconcileOutcome;
pub use reconcile_summary::ReconcileSummary;
pub use reconciler::Reconciler;
pub use reconciliation::Reconciliation;
pub use reference_index::ReferenceIndex;
pub use region_backend::RegionBackend;
pub use region_error::RegionError;
pub use region_handle::RegionHandle;
pub use registration::Registration;
pub use registry_error::RegistryError;
pub use release_outcome::ReleaseOutcome;
pub use released_segment::ReleasedSegment;
pub use replacement_budget::ReplacementBudget;
pub use replacement_info::ReplacementInfo;
pub use report_config::ReportConfig;
pub use report_entry::ReportEntry;
pub use report_error::ReportError;
pub use report_hit::ReportHit;
pub use report_options::ReportOptions;
pub use requirements::Requirements;
pub use rerank_policy::RerankPolicy;
pub use reservation::Reservation;
pub use residency_backend::ResidencyBackend;
pub use residency_controller::ResidencyController;
pub use residency_directory::ResidencyDirectory;
pub use residency_error_index::ResidencyErrorIndex;
pub use residency_error_residency::ResidencyErrorResidency;
pub use resident_load_strategy::ResidentLoadStrategy;
pub use resident_reconcile::ResidentReconcile;
pub use resolution_calibration::ResolutionCalibration;
pub use resolution_hit::ResolutionHit;
pub use resolve_context::ResolveContext;
pub use resolve_error::ResolveError;
pub use resolved_hit::ResolvedHit;
pub use resolved_normalization::ResolvedNormalization;
pub use resource_exec::ResourceExec;
pub use resource_key_type::ResourceKey;
pub use resource_kind::ResourceKind;
pub use resource_loader::ResourceLoader;
pub use resource_registry::ResourceRegistry;
pub use resource_requirements::ResourceRequirements;
pub use resource_resolver::ResourceResolver;
pub use resource_slot::ResourceSlot;
pub use resource_state::ResourceState;
pub use resource_status::ResourceStatus;
pub use result_error_chain::ResultErrorChain;
pub use result_error_queue::ResultErrorQueue;
pub use result_kind::ResultKind;
pub use root_slot::RootSlot;
pub use row_metrics::RowMetrics;
pub use row_span::RowSpan;
pub use run_outcome::RunOutcome;
pub use schema_version_calibration::SCHEMA_VERSIONCalibration;
pub use schema_version_index::SCHEMA_VERSIONIndex;
#[cfg(test)]
pub use segments_base::SEGMENTS_BASE;
#[cfg(test)]
pub use segment_bytes_fixture::SEGMENT_BYTESFixture;
pub use segment_bytes_table::SEGMENT_BYTESTable;
#[cfg(test)]
pub use slots_per_segment::SLOTS_PER_SEGMENT;
#[cfg(test)]
pub use slot_bytes_fixture::SLOT_BYTESFixture;
pub use stable_max_spread::STABLE_MAX_SPREAD;
pub use state_size::STATE_SIZE;
pub use save_config::SaveConfig;
pub use save_error::SaveError;
pub use save_outcome::SaveOutcome;
pub use scope::Scope;
pub use scope_kind::ScopeKind;
pub use scope_resolver::ScopeResolver;
pub use scope_resolver_registry::ScopeResolverRegistry;
pub use score_transform::ScoreTransform;
pub use scored_hit_result::ScoredHitResult;
pub use scorer_choice::ScorerChoice;
pub use scorer_error::ScorerError;
pub use scoring::Scoring;
pub use scoring_plan::ScoringPlan;
pub use segment::Segment;
pub use segment_arena::SegmentArena;
pub use segment_arena_config::SegmentArenaConfig;
pub use segment_arena_error::SegmentArenaError;
pub use segment_binding::SegmentBinding;
pub use segment_desc::SegmentDesc;
pub use segment_directory::SegmentDirectory;
pub use segment_entry::SegmentEntry;
pub use segment_id::SegmentId;
pub use segment_layout::SegmentLayout;
pub use segment_sink_device_transfer::SegmentSinkDeviceTransfer;
pub use segment_spec::SegmentSpec;
pub use segment_stats::SegmentStats;
pub use segment_table::SegmentTable;
pub use segment_view::SegmentView;
pub use segment_writer::SegmentWriter;
pub use selection_error::SelectionError;
pub use shape_class::ShapeClass;
pub use shape_error::ShapeError;
pub use shape_source::ShapeSource;
pub use shared_bytes::SharedBytes;
pub use shared_lane::SharedLane;
pub use shared_tokenizer::SharedTokenizer;
pub use shutdown_report::ShutdownReport;
pub use side::Side;
pub use similarity_error::SimilarityError;
pub use similarity_job::SimilarityJob;
pub use similarity_output::SimilarityOutput;
pub use similarity_params::SimilarityParams;
pub use similarity_report::SimilarityReport;
pub use similarity_spec::SimilaritySpec;
pub use single_flight::SingleFlight;
pub use sink_error_struct::SinkError;
pub use skip_reason::SkipReason;
pub use slot_assignment::SlotAssignment;
pub use slot_class::SlotClass;
pub use slot_error::SlotError;
pub use slot_id::SlotId;
pub use slot_info::SlotInfo;
pub use slot_kernel::SlotKernel;
pub use slot_map::SlotMap;
pub use slot_meta::SlotMeta;
pub use slot_move::SlotMove;
pub use slot_output::SlotOutput;
pub use slot_ref::SlotRef;
pub use slot_report::SlotReport;
pub use slot_state::SlotState;
pub use slot_states::SlotStates;
pub use slot_updates::SlotUpdates;
pub use snapshot::Snapshot;
pub use snapshot_entry::SnapshotEntry;
pub use snapshot_source::SnapshotSource;
pub use snapshot_token::SnapshotToken;
pub use softmax::Softmax;
pub use source_error_query::SourceErrorQuery;
pub use source_error_similarity::SourceErrorSimilarity;
pub use source_ref::SourceRef;
pub use stability::Stability;
pub use stage_addons::StageAddons;
pub use stage_calibration::StageCalibration;
pub use stage_worker::StageWorker;
pub use staging_error::StagingError;
pub use staging_ring::StagingRing;
pub use stamp::Stamp;
pub use stamp_counter::StampCounter;
pub use stamp_error::StampError;
pub use stamp_observer::StampObserver;
pub use stamp_signal::StampSignal;
pub use standard_expander::StandardExpander;
pub use state_queue::StateQueue;
pub use state_snapshot::StateSnapshot;
pub use step_error::StepError;
pub use step_factory::StepFactory;
pub use step_output::StepOutput;
pub use step_payload::StepPayload;
pub use step_progress::StepProgress;
pub use step_report::StepReport;
pub use step_sink::StepSink;
pub use step_worker::StepWorker;
pub use stop_reason::StopReason;
pub use store_config::StoreConfig;
pub use store_source::StoreSource;
pub use stream_backend::StreamBackend;
pub use structure_guard::StructureGuard;
pub use structure_hold::StructureHold;
pub use structure_lock::StructureLock;
pub use subengine::Subengine;
pub use subengine_config::SubengineConfig;
pub use subengine_core::SubengineCore;
pub use subengine_error::SubengineError;
pub use subengine_factory::SubengineFactory;
pub use subengine_handle::SubengineHandle;
pub use subengine_loop::SubengineLoop;
pub use subengine_notifier::SubengineNotifier;
pub use subscriber::Subscriber;
pub use subscription::Subscription;
pub use subtree_resolver::SubtreeResolver;
pub use summary_calibration::SummaryCalibration;
pub use summary_index::SummaryIndex;
#[cfg(test)]
pub use switch_sink::SwitchSink;
pub use sync_error_kernel::SyncErrorKernel;
pub use sync_error_manifest::SyncErrorManifest;
pub use table_header_bytes::TABLE_HEADER_BYTES;
pub use tensor_core_path::TENSOR_CORE_PATH;
pub use tensor_library::TENSOR_LIBRARY;
pub use tokenizer_file_name::TOKENIZER_FILE_NAME;
pub use tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
pub use table_guard::TableGuard;
pub use table_publisher::TablePublisher;
pub use table_sink::TableSink;
pub use table_swap::TableSwap;
pub use table_swap_error::TableSwapError;
pub use taken_via::TakenVia;
pub use target_calibration::TargetCalibration;
pub use target_env_error::TargetEnvError;
pub use target_error::TargetError;
pub use task::Task;
pub use task_class::TaskClass;
pub use task_context::TaskContext;
pub use task_error::TaskError;
pub use task_id::TaskId;
pub use task_kind_tag::TaskKindTag;
pub use task_meta::TaskMeta;
pub use task_outcome::TaskOutcome;
pub use task_params::TaskParams;
pub use task_planner::TaskPlanner;
pub use task_queue::TaskQueue;
pub use task_receiver::TaskReceiver;
pub use task_resolver::TaskResolver;
pub use task_result::TaskResult;
pub use task_sender::TaskSender;
pub use task_spec::TaskSpec;
pub use task_state::TaskState;
pub use tensor_ref::TensorRef;
pub use tensor_ref_error::TensorRefError;
pub use text_encoding_error::TextEncodingError;
pub use text_normalizer::TextNormalizer;
pub use text_preprocessor::TextPreprocessor;
pub use text_query::TextQuery;
pub use text_query_outcome::TextQueryOutcome;
pub use ticket::Ticket;
pub use tier_budget::TierBudget;
pub use tier_eviction::TierEviction;
pub use tier_load_strategy::TierLoadStrategy;
pub use tile_ops::TileOps;
pub use tile_scorer::TileScorer;
pub use tiled_max_sim::TiledMaxSim;
pub use time_probe::TimeProbe;
pub use timing_mark::TimingMark;
pub use tokenizer::Tokenizer;
pub use tokenizer_error::TokenizerError;
pub use tokenizer_fingerprint::TokenizerFingerprint;
pub use tokenizer_load_error::TokenizerLoadError;
pub use tokenizer_loader::TokenizerLoader;
pub use tokenizer_schema::TokenizerSchema;
pub use top_k::TopK;
pub use top_k_error::TopKError;
pub use top_k_request::TopKRequest;
pub use tracing_cycle_observer::TracingCycleObserver;
pub use track_spec::TrackSpec;
pub use transfer_config::TransferConfig;
pub use transfer_direction::TransferDirection;
pub use transfer_error::TransferError;
pub use transfer_report::TransferReport;
pub use transformer_error::TransformerError;
pub use transformer_model::TransformerModel;
pub use unicode_form::UnicodeForm;
pub use uniform_geometry::UniformGeometry;
pub use update::Update;
pub use update_applier::UpdateApplier;
pub use update_kind::UpdateKind;
pub use update_outcome::UpdateOutcome;
pub use update_queue::UpdateQueue;
pub use used_range::UsedRange;
pub use validity::Validity;
pub use validity_kind::ValidityKind;
pub use value_builder::ValueBuilder;
pub use value_capability::ValueCapability;
pub use variable_layout::VariableLayout;
pub use variant::Variant;
pub use verdict::Verdict;
pub use verify_error::VerifyError;
pub use vram_manager::VramManager;
pub use vram_table::VramTable;
pub use warp_size::WARP_SIZE;
pub use weights_format::WEIGHTS_FORMAT;
pub use weight_align::WEIGHT_ALIGN;
pub use write_kernel_name::WRITE_KERNEL_NAME;
pub use write_pointer_device_src::WRITE_POINTER_DEVICE_SRC;
pub use wake::Wake;
pub use warm_up::WarmUp;
pub use warning::Warning;
pub use weight_error::WeightError;
pub use weight_file::WeightFile;
pub use weight_info::WeightInfo;
pub use weight_set::WeightSet;
pub use work_source::WorkSource;
pub use worker_loop::WorkerLoop;
pub use worker_pool::WorkerPool;
pub use worker_report::WorkerReport;
pub use workload::Workload;
pub use workload_config::WorkloadConfig;
pub use workspace::Workspace;
pub use write_error::WriteError;
pub use write_kernel_args::WriteKernelArgs;
pub use write_kernel_launcher::WriteKernelLauncher;
pub use write_pointer_region::WritePointerRegion;
pub use write_producer::WriteProducer;
pub use write_report::WriteReport;
pub use write_result::WriteResult;
pub use write_span::WriteSpan;
pub use write_state::WriteState;
pub use accumulator::accumulator;
pub use advise::advise;
pub use arch_level_for::arch_level_for;
pub use assess::assess;
pub use batch_size_capability::batch_sizeCapability;
pub use batch_size_for::batch_size_for;
pub use bias_tensor_name::bias_tensor_name;
#[cfg(test)]
pub use build_fixture::buildFixture;
pub use build_batches::build_batches;
pub use build_encoder::build_encoder;
pub use build_report::build_report;
pub use builtin_catalog::builtin_catalog;
pub use bytes_to_elems::bytes_to_elems;
pub use calibrate_record::calibrate_record;
pub use cascade::cascade;
pub use channel_fn::channel;
pub use check::check;
pub use check_column_schema::check_column_schema;
pub use check_file::check_file;
pub use check_many::check_many;
pub use check_name::check_name;
pub use check_range_page::check_rangePage;
pub use check_slot_range::check_slot_range;
pub use choose_layout::choose_layout;
pub use clamp_wish::clamp_wish;
pub use column_schema::column_schema;
pub use compare_content::compare_content;
pub use compare_hits::compare_hits;
pub use compare_scorers::compare_scorers;
pub use compute_checksum::compute_checksum;
pub use compute_checksum_parts::compute_checksum_parts;
pub use compute_metrics::compute_metrics;
#[cfg(test)]
pub use config_fixture::configFixture;
#[cfg(test)]
pub use config_fixture_test::configFixtureTest;
pub use content_hash::content_hash;
pub use content_hash_reader::content_hash_reader;
pub use cosine_deviation::cosine_deviation;
pub use cpu_capabilities::cpu_capabilities;
pub use cpu_reference::cpu_reference;
pub use cpu_runner_fn::cpu_runner;
pub use create_default::create_default;
pub use decode_meta::decode_meta;
pub use decode_record::decode_record;
pub use default_max_workers::default_max_workers;
pub use density::density;
pub use derive_extensions::derive_extensions;
pub use derive_params::derive_params;
pub use derive_profiles::derive_profiles;
pub use detect_capabilities::detect_capabilities;
#[cfg(any (target_arch = "x86" , target_arch = "x86_64"))]
pub use detect_cpu_features_capability::detect_cpu_featuresCapability;
#[cfg(not (any (target_arch = "x86" , target_arch = "x86_64")))]
pub use detect_cpu_features_capability_detection::detect_cpu_featuresCapabilityDetection;
#[cfg(test)]
pub use device_fixture::deviceFixture;
pub use dispersion_fn::dispersion;
pub use dot_cpu::dotCpu;
pub use dot_with::dot_with;
pub use dtype_for::dtype_for;
pub use dtype_value::dtype_value;
pub use elems_to_bytes::elems_to_bytes;
pub use encode_and_batch::encode_and_batch;
pub use encode_f32_slice::encode_f32_slice;
pub use encode_meta::encode_meta;
pub use encode_meta_parts::encode_meta_parts;
pub use encode_record::encode_record;
pub use encode_segment_table::encode_segment_table;
pub use encode_slot::encode_slot;
pub use encode_texts::encode_texts;
pub use encoder_key::encoder_key;
pub use enqueue_all::enqueue_all;
pub use estimate::estimate;
pub use execute_embedding_batch::execute_embedding_batch;
pub use execute_plans::execute_plans;
pub use execution_failed::execution_failed;
pub use expand::expand;
pub use f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;
pub use f32_to_f16_bits_float::f32_to_f16_bitsFloat;
pub use fail_batch::fail_batch;
pub use find_current_location::find_current_location;
pub use fit_check::fit_check;
pub use fit_check_cow::fit_check_cow;
pub use fnv1a64_extend::fnv1a64_extend;
pub use follow_ups::follow_ups;
pub use fp16::fp16;
pub use fp16_storage_fp32_compute::fp16_storage_fp32_compute;
pub use fp32::fp32;
pub use from_lib_dtype::from_lib_dtype;
pub use fusion::fusion;
pub use gpu_capabilities::gpu_capabilities;
pub use gpu_reference::gpu_reference;
pub use has_scoring_kernel::has_scoring_kernel;
pub use has_tensor_cores::has_tensor_cores;
pub use hash_matches_header::hash_matches_header;
pub use int8::int8;
pub use int8_dp4a::int8_dp4a;
pub use int8_vnni::int8_vnni;
pub use is_noise::is_noise;
pub use is_supported_output::is_supported_output;
pub use jit_target_for::jit_target_for;
pub use kernel_resource_key::kernel_resource_key;
pub use l2_normalize::l2_normalize;
#[cfg(test)]
pub use lane_fixture::laneFixture;
pub use library_kernel_source_fn::library_kernel_source;
pub use load_aggregated::load_aggregated;
pub use load_candidates::load_candidates;
pub use load_entry::load_entry;
pub use locate::locate;
pub use lock::lock;
pub use logical_cores::logical_cores;
pub use materialize::materialize;
pub use max_sim::max_sim;
pub use median::median;
pub use method_name::method_name;
pub use metric_for::metric_for;
pub use minimum::minimum;
pub use off_capability::offCapability;
pub use on::on;
pub use oneshot::oneshot;
pub use operands::operands;
pub use padded_len::padded_len;
pub use panic_payload_text::panic_payload_text;
pub use pareto_front::pareto_front;
pub use pareto_front_pairs::pareto_front_pairs;
pub use plan_scoring::planScoring;
pub use plan_loads::plan_loads;
pub use positions::positions;
pub use precision_capabilities::precision_capabilities;
pub use prefetch::prefetch;
pub use query_count::query_count;
pub use query_count_from_value::query_count_from_value;
pub use read_blocking::read_blocking;
pub use read_with_advice::read_with_advice;
pub use record_from_report::record_from_report;
pub use reduce_to_kernels::reduce_to_kernels;
#[cfg(test)]
pub use reference_index_fn::reference_index;
pub use register_gpu_kernels::register_gpu_kernels;
pub use register_resource::register_resource;
pub use register_score_kernels::register_score_kernels;
pub use register_write_kernel::register_write_kernel;
pub use relative_error::relative_error;
pub use require_bf16_compute::require_bf16_compute;
pub use require_tensor_core_path::require_tensor_core_path;
pub use rerank_job::rerank_job;
pub use resolve_hits::resolve_hits;
pub use resolve_location::resolve_location;
pub use resolve_normalization::resolve_normalization;
pub use rounded_len::rounded_len;
pub use run_calibration::run_calibration;
pub use run_chunks::run_chunks;
pub use run_similarity::run_similarity;
pub use scan_slots::scan_slots;
pub use score_range::score_range;
pub use scoring_fn::scoring;
pub use scoring_dtypes::scoring_dtypes;
pub use segment_bytes_for_budget::segment_bytes_for_budget;
pub use sequence_lengths::sequence_lengths;
#[cfg(test)]
pub use set::set;
#[cfg(test)]
pub use shared::shared;
#[cfg(test)]
pub use shared_with::shared_with;
pub use slot_size::slot_size;
pub use sq_dist_cpu::sq_distCpu;
pub use sq_dist_with::sq_dist_with;
pub use start_chain::start_chain;
#[cfg(test)]
pub use subengine_fn::subengine;
#[cfg(test)]
pub use subengine_with::subengine_with;
pub use text_query_fn::text_query;
pub use thread_count::thread_count;
pub use thread_counts::thread_counts;
pub use tile_size::tile_size;
pub use to_lib_dtype::to_lib_dtype;
pub use tolerance::tolerance;
pub use top_k_overlap::top_k_overlap;
pub use transfer::transfer;
#[cfg(test)]
pub use vector_fixture::vectorFixture;
pub use verify_checksum::verify_checksum;
pub use withdraw_pending::withdraw_pending;
pub use withdraw_planned::withdraw_planned;
pub use wrap_region::wrap_region;
pub use write_embeddings::write_embeddings;
pub use write_embeddings_gpu::write_embeddings_gpu;
pub use write_kernel_source::write_kernel_source;
