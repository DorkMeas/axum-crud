use std::sync::{Arc, Mutex};
use crate::models::User;
pub type AppState = Arc<Mutex<Vec<User>>>;