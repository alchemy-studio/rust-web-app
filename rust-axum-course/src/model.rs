// region: --- Modules

#[path = "model/error.rs"]
mod error;
#[path = "model/store.rs"]
mod store;
#[path = "model/task.rs"]
pub mod task;
#[path = "model/ticket.rs"]
pub mod ticket;

use crate::model::store::{new_db_pool, Db};

pub use self::error::{Error, Result};

// Model Layer
//
// Design:
//
// - The Model layer normalized ths application's data type
//   structures and access.
// - All application code data access must go throught the Model layer.
// - The 'ModelManager' holds the internal states/resources
//   needed by ModelControllers to access data.
//   (e.g., db_pool, S3 client, redis client).
// - Model Controllers (e.g., 'TaskBmc', 'ProjectBmc') implement
//   CRUD and other data access methods on a given "entity"
//   (e.g., 'Task', 'Prject').
//   ('Bmc' is short for Backend Model Controller).
// - Im frameworks like Axum, Tauri, 'ModelManger' are typically used as App
//   State.
// - ModeManager are designed to be passed as an argument
//   to all Model COntrollers funcitons.


// endregion: --- Moudles

#[derive(Clone)]
pub struct ModelManager {
    db: Db,
}

impl ModelManager {
    /// Constructor
    pub async fn new() -> Result<Self> {
        let db = new_db_pool().await?;

        Ok(ModelManager { db })
    }

    /*
    可见性修饰符 pub(in crate::model) ：这是一个受限的公共方法，
    只能在 crate::model 模块内部访问。
    这意味着只有同一个 model 模块及其子模块可以调用这个方法，
    外部模块无法访问。
    */
    pub(in crate::model) fn db(&self) -> &Db {
        &self.db
    }
}