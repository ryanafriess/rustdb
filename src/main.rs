use std::io::{self, Write};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::fs::File;
use std::io::BufReader;
use std::io::BufRead;


fn recover_log(variables: &mut HashMap<String, String>) {
    let file = File::open("rustdb.log")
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

fn main() {
    let mut variables: HashMap<String, String> = HashMap::new();
    let mut line = String::new();

    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("rustdb.log")
        .expect("Failed to open log file");

    recover_log(&mut variables);

    loop {
        print!("rustdb> ");
        io::stdout().flush().expect("Failed to flush stdout");
        line.clear(); // Use line already allocated memory

        let read = io::stdin()
            .read_line(&mut line)
            .expect("Failed to read line");
        
        if read == 0 {
            break; 
        }

        let commands: Vec<&str> = line.split_whitespace().collect();

        if commands.is_empty() {
            continue;
        }

        let command = commands[0];

        match command {
            "SET" => {
                if commands.len() != 3 {
                    println!("Usage: SET key value");
                    continue;
                }

                let key = commands[1];
                let value = commands[2];

                writeln!(file, "SET {} {}", key, value)
                    .expect("Failed to write to log");

                variables.insert(key.to_string(), value.to_string());
                println!("OK")
            },

            "GET" => {
                if commands.len() != 2 {
                    println!("Usage: GET key");
                    continue;
                }

                let key = commands[1];
                match variables.get(key) {
                    Some(value) => println!("Value for {}: {}", key, value),
                    None => println!("NOT FOUND")
                }
            },

            "DELETE" => {
                if commands.len() != 2 {
                    println!("Usage: DELETE key");
                    continue;
                }

                let key = commands[1];
                if variables.contains_key(key) {
                    writeln!(file, "DELETE {}", key)
                    .expect("Failed to write to log");

                    variables.remove(key);
                    println!("{} removed", key);
                }
                else {
                    println!("NOT FOUND")
                }
            },

            "exit" => {
                if commands.len() != 1 {
                    println!("Usage: exit");
                    continue;
                }

                break;
            },

            _ => println!("Unknown command"),
        }

        // println!("{:?}", variables);
    }
}