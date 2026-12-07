use crate::t::chunking_config::ChunkingConfig;
use crate::v::chunk::Chunk;
use std::borrow::Cow;
use tokenizers::{Encoding, Tokenizer};

pub(crate) fn chunk_text(
    text: &str,
    tokenizer: &Tokenizer,
    cfg: &ChunkingConfig,
    prefix_tokens: usize,
) -> Vec<Chunk> {
    let tokenizer = if tokenizer.get_truncation().is_some() || tokenizer.get_padding().is_some() {
        let mut tokenizer = tokenizer.clone();
        tokenizer.with_padding(None);
        if tokenizer.with_truncation(None).is_err() {
            return Vec::new();
        }
        Cow::Owned(tokenizer)
    } else {
        Cow::Borrowed(tokenizer)
    };
    Chunker::new(&tokenizer, *cfg, prefix_tokens, "")
        .and_then(|chunker| chunker.split(text))
        .unwrap_or_default()
}

pub(crate) struct Chunker<'a> {
    tokenizer: &'a Tokenizer,
    cfg: ChunkingConfig,
    prefix: &'a str,
    reserved_prefix: usize,
    content_budget: usize,
}

impl<'a> Chunker<'a> {
    /// `cfg.max_tokens` is already capped at the model limit; the tokenizer must not truncate or pad.
    pub(crate) fn with_prefix(
        tokenizer: &'a Tokenizer,
        cfg: ChunkingConfig,
        prefix: &'a str,
    ) -> Result<Self, String> {
        let prefix_tokens = encode(tokenizer, prefix, false)?.len();
        Self::new(tokenizer, cfg, prefix_tokens, prefix)
    }

    fn new(
        tokenizer: &'a Tokenizer,
        cfg: ChunkingConfig,
        prefix_tokens: usize,
        prefix: &'a str,
    ) -> Result<Self, String> {
        let special = encode(tokenizer, "", true)?
            .get_special_tokens_mask().iter().filter(|&&s| s != 0).count();
        let content_budget = cfg.max_tokens.saturating_sub(prefix_tokens.saturating_add(special));
        if content_budget == 0 {
            return Err("chunk token limit leaves no room after prefix and special tokens".into());
        }
        let reserved_prefix = if prefix.is_empty() { prefix_tokens } else { 0 };
        Ok(Self { tokenizer, cfg, prefix, reserved_prefix, content_budget })
    }

    pub(crate) fn split(&self, text: &str) -> Result<Vec<Chunk>, String> {
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let encoding = encode(self.tokenizer, text, false)?;
        let cuts = cuts(text, encoding.get_offsets());
        let line_ends: Vec<_> = text.match_indices('\n').map(|(byte, _)| byte + 1).collect();
        let mut chunks = Vec::new();
        let mut start = (0, 0);
        let mut previous_end = start;
        while previous_end.1 < text.len() {
            let end = match self.end(text, &cuts, &line_ends, start, previous_end)? {
                Some(end) => end,
                None if start != previous_end => {
                    start = previous_end;
                    continue;
                }
                None => return Err(format!("chunk token limit cannot fit text at byte {}", start.1)),
            };
            if !text[start.1..end.1].trim().is_empty() {
                let first = line_ends.partition_point(|&line_end| line_end <= start.1) + 1;
                let after_last = line_ends.partition_point(|&line_end| line_end < end.1) + 2;
                chunks.push(Chunk { byte_range: start.1..end.1, line_range: first..after_last, index: chunks.len() });
            }
            let overlap_start = cuts[end.0].token.saturating_sub(self.cfg.overlap_tokens);
            let next = cuts[..end.0].partition_point(|cut| cut.token < overlap_start)
                .max(start.0 + 1);
            start = if next < end.0 { (next, cuts[next].latest) } else { end };
            previous_end = end;
        }
        Ok(chunks)
    }

    fn end(
        &self,
        text: &str,
        cuts: &[Cut],
        line_ends: &[usize],
        start: (usize, usize),
        previous_end: (usize, usize),
    ) -> Result<Option<(usize, usize)>, String> {
        let token_limit = cuts[start.0].token.saturating_add(self.content_budget);
        let within_budget = cuts.partition_point(|cut| cut.token <= token_limit);
        let first = previous_end.0 + 1;
        if first >= within_budget {
            return Ok(None);
        }
        if within_budget == cuts.len() && self.fits(&text[start.1..])? {
            return Ok(Some((cuts.len() - 1, text.len())));
        }
        for index in (first..within_budget).rev() {
            let cut = &cuts[index];
            let line = line_ends.partition_point(|&line_end| line_end <= cut.latest);
            if let Some(&end) = line.checked_sub(1).and_then(|i| line_ends.get(i)) {
                if end >= cut.earliest && end > previous_end.1 && self.fits(&text[start.1..end])? {
                    return Ok(Some((index, end)));
                }
            }
        }
        for index in (first..within_budget).rev() {
            let end = cuts[index].latest;
            if end > previous_end.1 && self.fits(&text[start.1..end])? {
                return Ok(Some((index, end)));
            }
        }
        Ok(None)
    }

    fn fits(&self, text: &str) -> Result<bool, String> {
        let input = if self.prefix.is_empty() {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(format!("{}{text}", self.prefix))
        };
        Ok(encode(self.tokenizer, &input, true)?.len().saturating_add(self.reserved_prefix)
            <= self.cfg.max_tokens)
    }
}

fn encode(tokenizer: &Tokenizer, text: &str, special: bool) -> Result<Encoding, String> {
    tokenizer.encode(text, special).map_err(|error| error.to_string())
}

struct Cut {
    token: usize,
    earliest: usize,
    latest: usize,
}

fn cuts(text: &str, offsets: &[(usize, usize)]) -> Vec<Cut> {
    let mut cuts = Vec::with_capacity(offsets.len() + 1);
    cuts.push(Cut { token: 0, earliest: 0, latest: 0 });
    let mut earliest = 0;
    for (i, pair) in offsets.windows(2).enumerate() {
        earliest = earliest.max(pair[0].1);
        let latest = pair[1].0;
        // Multiple tokens can map to the same original character after normalization.
        if earliest <= latest && latest > cuts.last().unwrap().latest
            && text.is_char_boundary(latest)
        {
            cuts.push(Cut { token: i + 1, earliest, latest });
        }
    }
    cuts.push(Cut { token: offsets.len(), earliest: text.len(), latest: text.len() });
    cuts
}

#[cfg(test)]
#[path = "test/chunk_text.rs"]
mod tests;
