use crate::c::cpu_error::CpuError;
use crate::a::cpu_topology::CpuTopology;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl CpuTopology {
    pub(crate) fn new(lanes_per_core_per_socket: Vec<Vec<usize>>) -> Result<Self, CpuError> {
        if lanes_per_core_per_socket.is_empty() {
            return Err(CpuError::InvalidConfig("topology has no socket".to_string()));
        }
        for (s, cores) in lanes_per_core_per_socket.iter().enumerate() {
            if cores.is_empty() {
                return Err(CpuError::InvalidConfig(format!("socket {s} has no core")));
            }
            if let Some(c) = cores.iter().position(|&lanes| lanes == 0) {
                return Err(
                    CpuError::InvalidConfig(
                        format!("core {c} of socket {s} has no lane"),
                    ),
                );
            }
        }
        Ok(Self {
            sockets: lanes_per_core_per_socket,
        })
    }
}
