use std::mem::take;
use PreparedFile::{Finished, Write};
use crate::c::file_index_status::FileIndexStatus::{NoText, RebuildRequired};
use crate::g::chain_input::ChainInput::{File, FileWrite, Upstream, Data};
use crate::d::ram_data::RamData::{FileIndex, TokenSequences};
use crate::o::impl_step_closer_close_output::impl_step_closer_close_output::file_write_status;
use std::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::time::Instant;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::a::follow_up_sink::FollowUpSink;
use crate::a::payload_ref::PayloadRef;
use crate::b::chunker::Chunker;
use crate::b::resident_task_error::ResidentTaskError;
use crate::b::resident_task_error::ResidentTaskError::{Contract, Index as IndexError};
use crate::c::file_index_status::FileIndexStatus;
use crate::c::file_task::FileTask;
use crate::d::index::Index;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput;
use crate::g::file_write_batch::FileWriteBatch;
use crate::g::index_store::IndexStore;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::m::resident_step::ResidentStep;
use crate::n::step_closer::StepCloser;
use super::file_source::FileSource;
use crate::k::cpu_context::CpuContext;
use super::file_index::FileIndex as FileIndexHandle;
use super::resident_file_api::FileHandleSlot;
use crate::c::file_task::FileTaskGuard;
struct ChunkRow {
    tokens: Vec<u32>,
    entry: (EntryId, Vec<u8>),
}
enum PreparedFile {
    Finished(FileIndexStatus),
    Write(Arc<IndexStore>, Vec<ChunkRow>),
}
pub(crate) fn run_file_task(
    closer: &StepCloser,
    ctx: &CpuContext<'_>,
    mut step: ResidentStep,
) {
    let outcome = catch_unwind(AssertUnwindSafe(|| prepare_file(ctx, &step)))
        .unwrap_or_else(|_| Err(Contract("file chunking panicked".into())));
    match outcome {
        Err(error) => closer.close(&mut step, Err(error)),
        Ok(Finished(status)) => finish_head(closer, &mut step, status),
        Ok(Write(store, rows)) if rows.is_empty() => {
            match file_write_status(&store, request(&step).persist, 0) {
                Ok(status) => finish_head(closer, &mut step, status),
                Err(error) => closer.close(&mut step, Err(error)),
            }
        }
        Ok(Write(store, rows)) => enqueue_branches(closer, step, store, rows),
    }
}
fn finish_head(closer: &StepCloser, step: &mut ResidentStep, status: FileIndexStatus) {
    step.step.replace_rest(Vec::new());
    closer.close(step, Ok(FileIndex(status)));
}
fn request(step: &ResidentStep) -> &FileTask {
    let File(request) = &step.step.node.input else { unreachable!() };
    request
}
fn prepare_file(
    ctx: &CpuContext<'_>,
    step: &ResidentStep,
) -> Result<PreparedFile, ResidentTaskError> {
    let request = request(step);
    let op = &step.step.node.operation;
    let model = op
        .descriptor
        .params
        .requirements
        .model
        .as_ref()
        .ok_or_else(|| Contract("chunking requires a model".into()))?;
    let config = op
        .config
        .chunking
        .ok_or_else(|| Contract("missing chunking configuration".into()))?;
    let lease = ctx.tokenizer(model).map_err(|error| Contract(error.to_string()))?;
    let tokenizer = lease
        .handle()
        .chunking_tokenizer()
        .map_err(|error| Contract(error.to_owned()))?;
    let chunker = Chunker::with_prefix(
            tokenizer,
            config,
            op.config.prefix.as_deref().unwrap_or(""),
        )
        .map_err(|error| Contract(error.to_string()))?;
    let source = FileSource::read(&request.root, &request.relative, request.max_bytes)
        .map_err(|error| Contract(error.to_string()))?;
    let Some(source) = source else { return Ok(Finished(NoText)) };
    let exists = request
        .destination
        .try_exists()
        .map_err(|error| IndexError(error.to_string()))?;
    if request.delta.is_some() && !exists {
        return Ok(Finished(RebuildRequired));
    }
    let store = match IndexStore::open_target(
        &request.destination,
        &request.header,
        exists,
    ) {
        Ok(store) => Arc::new(store),
        Err(_) if exists => {
            return Ok(Finished(RebuildRequired));
        }
        Err(error) => return Err(IndexError(error.to_string())),
    };
    let offsets = source.line_offsets();
    let Some((ranges, mut next_id)) = prepare_baseline(
        &store,
        request,
        &source,
        &offsets,
    )? else {
        return Ok(Finished(RebuildRequired));
    };
    let mut rows = Vec::new();
    for range in ranges {
        let origin = range.start - 1;
        let text = &source.text[offsets[origin]..offsets[range.end - 1]];
        for chunk in chunker.split(text).map_err(Contract)? {
            let lines = (chunk.line_range.start
                + origin)..(chunk.line_range.end + origin);
            let ordinal = usize::try_from(next_id - 1)
                .map_err(|_| Contract("too many file chunks".into()))?;
            let meta = source
                .chunk_meta(lines, ordinal, &offsets)
                .map_err(|error| Contract(error.to_string()))?;
            rows.push(ChunkRow {
                tokens: chunk.tokens,
                entry: (EntryId(next_id), meta.encode()),
            });
            next_id = next_id
                .checked_add(1)
                .ok_or_else(|| Contract("too many file chunks".into()))?;
        }
    }
    lease.release(Instant::now());
    if let Some(slot) = request.extensions.get::<FileHandleSlot>() {
        let _ = slot.set(Arc::new(FileIndexHandle::from_store(Arc::clone(&store))));
    }
    Ok(Write(store, rows))
}
fn prepare_baseline(
    store: &IndexStore,
    request: &FileTask,
    source: &FileSource,
    offsets: &[usize],
) -> Result<Option<(Vec<Range<usize>>, u64)>, ResidentTaskError> {
    let end = offsets.len();
    let stamps = store.stamps();
    let Some(delta) = &request.delta else {
        for (id, _) in stamps {
            store.delete(id).map_err(|error| IndexError(format!("{error:?}")))?;
        }
        return Ok(Some(((end > 1).then_some(1..end).into_iter().collect(), 1)));
    };
    if delta.remove.iter().any(|r| r.start == 0 || r.is_empty())
        || delta.add.iter().any(|r| r.start == 0 || r.is_empty() || r.end > end)
    {
        return Err(Contract("invalid file index delta line ranges".into()));
    }
    let mut ranges = delta.add.clone();
    let mut next = 1;
    for (id, _) in stamps {
        next = next
            .max(
                id
                    .0
                    .checked_add(1)
                    .ok_or_else(|| Contract("too many file chunks".into()))?,
            );
        let payload = store.read(id);
        let Ok(meta) = ChunkMeta::decode(&payload.meta) else { return Ok(None) };
        let lines = meta.line_start as usize..meta.line_end as usize;
        if !source.matches(&meta) || lines.start == 0 || lines.is_empty()
            || payload.vector.len() != request.header.vector_bytes()
        {
            return Ok(None);
        }
        if delta.remove.iter().any(|old| lines.start < old.end && old.start < lines.end)
        {
            store.delete(id).map_err(|error| IndexError(format!("{error:?}")))?;
            let remaining = lines.start..lines.end.min(end);
            if !remaining.is_empty() {
                ranges.push(remaining);
            }
        } else if lines.end <= end {
            let meta = source
                .chunk_meta(lines, meta.chunk as usize, offsets)
                .map_err(|error| Contract(error.to_string()))?
                .encode();
            if &meta[..] != &*payload.meta {
                store
                    .write(
                        id,
                        PayloadRef {
                            vector: &payload.vector,
                            meta: &meta,
                        },
                    )
                    .map_err(|error| IndexError(format!("{error:?}")))?;
            }
        } else {
            return Ok(None);
        }
    }
    Ok(Some((merge_ranges(ranges), next)))
}
fn merge_ranges(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}
fn enqueue_branches(
    closer: &StepCloser,
    mut step: ResidentStep,
    store: Arc<IndexStore>,
    rows: Vec<ChunkRow>,
) {
    const BATCH_TOKENS: usize = 1024;
    let persist = request(&step).persist;
    let guard = request(&step).extensions.get::<FileTaskGuard>().cloned();
    let embedded = rows.len();
    let mut pending = rows.into_iter().peekable();
    let mut batches = Vec::new();
    while let Some(row) = pending.next() {
        let mut max_len = row.tokens.len();
        let mut tokens = vec![row.tokens];
        let mut entries = vec![row.entry];
        while let Some(row) = pending.peek() {
            let padded = max_len.max(row.tokens.len());
            if (tokens.len() + 1).saturating_mul(padded) > BATCH_TOKENS {
                break;
            }
            let row = pending.next().unwrap();
            max_len = padded;
            tokens.push(row.tokens);
            entries.push(row.entry);
        }
        batches.push((tokens, entries));
    }
    let plan = take(&mut step.step.rest);
    step.step.context.register_follow_ups(batches.len());
    for (tokens, entries) in batches {
        let batch = Arc::new(FileWriteBatch {
            store: Arc::clone(&store),
            entries,
            persist,
            embedded,
            _guard: guard.clone(),
        });
        let mut input = Data(Ram(TokenSequences(tokens)));
        let mut nodes = Vec::with_capacity(plan.len());
        for (i, template) in plan.iter().enumerate() {
            if i + 1 == plan.len() {
                let Upstream(output) = input else { unreachable!() };
                input = FileWrite(output, Arc::clone(&batch));
            }
            let node = OperationNode::new(
                    step.step.node.task_id,
                    template.node.operation.clone(),
                    input,
                    template.node.materialize,
                    step.step.node.task.clone(),
                )
                .with_ends_chain(false);
            input = Upstream(node.output_handle());
            nodes
                .push(PlannedStep {
                    placement: template.placement.clone(),
                    node,
                });
        }
        let mut nodes = nodes.into_iter();
        let first = nodes.next().expect("file plan has an encoder");
        step.sink
            .submit(
                Some(first.placement),
                StepPayload::new(
                    first.node,
                    Arc::clone(&step.step.context),
                    nodes.collect(),
                ),
            );
    }
    let finished = step.step.context.complete_operation();
    closer.counters.add(closer.device, step.step.node.operation.kind(), 1);
    if finished {
        let result = file_write_status(&store, persist, embedded);
        let _ = step
            .step
            .node
            .task
            .complete(result.map(|status| Ram(FileIndex(status))));
    }
}
