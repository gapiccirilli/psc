use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;
use crate::META;

pub fn check_metadata_dir_exists(project_dirs: &ProjectDirs) -> PathBuf {
    let config_dir = project_dirs.config_dir();

    let meta_folder_path = PathBuf::from(config_dir).join(META);

    if !meta_folder_path.exists() {
        fs::create_dir_all(&meta_folder_path).unwrap();
    }

    meta_folder_path
}