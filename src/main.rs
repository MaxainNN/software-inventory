mod application;
mod inventory;

use application::Application;
use inventory::Inventory;

//#[allow(dead_code)]
fn main() {
    // Sep name ref
    let name = String::from("Firefox");
    //let copied_name = name.clone();

    let application_first = Application::new(
        1,
        name,
        String::from("125.0"),
        String::from("Browser"),
        250,
    );

    let application_second = Application::new(
        2,
        String::from("Chrome"),
        String::from("134.4"),
        String::from("Browser"),
        300
    );

    let application_third = Application::new(
        3,
        String::from("Spotify"),
        String::from("1.0"),
        String::from("Player"),
        400
    );

    //println!("First app ID: {}", application_first.id);
    //println!("First app Name: {}", application_first.name);
    //println!("First app Version: {}", application_first.version);
    //println!("First app Category: {}", application_first.category);
    //println!("First app Size: {} MB", application_first.size_mb);

    //println!("Initial name {}: ", name); // compilation error
    //println!("\nCopied first app Name : {}", copied_name);

    let mut inventory = Inventory::new();
    inventory.add(application_first);
    inventory.add(application_second);
    inventory.add(application_third);

    let applications = inventory.get_applications();

    for application in applications {
        println!("\nId: {}", application.id);
        println!("Name: {}", application.name);
        println!("Version: {}", application.version);
        println!("Category: {}", application.category);
        println!("Size: {} MB", application.size_mb);
    }

    let found_application = inventory.find_by_id(1);

    match found_application {
         Some(application) => {
             println!("\nFound application form method : {}", application.name);
         }
        None => {
            println!("Application not found");
        }
    }

    println!("\nProgram executed");
}
