use crate::b::chunker::Chunker;
use crate::c::impl_chunker_split::a::cut::Cut;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
impl<'a> Chunker<'a> {
    pub(crate) fn end(
        &self,
        text: &str,
        cuts: &[Cut],
        line_ends: &[usize],
        start: (usize, usize),
        previous_end: (usize, usize),
    ) -> Result<Option<((usize, usize), Vec<u32>)>, String> {
        let token_limit = cuts[start.0].token.saturating_add(self.content_budget);
        let within_budget = cuts.partition_point(|cut| cut.token <= token_limit);
        let first = previous_end.0 + 1;
        if first >= within_budget {
            return Ok(None);
        }
        if within_budget == cuts.len() {
            if let Some(tokens) = self.encode_candidate(&text[start.1..])? {
                return Ok(Some(((cuts.len() - 1, text.len()), tokens)));
            }
        }
        for index in (first..within_budget).rev() {
            let cut = &cuts[index];
            let line = line_ends.partition_point(|&line_end| line_end <= cut.latest);
            if let Some(&end) = line.checked_sub(1).and_then(|i| line_ends.get(i)) {
                if end >= cut.earliest && end > previous_end.1 {
                    if let Some(tokens) = self.encode_candidate(&text[start.1..end])? {
                        return Ok(Some(((index, end), tokens)));
                    }
                }
            }
        }
        for index in (first..within_budget).rev() {
            let end = cuts[index].latest;
            if end > previous_end.1 {
                if let Some(tokens) = self.encode_candidate(&text[start.1..end])? {
                    return Ok(Some(((index, end), tokens)));
                }
            }
        }
        Ok(None)
    }
}
