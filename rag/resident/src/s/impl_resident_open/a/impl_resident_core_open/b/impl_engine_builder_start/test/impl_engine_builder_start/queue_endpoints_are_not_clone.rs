use crate::c::hit_producer::HitProducer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::c::queue_consumer::QueueConsumer;
use crate::c::write_producer::WriteProducer;
use std::string::String;

#[test]
fn queue_endpoints_are_not_clone() {
    macro_rules! implements_clone {
        ($ty:ty) => {
            { #[allow(dead_code)] trait Fallback { const VALUE : bool = false; } impl < T
            > Fallback for T {} struct Probe < T > (std::marker::PhantomData < T >);
            #[allow(dead_code)] impl < T : Clone > Probe < T > { const VALUE : bool =
            true; } Probe::<$ty >::VALUE }
        };
    }
    assert!(! implements_clone!(WriteProducer));
    assert!(! implements_clone!(HitProducer));
    assert!(! implements_clone!(QueueConsumer));
    assert!(implements_clone!(String));
}
