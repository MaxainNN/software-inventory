#[derive(Debug)]
pub struct Application {
    pub id: u64,
    pub name: String,
    pub version: String,
    pub category: String,
    pub size_mb: u64,
}

#[allow(dead_code)]
pub struct ApplicationUpdate {
    pub name: Option<String>,
    pub version: Option<String>,
    pub category: Option<String>,
    pub size_mb: Option<u64>,
}

impl Application {
    pub fn new(id: u64, name: String, version: String, category: String, size_mb: u64) -> Self {
        Self {
            id,
            name,
            version,
            category,
            size_mb,
        }
    }
}
