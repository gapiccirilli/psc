mod create;
mod list;
mod new;
mod model;
mod helper;

static APP_NAME: &str = "project-structure-cli";
static CONFIG: &str = "config";
static META: &str = "metadata";
static LIST: &str = "project_list.txt";

pub fn create(name: String, structure: String) {
    create::create_structure(name, structure);
}

pub fn list() {
    list::list_projects();
}

pub fn new(name: &str) {
    new::create_project(name);
}