// region: --- Modules

#[path = "model/base.rs"]
mod base;
#[path = "model/error.rs"]
mod error;
#[path = "model/store.rs"]
mod store;
#[path = "model/task.rs"]
pub mod task;
#[path = "model/ticket.rs"]
pub mod ticket;
#[path = "model/user.rs"]
pub mod user;

use crate::model::store::{new_db_pool, new_db_pool_for_test, Db};

pub use self::error::{Error, Result};

// 模型层
//
// 设计：
//
// - 模型层规范化应用程序的数据类型结构和访问方式。
// - 所有应用程序代码的数据访问必须通过模型层进行。
// - 'ModelManager'持有ModelControllers访问数据所需的内部状态/资源
//   (例如，数据库连接池、S3客户端、Redis客户端)。
// - 模型控制器(例如，'TaskBmc'，'ProjectBmc')在给定的"实体"上实现
//   CRUD和其他数据访问方法(例如，'Task'，'Project')。
//   ('Bmc'是Backend Model Controller的缩写)。
// - 在Axum、Tauri等框架中，'ModelManager'通常用作应用程序状态。
// - ModelManager被设计为作为参数传递给所有模型控制器函数。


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

    /// 创建测试环境专用的ModelManager
    /// 使用更大的连接池以支持并发测试
    pub async fn new_for_test() -> Result<Self> {
        let db = new_db_pool_for_test().await?;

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
