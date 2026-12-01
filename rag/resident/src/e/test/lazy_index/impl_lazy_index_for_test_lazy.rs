#[cfg(test)]
use crate::e::lazy_index::tests::fake_index_manager_test::FakeIndexManagerTest;
use crate::d::index::Index;
use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;

impl LazyIndex for TestLazy {
    fn get(&self) -> Result<Arc<dyn Index>, String> {
        if let Some(index) = self.slot.lock().unwrap().as_ref() {
            return Ok(Arc::clone(index));
        }
        self.attempts.fetch_add(1, Ordering::SeqCst);
        if let Some(gate) = &self.gate {
            gate.wait();
        }
        let failing = {
            let mut left = self.failures_left.load(Ordering::SeqCst);
            loop {
                if left == 0 {
                    break false;
                }
                match self
                    .failures_left
                    .compare_exchange(left, left - 1, Ordering::SeqCst, Ordering::SeqCst)
                {
                    Ok(_) => break true,
                    Err(actual) => left = actual,
                }
            }
        };
        if failing {
            return Err("open failed".to_string());
        }
        let fresh = FakeIndexManagerTest::arc();
        let mut slot = self.slot.lock().unwrap();
        Ok(Arc::clone(slot.get_or_insert(fresh)))
    }
}
