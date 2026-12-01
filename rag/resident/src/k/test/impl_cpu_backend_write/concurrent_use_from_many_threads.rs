use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::i::cpu_backend::CpuBackend;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;

#[test]
fn concurrent_use_from_many_threads() {
    let b = backendCpu();
    std::thread::scope(|s| {
        for t in 0..8u8 {
            let b = &b;
            s.spawn(move || {
                for i in 0..200u32 {
                    let r = b.allocate(ArenaKind::Weights, 100, 8).unwrap();
                    let v = t.wrapping_add(i as u8);
                    b.write(&r, 0, &[v; 100]).unwrap();
                    let mut out = [0u8; 100];
                    b.read(&r, 0, &mut out).unwrap();
                    assert!(out.iter().all(|& x | x == v));
                    let dst = b.allocate(ArenaKind::MappedHost, 100, 1).unwrap();
                    b.copy(&r, &dst).unwrap();
                    b.read(&dst, 0, &mut out).unwrap();
                    assert!(out.iter().all(|& x | x == v));
                    b.free(&r).unwrap();
                    b.free(&dst).unwrap();
                }
            });
        }
    });
    let info = b.budget().unwrap();
    assert_eq!(info.free, info.total);
}
