use crate::{
    error::insert_error::InsertError,
    structure::data::{self, Redis},
};
use std::{collections::HashMap, print};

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

    pub fn display_hash(&self) {
        println!("{:?}", self.data);
    }
}
