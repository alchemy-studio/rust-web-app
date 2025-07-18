// region: --- Modules

mod error;
mod store;

use create::model::store::Db;

pub use self::error::{Error, Result};

//! Model Layer
//!
//! Design:
//!
//! - The Model layer normalized ths application's data type
//!   structures and access.
//! - All application code data access must go throught the Model layer.
//! - The 'ModelManager' holds the internal states/resources
//!   needed by ModelControllers to access data.
//!   (e.g., db_pool, S3 client, redis client).
//! - Model Controllers (e.g., 'TaskBmc', 'ProjectBmc') implement
//!   CRUD and other data access methods on a given "entity"
//!   (e.g., 'Task', 'Prject').
//!   ('Bmc' is short for Backend Model Controller).
//! - Im frameworks like Axum, Tauri, 'ModelManger' are typically used as App
//!   State.
//! - ModeManager are designed to be passed as an argument
//!   to all Model COntrollers funcitons.


// endregion: --- Moudles

#[derive(Clone)]
pub struct ModelManager {
    db: DB,
}

impl ModelManager {
    pub async fn new() -> Result<Self> {
        let db = new_db_pool().await?;

        Ok(MdelManager { db })
    }
}
