use async_trait::async_trait;
use super::deadlock_items::Item;
use crate::dbaccess_layer::shop_item_raw::ShopItem;
use crate::dbaccess_layer::full_hero_raw::{Ability, Hero, HeroAndAbility};
use crate::dbaccess_layer::reqwest_helper::ReqwestHelper;

#[async_trait]
pub trait ItemRepository: Send + Sync {
    async fn get_all_items(&self) -> Result<Vec<ShopItem>, Box<dyn std::error::Error + Send + Sync>>;
    async fn get_all_items_hero(&self, id: i32) -> Result<Vec<Item>, Box<dyn std::error::Error>>;
    async fn get_hero_by_id(&self, id: i32) -> Result<HeroAndAbility, Box<dyn std::error::Error>>;
}

pub struct DeadlockApiRepo{
    pub helper: ReqwestHelper,
}

impl DeadlockApiRepo {
        pub fn new() -> Self {
            Self {
                helper: ReqwestHelper::new("https://assets.deadlock-api.com/v2/".to_string()),
        }
    }   
}

#[async_trait]
impl ItemRepository for DeadlockApiRepo {
    async fn get_all_items(&self) -> Result<Vec<ShopItem>, Box<dyn std::error::Error + Send + Sync>> {
        let mut all_items: Vec<ShopItem> = Vec::new();

        let weapon_url = "items/by-slot-type/weapon".to_string();
        let spirit_url = "items/by-slot-type/spirit".to_string();
        let armor_url = "items/by-slot-type/vitality".to_string();

        let (weapon_res, spirit_res, armor_res) = tokio::join!(
            self.helper.get(weapon_url),
            self.helper.get(spirit_url),
            self.helper.get(armor_url)
        );

        let mut items_weapon: Vec<ShopItem> = weapon_res?.json().await?;
        let mut items_spirit: Vec<ShopItem> = spirit_res?.json().await?;
        let mut items_armor: Vec<ShopItem> = armor_res?.json().await?;

        all_items.append(&mut items_weapon);
        all_items.append(&mut items_spirit);
        all_items.append(&mut items_armor);

        Ok(all_items)
        }
    async fn get_all_items_hero(&self, id: i32) -> Result<Vec<Item>, Box<dyn std::error::Error>> {
        let url = format!("https://assets.deadlock-api.com/v2/items/by-hero-id/{}", id);
        let items_hero: Vec<Item> = reqwest::get(url).await?.json().await?;

        Ok(items_hero)
    }
    async fn get_hero_by_id(&self, id: i32) -> Result<HeroAndAbility, Box<dyn std::error::Error>> {
        let hero_url = format!("heroes/{}", id);
        let ability_url = format!("items/by-hero-id/{}", id);

        let (hero_req_res, abilities_req_res) = tokio::join!(
            self.helper.get(hero_url),
            self.helper.get(ability_url),
        );
        
        let hero_res: Hero = hero_req_res?.json().await?;
        let abilities_res: Vec<Ability> = abilities_req_res?.json().await?;

        let hero_and_ability = HeroAndAbility::new(hero_res, abilities_res);

        Ok(hero_and_ability)
    }
}
