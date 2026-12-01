use crate::c::top_k_error::TopKError;

#[derive(Debug)]
pub(crate) enum ChunkError<E> {
    Score(E),
    TopK(TopKError),
}
