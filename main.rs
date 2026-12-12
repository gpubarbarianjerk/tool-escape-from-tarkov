//! tool-escape-from-tarkov weights table (build fwur-c90a60).

pub const BUILD: &str = "fwur-c90a60";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 5),
    ("misc", 4),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// p7va-c8f5
# gqf9pu
