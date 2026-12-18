use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::a::cut_fn::cut;
use std::iter::Iterator;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Instant;
use std::vec::Vec;
/// Token ids per text: `prefix` before the normalized text, at most `max_seq_len` ids (the
/// tokenizer's limit if `None`), a special last token kept.
pub(crate) fn tokenize_texts(
    ctx: &CpuContext<'_>,
    model: &ModelId,
    texts: &[String],
    prefix: &str,
    max_seq_len: Option<usize>,
) -> Result<Vec<Vec<u32>>, String> {
    let lease = ctx.tokenizer(model).map_err(|e| e.to_string())?;
    let tokenizer = lease.handle();
    let limit = max_seq_len.unwrap_or_else(|| tokenizer.max_seq_len());
    let result = texts
        .iter()
        .map(|text| {
            let normalized = ctx.preprocess(model, text).map_err(|e| e.to_string())?;
            let encoding = tokenizer
                .tokenizer()
                .encode(format!("{prefix}{normalized}"), true)
                .map_err(|e| e.to_string())?;
            Ok(
                cut(
                    encoding.get_ids().to_vec(),
                    encoding.get_special_tokens_mask(),
                    limit,
                ),
            )
        })
        .collect();
    lease.release(Instant::now());
    result
}
