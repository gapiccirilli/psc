use std::{env, fs, io::{Error, Write}, path::{Path, PathBuf}};
use serde::{Serialize, Deserialize};
use directories::ProjectDirs;
use whoami;

const SKIPPED_ARG_COUNT: usize = 1;
static APP_NAME: &str = "project-structure-cli";
static CONFIG: &str = "config";
static META: &str = "metadata";
static LIST: &str = "project_list.txt";

// enum Command {
//     CreateStructure {
//         name: String
//     }
// }

#[derive(Serialize, Deserialize, Debug)]
struct Folder {
    name: String,
    subfolders: Vec<Folder>,
    files: Vec<File>,
}

#[derive(Serialize, Deserialize, Debug)]
struct File {
    name: String,
    extension: String
}

fn main() {

    let mut args_iter = env::args().skip(SKIPPED_ARG_COUNT);

    while let Some(arg) = args_iter.next() {
        match arg.as_str() {
            "cs" => {
                let command_arg1 = validate_command_arg(args_iter.next(), "Project name is not provided").unwrap();
                let command_arg2 = validate_command_arg(args_iter.next(), "No structure given").unwrap();
                create_structure(command_arg1, command_arg2);
            },
            "ls" => list_projects(),
            "new" => {
                let command_arg = validate_command_arg(args_iter.next(), "No project name provided").unwrap();
                create_project(&command_arg);
            },
            _ => println!("Unknown command: {}", arg)
        }
        
    }
}

// validate command has required arguments

fn validate_command_arg(arg: Option<String>, err_msg: &str) -> Result<String, Error> {
    if let Some(name) = arg {
        Ok(name)
    } else {
        Err(Error::new(std::io::ErrorKind::InvalidInput, err_msg))
    }
}

// create structure and store in config file -- cs

fn create_structure(name: String, structure: String) {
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

// list projects -- ls

fn list_projects() {

    if let Some(proj_dirs) = ProjectDirs::from("com", whoami::username().as_str(),  APP_NAME) {

        let meta_list_path = check_metadata_dir_exists(&proj_dirs).join(LIST);

        let project_list_str = fs::read_to_string(meta_list_path).expect("Unable to read file");
        let project_list: Vec<&str> = project_list_str.lines().collect();
        
        for project in project_list {
            println!("{}", project);
        }
    } 
}

// write the folder structure to disk -- new

fn create_project(name: &str) {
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

// helpers

fn check_metadata_dir_exists(project_dirs: &ProjectDirs) -> PathBuf {
    let config_dir = project_dirs.config_dir();

    let meta_folder_path = PathBuf::from(config_dir).join(META);

    if !meta_folder_path.exists() {
        fs::create_dir_all(&meta_folder_path).unwrap();
    }

    meta_folder_path
}