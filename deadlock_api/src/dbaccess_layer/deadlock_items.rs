use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: i64,
    pub class_name: String,
    pub name: String,
    pub start_trained: bool,
    pub image: String,
    pub image_webp: String,
    pub hero: i64,
    pub heroes: Vec<i64>,
    pub update_time: i64,
    pub properties: HashMap<String, Property>,
    pub weapon_info: WeaponInfo,
    #[serde(rename = "type")]
    pub item_type: String,
    pub grant_ammo_on_cast: bool,
    pub behaviours: Vec<String>,
    pub description: Description,
    pub tooltip_details: TooltipDetails,
    pub upgrades: Vec<Upgrade>,
    pub ability_type: String,
    pub boss_damage_scale: f64,
    pub dependant_abilities: Vec<String>,
    pub videos: Videos,
    pub dependent_abilities: HashMap<String, DependentAbility>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    pub value: String,
    pub street_brawl_value: String,
    pub can_set_token_override: bool,
    pub provided_property_type: String,
    pub css_class: String,
    pub usage_flags: Vec<String>,
    pub negative_attribute: bool,
    pub disable_value: String,
    pub loc_token_override: String,
    pub display_units: String,
    pub icon_path: String,
    pub scale_function: ScaleFunction,
    pub prefix: String,
    pub label: String,
    pub postfix: String,
    pub postvalue_label: String,
    pub conditional: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaleFunction {
    pub class_name: String,
    pub subclass_name: String,
    pub specific_stat_scale_type: String,
    pub scaling_stats: Vec<String>,
    pub stat_scale: f64,
    pub street_brawl_stat_scale: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponInfo {
    pub bullet_speed_curve: BulletSpeedCurve,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulletSpeedCurve {
    pub spline: Vec<SplinePoint>,
    pub domain_maxs: Vec<f64>,
    pub domain_mins: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplinePoint {
    pub slope_incoming: f64,
    pub slope_outgoing: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Description {
    pub desc: String,
    pub quip: String,
    pub t1_desc: String,
    pub t2_desc: String,
    pub t3_desc: String,
    pub active: String,
    pub passive: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipDetails {
    pub info_sections: Vec<InfoSection>,
    pub additional_header_properties: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoSection {
    pub loc_string: String,
    pub property_upgrade_required: String,
    pub properties_block: Vec<PropertiesBlock>,
    pub basic_properties: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertiesBlock {
    pub loc_string: String,
    pub properties: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Upgrade {
    pub property_upgrades: Vec<PropertyUpgrade>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyUpgrade {
    pub name: String,
    pub bonus: String,
    pub scale_stat_filter: String,
    pub upgrade_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Videos {
    pub webm: String,
    pub mp4: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependentAbility {
    pub flags: Vec<String>,
}

