#![allow(unused_imports)]

#[macro_use]
mod device_common;
mod abandoned;
pub mod alloc_granule;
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
mod attempt;
mod attempt2;
pub mod axis;
pub mod batch_rows;
mod batch_rows2;
mod bert_architecture;
pub mod bf16_compute;
pub mod block_threads;
pub mod buckets;
mod buffer_align;
pub mod backend_error;
pub mod backend_error2;
pub mod backend_factory;
pub mod background_pool;
mod backing;
pub mod batch;
pub mod batch_class;
pub mod batch_compute;
pub mod batch_config;
pub mod batch_error2;
pub mod batch_error3;
pub mod batch_error4;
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
mod bounds;
pub mod budget;
pub mod budget_error;
pub mod budget_status;
mod build_result;
pub mod built_encoder;
pub mod built_index;
mod builtin_kernel;
pub mod bump_segment;
pub mod byte_range;
mod cancelled;
pub mod cargo_manifest_path;
mod chunk_bits;
mod chunk_bytes;
mod claimed;
pub mod col_change_stamp;
pub mod col_char_end;
pub mod col_char_start;
pub mod col_checksum;
pub mod col_entry_id;
pub mod col_target_file;
pub mod col_vector;
mod completed;
pub mod constant_row_eps;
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
pub mod candidate2;
pub mod candidate3;
pub mod candidate_source;
pub mod capability_config;
pub mod capability_error;
pub mod capability_set;
pub mod cell_id;
pub mod cell_selector;
pub mod centroid_id;
pub mod centroid_resolver;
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
pub mod claim2;
pub mod claim3;
pub mod claim_error2;
pub mod claim_error3;
mod claim_of;
pub mod class_deadline;
pub mod clock;
mod closed_gate;
pub mod code_image;
pub mod code_kind;
pub mod collected_result;
pub mod collector2;
pub mod collector3;
pub mod combination;
pub mod combination_error;
pub mod communication_slot;
pub mod compaction_plan;
pub mod compare_error;
pub mod compare_report;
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
pub mod content_check;
pub mod continuation_handler;
mod copied_ranges;
mod copy_stream;
mod copy_stream_backend;
pub mod counters;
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
mod cu_event2;
mod cu_event3;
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
mod done;
pub mod driver_version;
pub mod d_type;
pub mod data_shape;
pub mod decode_error;
pub mod decoded_batch;
pub mod defer_reason;
mod deferred2;
mod deferred3;
mod deferred_subengine;
pub mod descriptor;
pub mod detect_error;
pub mod detected_capabilities;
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
pub mod driver_function;
pub mod driver_info;
pub mod driver_launcher;
pub mod driver_loader;
mod driver_query2;
mod driver_query3;
pub mod e5_small_model_id;
pub mod e5_small_repo_dir;
pub mod ema_alpha;
pub mod encoder_init_cost;
mod encoder_kernel;
mod enqueued;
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
mod expected_task_kinds2;
mod expected_task_kinds3;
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
mod engine_view;
pub mod engine_wiring;
mod engine_work;
pub mod enqueue;
pub mod enqueue_error;
pub mod ensure_report;
pub mod ensure_summary;
mod entries;
mod entry2;
mod entry3;
mod entry4;
mod entry5;
pub mod entry6;
mod entry7;
mod entry8;
pub mod entry_data;
pub mod entry_error;
pub mod entry_id;
pub mod entry_identity;
pub mod entry_metadata;
pub mod entry_ref;
pub mod entry_set;
pub mod entry_store;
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
pub mod exec_batch;
pub mod exec_config;
pub mod exec_error;
pub mod execution_environment;
pub mod expand_error2;
pub mod expand_error3;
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
pub mod feed_factory;
pub mod feed_step;
mod fetch;
pub mod file_info;
pub mod file_lazy_index;
pub mod file_meta;
pub mod file_record;
pub mod fingerprint;
pub mod finished_handler;
pub mod finished_lane;
pub mod finished_router;
mod fit_state;
pub mod fixed_layout;
mod flight2;
pub mod flight3;
pub mod flight_completer;
mod flight_entry;
pub mod flight_role;
pub mod float_batch;
mod fnv1a64;
pub mod follow_up;
pub mod follow_up_sink;
pub mod format_decoder;
pub mod format_error;
mod formed;
pub mod fp16_first_policy;
pub mod free_error;
pub mod front_point;
pub mod fused_io;
pub mod fused_max_sim;
mod future_shared;
mod gpu_dtypes;
pub mod gpu_flush_bytes;
pub mod gpu_name;
pub mod gpu_warmup_ns;
mod graph_capture_disabled;
pub mod gap;
pub mod gap_context;
pub mod gap_guard;
pub mod gap_kind;
pub mod gap_report2;
pub mod gap_report3;
mod gate2;
mod gate3;
mod gate_guard;
pub mod generation;
mod geometry2;
pub mod geometry3;
pub mod gpu_backend2;
pub mod gpu_backend3;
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
pub mod gpu_services;
pub mod gpu_shared;
mod gpu_state2;
mod gpu_state3;
pub mod gpu_subengine;
pub mod gpu_write_ticket;
pub mod hash_algorithm;
pub mod hash_version;
pub mod handle_factory;
pub mod has_operation_kind;
pub mod has_resource_requirements;
pub mod hash_algorithm_enum;
mod hint_plan;
pub mod hit2;
pub mod hit3;
pub mod hit_location;
pub mod hit_producer;
pub mod hit_resolve_error;
pub mod hooks;
mod host_buffer;
mod host_region;
pub mod host_root_slot;
pub mod host_source;
pub mod index_format;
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
pub mod index_saver;
pub mod index_segment;
mod index_services;
mod index_shared;
pub mod index_slot;
pub mod index_spec;
pub mod index_writer;
pub mod init_request;
pub mod init_starter;
mod inner2;
mod inner3;
mod inner4;
mod inner5;
mod inner6;
mod inner7;
mod inner8;
pub mod isa;
mod item;
mod iter_inner;
pub mod iteration_outcome;
mod iteration_state;
mod job2;
mod job3;
mod job4;
pub mod job_error;
pub mod job_future;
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
mod len_bytes;
mod loading_poll;
mod load_chunk;
mod log_target2;
mod log_target3;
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
pub mod lease2;
pub mod lease3;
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
pub mod load_manager;
pub mod load_meter;
pub mod load_plan;
pub mod load_policy;
pub mod load_report;
pub mod load_reporting;
pub mod load_request;
pub mod load_ticket;
mod loaded2;
pub mod loaded3;
pub mod loaded_binding;
pub mod loaded_encoder;
pub mod loaded_entry;
pub mod loaded_queue;
pub mod loaded_segment2;
pub mod loaded_segment3;
pub mod loaded_tokenizer;
pub mod loaded_weights;
mod lru_map;
mod mad_scale;
mod map_publish_attempts;
pub mod mask_value;
pub mod max_align2;
mod max_align3;
mod max_alpha;
mod max_class_tokens;
mod max_consecutive_rejections;
pub mod max_load_retries;
mod max_preallocated_entries;
mod max_publish_attempts;
pub mod max_reps;
mod max_segment_bytes;
mod max_tokens;
mod max_warmup_groups;
mod metadata_key;
pub mod mib;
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
pub mod mem_info;
pub mod memory_backend;
pub mod memory_class;
pub mod memory_query;
pub mod meta_error;
pub mod meta_fields;
mod meta_source;
pub mod metric;
pub mod metrics;
pub mod mirror_item;
pub mod mirror_report;
mod mirrored_index;
pub mod mismatch;
pub mod missing_policy;
pub mod missing_resolution;
pub mod mmap_advisor;
pub mod mock_event_control;
mod mock_state;
mod mock_status;
pub mod model_config_error;
pub mod model_descriptor;
pub mod model_descriptors;
mod model_entry;
pub mod model_id;
pub mod model_registry;
pub mod model_setup;
pub mod module_loader;
mod module_owner;
pub mod monotonic_clock;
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
pub mod no_cycle_observer;
pub mod no_warm_up;
mod node;
pub mod node_id;
pub mod normalization;
pub mod normalization_params;
pub mod normalize_error;
pub mod normalizer_loader;
mod notice_sets;
pub mod notification_topology;
mod notifier2;
pub mod notifier3;
pub mod nvcc_compiler;
pub mod op_meta;
pub mod open_error;
pub mod open_options;
pub mod operation_config;
pub mod operation_descriptor;
pub mod operation_kind;
pub mod operation_node;
pub mod operation_params;
pub mod ops_queue;
pub mod outcome;
pub mod output_error;
pub mod output_handle;
pub mod owned_payload;
mod pad_token_candidates;
mod params_size;
mod pending2;
mod pending3;
mod persistent_disabled;
mod phase_cancelled;
mod phase_pending;
mod phase_running;
mod pool_name;
mod publish_attempts;
mod pack_error;
mod packed_run;
pub mod page_range;
pub mod parquet_decoder;
mod parsed_config;
pub mod path_policy;
pub mod payload2;
mod payload3;
pub mod payload_checksums;
pub mod payload_ref;
mod pending;
pub mod pending_flag;
mod pending_slot;
pub mod pending_tasks;
pub mod persist_error;
mod phase2;
mod phase3;
mod phases;
pub mod pin;
pub mod pin_count;
pub mod pinned_buffer;
mod placed;
mod placement;
mod plan;
pub mod plan_error;
pub mod plan_error_fn;
pub mod plan_step;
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
pub mod query;
pub mod query_batch;
pub mod query_guard;
pub mod queue;
pub mod queue_consumer;
pub mod queue_error;
pub mod queue_kind;
pub mod queue_registrations;
mod queue_state;
mod queues;
pub mod racy_window;
pub mod read_batch_rows;
mod read_block_size;
pub mod reference_cc;
mod reservation_ttl;
pub mod resource_key;
mod root_bytes;
pub mod root_sentinel;
mod running;
pub mod ram_data;
pub mod ram_source;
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
mod reference_cache;
pub mod reference_index;
pub mod region_backend;
pub mod region_error;
pub mod region_handle;
pub mod registration;
mod registry;
pub mod registry_error;
pub mod release_outcome;
pub mod released_segment;
pub mod replacement_budget;
pub mod replacement_info;
pub mod report_config;
pub mod report_entry;
pub mod report_error;
pub mod report_hit;
pub mod report_options;
mod repr;
pub mod requirements;
pub mod rerank_policy;
pub mod reservation;
mod reserve;
mod reserve_guard;
mod reserved2;
mod reserved3;
pub mod residency_backend;
pub mod residency_controller;
pub mod residency_directory;
pub mod residency_error2;
pub mod residency_error3;
pub mod resident2;
pub mod resident3;
pub mod resolution2;
pub mod resolution3;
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
pub mod result_error2;
pub mod result_error3;
pub mod result_kind;
mod retire_queue;
mod retired2;
mod retired3;
mod ring;
mod ring_rx;
mod ring_tx;
mod role2;
mod role3;
pub mod root_slot;
mod row_lookup;
pub mod row_metrics;
pub mod row_span;
mod run;
pub mod run_outcome;
mod runner;
mod runtime;
pub mod schema_version2;
pub mod schema_version3;
mod score_block_rows;
mod score_dot_body;
mod score_dtypes;
mod score_negl2_body;
pub mod segment_bytes;
mod slots;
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
pub mod score_transform;
pub mod scored_hit_result;
pub mod scorer_choice;
pub mod scorer_error;
pub mod scoring;
pub mod scoring_plan;
mod scratch;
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
pub mod segment_sink2;
mod segment_sink3;
pub mod segment_spec;
mod segment_state;
pub mod segment_stats;
pub mod segment_table;
pub mod segment_view;
pub mod segment_writer;
pub mod selection_error;
pub mod shape_class;
pub mod shape_error;
pub mod shape_source;
mod shared2;
mod shared3;
mod shared4;
pub mod shared_bytes;
pub mod shared_lane;
pub mod shared_tokenizer;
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
pub mod sink_error;
pub mod skip_reason;
mod slice_source;
mod slot10;
mod slot11;
mod slot2;
mod slot3;
mod slot4;
pub mod slot5;
mod slot6;
mod slot7;
mod slot8;
mod slot9;
pub mod slot_assignment;
pub mod slot_class;
pub mod slot_error;
pub mod slot_id;
pub mod slot_info;
mod slot_lease;
pub mod slot_map;
pub mod slot_meta;
pub mod slot_move;
pub mod slot_output;
pub mod slot_ref;
pub mod slot_report;
pub mod slot_state;
pub mod slot_states;
pub mod slot_updates;
pub mod snapshot;
pub mod snapshot_entry;
pub mod snapshot_source;
pub mod snapshot_token;
pub mod softmax;
pub mod source_error2;
pub mod source_error3;
pub mod source_ref;
mod span;
mod split_mix64;
pub mod stability;
pub mod stage2;
pub mod stage3;
pub mod stage4;
pub mod staging_error;
pub mod staging_ring;
pub mod stamp;
pub mod stamp_counter;
pub mod stamp_error;
pub mod stamp_observer;
pub mod stamp_signal;
pub mod standard_expander;
mod state10;
mod state11;
pub mod state2;
mod state3;
mod state4;
mod state5;
mod state6;
mod state7;
mod state8;
mod state9;
pub mod state_snapshot;
pub mod step2;
mod step3;
pub mod step_error;
pub mod step_factory;
pub mod step_output;
pub mod step_payload;
pub mod step_progress;
pub mod step_report;
pub mod step_sink;
pub mod stop_reason;
mod stop_state;
pub mod store_config;
pub mod store_source;
pub mod stream_backend;
mod stream_owner2;
mod stream_owner3;
pub mod structure_guard;
pub mod structure_hold;
pub mod structure_lock;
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
pub mod summary2;
pub mod summary3;
pub mod sync_error2;
pub mod sync_error3;
mod table_align;
pub mod table_header_bytes;
mod tail_bytes;
mod taken;
mod tensor_core_exclusions;
pub mod tensor_core_path;
pub mod tensor_library;
mod tmp_counter;
pub mod tokenizer_file_name;
pub mod tokenizer_fp_algorithm;
pub mod table_guard;
pub mod table_publisher;
pub mod table_sink;
pub mod table_swap;
pub mod table_swap_error;
pub mod taken_via;
pub mod target2;
mod target3;
pub mod target_env_error;
pub mod target_error;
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
pub mod tensor_ref;
pub mod tensor_ref_error;
pub mod text_encoding_error;
pub mod text_normalizer;
pub mod text_preprocessor;
pub mod text_query;
pub mod text_query_outcome;
pub mod ticket;
pub mod tier2;
pub mod tier3;
pub mod tier_budget;
pub mod tile_ops;
pub mod tile_scorer;
pub mod tiled_max_sim;
pub mod time_probe;
pub mod timing_mark;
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
pub mod used_range;
pub mod validity;
pub mod validity_kind;
pub mod value;
pub mod value_builder;
pub mod variable_layout;
mod variable_repr;
pub mod variant;
mod vector_column;
pub mod verdict;
pub mod verify_error;
mod view;
pub mod vram_manager;
pub mod vram_table;
mod wait_slice;
mod warmup_pilot_slots;
pub mod warp_size;
pub mod weights_format;
pub mod weight_align;
mod words_per_chunk;
mod write_kernel_body;
mod write_kernel_dtypes;
mod write_kernel_entry;
pub mod write_kernel_name;
pub mod write_pointer_device_src;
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
mod _object_safe2;
mod _object_safe3;
pub mod accumulator;
mod acquire;
mod add_axis;
mod add_numeric_axes;
pub mod advise;
mod align_up2;
mod align_up3;
mod align_up4;
mod align_up5;
mod alloc_device;
mod alloc_mapped;
mod alloc_zeros;
mod any_ready;
mod append_f16_row;
pub mod arch_level_for;
pub mod assess;
mod backend;
mod batch_error;
pub mod batch_size;
pub mod batch_size_for;
mod bf16_to_f32;
pub mod bias_tensor_name;
mod bitmap_runs;
mod bitmap_worthwhile;
mod build;
mod build_batch;
pub mod build_batches;
mod build_bert_encoder;
mod build_bitmap;
pub mod build_encoder;
mod build_front;
mod build_node;
pub mod build_report;
mod build_segment;
mod build_source;
mod build_worker_loop;
pub mod builtin_catalog;
pub mod bytes_to_elems;
pub mod calibrate_record;
mod candidate_queues;
mod capture_stamps;
pub mod cascade;
mod change_events;
pub mod channel_fn;
pub mod check;
pub mod check_column_schema;
mod check_config;
mod check_entry;
pub mod check_file;
mod check_fit;
mod check_len;
mod check_lengths;
pub mod check_many;
pub mod check_name;
mod check_operands;
mod check_pair;
mod check_prefix;
pub mod check_range;
mod check_same_shape;
pub mod check_slot_range;
mod check_supported;
mod check_tensor;
mod checked_add;
mod checked_elem_count;
pub mod choose_layout;
mod chunk_ranges;
pub mod clamp_wish;
mod coalesce;
mod collect_top_k;
mod column;
pub mod column_schema;
pub mod compare_content;
pub mod compare_hits;
pub mod compare_scorers;
pub mod compute_checksum;
pub mod compute_checksum_parts;
pub mod compute_metrics;
pub mod content_hash;
pub mod content_hash_reader;
mod contiguous_strides;
mod copy_into;
pub mod cosine_deviation;
pub mod cpu_capabilities;
mod cpu_features_text;
mod cpu_matmul;
mod cpu_precision;
pub mod cpu_reference;
pub mod cpu_runner_fn;
mod cpu_softmax;
pub mod create_default;
mod cut;
mod data_type_text;
mod data_types_match;
mod deadline;
mod decode;
mod decode_annotated;
pub mod decode_meta;
mod decode_pairs;
mod decode_profile;
pub mod decode_record;
mod decode_rows;
mod default_kernel_names;
pub mod default_max_workers;
mod degenerate;
mod demands_fp32_only;
pub mod density;
pub mod derive_extensions;
pub mod derive_params;
pub mod derive_profiles;
mod describe;
mod descriptor_tokenizer_path;
pub mod detect_capabilities;
#[cfg(any (target_arch = "x86" , target_arch = "x86_64"))]
pub mod detect_cpu_features2;
#[cfg(not (any (target_arch = "x86" , target_arch = "x86_64")))]
pub mod detect_cpu_features3;
mod detect_gpu;
mod device_rank;
mod device_region_fn;
mod dimension_error;
mod discard_text;
pub mod dispersion_fn;
pub mod dot2;
#[cfg(target_arch = "x86_64")]
mod dot3;
#[cfg(target_arch = "aarch64")]
mod dot4;
pub mod dot_with;
mod draw_unique_set;
pub mod dtype_for;
mod dtype_from_text;
mod dtype_name;
mod dtype_of;
pub mod dtype_value;
pub mod elems_to_bytes;
mod empty_result;
pub mod encode_and_batch;
pub mod encode_f32_slice;
pub mod encode_meta;
pub mod encode_meta_parts;
mod encode_pairs;
pub mod encode_record;
pub mod encode_segment_table;
pub mod encode_slot;
pub mod encode_texts;
mod encoder_environment;
pub mod encoder_key;
mod encoder_key_of;
mod encoding_failed;
pub mod enqueue_all;
mod ensure_driver;
mod entry_ref_fn;
mod escape;
pub mod estimate;
mod event_error_fn;
mod execute;
pub mod execute_embedding_batch;
pub mod execute_plans;
pub mod execution_failed;
pub mod expand;
mod expand_embedding;
mod expand_similarity;
mod expected_tensor_names;
mod extend_normalizer;
mod extension_steps;
mod f16_to_f32;
pub mod f32_to_bf16_bits2;
mod f32_to_bf16_bits3;
pub mod f32_to_f16_bits2;
mod f32_to_f16_bits3;
pub mod fail_batch;
mod feed_until_progress;
mod fetch_from_file;
mod fetch_from_header;
mod fetch_ranges;
mod file_name;
mod fill_blocks;
pub mod find_current_location;
mod find_pad_token;
mod finish_batch;
mod finish_setup;
mod first_non_finite;
pub mod fit_check;
pub mod fit_check_cow;
mod fixed_slot;
mod fnv1a64_fn;
pub mod fnv1a64_extend;
pub mod follow_ups;
mod format_optional_time;
mod format_time;
pub mod fp16;
pub mod fp16_storage_fp32_compute;
pub mod fp32;
pub mod from_lib_dtype;
pub mod fusion;
pub mod gpu_capabilities;
mod gpu_dtype;
mod gpu_error_fn;
pub mod gpu_reference;
mod group_rows;
mod guarded;
mod h2d;
pub mod has_scoring_kernel;
pub mod has_tensor_cores;
mod hash_f32_slice;
pub mod hash_matches_header;
mod hex_digit;
#[cfg(target_arch = "x86_64")]
mod hsum;
mod incompatible2;
mod incompatible3;
mod incompatible4;
mod incompatible5;
mod incompatible6;
pub mod int8;
pub mod int8_dp4a;
pub mod int8_vnni;
mod into_snapshot;
mod invalid;
mod io_err;
mod is_constant_row;
mod is_done;
mod is_escaped;
mod is_float;
pub mod is_noise;
mod is_precision_axis;
pub mod is_supported_output;
pub mod jit_target_for;
mod join_failed;
mod judge2;
mod judge3;
mod kernel_add;
mod kernel_matmul;
mod kernel_mul;
pub mod kernel_resource_key;
mod kernel_softmax_last_dim;
mod knee_fn;
pub mod l2_normalize;
mod lane_config_fn;
mod lane_key;
mod le_u64;
mod lib_err;
pub mod library_kernel_source_fn;
pub mod load_aggregated;
pub mod load_candidates;
pub mod load_entry;
mod load_error2;
mod load_error3;
mod load_error4;
mod load_error5;
mod load_file;
mod load_header;
mod load_index;
mod load_metadata;
mod load_projection;
pub mod locate;
mod locate_hints;
pub mod lock;
mod lock_slot;
pub mod logical_cores;
mod lookup_model;
#[cfg(target_os = "linux")]
mod lower_priority2;
#[cfg(not (target_os = "linux"))]
mod lower_priority3;
mod make_handler;
mod make_meta;
mod map_allocator_error;
mod map_load_error;
mod map_model_error;
mod map_projection_error;
pub mod materialize;
mod materialize_flag;
pub mod max_sim;
mod max_sim_checked;
pub mod median;
mod median_of_sorted2;
mod median_of_sorted3;
mod merge;
mod merge_stamps;
pub mod method_name;
pub mod metric_for;
mod mib_fn;
pub mod minimum;
mod missing_tensor;
mod mock_error;
mod model_ready;
mod most_precise_combination;
mod nanos;
mod norm;
mod normalization_from_text;
mod normalization_text;
mod normalize2;
mod normalize3;
mod not_attached;
pub mod off;
pub mod on;
pub mod oneshot;
mod open_context;
mod open_gpu;
mod open_reader;
pub mod operands;
mod ordered_values;
mod out_of_bounds;
mod outcome_of;
mod outside;
mod pack_run;
pub mod padded_len;
pub mod panic_payload_text;
mod panic_text;
mod parent_dir;
pub mod pareto_front;
pub mod pareto_front_pairs;
mod pareto_winners;
mod parse_entry;
mod parse_hidden_act;
mod parse_u64;
mod path_component;
mod path_id;
mod place;
mod plan2;
pub mod plan3;
mod plan_direct;
mod plan_hints;
pub mod plan_loads;
mod pooling_from_text;
mod pooling_text;
pub mod positions;
pub mod precision_capabilities;
mod precision_rank;
pub mod prefetch;
mod prefix_set;
mod preflight;
mod prelude;
mod probe_error_fn;
mod process_write;
mod product;
mod prune_resident;
mod push_annotated;
mod push_element;
mod push_unique;
mod put;
pub mod query_count;
pub mod query_count_from_value;
mod queue_slot;
mod rank_order2;
mod rank_order3;
mod read2;
mod read3;
pub mod read_blocking;
mod read_config;
mod read_pairs;
mod read_tokenizer;
mod read_u32;
mod read_u642;
mod read_u643;
pub mod read_with_advice;
mod reader_error;
pub mod record_from_report;
mod record_path;
pub mod reduce_to_kernels;
pub mod register_gpu_kernels;
pub mod register_resource;
pub mod register_score_kernels;
pub mod register_write_kernel;
pub mod relative_error;
mod release_all;
mod release_block;
mod remove_temp;
mod requested_model;
pub mod require_bf16_compute;
pub mod require_tensor_core_path;
mod required;
mod required_size;
mod requirements_fn;
pub mod rerank_job;
pub mod resolve_hits;
pub mod resolve_location;
pub mod resolve_normalization;
mod resolve_union;
mod resolve_with_binding;
mod ring_pair;
mod rollback;
mod root_indices;
pub mod rounded_len;
mod row_score;
pub mod run_calibration;
mod run_callback;
pub mod run_chunks;
mod run_job2;
mod run_job3;
pub mod run_similarity;
mod run_steps;
mod sample_ns;
mod save_record;
mod scan_range;
pub mod scan_slots;
mod schema_of;
mod schema_text;
mod score;
pub mod score_range;
pub mod scoring_fn;
pub mod scoring_dtypes;
pub mod segment_bytes_for_budget;
pub mod sequence_lengths;
mod set_bits;
mod settle2;
mod settle3;
mod settle_report;
mod setup_blocks;
mod slice_bits_eq;
mod slot_of;
pub mod slot_size;
mod softmax_fn;
mod sort_values;
mod sorted_copy;
mod sorted_valid;
mod span_bytes;
mod split_ranges;
pub mod sq_dist2;
#[cfg(target_arch = "x86_64")]
mod sq_dist3;
#[cfg(target_arch = "aarch64")]
mod sq_dist4;
pub mod sq_dist_with;
pub mod start_chain;
mod stop_and_join;
mod stream_of;
mod summary_bytes;
mod sync_directory;
mod temp_path;
mod text2;
mod text3;
mod text4;
pub mod text_query_fn;
pub mod thread_count;
pub mod thread_counts;
pub mod tile_size;
pub mod to_lib_dtype;
mod to_storage_bytes;
mod tokenizer_key_of;
pub mod tolerance;
pub mod top_k_overlap;
mod top_positions;
mod total_rows;
pub mod transfer;
mod transfer_one;
mod trivial_result;
mod unavailable2;
mod unavailable3;
mod unavailable4;
mod unescape;
mod union_into;
mod unsupported;
mod validate2;
mod validate3;
mod validate_wrap;
mod variable_slot;
mod vector_leaf_path;
mod verdict_fn;
pub mod verify_checksum;
mod with_lengths;
mod with_model;
pub mod withdraw_pending;
pub mod withdraw_planned;
mod within;
mod within_reference;
mod worker_loop2;
mod worker_loop3;
mod wrap_device_memory;
pub mod wrap_region;
mod write2;
mod write3;
pub mod write_embeddings;
pub mod write_embeddings_gpu;
pub mod write_kernel_source;
mod write_slot;
mod write_temp;
mod write_then_rename;
mod writer_properties;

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
pub use axis::Axis;
pub use batch_rows::BATCH_ROWS;
pub use bf16_compute::BF16_COMPUTE;
pub use block_threads::BLOCK_THREADS;
pub use buckets::BUCKETS;
pub use backend_error::BackendError;
pub use backend_error2::BackendError2;
pub use backend_factory::BackendFactory;
pub use background_pool::BackgroundPool;
pub use batch::Batch;
pub use batch_class::BatchClass;
pub use batch_compute::BatchCompute;
pub use batch_config::BatchConfig;
pub use batch_error2::BatchError2;
pub use batch_error3::BatchError3;
pub use batch_error4::BatchError4;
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
pub use candidate2::Candidate2;
pub use candidate3::Candidate3;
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
pub use claim2::Claim2;
pub use claim3::Claim3;
pub use claim_error2::ClaimError2;
pub use claim_error3::ClaimError3;
pub use class_deadline::ClassDeadline;
pub use clock::Clock;
pub use code_image::CodeImage;
pub use code_kind::CodeKind;
pub use collected_result::CollectedResult;
pub use collector2::Collector2;
pub use collector3::Collector3;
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
pub use driver_function::DriverFunction;
pub use driver_info::DriverInfo;
pub use driver_launcher::DriverLauncher;
pub use driver_loader::DriverLoader;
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
pub use entry6::Entry6;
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
pub use expand_error2::ExpandError2;
pub use expand_error3::ExpandError3;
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
pub use fixed_layout::FixedLayout;
pub use flight3::Flight3;
pub use flight_completer::FlightCompleter;
pub use flight_role::FlightRole;
pub use float_batch::FloatBatch;
pub use follow_up::FollowUp;
pub use follow_up_sink::FollowUpSink;
pub use format_decoder::FormatDecoder;
pub use format_error::FormatError;
pub use fp16_first_policy::Fp16FirstPolicy;
pub use free_error::FreeError;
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
pub use gap_report2::GapReport2;
pub use gap_report3::GapReport3;
pub use generation::Generation;
pub use geometry3::Geometry3;
pub use gpu_backend2::GpuBackend2;
pub use gpu_backend3::GpuBackend3;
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
pub use hit2::Hit2;
pub use hit3::Hit3;
pub use hit_location::HitLocation;
pub use hit_producer::HitProducer;
pub use hit_resolve_error::HitResolveError;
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
pub use lease2::Lease2;
pub use lease3::Lease3;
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
pub use loaded3::Loaded3;
pub use loaded_binding::LoadedBinding;
pub use loaded_encoder::LoadedEncoder;
pub use loaded_entry::LoadedEntry;
pub use loaded_queue::LoadedQueue;
pub use loaded_segment2::LoadedSegment2;
pub use loaded_segment3::LoadedSegment3;
pub use loaded_tokenizer::LoadedTokenizer;
pub use loaded_weights::LoadedWeights;
pub use mask_value::MASK_VALUE;
pub use max_align2::MAX_ALIGN2;
pub use max_load_retries::MAX_LOAD_RETRIES;
pub use max_reps::MAX_REPS;
pub use mib::MIB;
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
pub use missing_policy::MissingPolicy;
pub use missing_resolution::MissingResolution;
pub use mmap_advisor::MmapAdvisor;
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
pub use notifier3::Notifier3;
pub use nvcc_compiler::NvccCompiler;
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
pub use payload2::Payload2;
pub use payload_checksums::PayloadChecksums;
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
pub use residency_error2::ResidencyError2;
pub use residency_error3::ResidencyError3;
pub use resident2::Resident2;
pub use resident3::Resident3;
pub use resolution2::Resolution2;
pub use resolution3::Resolution3;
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
pub use result_error2::ResultError2;
pub use result_error3::ResultError3;
pub use result_kind::ResultKind;
pub use root_slot::RootSlot;
pub use row_metrics::RowMetrics;
pub use row_span::RowSpan;
pub use run_outcome::RunOutcome;
pub use schema_version2::SCHEMA_VERSION2;
pub use schema_version3::SCHEMA_VERSION3;
pub use segment_bytes::SEGMENT_BYTES;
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
pub use segment_sink2::SegmentSink2;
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
pub use sink_error::SinkError;
pub use skip_reason::SkipReason;
pub use slot5::Slot5;
pub use slot_assignment::SlotAssignment;
pub use slot_class::SlotClass;
pub use slot_error::SlotError;
pub use slot_id::SlotId;
pub use slot_info::SlotInfo;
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
pub use source_error2::SourceError2;
pub use source_error3::SourceError3;
pub use source_ref::SourceRef;
pub use stability::Stability;
pub use stage2::Stage2;
pub use stage3::Stage3;
pub use stage4::Stage4;
pub use staging_error::StagingError;
pub use staging_ring::StagingRing;
pub use stamp::Stamp;
pub use stamp_counter::StampCounter;
pub use stamp_error::StampError;
pub use stamp_observer::StampObserver;
pub use stamp_signal::StampSignal;
pub use standard_expander::StandardExpander;
pub use state2::State2;
pub use state_snapshot::StateSnapshot;
pub use step2::Step2;
pub use step_error::StepError;
pub use step_factory::StepFactory;
pub use step_output::StepOutput;
pub use step_payload::StepPayload;
pub use step_progress::StepProgress;
pub use step_report::StepReport;
pub use step_sink::StepSink;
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
pub use summary2::Summary2;
pub use summary3::Summary3;
pub use sync_error2::SyncError2;
pub use sync_error3::SyncError3;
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
pub use target2::Target2;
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
pub use tier2::Tier2;
pub use tier3::Tier3;
pub use tier_budget::TierBudget;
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
pub use value::Value;
pub use value_builder::ValueBuilder;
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
pub use batch_size::batch_size;
pub use batch_size_for::batch_size_for;
pub use bias_tensor_name::bias_tensor_name;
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
pub use check_range::check_range;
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
pub use detect_cpu_features2::detect_cpu_features2;
#[cfg(not (any (target_arch = "x86" , target_arch = "x86_64")))]
pub use detect_cpu_features3::detect_cpu_features3;
pub use dispersion_fn::dispersion;
pub use dot2::dot2;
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
pub use f32_to_bf16_bits2::f32_to_bf16_bits2;
pub use f32_to_f16_bits2::f32_to_f16_bits2;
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
pub use off::off;
pub use on::on;
pub use oneshot::oneshot;
pub use operands::operands;
pub use padded_len::padded_len;
pub use panic_payload_text::panic_payload_text;
pub use pareto_front::pareto_front;
pub use pareto_front_pairs::pareto_front_pairs;
pub use plan3::plan3;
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
pub use slot_size::slot_size;
pub use sq_dist2::sq_dist2;
pub use sq_dist_with::sq_dist_with;
pub use start_chain::start_chain;
pub use text_query_fn::text_query;
pub use thread_count::thread_count;
pub use thread_counts::thread_counts;
pub use tile_size::tile_size;
pub use to_lib_dtype::to_lib_dtype;
pub use tolerance::tolerance;
pub use top_k_overlap::top_k_overlap;
pub use transfer::transfer;
pub use verify_checksum::verify_checksum;
pub use withdraw_pending::withdraw_pending;
pub use withdraw_planned::withdraw_planned;
pub use wrap_region::wrap_region;
pub use write_embeddings::write_embeddings;
pub use write_embeddings_gpu::write_embeddings_gpu;
pub use write_kernel_source::write_kernel_source;

#[cfg(test)]
#[path = "../tests/background_pool.rs"]
mod background_pool_test;

#[cfg(test)]
#[path = "../tests/batching.rs"]
mod batching_test;

#[cfg(test)]
#[path = "../tests/capability_model.rs"]
mod capability_model_test;

#[cfg(test)]
#[path = "../tests/change_stamp.rs"]
mod change_stamp_test;

#[cfg(test)]
#[path = "../tests/combination.rs"]
mod combination_test;

#[cfg(test)]
#[path = "../tests/completion_wait.rs"]
mod completion_wait_test;

#[cfg(test)]
#[path = "../tests/device_lane_event.rs"]
mod device_lane_event_test;

#[cfg(test)]
#[path = "../tests/extensions.rs"]
mod extensions_test;

#[cfg(test)]
#[path = "../tests/float_codec.rs"]
mod float_codec_test;

#[cfg(test)]
#[path = "../tests/layout.rs"]
mod layout_test;

#[cfg(test)]
#[path = "../tests/page_advice.rs"]
mod page_advice_test;

#[cfg(test)]
#[path = "../tests/queue.rs"]
mod queue_test;

#[cfg(test)]
#[path = "../tests/region_pinning.rs"]
mod region_pinning_test;

#[cfg(test)]
#[path = "../tests/scopes_and_entry_sets.rs"]
mod scopes_and_entry_sets_test;

#[cfg(test)]
#[path = "../tests/statistics.rs"]
mod statistics_test;

#[cfg(test)]
#[path = "../tests/sync_util.rs"]
mod sync_util_test;

#[cfg(test)]
#[path = "../tests/target_env.rs"]
mod target_env_test;

#[cfg(test)]
#[path = "../tests/arenas.rs"]
mod arenas_test;

#[cfg(test)]
#[path = "../tests/cpu_compute.rs"]
mod cpu_compute_test;

#[cfg(test)]
#[path = "../tests/index_contract.rs"]
mod index_contract_test;

#[cfg(test)]
#[path = "../tests/kernel_sync.rs"]
mod kernel_sync_test;

#[cfg(test)]
#[path = "../tests/memory_access.rs"]
mod memory_access_test;

#[cfg(test)]
#[path = "../tests/model_descriptor.rs"]
mod model_descriptor_test;

#[cfg(test)]
#[path = "../tests/pareto_profiles.rs"]
mod pareto_profiles_test;

#[cfg(test)]
#[path = "../tests/supported_precisions.rs"]
mod supported_precisions_test;

#[cfg(test)]
#[path = "../tests/task_model.rs"]
mod task_model_test;

#[cfg(test)]
#[path = "../tests/bookkeeping.rs"]
mod bookkeeping_test;

#[cfg(test)]
#[path = "../tests/calibration_run.rs"]
mod calibration_run_test;

#[cfg(test)]
#[path = "../tests/index_open.rs"]
mod index_open_test;

#[cfg(test)]
#[path = "../tests/kernel_layout.rs"]
mod kernel_layout_test;

#[cfg(test)]
#[path = "../tests/pooling_norm.rs"]
mod pooling_norm_test;

#[cfg(test)]
#[path = "../tests/reference_index.rs"]
mod reference_index_test;

#[cfg(test)]
#[path = "../tests/region_handle.rs"]
mod region_handle_test;

#[cfg(test)]
#[path = "../tests/result_kinds.rs"]
mod result_kinds_test;

#[cfg(test)]
#[path = "../tests/tokenizer.rs"]
mod tokenizer_test;

#[cfg(test)]
#[path = "../tests/weight_source.rs"]
mod weight_source_test;

#[cfg(test)]
#[path = "../tests/task_context.rs"]
mod task_context_test;

#[cfg(test)]
#[path = "../tests/allocator.rs"]
mod allocator_test;

#[cfg(test)]
#[path = "../tests/kernel_batch.rs"]
mod kernel_batch_test;

#[cfg(test)]
#[path = "../tests/library_adapter.rs"]
mod library_adapter_test;

#[cfg(test)]
#[path = "../tests/resource_requirements.rs"]
mod resource_requirements_test;

#[cfg(test)]
#[path = "../tests/slot_layout.rs"]
mod slot_layout_test;

#[cfg(test)]
#[path = "../tests/embedding_task.rs"]
mod embedding_task_test;

#[cfg(test)]
#[path = "../tests/operation.rs"]
mod operation_test;

#[cfg(test)]
#[path = "../tests/similarity_task.rs"]
mod similarity_task_test;

#[cfg(test)]
#[path = "../tests/index_residency.rs"]
mod index_residency_test;

#[cfg(test)]
#[path = "../tests/encoder_interface.rs"]
mod encoder_interface_test;

#[cfg(test)]
#[path = "../tests/projection_layer.rs"]
mod projection_layer_test;

#[cfg(test)]
#[path = "../tests/transformer_model.rs"]
mod transformer_model_test;

#[cfg(test)]
#[path = "../tests/batch_compute.rs"]
mod batch_compute_test;

#[cfg(test)]
#[path = "../tests/cpu_backend.rs"]
mod cpu_backend_test;

#[cfg(test)]
#[path = "../tests/expander.rs"]
mod expander_test;

#[cfg(test)]
#[path = "../tests/gpu_backend.rs"]
mod gpu_backend_test;

#[cfg(test)]
#[path = "../tests/load_meter.rs"]
mod load_meter_test;

#[cfg(test)]
#[path = "../tests/memory_backend.rs"]
mod memory_backend_test;

#[cfg(test)]
#[path = "../tests/operation_node.rs"]
mod operation_node_test;

#[cfg(test)]
#[path = "../tests/segments.rs"]
mod segments_test;

#[cfg(test)]
#[path = "../tests/similarity_report.rs"]
mod similarity_report_test;

#[cfg(test)]
#[path = "../tests/step_completion.rs"]
mod step_completion_test;

#[cfg(test)]
#[path = "../tests/table_swap.rs"]
mod table_swap_test;

#[cfg(test)]
#[path = "../tests/query_batch.rs"]
mod query_batch_test;

#[cfg(test)]
#[path = "../tests/addons.rs"]
mod addons_test;

#[cfg(test)]
#[path = "../tests/address_map.rs"]
mod address_map_test;

#[cfg(test)]
#[path = "../tests/chain_handover.rs"]
mod chain_handover_test;

#[cfg(test)]
#[path = "../tests/consistency.rs"]
mod consistency_test;

#[cfg(test)]
#[path = "../tests/materialization.rs"]
mod materialization_test;

#[cfg(test)]
#[path = "../tests/resource_lifecycle.rs"]
mod resource_lifecycle_test;

#[cfg(test)]
#[path = "../tests/segment_arena.rs"]
mod segment_arena_test;

#[cfg(test)]
#[path = "../tests/doorbell.rs"]
mod doorbell_test;

#[cfg(test)]
#[path = "../tests/encoder_build.rs"]
mod encoder_build_test;

#[cfg(test)]
#[path = "../tests/topk.rs"]
mod topk_test;

#[cfg(test)]
#[path = "../tests/index_build.rs"]
mod index_build_test;

#[cfg(test)]
#[path = "../tests/kernel_register.rs"]
mod kernel_register_test;

#[cfg(test)]
#[path = "../tests/manifest.rs"]
mod manifest_test;

#[cfg(test)]
#[path = "../tests/mutation.rs"]
mod mutation_test;

#[cfg(test)]
#[path = "../tests/notification_topology.rs"]
mod notification_topology_test;

#[cfg(test)]
#[path = "../tests/reconcile.rs"]
mod reconcile_test;

#[cfg(test)]
#[path = "../tests/text_normalization.rs"]
mod text_normalization_test;

#[cfg(test)]
#[path = "../tests/tokenizer_loader.rs"]
mod tokenizer_loader_test;

#[cfg(test)]
#[path = "../tests/reference_compare.rs"]
mod reference_compare_test;

#[cfg(test)]
#[path = "../tests/work_chunks.rs"]
mod work_chunks_test;

#[cfg(test)]
#[path = "../tests/device_transfer.rs"]
mod device_transfer_test;

#[cfg(test)]
#[path = "../tests/staging_ring.rs"]
mod staging_ring_test;

#[cfg(test)]
#[path = "../tests/communication_slot.rs"]
mod communication_slot_test;

#[cfg(test)]
#[path = "../tests/hit_queues.rs"]
mod hit_queues_test;

#[cfg(test)]
#[path = "../tests/hit_resolution.rs"]
mod hit_resolution_test;

#[cfg(test)]
#[path = "../tests/embedding_output.rs"]
mod embedding_output_test;

#[cfg(test)]
#[path = "../tests/segment_writer.rs"]
mod segment_writer_test;

#[cfg(test)]
#[path = "../tests/capability_detection.rs"]
mod capability_detection_test;

#[cfg(test)]
#[path = "../tests/cpu_kernels.rs"]
mod cpu_kernels_test;

#[cfg(test)]
#[path = "../tests/encoding_schemata.rs"]
mod encoding_schemata_test;

#[cfg(test)]
#[path = "../tests/index_format.rs"]
mod index_format_test;

#[cfg(test)]
#[path = "../tests/kernel_scoring.rs"]
mod kernel_scoring_test;

#[cfg(test)]
#[path = "../tests/launch_modes.rs"]
mod launch_modes_test;

#[cfg(test)]
#[path = "../tests/meta_codec.rs"]
mod meta_codec_test;

#[cfg(test)]
#[path = "../tests/parquet_decoder.rs"]
mod parquet_decoder_test;

#[cfg(test)]
#[path = "../tests/text_encoding.rs"]
mod text_encoding_test;

#[cfg(test)]
#[path = "../tests/update_queue.rs"]
mod update_queue_test;

#[cfg(test)]
#[path = "../tests/subengine_loop.rs"]
mod subengine_loop_test;

#[cfg(test)]
#[path = "../tests/gpu_kernel.rs"]
mod gpu_kernel_test;

#[cfg(test)]
#[path = "../tests/max_similarity_operation.rs"]
mod max_similarity_operation_test;

#[cfg(test)]
#[path = "../tests/entry_payload.rs"]
mod entry_payload_test;

#[cfg(test)]
#[path = "../tests/index_save.rs"]
mod index_save_test;

#[cfg(test)]
#[path = "../tests/calibration_store.rs"]
mod calibration_store_test;

#[cfg(test)]
#[path = "../tests/change_detect.rs"]
mod change_detect_test;

#[cfg(test)]
#[path = "../tests/entry_store.rs"]
mod entry_store_test;

#[cfg(test)]
#[path = "../tests/gpu_completion.rs"]
mod gpu_completion_test;

#[cfg(test)]
#[path = "../tests/lane_batching.rs"]
mod lane_batching_test;

#[cfg(test)]
#[path = "../tests/manager_lifecycle.rs"]
mod manager_lifecycle_test;

#[cfg(test)]
#[path = "../tests/model_registry.rs"]
mod model_registry_test;

#[cfg(test)]
#[path = "../tests/residency_control.rs"]
mod residency_control_test;

#[cfg(test)]
#[path = "../tests/embedding_batch.rs"]
mod embedding_batch_test;

#[cfg(test)]
#[path = "../tests/write_pointer_region.rs"]
mod write_pointer_region_test;

#[cfg(test)]
#[path = "../tests/bench_workload.rs"]
mod bench_workload_test;

#[cfg(test)]
#[path = "../tests/calibration_adapter.rs"]
mod calibration_adapter_test;

#[cfg(test)]
#[path = "../tests/cpu_measurer.rs"]
mod cpu_measurer_test;

#[cfg(test)]
#[path = "../tests/gpu_measurer.rs"]
mod gpu_measurer_test;

#[cfg(test)]
#[path = "../tests/hooks.rs"]
mod hooks_test;

#[cfg(test)]
#[path = "../tests/measurement.rs"]
mod measurement_test;

#[cfg(test)]
#[path = "../tests/result.rs"]
mod result_test;

#[cfg(test)]
#[path = "../tests/planner.rs"]
mod planner_test;

#[cfg(test)]
#[path = "../tests/backpressure.rs"]
mod backpressure_test;

#[cfg(test)]
#[path = "../tests/engine.rs"]
mod engine_test;

#[cfg(test)]
#[path = "../tests/processor.rs"]
mod processor_test;

#[cfg(test)]
#[path = "../tests/subengine.rs"]
mod subengine_test;

#[cfg(test)]
#[path = "../tests/subengine_core.rs"]
mod subengine_core_test;

#[cfg(test)]
#[path = "../tests/worker_loop.rs"]
mod worker_loop_test;

#[cfg(test)]
#[path = "../tests/worker_pool.rs"]
mod worker_pool_test;

#[cfg(test)]
#[path = "../tests/file_lazy_index.rs"]
mod file_lazy_index_test;

#[cfg(test)]
#[path = "../tests/manager.rs"]
mod manager_test;

#[cfg(test)]
#[path = "../tests/driver_launcher.rs"]
mod driver_launcher_test;

#[cfg(test)]
#[path = "../tests/driver_loader.rs"]
mod driver_loader_test;

#[cfg(test)]
#[path = "../tests/nvcc_compiler.rs"]
mod nvcc_compiler_test;

#[cfg(test)]
#[path = "../tests/config.rs"]
mod config_test;

#[cfg(test)]
#[path = "../tests/device_manager.rs"]
mod device_manager_test;

#[cfg(test)]
#[path = "../tests/error.rs"]
mod error_test;

#[cfg(test)]
#[path = "../tests/fixture.rs"]
mod fixture_test;

#[cfg(test)]
#[path = "../tests/index_services.rs"]
mod index_services_test;

#[cfg(test)]
#[path = "../tests/policy.rs"]
mod policy_test;

#[cfg(test)]
#[path = "../tests/subengine_2.rs"]
mod subengine_2_test;

#[cfg(test)]
#[path = "../tests/vram.rs"]
mod vram_test;

#[cfg(test)]
#[path = "../tests/ensure.rs"]
mod ensure_test;

#[cfg(test)]
#[path = "../tests/fixture_2.rs"]
mod fixture_2_test;

#[cfg(test)]
#[path = "../tests/gpu_manager.rs"]
mod gpu_manager_test;

#[cfg(test)]
#[path = "../tests/lifecycle.rs"]
mod lifecycle_test;

#[cfg(test)]
#[path = "../tests/load_aggregation.rs"]
mod load_aggregation_test;

#[cfg(test)]
#[path = "../tests/placement.rs"]
mod placement_test;

#[cfg(test)]
#[path = "../tests/reconcile_pass.rs"]
mod reconcile_pass_test;

#[cfg(test)]
#[path = "../tests/scope_resolution.rs"]
mod scope_resolution_test;

#[cfg(test)]
#[path = "../tests/slot_services.rs"]
mod slot_services_test;

#[cfg(test)]
#[path = "../tests/types.rs"]
mod types_test;

#[cfg(test)]
#[path = "../tests/vram_sync.rs"]
mod vram_sync_test;

#[cfg(test)]
#[path = "../tests/write_back.rs"]
mod write_back_test;

#[cfg(test)]
#[path = "../tests/load_strategy.rs"]
mod load_strategy_test;

#[cfg(test)]
#[path = "../tests/profile_selection.rs"]
mod profile_selection_test;

#[cfg(test)]
#[path = "../tests/eviction.rs"]
mod eviction_test;

#[cfg(test)]
#[path = "../tests/index_ops.rs"]
mod index_ops_test;

#[cfg(test)]
#[path = "../tests/cpu_subengine.rs"]
mod cpu_subengine_test;

#[cfg(test)]
#[path = "../tests/cuda_backend.rs"]
mod cuda_backend_test;

#[cfg(test)]
#[path = "../tests/scoring_plan.rs"]
mod scoring_plan_test;
