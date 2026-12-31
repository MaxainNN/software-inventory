mod application;
mod inventory;
mod storage;
mod cli;

use std::env;
use inventory::Inventory;

fn main() {
    let arguments: Vec<String> = env::args().collect();
    let path: &str = match arguments.get(1) {
        Some(path) => path,
        None => "inventory.txt",
    };

    let content = match storage::read_inventory_file(path) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("Could not read '{}': {}", path, error);
            return;
        }
    };

    let mut inventory = Inventory::new();

    for (index, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        let application = match storage::parse_application(line) {
            Ok(application) => application,
            Err(error) => {
                eprintln!("{}:{}: {}", path, index + 1, error);
                continue;
            }
        };

        if let Err(error) = inventory.add(application) {
            eprintln!("{}:{}: {}", path, index + 1, error);
        }
    }

    let applications = inventory.get_applications();
    println!("Applications: {}", applications.len());

    for application in applications {
        println!("\nID: {}", application.id);
        println!("Name: {}", application.name);
        println!("Version: {}", application.version);
        println!("Category: {}", application.category);
        println!("Size: {} MB", application.size_mb);
    }

    cli::run(&inventory);
}
