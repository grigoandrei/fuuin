use fuuin::KvStore;

fn main() {
    let mut store = KvStore::new();

    // Read one command per line until the input ends. Ctrl+D ends it.
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts.as_slice() {
            ["set", key, value] => {
                store.set(key.to_string(), value.to_string());
            }
            ["get", key] => {
                let value = store.get(key);
                match value {
                    Some(value) => println!("Value is: {value}"),
                    None => println!("Key not in store!"),
                }
            }
            ["rm", key] => {
                store.remove(key);
            }
            _ => println!("usage: set <key> <value> | get <key> | rm <key>"),
        }
    }
}
