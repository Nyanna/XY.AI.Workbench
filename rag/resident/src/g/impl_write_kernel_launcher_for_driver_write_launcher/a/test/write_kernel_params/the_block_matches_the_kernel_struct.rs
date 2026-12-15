use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::b::write_kernel_args::WriteKernelArgs;
use crate::g::impl_write_kernel_launcher_for_driver_write_launcher::a::write_kernel_params::write_kernel_params;
use std::convert::TryInto;
use std::ops::Fn;
use std::ops::Index;

#[test]
fn the_block_matches_the_kernel_struct() {
    let args = WriteKernelArgs {
        num_vectors: 3,
        dim: 384,
        normalize: true,
        out_dtype: DTypeD::F16,
        dst: Addr(0x2000),
    };
    let block = write_kernel_params(0x1000, &args).unwrap();
    assert_eq!(block.len(), 32);
    let word = |at: usize| u64::from_ne_bytes(block[at..at + 8].try_into().unwrap());
    let half = |at: usize| u32::from_ne_bytes(block[at..at + 4].try_into().unwrap());
    assert_eq!((word(0), word(8), word(16)), (0x1000, 0x2000, 3));
    assert_eq!((half(24), half(28)), (1, 1));
    for (dtype, code) in [(DTypeD::F32, 0), (DTypeD::BF16, 2)] {
        let block = write_kernel_params(0, &WriteKernelArgs { out_dtype: dtype, normalize: false, ..args })
            .unwrap();
        assert_eq!(u32::from_ne_bytes(block[24..28].try_into().unwrap()), 0);
        assert_eq!(u32::from_ne_bytes(block[28..32].try_into().unwrap()), code);
    }
}
