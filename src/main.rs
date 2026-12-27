use std::io::{self, Write};
use std::collections::HashMap;

fn main() {
    let mut variables: HashMap<String, String> = HashMap::new();

    loop {
        print!("rustdb> ");
        io::stdout().flush().expect("Failed to flush stdout");
        let mut line = String::new();
        io::stdin()
            .read_line(&mut line)
            .expect("Failed to read line");

        let commands: Vec<&str> = line.split_whitespace().collect();
        
        if line.trim() == "exit" {
            break
        }

        if commands.len() == 3 {
            let command = commands[0];
            let key = commands[1];
            let value = commands[2];

            if command == "SET" {
                variables.insert(key.to_string(), value.to_string());
                println!("OK")
            }
        }

        else if commands.len() == 2 {
            let command = commands[0];
            let key = commands[1];

            if command == "GET" {
                match variables.get(key) {
                    Some(value) => println!("Value for {}: {}", key, value),
                    None => println!("NOT FOUND")
                }
            }
            else if command == "DELETE" {
                match variables.remove(key) {
                    Some(_) => println!("{} removed", key),
                    None => println!("NOT FOUND")
                }
            }
        }

        println!("{:?}", variables);
    }
}