use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::probe_backend::ProbeBackend;
use crate::a::lock::lock;
use std::ops::Deref;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::PoisonError;
use std::thread;
use std::thread::current;

impl ProbeBackend {
    pub(crate) fn note(&self) {
        lock(&self.threads).push(current().name().map(str::to_string));
        if self.panic {
            panic!("probe failed");
        }
        if let Some(gate) = &self.gate {
            let mut open = lock(&gate.0);
            while !*open {
                open = gate.1.wait(open).unwrap_or_else(PoisonError::into_inner);
            }
        }
    }
}
