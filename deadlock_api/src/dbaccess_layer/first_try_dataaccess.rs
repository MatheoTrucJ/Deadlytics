use async_trait::async_trait;
use super::deadlock_items::DeadlockItem;

#[async_trait]
pub trait ItemRepository: Send + Sync {
    async fn get_all_items(&self) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error + Send + Sync>>;
    async fn get_all_items_hero(&self, id: i32) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error>>;
}

pub struct DeadlockApiRepo;

#[async_trait]
impl ItemRepository for DeadlockApiRepo {
    async fn get_all_items(&self) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error + Send + Sync>> {
        let mut all_items: Vec<DeadlockItem> = Vec::new();

        let weapon_url = "https://assets.deadlock-api.com/v2/items/by-slot-type/weapon";
        let ability_url = "https://assets.deadlock-api.com/v2/items/by-slot-type/spirit";
        let armor_url = "https://assets.deadlock-api.com/v2/items/by-slot-type/vitality";

    // Fire all 3 requests at the exact same time!
        let (weapon_res, ability_res, armor_res) = tokio::join!(
            fetch_category(weapon_url),
            fetch_category(ability_url),
            fetch_category(armor_url)
        );

        // Extract the data from the Results (the ? handles any errors)
        let mut items_weapon = weapon_res?;
        let mut items_ability = ability_res?;
        let mut items_armor = armor_res?;

        // Smash them all together!
        all_items.append(&mut items_weapon);
        all_items.append(&mut items_ability);
        all_items.append(&mut items_armor);

        Ok(all_items)
        }
    async fn get_all_items_hero(&self, id: i32) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error>> {
        let url = format!("https://assets.deadlock-api.com/v2/items/by-hero-id/{}", id);
        let items_hero: Vec<DeadlockItem> = reqwest::get(url).await?.json().await?;

        Ok(items_hero)
    }
}
async fn fetch_category(url: &str) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error + Send + Sync>> {
    // We attach ::<Vec<DeadlockItem>> directly to json() so the compiler 
    // knows exactly what is coming through the network!
    let items = reqwest::get(url)
        .await?
        .json::<Vec<DeadlockItem>>() 
        .await?;
        
    Ok(items)
}