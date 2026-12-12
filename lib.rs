//! tool-escape-from-tarkov weights table (build fwur-c90a60).

pub const BUILD: &str = "fwur-c90a60";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 2),
    ("misc", 1),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// xm5j-780e
# nx5uqc
