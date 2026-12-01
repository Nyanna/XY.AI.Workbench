use crate::a::index_id::IndexId;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::base_resource::baseResource;
use std::clone::Clone;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::convert::From;
use std::ops::Index;
use std::string::String;

#[test]
fn usable_as_map_key() {
    let k = baseResource().with_index(IndexId::new("i"));
    let mut h = HashMap::new();
    h.insert(k.clone(), 1);
    let mut b = BTreeMap::new();
    b.insert(k.clone(), 2);
    assert_eq!(h[& k], 1);
    assert_eq!(b[& k], 2);
    assert_eq!(format!("{}", IndexId::from(String::from("i"))), "i");
}
