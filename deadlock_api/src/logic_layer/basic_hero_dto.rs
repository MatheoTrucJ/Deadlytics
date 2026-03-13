use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::dbaccess_layer::full_hero_raw::{Hero, Ability};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicHeroAndAbilityDto {
    pub id: i32,
    pub name: String,
    pub hero_type: String,
    pub role: String,
    pub playstyle: String,
    pub image_url: String, 
    
    // A clean map of just the stat name and its value (e.g., {"Max Health": 840.0})
    pub stats: HashMap<String, f32>,
    
    pub abilities: Vec<BasicAbilityDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicAbilityDto {
    pub name: String,
    pub ability_type: String, // e.g., "signature" or "ultimate"
    pub image_url: String,
    pub summary: String, // The short "quip" or a fallback description
    pub cooldown: Option<String>, // Everyone wants to know the cooldown!
}

impl BasicHeroAndAbilityDto {
    pub fn new(raw_hero: Hero, raw_abilities: Vec<Ability>) -> Self {
        // 1. Flatten the stats map to just "Stat Name" -> Value
        let mut clean_stats = HashMap::new();
        for (key, stat) in raw_hero.starting_stats {
            clean_stats.insert(stat.display_stat_name, stat.value);
        }

        // 2. Map the raw abilities into the clean BasicAbilityDto
        let mut clean_abilities = Vec::new();
        for ability in raw_abilities {
            
            // Try to grab the cooldown from the messy properties map
            let cooldown = ability.properties.get("AbilityCooldown")
                .and_then(|prop| prop.value.as_ref())
                .map(|v| v.to_string());

            // Use the short quip if it exists, otherwise fall back to the long desc
            let summary = ability.description.quip.unwrap_or(ability.description.desc);

            clean_abilities.push(BasicAbilityDto {
                name: ability.name,
                ability_type: ability.ability_type,
                image_url: ability.image,
                summary,
                cooldown,
            });
        }

        // 3. Construct and return the final clean DTO
        Self {
            id: raw_hero.id,
            name: raw_hero.name,
            hero_type: raw_hero.hero_type,
            role: raw_hero.description.role,
            playstyle: raw_hero.description.playstyle,
            image_url: raw_hero.images.icon_hero_card,
            stats: clean_stats,
            abilities: clean_abilities,
        }
    }
}