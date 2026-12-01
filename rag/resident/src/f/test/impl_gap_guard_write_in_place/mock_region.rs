use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::f::impl_gap_guard_write_in_place::tests::mock_backend_mutation::MockBackendMutation;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn mock_region(len: usize) -> AccessRegion {
    AccessRegion::new(
        Arc::new(MockBackendMutation {
            data: Mutex::new(vec![0; len]),
        }),
    )
}
