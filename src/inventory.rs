use crate::application::Application;
use crate::application::ApplicationUpdate;

pub struct Inventory {
    applications: Vec<Application>,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            applications: Vec::new(),
        }
    }

    pub fn add(&mut self, application: Application) -> Result<(), String> {
        if application.name.trim().is_empty() {
            return Err(String::from("Application name is empty"));
        }
        if application.version.trim().is_empty() {
            return Err(String::from("Application version is empty"));
        }
        if self.find_by_id(application.id).is_some() {
            return Err(format!("Duplicate ID {}", application.id));
        }

        self.applications.push(application);
        Ok(())
    }

    pub fn get_applications(&self) -> &[Application] {
        self.applications.as_slice()
    }

    pub fn find_by_id(&self, id: u64) -> Option<&Application> {
        for application in &self.applications {
            if application.id == id {
                return Some(application);
            }
        }

        return None;
    }

    #[allow(dead_code)]
    pub fn find_by_id_mut(&mut self, id: u64) -> Option<&mut Application> {
        for application in &mut self.applications {
            if application.id == id {
                return Some(application);
            }
        }

        return None;
    }

    #[allow(dead_code)]
    pub fn remove_by_id(&mut self, id: u64) -> Option<Application> {
        for index in 0..self.applications.len() {
            if self.applications[index].id == id {
                let removed_application = self.applications.remove(index);
                return Some(removed_application);
            }
        }

        return None;
    }

    // Update fields
    #[allow(dead_code)]
    pub fn update(&mut self, id: u64, update: ApplicationUpdate) -> bool {
        match self.find_by_id_mut(id) {
            Some(application) => {
                if let Some(name) = update.name {
                    application.name = name;
                }

                if let Some(version) = update.version {
                    application.version = version;
                }

                if let Some(category) = update.category {
                    application.category = category;
                }

                if let Some(size_mb) = update.size_mb {
                    application.size_mb = size_mb;
                }

                return true;
            }

            None => {
                return false;
            }
        }
    }
}
