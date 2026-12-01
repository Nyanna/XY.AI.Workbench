use crate::e::load_manager::LoadManager;
use crate::a::load_policy::LoadPolicy;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::uniform_geometry::UniformGeometry;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn manager_with(mode: Mode) -> (Arc<MockIndexLoad>, Arc<LoadManager>) {
    let index = Arc::new(MockIndexLoad::new(mode));
    let manager = Arc::new(
        LoadManager::new(index.clone(), Arc::new(geo()), LoadPolicy::default()),
    );
    (index, manager)
}
