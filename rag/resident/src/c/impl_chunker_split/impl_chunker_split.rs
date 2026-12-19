use crate::a::chunk_chunk::ChunkChunk;
use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::c::impl_chunker_split::a::cut::Cut;
use crate::a::encode_chunk::encodeChunk;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
impl<'a> Chunker<'a> {
    pub(crate) fn split(&self, text: &str) -> Result<Vec<ChunkChunk>, String> {
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let encoding = encodeChunk(self.tokenizer, text, false)?;
        let cuts = cuts(text, encoding.get_offsets());
        let line_ends: Vec<_> = text
            .match_indices('\n')
            .map(|(byte, _)| byte + 1)
            .collect();
        let mut chunks = Vec::new();
        let mut start = (0, 0);
        let mut previous_end = start;
        while previous_end.1 < text.len() {
            let (end, tokens) = match self
                .end(text, &cuts, &line_ends, start, previous_end)?
            {
                Some(end) => end,
                None if start != previous_end => {
                    start = previous_end;
                    continue;
                }
                None => {
                    return Err(
                        format!("chunk token limit cannot fit text at byte {}", start.1),
                    );
                }
            };
            if !text[start.1..end.1].trim().is_empty() {
                let first = line_ends.partition_point(|&line_end| line_end <= start.1)
                    + 1;
                let after_last = line_ends.partition_point(|&line_end| line_end < end.1)
                    + 2;
                chunks
                    .push(ChunkChunk {
                        byte_range: start.1..end.1,
                        line_range: first..after_last,
                        index: chunks.len(),
                        tokens,
                    });
            }
            let overlap_start = cuts[end.0]
                .token
                .saturating_sub(self.cfg.overlap_tokens);
            let next = cuts[..end.0]
                .partition_point(|cut| cut.token < overlap_start)
                .max(start.0 + 1);
            start = if next < end.0 { (next, cuts[next].latest) } else { end };
            previous_end = end;
        }
        Ok(chunks)
    }
}
pub(crate) fn cuts(text: &str, offsets: &[(usize, usize)]) -> Vec<Cut> {
    let mut cuts = Vec::with_capacity(offsets.len() + 1);
    cuts.push(Cut {
        token: 0,
        earliest: 0,
        latest: 0,
    });
    let mut earliest = 0;
    for (i, pair) in offsets.windows(2).enumerate() {
        earliest = earliest.max(pair[0].1);
        let latest = pair[1].0;
        if earliest <= latest && latest > cuts.last().unwrap().latest
            && text.is_char_boundary(latest)
        {
            cuts.push(Cut {
                token: i + 1,
                earliest,
                latest,
            });
        }
    }
    cuts.push(Cut {
        token: offsets.len(),
        earliest: text.len(),
        latest: text.len(),
    });
    cuts
}
