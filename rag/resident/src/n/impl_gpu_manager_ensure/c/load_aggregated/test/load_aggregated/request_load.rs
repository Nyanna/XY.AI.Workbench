use crate::e::load_request::LoadRequest;
use crate::d::scope::Scope;

pub(crate) fn requestLoad(index: u32, scope: Scope) -> LoadRequest<u32> {
    LoadRequest { index, scope }
}
