use crate::b::expand_error_expander::ExpandErrorExpander::UnknownModel;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use std::result::Result;
use std::string::ToString;

pub(crate) fn lookup_model<'a>(
    models: &'a ModelDescriptors,
    model: &str,
) -> Result<&'a ModelDescriptor, ExpandErrorExpander> {
    models
        .get(model)
        .ok_or_else(|| UnknownModel {
            model: model.to_string(),
        })
}
