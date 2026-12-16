use crate::c::weight_error::WeightError::Dtype;
use crate::c::weight_error::WeightError::InvalidFormat;
use crate::c::weight_error::WeightError::Io;
use serde_json::from_slice;
use std::io::Error;
use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::a::raw_entry::RawEntry;
use crate::b::raw_header::RawHeader;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use memmap2::Mmap;
use std::clone::Clone;
use std::cmp::Ord;
use std::convert::Into;
use std::convert::TryFrom;
use std::fs::File;
use std::iter::Iterator;
use std::ops::Index;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl WeightFile {
    /// Opens read-only, maps the whole file and validates the header. No tensor data is copied.
    pub(crate) fn open(path: &Path) -> Result<WeightFile, WeightError> {
        let file = File::open(path).map_err(|e| io_err(path, e))?;
        let file_len = file.metadata().map_err(|e| io_err(path, e))?.len();
        if file_len < 8 {
            return Err(invalidWeight(path, "file shorter than 8 bytes"));
        }
        let mmap = unsafe { Mmap::map(&file) }.map_err(|e| io_err(path, e))?;
        let total = mmap.len() as u64;
        if total < 8 {
            return Err(invalidWeight(path, "file shorter than 8 bytes"));
        }
        let mut len_bytes = [0u8; 8];
        len_bytes.copy_from_slice(&mmap[..8]);
        let header_len = u64::from_le_bytes(len_bytes);
        let data_start64 = header_len
            .checked_add(8)
            .filter(|e| *e <= total)
            .ok_or_else(|| invalidWeight(path, "header length exceeds file size"))?;
        let data_start = usize::try_from(data_start64)
            .map_err(|_| invalidWeight(path, "header length exceeds address space"))?;
        let data_len = total - data_start64;
        let raw: RawHeader = from_slice(&mmap[8..data_start])
            .map_err(|e| invalidWeight(path, format!("header JSON: {e}")))?;
        let mut infos = Vec::with_capacity(raw.0.len());
        for (name, e) in raw.0 {
            let source = format!("{}:{}", path.display(), name);
            let dtype = DTypeD::from_safetensors(&e.dtype, &source)
                .map_err(Dtype)?;
            let [begin, end] = e.data_offsets;
            if begin > end {
                return Err(
                    invalidWeight(
                        path,
                        format!("tensor {name}: begin offset exceeds end offset"),
                    ),
                );
            }
            if end > data_len {
                return Err(
                    invalidWeight(
                        path,
                        format!("tensor {name}: end offset beyond data section"),
                    ),
                );
            }
            let elems = e
                .shape
                .iter()
                .try_fold(1u64, |acc, d| acc.checked_mul(*d as u64))
                .ok_or_else(|| invalidWeight(path, format!("tensor {name}: shape overflow")))?;
            let expected = elems
                .checked_mul(dtype.size_in_bytes() as u64)
                .ok_or_else(|| invalidWeight(path, format!("tensor {name}: size overflow")))?;
            if end - begin != expected {
                return Err(
                    invalidWeight(
                        path,
                        format!(
                            "tensor {name}: byte range does not match shape and dtype"
                        ),
                    ),
                );
            }
            infos
                .push(WeightInfo {
                    name,
                    dtype,
                    shape: e.shape,
                    data_begin: begin,
                    data_end: end,
                });
        }
        infos
            .sort_by(|a, b| {
                (a.data_begin, a.data_end, &a.name)
                    .cmp(&(b.data_begin, b.data_end, &b.name))
            });
        let mut cursor = 0u64;
        for i in &infos {
            if i.data_begin < cursor {
                return Err(
                    invalidWeight(path, format!("tensor {} overlaps another tensor", i.name)),
                );
            }
            if i.data_begin > cursor {
                return Err(invalidWeight(path, format!("gap before tensor {}", i.name)));
            }
            cursor = i.data_end;
        }
        if cursor != data_len {
            return Err(invalidWeight(path, "data section is not fully covered by tensors"));
        }
        let index = infos.iter().enumerate().map(|(n, i)| (i.name.clone(), n)).collect();
        Ok(WeightFile {
            mmap,
            path: path.to_path_buf(),
            data_start,
            infos,
            index,
        })
    }
}

pub(crate) fn invalidWeight(path: &Path, reason: impl Into<String>) -> WeightError {
    InvalidFormat {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

pub(crate) fn io_err(path: &Path, e: Error) -> WeightError {
    Io {
        path: path.to_path_buf(),
        reason: e.to_string(),
    }
}
