/*
Design
my_lists is a hashmap that contains lists, so the user can have a bunch of different todo lists

*/
use std::{collections::HashMap, path::PathBuf};

// derive generates trait behavior automaticly
#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct Store {
    pub my_lists: HashMap<String, Vec<String>>,
}

// --- save/load into disk ---

pub fn save(store: &Store, path: &std::path::Path) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(store).unwrap(); // turns hashmap into json string, unwrap used for error handling
    std::fs::write(path, json) // write json to path
}

pub fn load(path: &PathBuf) -> Store {
    // if there is a file, read it
    if let Ok(data) = std::fs::read_to_string(path) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        // create a new hashmap if there is nothing to load
        Store {
            my_lists: HashMap::new(),
        }
    }
}

// --- edit todo list methods ---

impl Store {
    pub fn view_my_lists(&self) -> Result<Vec<String>, String> {
        // error: no lists
        if self.my_lists.is_empty() {
            return Err("no lists found".to_string());
        }

        // ok: return list names
        Ok(self.my_lists.keys().cloned().collect())
    }

    pub fn view_items_in_list(&self, list_name: &str) -> Result<Vec<String>, String> {
        // error: list not found
        let Some(list) = self.my_lists.get(list_name) else {
            return Err(format!("'{list_name}' not found"));
        };

        // error: list is empty
        if list.is_empty() {
            return Err(format!("'{list_name}' is empty"));
        }

        // ok: return items
        Ok(list.clone())
    }

    pub fn create_list(&mut self, list_name: String) -> Result<(), String> {
        // error: list already exists
        if self.my_lists.contains_key(&list_name) {
            return Err(format!("'{list_name}' already exists"));
        }

        // ok: create empty list
        self.my_lists.insert(list_name, Vec::<String>::new());
        Ok(())
    }

    pub fn delete_list(&mut self, list_name: &str) -> Result<(), String> {
        // error: list not found
        let Some(_) = self.my_lists.remove(list_name) else {
            return Err(format!("'{list_name}' not found"));
        };

        // ok: list removed
        Ok(())
    }

    // reference list_name and item, since we dont need to create a new string for them
    pub fn add_to_list(&mut self, list_name: &str, item: &str) -> Result<(), String> {
        // error: list not found
        let Some(list) = self.my_lists.get_mut(list_name) else {
            return Err(format!("'{list_name}' not found"));
        };

        // ok: add to existing list
        // format string
        let length = list.len() + 1;
        let counter = length.to_string();
        let list_item = format!("{counter}. {item}");
        list.push(list_item);
        Ok(())
    }

    // removes item by index
    pub fn delete_from_list(&mut self, list_name: &str, item_index: usize) -> Result<(), String> {
        // error: list not found
        let Some(list) = self.my_lists.get_mut(list_name) else {
            return Err(format!("'{list_name}' not found"));
        };

        // error: list is empty
        if list.is_empty() {
            return Err(format!("'{list_name}' is empty"));
        }

        // error: index out of bounds
        if item_index >= list.len() {
            return Err(format!(
                "index {item_index} out of bounds (len {})",
                list.len()
            ));
        }

        // ok: remove from index
        list.remove(item_index);
        Ok(())
    }
}
