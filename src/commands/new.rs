use crate::{
    files::create::create_note_file_with_folders, projects::initialize::initialize_project,
};

pub fn new(not_path: &str, date_in_string: Option<String>) {
    println!("Creating new note...");
    let _ = initialize_project(not_path);
    if let Err(e) = create_note_file_with_folders(not_path, "default".to_string(), date_in_string) {
        eprintln!("{e}");
        std::process::exit(1);
    }

    println!("✅ Note has been created successfully!");
}
