use futures::Future;
use futures::FutureExt;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use std::option::Option;

pub(crate) async fn next_for_admission<F: Future>(
    pending: &mut FuturesUnordered<F>,
    watermark: usize,
) -> Option<F::Output> {
    if pending.len() >= watermark {
        pending.next().await
    } else {
        pending.next().now_or_never().flatten()
    }
}

#[cfg(test)]
#[path = "test/next_for_admission.rs"]
mod tests;
