use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use crate::record::{self, Record};

const MIN_LOG_ENTRIES: usize = 100;

fn recover_log(path: &Path, index: &mut HashMap<String, u64>) -> usize {
    let file = File::open(path)
        .expect("Failed to open log file");
    let mut reader = BufReader::new(file);
    let mut log_entries = 0;

    loop {
        let offset = reader.stream_position()
            .expect("Failed to get offset");

        let result = record::read_record(&mut reader)
            .expect("Failed to read log record");
        
        match result {
            Some(Record::Set { key, value: _ }) => {
                index.insert(key, offset);
                log_entries += 1;
            }

            Some(Record::Delete { key }) => {
                index.remove(&key);
                log_entries += 1;
            }

            None => break,
        }
    }

    return log_entries;
    
}

pub struct Database {
    index: HashMap<String, u64>,
    file: File,
    path: PathBuf,
    log_entries: usize, 
}

impl Database {
    pub fn open(path: &str) -> Self {
        let mut index: HashMap<String, u64> = HashMap::new();
        let path = PathBuf::from(path);
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .open(&path)
            .expect("Failed to open log file");

        let log_entries = recover_log(&path, &mut index);

        Self {
            index,
            file,
            path,
            log_entries
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        let offset = self.file.seek(SeekFrom::End(0))
            .expect("Failed to seek to end of file");

        record::write_set(&mut self.file, key, value)
            .expect("Failed to write to log");
        self.index.insert(key.to_string(), offset);
        self.log_entries += 1;
        self.should_compact();
    }

    pub fn get(&mut self, key: &str) -> Option<String> {
        let offset = match self.index.get(key) {
            Some(offset) => *offset,
            None => return None,
        };

        self.file.seek(SeekFrom::Start(offset))
            .expect("Failed to seek to record");
        let result = record::read_record(&mut self.file)
            .expect("Failed to read record");

        match result {
            Some(Record::Set { key: stored_key, value }) => {
                assert_eq!(stored_key, key, "Incorrect record offset");
                return Some(value);
            }

            _ => panic!("Invalid record"),
        }
    }

    // pub fn get(&self, key: &str) -> Option<&String> {
    //     return self.variables.get(key);
    // }

    pub fn delete(&mut self, key: &str) -> bool {
        if !self.index.contains_key(key) {
            return false;
        }

        record::write_delete(&mut self.file, key)
            .expect("Failed to write to log");

        self.index.remove(key);
        self.log_entries += 1;
        self.should_compact();
        return true;
    }

    pub fn compact(&mut self) {
        let temp_path = self.path.with_extension("tmp");
        let mut temp_file = File::create(&temp_path).expect("Failed to create temp file");

        let mut new_index: HashMap<String, u64> = HashMap::new();
        for (key, offset) in self.index.iter() {
            self.file.seek(SeekFrom::Start(*offset))
                .expect("Failed to seek to record");
            let result = record::read_record(&mut self.file)
                .expect("Failed to read record");

            match result {
                Some(Record::Set { key: stored_key, value }) => {
                    assert_eq!(&stored_key, key, "Incorrect record offset");
                    let new_offset = temp_file.stream_position()
                        .expect("Failed to get new offset");
                    record::write_set(&mut temp_file, key, &value)
                        .expect("Failed to write to temp file");

                    new_index.insert(key.to_string(), new_offset);
                },
                _ => panic!("Invalid record"),
            }
        }

        temp_file.sync_all().expect("Failed to sync temp file");
        drop(temp_file); // Close file before renaming it

        std::fs::rename(&temp_path, &self.path)
            .expect("Failed to rename file");
        
        self.file = OpenOptions::new()
            .read(true)
            .append(true)
            .open(&self.path)
            .expect("Failed to open new file");
        
        self.index = new_index;
        self.log_entries = self.index.len();
    }

    fn should_compact(&mut self) {
        if self.log_entries < MIN_LOG_ENTRIES {
            return;
        }

        let obsolete_entries = self.log_entries - self.index.len();
        if obsolete_entries >= self.index.len() {
            self.compact();
        }
    }
}