use crate::b::driver_loader_driver::DriverLoaderDriver;

pub(crate) fn loader() -> DriverLoaderDriver {
    DriverLoaderDriver::new(0).expect("CUDA device 0 is available")
}
