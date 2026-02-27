mod dbaccess_layer; // Points to the folder
mod logic_layer;
mod controller;

// Now use them like this (Folder::File::Item)
use dbaccess_layer::first_try_dataaccess::DeadlockApiRepo;
use logic_layer::first_try_logic::ItemService;
use controller::first_try_controller::ItemController;
use logic_layer::simple_item_dto::SimpleItemFormat;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Setup Data Layer
    let repo = Box::new(DeadlockApiRepo);

    // 2. Setup Logic Layer (Inject Repo)
    let service = ItemService::new(repo);

    // 3. Setup Presentation Layer (Inject Service)
    let controller = ItemController::new(service);

    // 4. Run the app
    match controller.get_all_items().await {

        Ok(result) => { 
            for item in result.into_iter().take(50) {
                println!("Item name: {}", item.name);
                println!("Class name: {}", item.class_name);
                println!("Property label: {}", match item.property_label {
                Some(label) => label, // If it exists, return the string
                None => "N/A".to_string(), // If it's missing, return a fallback string
                });
                println!("||~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~||");
            }
        },

        Err(e) => {
            eprintln!("Something went wrong: {}", e);
        }
    }; // (Put a semicolon here since it's just a statement executing code)
    match controller.get_all_hero_items(1).await {

        Ok(result) => { 
            for item in result.into_iter().take(50) {
                println!("Item name: {}", item.name);
                println!("Class name: {}", item.class_name);
                println!("Property label: {}", match item.property_label {
                Some(label) => label, // If it exists, return the string
                None => "N/A".to_string(), // If it's missing, return a fallback string
                });
                println!("||~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~||");
            }
        },

        Err(e) => {
            eprintln!("Something went wrong: {}", e);
        }
    };

    Ok(())
}