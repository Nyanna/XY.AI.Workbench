use crate::f::top_k_request::TopKRequest;

pub(crate) fn empty_result(req: &TopKRequest<'_>) -> bool {
    req.k == 0 || req.range.is_empty() || req.queries.is_empty()
}
