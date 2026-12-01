use std::convert::From;
use std::iter::Iterator;
use std::ops::Sub;

pub(crate) fn assert_closeGpu(got: &[f32], want: &[f64], what: &str) {
        assert_eq!(got.len(), want.len(), "{what}: length");
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            let tol = 1e-4 * (1.0 + w.abs());
            assert!((f64::from(* g) - w).abs() <= tol, "{what}[{i}]: got {g}, want {w}");
        }
    }
