mod dbaccess_layer; // Points to the folder
mod logic_layer;
mod controller;

use std::{hash::RandomState, result};

// Now use them like this (Folder::File::Item)
use dbaccess_layer::first_try_dataaccess::DeadlockApiRepo;
use logic_layer::first_try_logic::ItemService;
use controller::first_try_controller::ItemController;
use logic_layer::simple_item_dto::SimpleItemFormat;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Setup Data Layer
    let repo = Box::new(DeadlockApiRepo::new());

    // 2. Setup Logic Layer (Inject Repo)
    let service = ItemService::new(repo);

    // 3. Setup Presentation Layer (Inject Service)
    let controller = ItemController::new(service);

    // 4. Run the app
    match controller.get_all_basic().await {

        Ok(result) => { 
            for item in result.into_iter().take(50) {
                println!("Item name: {}", item.name);
                println!("Class name: {}", item.class_name);
                println!(
                    "Cost: {}", 
                    match item.cost {
                        Some(val) => val.to_string(),
                        None => "Free".to_string(),
                        });
                println!("||~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~||");
            };
        },

        Err(e) => {
            eprintln!("Something went wrong: {}", e);
        }
    }; 
    match controller.get_hero_by_id(1).await  {
        Ok(result) => {
            println!("Hero {} is locked and loaded!", result.name);
            for item in result.abilities {
                println!("{}", item.ability_type);
                println!("{}", item.name);
                println!("{}", item.summary);
                println!();
            }
            println!("||~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~||");
        }
        Err(e) => {
            eprintln!("Something went wrong ye fuckin noob: {}", e);
        }
    }

    Ok(())
}