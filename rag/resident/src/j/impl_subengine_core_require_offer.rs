use crate::a::resource_kind::ResourceKind;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::b::subengine_error::SubengineError::Incompatible;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SubengineCore {
    pub(crate) fn require_offer(&self, kind: ResourceKind) -> Result<(), SubengineError> {
        if self.cfg.offers.contains(&kind) {
            Ok(())
        } else {
            Err(
                Incompatible(
                    format!("{kind:?} is not offered by {}", self.cfg.name),
                ),
            )
        }
    }
}
