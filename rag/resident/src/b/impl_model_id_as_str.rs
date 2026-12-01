use crate::a::model_id::ModelId;

impl ModelId {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
