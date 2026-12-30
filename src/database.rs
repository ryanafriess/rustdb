use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const MIN_LOG_ENTRIES: usize = 100;

fn recover_log(path: &Path, variables: &mut HashMap<String, String>) -> usize {
    let file = File::open(path)
        .expect("Failed to open log file");
    let reader = BufReader::new(file);
    let mut log_entries = 0;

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
                log_entries += 1;
            },

            "DELETE" => {
                assert_eq!(commands.len(), 2, "Invalid DELETE log entry");
                let key = commands[1];
                variables.remove(key);
                log_entries += 1;
            },

            _ => println!("Unknown log")
        }
    }

    return log_entries;
    
}

pub struct Database {
    variables: HashMap<String, String>,
    file: File,
    path: PathBuf,
    log_entries: usize, 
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

        let log_entries = recover_log(&path, &mut variables);

        Self {
            variables,
            file,
            path,
            log_entries
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        writeln!(self.file, "SET {} {}", key, value)
            .expect("Failed to write to log");
        self.variables.insert(key.to_string(), value.to_string());
        self.log_entries += 1;
        self.should_compact();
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
        self.log_entries += 1;
        self.should_compact();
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
        
        self.log_entries = self.variables.len();
    }

    fn should_compact(&mut self) {
        if self.log_entries < MIN_LOG_ENTRIES {
            return;
        }

        let obsolete_entries = self.log_entries - self.variables.len();
        if obsolete_entries >= self.variables.len() {
            self.compact();
        }
    }
}