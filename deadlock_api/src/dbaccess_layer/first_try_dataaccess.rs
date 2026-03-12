use async_trait::async_trait;
use super::deadlock_items::Item;
use crate::dbaccess_layer::shop_item_raw::ShopItem;
use crate::dbaccess_layer::full_hero_raw::{Ability, Hero, HeroAndAbility};

#[async_trait]
pub trait ItemRepository: Send + Sync {
    async fn get_all_items(&self) -> Result<Vec<ShopItem>, Box<dyn std::error::Error + Send + Sync>>;
    async fn get_all_items_hero(&self, id: i32) -> Result<Vec<Item>, Box<dyn std::error::Error>>;
    async fn get_hero_by_id(&self, id: i32) -> Result<Vec<HeroAndAbility>, Box<dyn std::error::Error>>;
}

pub struct DeadlockApiRepo;

#[async_trait]
impl ItemRepository for DeadlockApiRepo {
    async fn get_all_items(&self) -> Result<Vec<ShopItem>, Box<dyn std::error::Error + Send + Sync>> {
        let mut all_items: Vec<ShopItem> = Vec::new();

        let weapon_url = "https://assets.deadlock-api.com/v2/items/by-slot-type/weapon";
        let spirit_url = "https://assets.deadlock-api.com/v2/items/by-slot-type/spirit";
        let armor_url = "https://assets.deadlock-api.com/v2/items/by-slot-type/vitality";

        let (weapon_res, spirit_res, armor_res) = tokio::join!(
            fetch_category(weapon_url),
            fetch_category(spirit_url),
            fetch_category(armor_url)
        );

        let mut items_weapon: Vec<ShopItem> = weapon_res?;
        let mut items_spirit: Vec<ShopItem> = spirit_res?;
        let mut items_armor: Vec<ShopItem> = armor_res?;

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
    async fn get_hero_by_id(&self, id: i32) -> Result<Vec<HeroAndAbility>, Box<dyn std::error::Error>> {
        let hero_url = "https://assets.deadlock-api.com/v2/heroes/1";
        let ability_url = "https://assets.deadlock-api.com/v2/items/by-hero-id/1";

        let (hero_res:Result<Hero, Box<dyn StdError>>, ability_res:Result<Vec<Ability>, Box<dyn StdError>>) = tokio::join!(
            fetch_category(hero_url),
            fetch_category(ability_url)
        );

        let mut hero: Hero = hero_res?;
        let mut abilities: Vec<Ability> = ability_res?;
    }
}
async fn fetch_category(url: &str) -> Result<Vec<ShopItem>, Box<dyn std::error::Error + Send + Sync>> {
    let items: Vec<ShopItem> = reqwest::get(url)
        .await?
        .json::<Vec<ShopItem>>() 
        .await?;
        
    Ok(items)
}