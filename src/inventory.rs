use crate::application::Application;

pub struct Inventory {
    applications: Vec<Application>,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            applications: Vec::new(),
        }
    }

    pub fn add(&mut self, application: Application) {
        self.applications.push(application);
    }

    pub fn get_applications(&self) -> &[Application] {
        &self.applications.as_slice()
    }

    pub fn find_by_id(&self, id: u64) -> Option<&Application> {
        for application in &self.applications {
            if application.id == id {
                return Some(&application);
            }
        }

        return None;
    }
}
