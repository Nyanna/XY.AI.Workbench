use crate::d::ram_data::RamData;
use crate::t::device_class::DeviceClass;
use crate::t::encode_runner::EncodeRunner;
use crate::t::impl_batch_runner_for_encode_runner::tests::embed_rows::embed_rows;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_subengine::e5_subengine;
use crate::t::resident_fixtures::test_closer::test_closer;
use std::sync::Arc;

#[test]
fn embedding_of_a_passage_is_a_unit_vector() {
    let sub = e5_subengine();
    let runner = EncodeRunner { sub: Arc::clone(&sub), closer: test_closer(), dimension: 384 };
    let outputs = embed_rows(&runner, &sub, &[&["passage: Hallo"]]);
    let Ok(RamData::Floats(vector)) = &outputs[0] else {
        panic!("embedding must succeed: {:?}", outputs[0]);
    };
    assert_eq!(vector.len(), e5_descriptor().dimension);
    assert_eq!(vector.len(), 384);
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-4, "norm {norm}");
    assert_eq!(
        runner.closer.counters.snapshot().ops,
        vec![(DeviceClass::Cpu, OpClass::Embedding, 1)]
    );
}
