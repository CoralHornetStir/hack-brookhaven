//! hack-brookhaven weights table (build c532-c1829b).

pub const BUILD: &str = "c532-c1829b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 7),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// ywwn-4d15
# f6qmqu
