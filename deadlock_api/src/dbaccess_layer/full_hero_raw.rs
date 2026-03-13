use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    #[serde(default)]
    pub value: Option<Value>,
    pub label: Option<Value>,
    pub postfix: Option<Value>,
    pub icon: Option<Value>,
    pub css_class: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ability {
    pub id: i64,
    pub class_name: String,
    pub name: String,
    pub image: String,
    pub ability_type: String, // "signature", "ultimate"
    pub properties: HashMap<String, Property>,
    pub description: AbilityDescription,
    pub upgrades: Vec<AbilityUpgradeTier>,
    pub videos: Option<Value>, // Captures the webm/mp4 links
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityDescription {
    pub desc: String,
    pub quip: Option<String>,
    pub t1_desc: Option<String>,
    pub t2_desc: Option<String>,
    pub t3_desc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityUpgradeTier {
    pub property_upgrades: Vec<PropertyUpgrade>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyUpgrade {
    pub name: String,
    pub bonus: Value, // Can be "10m" or -65.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hero {
    pub id: i32,
    pub name: String,
    pub class_name: String,
    pub hero_type: String,
    pub complexity: i32,
    pub description: HeroDescription,
    pub images: HeroImages,
    pub items: HeroItemKeys,
    pub starting_stats: HashMap<String, StatValue>,
    // These are deeply nested, Value keeps it simple for now
    pub purchase_bonuses: Value,
    pub standard_level_up_upgrades: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroDescription {
    pub lore: String,
    pub role: String,
    pub playstyle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroImages {
    pub icon_hero_card: String,
    pub icon_image_small: String,
    pub background_image: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroItemKeys {
    pub weapon_primary: String,
    pub signature1: String,
    pub signature2: String,
    pub signature3: String,
    pub signature4: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatValue {
    pub value: f32,
    pub display_stat_name: String,
}

pub struct HeroAndAbility {
    pub hero: Hero,
    pub abilities: Vec<Ability>
}

impl HeroAndAbility {
    pub fn new(hero: Hero, abilities: Vec<Ability>) -> Self {
        Self {
            hero,
            abilities,
        }
    }
}