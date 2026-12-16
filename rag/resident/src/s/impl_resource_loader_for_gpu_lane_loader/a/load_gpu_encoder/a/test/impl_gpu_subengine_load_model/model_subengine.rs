use crate::a::model_id::ModelId;

pub(crate) fn modelSubengine(id: &str) -> ModelId {
    ModelId::new(id)
}
