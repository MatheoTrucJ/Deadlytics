use crate::dbaccess_layer::first_try_dataaccess::ItemRepository;
use crate::dbaccess_layer::deadlock_items::Item;
use crate::dbaccess_layer::full_hero_raw::HeroAndAbility;
use crate::dbaccess_layer::shop_item_raw::ShopItem;
use crate::logic_layer::basic_hero_dto::BasicHeroAndAbilityDto;
use crate::logic_layer::basic_item_dto::BasicItemDto;
use super::simple_item_dto::SimpleItemFormat;


pub struct ItemService {
    repo: Box<dyn ItemRepository>,
}

impl ItemService {
    pub fn new(repo: Box<dyn ItemRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_all_items_basic(&self) -> Result<Vec<BasicItemDto>, Box<dyn std::error::Error + Send + Sync>> {
        let data: Vec<ShopItem> = self.repo.get_all_items().await?;
        
        let mut items_basic: Vec<BasicItemDto> = data.into_iter().map(|item: ShopItem| item.into()).collect();
        
        Ok(items_basic) 
    }

    pub async fn get_hero_by_id(&self, id: i32) -> Result<BasicHeroAndAbilityDto, Box<dyn std::error::Error>>{
        let data: HeroAndAbility = self.repo.get_hero_by_id(id).await?;

        let res: BasicHeroAndAbilityDto = BasicHeroAndAbilityDto::new(data.hero, data.abilities);

        Ok(res)
    }

    /* pub async fn get_all_hero_items(&self, id: i32) -> Result<Vec<SimpleItemFormat>, Box<dyn std::error::Error>> {
        let data: Vec<Item> = self.repo.get_all_items_hero(id).await?;
        let mut items_simple: Vec<SimpleItemFormat> = Vec::new(); 
        
        for item in data {
            items_simple.push(full_item_to_simple(item));
        }
        
        Ok(items_simple) 
    } */
}

/* fn full_item_to_simple(rawitem: Item) -> SimpleItemFormat {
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
} */