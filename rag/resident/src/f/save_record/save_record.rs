use crate::e::calibration_record::CalibrationRecord;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::f::save_record::a::encode_record::encode_record::encode_record;
use crate::a::record_path::record_path;
use crate::b::persist_error::PersistError::Io;
use std::borrow::ToOwned;
use std::convert::From;
use std::ffi::OsString;
use std::fs::File;
use std::fs::create_dir_all;
use std::fs::remove_file;
use std::fs::rename;
use std::io::Error;
use std::io::Result as IoResult;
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
    let io = |e: Error| Io(e.to_string());
    let fp = &record.fingerprint;
    let target = record_path(dir, &fp.subengine, &fp.model_id);
    create_dir_all(dir).map_err(io)?;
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
        let _ = remove_file(&tmp);
        return Err(io(e));
    }
    let _ = File::open(dir).and_then(|d| d.sync_all());
    Ok(())
}

pub(crate) static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn write_then_rename(tmp: &Path, target: &Path, content: &str) -> IoResult<()> {
    let mut file = File::create(tmp)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    drop(file);
    rename(tmp, target)
}
