use crate::a::projection_layer::ProjectionLayer;
use std::string::ToString;

pub(crate) fn layerEncoder(name: &str) -> ProjectionLayer {
    ProjectionLayer {
        tensor_name: name.to_string(),
    }
}
