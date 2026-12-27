use std::io::{self, Write};
use std::collections::HashMap;

fn main() {
    let mut variables = HashMap::new();

    loop {
        print!("rustdb>");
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
        }

        println!("{}", command.trim());
    }
}