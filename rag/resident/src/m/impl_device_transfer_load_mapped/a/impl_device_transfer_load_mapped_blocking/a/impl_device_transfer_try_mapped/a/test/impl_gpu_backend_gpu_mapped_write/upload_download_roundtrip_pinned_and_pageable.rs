use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::e::memory_backend::MemoryBackend;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::pinned::pinned;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::host_source::HostSource::Pageable;
use crate::b::host_source::HostSource::Pinned;

#[test]
fn upload_download_roundtrip_pinned_and_pageable() {
    let Some(b) = backendGpu() else { return };
    let region = b.allocate(Weights, 1024, 1).unwrap();
    let data: Vec<u8> = (0..1024u32).map(|i| (i % 251) as u8).collect();
    b.upload(&region, Pageable(&data)).unwrap().wait().unwrap();
    let out = pinned(&b, &vec![0xAA; 1024]);
    b.download(&region, &out).unwrap().wait().unwrap();
    assert_eq!(out.as_slice(), & data[..]);
    let src = pinned(&b, &vec![0x5C; 512]);
    b.upload(&region, Pinned(&src)).unwrap().wait().unwrap();
    let out = pinned(&b, &vec![0; 1024]);
    b.download(&region, &out).unwrap().wait().unwrap();
    assert!(out.as_slice() [..512].iter().all(|& v | v == 0x5C));
    assert_eq!(& out.as_slice() [512..], & data[512..]);
}
