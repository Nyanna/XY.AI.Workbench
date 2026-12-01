use crate::a::isa::Isa;
use crate::a::metric::Metric;

pub(crate) struct BuiltinKernel {
    pub(crate) metric: Metric,
    pub(crate) isa: Isa,
}
