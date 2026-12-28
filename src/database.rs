use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

fn recover_log(path: &Path, variables: &mut HashMap<String, String>) {
    let file = File::open(path)
        .expect("Failed to open log file");
    let reader = BufReader::new(file);

    for line in reader.lines() { 
        let line = line.expect("Unable to read line");
        let commands: Vec<&str> = line.split_whitespace().collect();

        if commands.is_empty() {
            continue;
        }
        let command = commands[0];

        match command {
            "SET" => {
                assert_eq!(commands.len(), 3, "Invalid SET log entry");
                let key = commands[1];
                let value = commands[2];
                variables.insert(key.to_string(), value.to_string());
            },

            "DELETE" => {
                assert_eq!(commands.len(), 2, "Invalid DELETE log entry");
                let key = commands[1];
                variables.remove(key);
            },

            _ => println!("Unknown log")
        }
    }
    
}

pub struct Database {
    variables: HashMap<String, String>,
    file: File,
    path: PathBuf,
}

impl Database {
    pub fn open(path: &str) -> Self {
        let mut variables: HashMap<String, String> = HashMap::new();
        let path = PathBuf::from(path);
        let file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path)
            .expect("Failed to open log file");

        recover_log(&path, &mut variables);

        Self {
            variables,
            file,
            path
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        writeln!(self.file, "SET {} {}", key, value)
            .expect("Failed to write to log");
        self.variables.insert(key.to_string(), value.to_string());
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        return self.variables.get(key);
    }

    pub fn delete(&mut self, key: &str) -> bool {
        if !self.variables.contains_key(key) {
            return false;
        }

        writeln!(self.file, "DELETE {}", key)
            .expect("Failed to write to log");
        self.variables.remove(key);
        return true;
    }

    pub fn compact(&mut self) {
        let temp_path = self.path.with_extension("tmp");
        let mut temp_file = File::create(&temp_path).expect("Failed to create temp file");

        for (key, value) in self.variables.iter() {
            writeln!(temp_file, "SET {} {}", key, value)
                .expect("Failed to write to temp file");
        }

        temp_file.sync_all().expect("Failed to sync temp file");
        drop(temp_file); // Close file before renaming it

        std::fs::rename(&temp_path, &self.path)
            .expect("Failed to rename file");
        
        self.file = OpenOptions::new()
            .append(true)
            .open(&self.path)
            .expect("Failed to open new file");
    }
}