use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItem {
    pub id: i64,
    pub name: String,
    pub class_name: String,
    pub start_trained: bool,
    pub heroes: Vec<i64>,
    pub properties: HashMap<String, Property>,
    pub description: serde_json::Value,
    pub weapon_info: serde_json::Value,
    #[serde(rename = "type")]
    pub item_type: String,
    pub item_slot_type: String,
    pub item_tier: i32,
    pub activation: serde_json::Value,
    pub tooltip_sections: serde_json::Value,
    pub is_active_item: bool,
    pub shopable: bool,
    pub cost: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    #[serde(default)]
    pub value: Option<serde_json::Value>,
    
    pub label: Option<serde_json::Value>,
    pub postfix: Option<serde_json::Value>,
    pub icon: Option<serde_json::Value>,
    pub css_class: Option<serde_json::Value>,
    pub provided_property_type: Option<serde_json::Value>,
    #[serde(default)]
    pub can_set_token_override: bool,
    pub disable_value: Option<serde_json::Value>,
    pub prefix: Option<serde_json::Value>,
    pub street_brawl_value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaleFunction {
    pub class_name: String,
    pub subclass_name: String,
    pub specific_stat_scale_type: Option<serde_json::Value>,
    #[serde(default)]
    pub scaling_stats: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Description {
    #[serde(default)]
    pub desc: Option<serde_json::Value>,
    #[serde(default)]
    pub active: Option<serde_json::Value>,
    #[serde(default)]
    pub passive: Option<serde_json::Value>,
}