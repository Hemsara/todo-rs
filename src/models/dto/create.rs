use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateTodo {
    pub title: String,
    pub description: String,
}
