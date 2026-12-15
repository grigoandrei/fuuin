use fuuin::{Command, CommandResult, KvStore};

fn parse(parts: Vec<&str>) -> Option<Command> {
    match parts.as_slice() {
        ["set", key, value] => Some(Command::Set {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ["get", key] => Some(Command::Get {
            key: key.to_string(),
        }),
        ["rm", key] => Some(Command::Rm {
            key: key.to_string(),
        }),
        _ => None,
    }
}

fn main() {
    let mut store = KvStore::new();

    // Read one command per line until the input ends. Ctrl+D ends it.
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split_whitespace().collect();

        match parse(parts) {
            Some(command) => match store.run(command) {
                CommandResult::Done => println!("OK"),
                CommandResult::Found { value } => println!("Value is: {}", value),
                CommandResult::NotFound => println!("Value is not present in store!"),
            },
            None => println!("usage: set <key> <value> | get <key> | rm <key>"),
        }
    }
}
