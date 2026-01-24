use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;
use whoami;

use crate::{APP_NAME, CONFIG, model::Folder};

pub fn create_project(name: &str) {
    println!("Creating {}...", name);
    fetch_structure(name);
}

fn fetch_structure(structure_name: &str) {
    if let Some(proj_dirs) = ProjectDirs::from("com", whoami::username().as_str(),  APP_NAME) {
        
        let config_dir = proj_dirs.config_dir().join(CONFIG);
        fs::create_dir_all(&config_dir).unwrap();

        let config_path = config_dir.join(format!("{}.json", structure_name));
        let structure_path: String = fs::read_to_string(config_path).expect("Unable to read file");

        let deserialized_structure = deserialize_structure(&structure_path);
        write_structure_to_disk(&deserialized_structure);

        println!("Project {} created successfully!", structure_name);

    } else {
        println!("Could not create project directories configuration file.");
    }
}

fn deserialize_structure(structure_str: &str) -> Folder {
    let deserialized: Folder = serde_json::from_str(structure_str).unwrap();
    deserialized
}

fn write_structure_to_disk(structure: &Folder) {

    let root_path = PathBuf::from(String::from(""));

    write_operation(structure, root_path);
}

// recursive function to write folders and files --private
fn write_operation(folder: &Folder, mut path: PathBuf) {
    println!("Creating folder: {}", folder.name);

    let new_path = path.join(&folder.name);
    path.push(&folder.name);

    fs::create_dir(new_path).unwrap();
    
    for file in &folder.files {
        println!("Creating file: {}.{}", file.name, file.extension);
        fs::File::create(path.join(format!("{}.{}", file.name, file.extension))).unwrap();
    }
    
    for subfolder in &folder.subfolders {
        write_operation(subfolder, path.clone());
    }

}