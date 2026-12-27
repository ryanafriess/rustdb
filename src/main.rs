use std::io::{self, Write};
use std::collections::HashMap;

fn main() {
    let mut variables: HashMap<String, String> = HashMap::new();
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

                let key = commands[1];
                let value = commands[2];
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
                match variables.remove(key) {
                    Some(_) => println!("{} removed", key),
                    None => println!("NOT FOUND")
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