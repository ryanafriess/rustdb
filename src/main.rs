mod database;
mod record;
mod pager;
use database::Database; // Equivalent to from __ import __ in python
use std::io::{self, Write};

fn main() {
    // let mut db = Database::open("rustdb.log");
    let mut db = Database::open("rustdb.db");
    let mut line = String::new();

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

                db.set(commands[1], commands[2]);
                println!("OK")
            },

            "GET" => {
                if commands.len() != 2 {
                    println!("Usage: GET key");
                    continue;
                }

                let key = commands[1];
                match db.get(key) {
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
                if db.delete(key) {
                    println!("{} removed", key);
                } else {
                    println!("NOT FOUND");
                }
            },

            "COMPACT" => {
                if commands.len() != 1 {
                    println!("Usage: COMPACT");
                    continue;
                }

                db.compact();
                println!("Log compacted successfully");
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

    }
}