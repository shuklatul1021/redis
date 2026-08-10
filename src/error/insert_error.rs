use std::fmt;
use std::error::Error;

#[derive(Debug)]
pub enum InsertError{
    ErrorInsert(String)
}

impl fmt::Display for InsertError {
    fn fmt(
        &self,
        f : &mut fmt::Formatter<'_>
    ) -> fmt::Result {
        match self {
            InsertError::ErrorInsert(data) => write!(f, "Error While Putting {}", data)
        }
    }
}

impl Error for InsertError {}