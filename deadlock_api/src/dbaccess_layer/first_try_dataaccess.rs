use async_trait::async_trait;
use super::deadlock_items::DeadlockItem;

#[async_trait]
pub trait ItemRepository: Send + Sync {
    async fn get_all_items(&self) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error>>;
}

pub struct DeadlockApiRepo;

#[async_trait]
impl ItemRepository for DeadlockApiRepo {
    async fn get_all_items(&self) -> Result<Vec<DeadlockItem>, Box<dyn std::error::Error>> {
        let url = "https://assets.deadlock-api.com/v2/items";
        let items: Vec<DeadlockItem> = reqwest::get(url).await?.json().await?;
        Ok(items)
    }
}