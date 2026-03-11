use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::dbaccess_layer::{deadlock_items::Item, shop_item_raw::ShopItem};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BasicItemDto {
    pub id: i64,
    pub name: String,
    pub class_name: String,
    pub item_type: String,       
    pub ability_type: String,    
    
    pub desc: String,            
    pub active: String,          
    pub passive: String,         
    
    pub stats: HashMap<String, String>, 
    
    pub cost: Option<i32>,       
}

impl From<ShopItem> for BasicItemDto {
    fn from(raw: ShopItem) -> Self {
        let mut stats = HashMap::new();
        for (stat_name, property) in raw.properties {
        let val_str = property.value
        .as_ref()
        .map(|v| safe_extract_string(v))
        .unwrap_or_else(|| "".to_string());
        
        stats.insert(stat_name, val_str);
        }

        BasicItemDto {
            id: raw.id,
            name: raw.name,
            class_name: raw.class_name,
            item_type: raw.item_type,
            ability_type: safe_extract_string(&raw.activation), 
            stats,
            cost: Some(raw.cost),
            ..Default::default()
        }
    }
}
fn safe_extract_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Object(map) => {
            map.get("value")
               .or_else(|| map.get("label"))
               .map(|v| safe_extract_string(v))
               .unwrap_or_else(|| "Complex".to_string())
        },
        _ => String::new(),
    }
}