use fuuin::KvStore;

enum Commands {
    Set { key: String, value: String },
    Get { key: String },
    Rm { key: String },
}

fn parse(parts: Vec<&str>) -> Option<Commands> {
    match parts.as_slice() {
        ["set", key, value] => Some(Commands::Set {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ["get", key] => Some(Commands::Get {
            key: key.to_string(),
        }),
        ["rm", key] => Some(Commands::Rm {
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
            Some(Commands::Set { key, value }) => {
                store.set(key, value);
            }
            Some(Commands::Get { key }) => {
                let value = store.get(&key);
                match value {
                    Some(value) => println!("Value is: {value}"),
                    None => println!("Key not in store!"),
                }
            }
            Some(Commands::Rm { key }) => {
                store.remove(&key);
            }
            None => println!("usage: set <key> <value> | get <key> | rm <key>"),
        }
    }
}
