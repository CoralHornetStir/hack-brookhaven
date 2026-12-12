//! hack-brookhaven weights table (build c532-c1829b).

pub const BUILD: &str = "c532-c1829b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 6),
    ("misc", 6),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// g7c9-1d5f
# epytmy
