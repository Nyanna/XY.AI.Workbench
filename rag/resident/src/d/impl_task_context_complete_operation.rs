use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

impl<E> TaskContext<E> {
    pub(crate) fn complete_operation(&self) -> bool {
        let mut cur = self.open.load(Ordering::SeqCst);
        let prev = loop {
            if cur == 0 {
                break Err(());
            }
            match self
                .open
                .compare_exchange_weak(cur, cur - 1, Ordering::SeqCst, Ordering::SeqCst)
            {
                Ok(_) => break Ok(cur),
                Err(actual) => cur = actual,
            }
        };
        match prev {
            Ok(1) => !self.is_cancelled(),
            Ok(_) => false,
            Err(_) => {
                debug_assert!(
                    false, "complete_operation called with no open operations (task {})",
                    self.id
                );
                warn!(
                    "task {}: complete_operation called with no open operations", self.id
                );
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_task_context_complete_operation.rs"]
mod tests;
