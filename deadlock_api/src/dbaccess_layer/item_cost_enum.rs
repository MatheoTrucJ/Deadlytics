#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemCost {
    Tier1 = 800,
    Tier2 = 1600,
    Tier3 = 3200,
    Tier4 = 6400,
    // How to cast it to an i32 later:
    // let cost_value = ItemCost::Tier1 as i32;
}