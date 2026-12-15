use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::lib_tensor::LibTensor;
use crate::a::mask_value::MASK_VALUE;
use crate::c::max_sim_error::MaxSimError;
use crate::h::impl_max_sim_op_for_tiled_max_sim::a::prepared_query::PreparedQuery;
use crate::b::tile_ops::TileOps;
use crate::c::tiled_max_sim::TiledMaxSim;
use std::cmp::Ord;
use std::collections::HashMap;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl TiledMaxSim {
    pub(crate) fn entry_scores(
        &self,
        docs: &LibTensor,
        queries: &[PreparedQuery],
        row_start: usize,
        rows: usize,
        full_masks: &mut HashMap<usize, LibTensor>,
    ) -> Result<Vec<f32>, MaxSimError> {
        if rows == 0 {
            return Ok(queries.iter().map(|q| MASK_VALUE * q.tokens as f32).collect());
        }
        let tile = self.tile_size.min(rows);
        let mut running: Vec<Option<LibTensor>> = queries.iter().map(|_| None).collect();
        let mut done = 0;
        while done < rows {
            let valid = (rows - done).min(tile);
            let docs_t = self.ops.doc_tile_t(docs, row_start + done, valid, tile)?;
            let partial_mask;
            let mask = if valid == tile {
                if !full_masks.contains_key(&tile) {
                    full_masks
                        .insert(tile, self.ops.tile_mask(tile, tile, self.precision)?);
                }
                &full_masks[&tile]
            } else {
                partial_mask = self.ops.tile_mask(valid, tile, self.precision)?;
                &partial_mask
            };
            for (slot, q) in running.iter_mut().zip(queries) {
                let Some(qt) = &q.tensor else { continue };
                let scores = self.ops.matmul(qt, &docs_t)?;
                let scores = self.ops.add_broadcast(&scores, mask)?;
                let tile_max = self.ops.max_last_dim(&scores)?;
                *slot = Some(
                    match slot.take() {
                        None => tile_max,
                        Some(prev) => self.ops.maximum(&prev, &tile_max)?,
                    },
                );
            }
            done += valid;
        }
        let mut out = Vec::with_capacity(queries.len());
        for slot in &running {
            out.push(
                match slot {
                    Some(v) => self.ops.sum_f32(v)?,
                    None => 0.0,
                },
            );
        }
        Ok(out)
    }
}
