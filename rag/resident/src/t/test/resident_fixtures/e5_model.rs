use crate::a::model_id::ModelId;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;

pub(crate) fn e5_model() -> ModelId {
    ModelId(e5_descriptor().model_id)
}
