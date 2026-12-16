use crate::e::calibration_record::CalibrationRecord;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::f::save_record::a::encode_record::encode_record::encode_record;
use crate::a::record_path::record_path;
use std::borrow::ToOwned;
use std::convert::From;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::mem::drop;
use std::ops::Fn;
use std::path::Path;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

pub(crate) fn save_record(dir: &Path, record: &CalibrationRecord) -> Result<(), PersistError> {
    let io = |e: std::io::Error| PersistError::Io(e.to_string());
    let fp = &record.fingerprint;
    let target = record_path(dir, &fp.subengine, &fp.model_id);
    fs::create_dir_all(dir).map_err(io)?;
    let mut tmp_name: OsString = target.as_os_str().to_owned();
    tmp_name
        .push(
            format!(
                ".tmp.{}.{}", std::process::id(), TMP_COUNTER.fetch_add(1,
                Ordering::Relaxed)
            ),
        );
    let tmp = PathBuf::from(tmp_name);
    if let Err(e) = write_then_rename(&tmp, &target, &encode_record(record)) {
        let _ = fs::remove_file(&tmp);
        return Err(io(e));
    }
    let _ = fs::File::open(dir).and_then(|d| d.sync_all());
    Ok(())
}

pub(crate) static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn write_then_rename(tmp: &Path, target: &Path, content: &str) -> std::io::Result<()> {
    let mut file = fs::File::create(tmp)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, target)
}
