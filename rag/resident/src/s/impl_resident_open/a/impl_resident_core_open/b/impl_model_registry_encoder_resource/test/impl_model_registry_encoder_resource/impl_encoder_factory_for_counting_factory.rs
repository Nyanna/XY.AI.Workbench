use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_factory::CountingFactory;
use crate::c::encoder::Encoder;
use crate::d::encoder_factory::EncoderFactory;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::build_bert_encoder::build_bert_encoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl EncoderFactory for CountingFactory {
    fn build(
        &self,
        _descriptor: &ModelDescriptor,
        class: DeviceClass,
    ) -> Result<Encoder, String> {
        self.calls.fetch_add(1, SeqCst);
        match &self.fail {
            Some(reason) => Err(reason.clone()),
            None => build_bert_encoder(&self.source, class),
        }
    }
}
