use std::result;

use crate::logic_layer::first_try_logic::ItemService;
use crate::logic_layer::simple_item_dto::SimpleItemFormat;
use crate::logic_layer::basic_item_dto::BasicItemDto;
use crate::logic_layer::basic_hero_dto::BasicHeroAndAbilityDto;

pub struct ItemController {
    service: ItemService,
}

impl ItemController {
    pub fn new(service: ItemService) -> Self {
        Self { service }
    }

    pub async fn get_all_basic(&self) -> Result<Vec<BasicItemDto>, Box<dyn std::error::Error>> {
        println!("🚀 Controller: Asking logic layer for items...");

        // 1. Remove the type annotations from Ok() and Err()
        match self.service.get_all_items_basic().await {
            Ok(result) => {
                println!("✅ Controller Output: Got {} items!", result.len());
            
                // 2. Return the Ok result so the function completes successfully
                Ok(result) 
            },
            Err(e) => {
                eprintln!("⚠️ Controller Error: {}", e);
            
                // 3. Return the Error if it fails
                Err(e) 
            }
        }
    }

    pub async fn get_hero_by_id(&self, id:i32) -> Result<BasicHeroAndAbilityDto, Box<dyn std::error::Error>>{
        println!("Asking logic layer for Hero with Abilities...");

        match self.service.get_hero_by_id(id).await {
            Ok(result) => {
                println!("Logic successful, got {}, with {} abilities.", result.name, result.abilities.len());

                Ok(result)
            },
            Err(e) => {
                eprintln!("Gulp, an error occurred you idiot: {}", e);
            
                Err(e) 
            }
        }
    }
    /* pub async fn get_all_hero_items(&self, id: i32) -> Result<Vec<SimpleItemFormat>, Box<dyn std::error::Error>> {
       println!("🚀 Controller: Asking logic layer for hero abilities...");

        // 1. Remove the type annotations from Ok() and Err()
        match self.service.get_all_hero_items(id).await {
            Ok(result) => {
                println!("✅ Controller Output: Got {} abilities", result.len());
            
                // 2. Return the Ok result so the function completes successfully
                Ok(result) 
            },
            Err(e) => {
                eprintln!("⚠️ Controller Error: {}", e);
            
                // 3. Return the Error if it fails
                Err(e) 
            }
        } 
    } */
}