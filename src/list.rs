use directories::ProjectDirs;
use std::fs;

use crate::{APP_NAME, LIST, helper::check_metadata_dir_exists};

pub fn list_projects() {

    if let Some(proj_dirs) = ProjectDirs::from("com", whoami::username().as_str(),  APP_NAME) {

        let meta_list_path = check_metadata_dir_exists(&proj_dirs).join(LIST);

        let project_list_str = fs::read_to_string(meta_list_path).expect("Unable to read file");
        let project_list: Vec<&str> = project_list_str.lines().collect();
        
        for project in project_list {
            println!("{}", project);
        }
    } 
}