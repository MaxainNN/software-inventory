use std::io;

use crate::inventory::Inventory;

pub fn run(inventory: &Inventory) {
    loop {
        println!("\n=== Software Inventory ===");
        println!("1. List applications");
        println!("2. Add application");
        println!("3. Find application");
        println!("4. Update application");
        println!("5. Remove application");
        println!("6. Show statistics");
        println!("7. Save inventory");
        println!("0. Exit");
        println!("Select action:");

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("Input error: {}", error);
                break;
            }
        }

        match input.trim() {
            "1" => print_applications(inventory),
            "0" => break,
            _ => println!("Unknown action"),
        }
    }
}

pub fn print_applications(inventory: &Inventory) {
    let applications = inventory.get_applications();
    println!("Applications: {}", applications.len());

    for application in applications {
        println!("\nID: {}", application.id);
        println!("Name: {}", application.name);
        println!("Version: {}", application.version);
        println!("Category: {}", application.category);
        println!("Size: {} MB", application.size_mb);
    }
}
