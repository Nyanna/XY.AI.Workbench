use crate::c::cpu_error::CpuError;
use crate::a::cpu_topology::CpuTopology;
use std::result::Result::Err;

#[test]
fn topology_counts_and_validation() {
    let t = CpuTopology::new(vec![vec![2, 2], vec![1]]).unwrap();
    assert_eq!((t.sockets(), t.cores(), t.lane_count()), (2, 3, 5));
    let single = CpuTopology::single_socket(4, 2).unwrap();
    assert_eq!((single.sockets(), single.cores(), single.lane_count()), (1, 4, 8));
    assert_eq!(single, CpuTopology::new(vec![vec![2; 4]]).unwrap());
    for bad in [vec![], vec![vec![]], vec![vec![1, 0]], vec![vec![1], vec![]]] {
        assert!(matches!(CpuTopology::new(bad), Err(CpuError::InvalidConfig(_))));
    }
    assert!(CpuTopology::single_socket(0, 2).is_err());
    assert!(CpuTopology::single_socket(2, 0).is_err());
}
