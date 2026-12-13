use std::collections::HashMap;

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
}
