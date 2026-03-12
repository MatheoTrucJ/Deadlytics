pub struct SimpleItemFormat {
    pub id: i64,
    pub name: String,
    pub class_name: String,
    // We use HashMap because "properties" has dynamic keys
    pub property_value: Option<String>,
    pub property_label: Option<String>,
    pub description_desc: Option<String>,
    pub description_active: Option<String>,
    pub description_passive: Option<String>,
}