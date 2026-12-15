use std::collections::HashMap;

pub enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Rm { key: String },
}

pub enum CommandResult {
    Found { value: String },
    NotFound,
    Done,
}

pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    pub fn new() -> Self {
        KvStore {
            map: HashMap::new(),
        }
    }

    /// Stores `value` under `key`. Replaces any old value.
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    /// Returns the value for `key`, or None if it is missing.
    pub fn get(&self, key: &str) -> Option<&String> {
        self.map.get(key)
    }

    /// Deletes `key`. Does nothing if it is missing.
    pub fn remove(&mut self, key: &str) {
        self.map.remove(key);
    }

    pub fn run(&mut self, command: Command) -> CommandResult {
        match command {
            Command::Set { key, value } => {
                self.set(key, value);
                CommandResult::Done
            }
            Command::Get { key } => {
                let value = self.get(&key);
                match value {
                    Some(value) => CommandResult::Found {
                        value: value.clone(),
                    },
                    None => CommandResult::NotFound,
                }
            }
            Command::Rm { key } => {
                self.remove(&key);
                CommandResult::Done
            }
        }
    }
}
