use crate::a::d_type_d::DTypeD;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::q::impl_gpu_subengine_build::a::default_kernel_names::default_kernel_names;

pub(crate) fn policy() -> Fp16FirstPolicy {
    Fp16FirstPolicy::new(DTypeD::F16, default_kernel_names())
}
