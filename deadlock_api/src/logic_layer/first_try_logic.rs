use crate::dbaccess_layer::first_try_dataaccess::ItemRepository;
use crate::dbaccess_layer::deadlock_items::DeadlockItem;
use super::simple_item_dto::SimpleItemFormat;

pub struct ItemService {
    repo: Box<dyn ItemRepository>,
}

impl ItemService {
    pub fn new(repo: Box<dyn ItemRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_all_items_simple(&self) -> Result<Vec<SimpleItemFormat>, Box<dyn std::error::Error + Send + Sync>> {
        let data: Vec<DeadlockItem> = self.repo.get_all_items().await?;
        
        let mut items_simple: Vec<SimpleItemFormat> = Vec::new(); 
        
        for item in data {
            items_simple.push(full_item_to_simple(item));
        }
        
        Ok(items_simple) 
    }

    pub async fn get_all_hero_items(&self, id: i32) -> Result<Vec<SimpleItemFormat>, Box<dyn std::error::Error>> {
        let data: Vec<DeadlockItem> = self.repo.get_all_items_hero(id).await?;
        let mut items_simple: Vec<SimpleItemFormat> = Vec::new(); 
        
        for item in data {
            items_simple.push(full_item_to_simple(item));
        }
        
        Ok(items_simple) 
    }
}

fn full_item_to_simple(rawitem: DeadlockItem) -> SimpleItemFormat {
        let (property_value, property_label) = rawitem.properties
        .map(|p| (p.value, p.label))
        .unwrap_or((None, None));

    // 2. Take the fields out of description
    let (description_active, description_desc, description_passive) = rawitem.description
        .map(|d| (d.active, d.desc, d.passive))
        .unwrap_or((None, None, None));

    // 3. Build the final struct (values are moved, no clones used!)
    let res: SimpleItemFormat;
    res = SimpleItemFormat {
        id: rawitem.id,
        name: rawitem.name,
        class_name: rawitem.class_name,
        property_value,
        property_label,
        description_active,
        description_desc,
        description_passive,
    };
    return res;
}