use crate::a::projection_layer::ProjectionLayer;
use std::borrow::ToOwned;

pub(crate) fn layerProjection(name: &str) -> ProjectionLayer {
    ProjectionLayer {
        tensor_name: name.to_owned(),
    }
}
