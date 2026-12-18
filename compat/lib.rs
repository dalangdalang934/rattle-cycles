//! Local Rust preview only. Native Rattle enters through src/lib.rt and checks src/split.rt.
#[path = "../src/lifecycle.rt"]
mod lifecycle;

pub use lifecycle::{Cycle, Direction, Error, Execution, SCALE, reconstruct};

mod split {
    pub fn closing_part(open_units: u64, fill_units: u64) -> u64 {
        if fill_units < open_units { fill_units } else { open_units }
    }

    pub fn opening_remainder(fill_units: u64, closed_units: u64) -> u64 {
        fill_units - closed_units
    }
}
