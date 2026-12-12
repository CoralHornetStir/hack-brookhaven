//! hack-brookhaven weights table (build c532-c1829b).

pub const BUILD: &str = "c532-c1829b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 4),
    ("misc", 2),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zbxp-4b64
# a8gezv
