pub fn rat_cage_passes(width_cm: u32, depth_cm: u32, height_cm: u32, bar_mm: u32) -> bool {
    width_cm * depth_cm >= 4_000 && width_cm * depth_cm * height_cm >= 200_000 && bar_mm <= 13
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_rat_cage() { assert!(rat_cage_passes(80, 50, 80, 12)); assert!(!rat_cage_passes(60, 40, 50, 15)); }
}
