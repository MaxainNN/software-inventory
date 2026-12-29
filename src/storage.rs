use std::fs;
use std::io;

use crate::application::Application;

pub fn read_inventory_file(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn parse_application(line: &str) -> Result<Application, String> {
    let fields: Vec<&str> = line.split(';').collect();
    if fields.len() != 5 {
        return Err(format!("Expected 5 fields, found {}", fields.len()));
    }

    let id = match fields[0].trim().parse::<u64>() {
        Ok(id) => id,
        Err(_) => return Err(format!("Invalid ID '{}'", fields[0])),
    };

    let name = String::from(fields[1].trim());
    let version = String::from(fields[2].trim());
    let category = String::from(fields[3].trim());

    let size_mb = match fields[4].trim().parse::<u64>() {
        Ok(size) => size,
        Err(_) => return Err(format!("Invalid size '{}'", fields[4])),
    };

    Ok(Application::new(id, name, version, category, size_mb))
}
