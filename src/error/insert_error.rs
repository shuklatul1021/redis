use std::fmt;
use std::error::Error;

#[derive(Debug)]
pub enum InsertError{
    ErrorInsert(String),
    GetError(String)
}

impl fmt::Display for InsertError {
    fn fmt(
        &self,
        f : &mut fmt::Formatter<'_>
    ) -> fmt::Result {
        match self {
            InsertError::ErrorInsert(data) => write!(f, "Error While Putting {}", data),
            InsertError::GetError(key) => write!(f, "Key Does Not Exist {}", key)
        }
    }
}

impl Error for InsertError {}