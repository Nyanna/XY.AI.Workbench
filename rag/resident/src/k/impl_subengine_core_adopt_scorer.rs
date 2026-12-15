use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;
use std::option::Option::None;
use crate::a::resource_kind::ResourceKind::Scorer;

impl SubengineCore {
    /// Makes the scorer available; it counts as loaded once its kernel is resident.
    pub(crate) fn adopt_scorer(&self) {
        let mut st = lock(&self.state);
        st.scorer = true;
        if st.active {
            self.register(&st, Scorer, None, None);
        }
    }
}
