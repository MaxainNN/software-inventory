use std::fs;
use std::io;

pub fn read_inventory_file(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}
