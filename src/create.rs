use crate::model::{Folder, File};
use crate::helper::check_metadata_dir_exists;
use crate::{APP_NAME, CONFIG, LIST};

use directories::ProjectDirs;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use whoami;

pub fn create_structure(name: String, structure: String) {
    println!("Creating project...");

    let root_project = parse_structure_str(name, structure);

    store_project_structure(&root_project);

    println!("Project {} configured!", root_project.name);
}

fn parse_structure_str(structure_name: String, structure_str: String) -> Folder {
    let mut root: Folder = Folder {
        name: structure_name,
        subfolders: Vec::new(),
        files: Vec::new(),
    };

    let folders: Vec<&str> = structure_str.split('|').collect();

    let mut files_str: Vec<&str> = Vec::new();
    
    for folder in folders {
        let mut folder_temp: Folder = Folder {
            name: String::new(),
            subfolders: Vec::new(),
            files: Vec::new(),
        };
        
        if folder.contains("::") {
            
            let combined_str = folder
                .split("::")
                .collect::<Vec<&str>>();

            let folder_str = combined_str[0];
            folder_temp.name = folder_str.to_string();

            files_str = combined_str[1].split(",").collect::<Vec<&str>>();
            
            let last = files_str.len() - 1;
            files_str[0] = files_str[0].trim_start_matches("{");
            files_str[last] = files_str[last].trim_end_matches("}");
            
            for file in &files_str {
                let file_split = file.split('.').collect::<Vec<&str>>();
                let [file_name, extension] = file_split.as_slice() else {
                    panic!("File name or extension missing");
                };

                let file_temp: File = File {
                    name: file_name.to_string(),
                    extension: extension.to_string(),
                };
                folder_temp.files.push(file_temp);
            }

        } else {
            folder_temp.name = folder.to_string();
        }

        root.subfolders.push(folder_temp);
    }
    root
}

fn store_project_structure(project: &Folder) {
    let serialized = serde_json::to_string_pretty(project).unwrap();

    if let Some(proj_dirs) = ProjectDirs::from("com", whoami::username().as_str(),  APP_NAME) {
        
        let config_dir = proj_dirs.config_dir();
        let config_folder_path = PathBuf::from(config_dir).join(CONFIG);
        fs::create_dir_all(&config_folder_path).unwrap();

        let config_file_path = config_folder_path.join(format!("{}.json", project.name));
        fs::write(config_file_path, serialized).expect("Unable to write file");

        let meta_folder_path = check_metadata_dir_exists(&proj_dirs);

        let mut file = fs::OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open(meta_folder_path.join(LIST))
            .unwrap();

        writeln!(file, "{}", project.name).unwrap();

    } else {
        println!("Could not create project directories configuration file.");
    }
}