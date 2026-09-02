use crate::{
    error::insert_error::InsertError,
    structure::data::Redis,
};
use std::{ collections::HashMap };

impl Redis {
    pub fn new() -> Self {
        Redis {
            data: HashMap::new(),
        }
    }

    pub fn insert_data(&mut self, key: String, value: String) -> Result<String, InsertError> {
        let map = self.data.insert(key, value);
        match map {
            Some(_) => Err(InsertError::ErrorInsert(String::from("key already exists"))),

            None => Ok(String::from("data inserted successfully")),
        }
    }

    pub fn get_data(&mut self, key : String) -> Result<String, InsertError>{
        let data = self.data.get(&key);
        match data {
            Some(value) => {
                Ok(value.to_string())
            },
            None => Err(InsertError::GetError(String::from("Key Not Found")))
        }
    }

    pub fn display_hash(&self) {
        println!("{:?}", self.data);
    }
}
