use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DeadlockItem {
    pub id: u32,
    pub name: String,
    pub class_name: String,
    // We use HashMap because "properties" has dynamic keys
    pub properties: Option<ItemProperty>,
    pub description: Option<ItemDescription>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemProperty {
    pub value: Option<String>,
    pub label: Option<String>,
    pub css_class: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemDescription {
    pub desc: Option<String>,
    pub active: Option<String>,
    pub passive: Option<String>,
}