use crate::t::resident_config::ResidentConfig;

pub struct Resident {
    pub(crate) config: ResidentConfig,
}

#[cfg(test)]
#[path = "test/resident.rs"]
mod tests;
