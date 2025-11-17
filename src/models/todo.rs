use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::todos;

#[derive(Queryable, Selectable, Serialize, Deserialize, Debug)]
#[diesel(table_name = todos)]
pub struct Todo {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub completed: bool,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = todos)]
pub struct NewTodo {
    pub title: String,
    pub description: String,
    pub completed: bool,
}
