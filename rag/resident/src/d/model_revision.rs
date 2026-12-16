use crate::c::model_descriptor::ModelDescriptor;
use std::iter::Iterator;
use std::iter::once;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) fn model_revision(model: &ModelDescriptor) -> Result<String, String> {
    model
        .weight_paths
        .iter()
        .chain(once(&model.config_path))
        .map(|path| {
            let meta = path
                .metadata()
                .map_err(|error| format!("{}: {error}", path.display()))?;
            Ok(format!("{}:{}:{:?}", path.display(), meta.len(), meta.modified().ok()))
        })
        .collect::<Result<Vec<_>, String>>()
        .map(|files| files.join(";"))
}
