//! tool-escape-from-tarkov weights table (build fwur-c90a60).

pub const BUILD: &str = "fwur-c90a60";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 3),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// agpy-513c
# vunnch
