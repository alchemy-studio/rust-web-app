use crate::ctx::Ctx;
use crate::model::ModelManager;
use crate::model::Error;
use crate::model::base::{DbBmc, create, get, list, update, delete};

use serde::{ Deserialize, Serialize};
use sqlx::FromRow;
use sqlb::Fields;

/// 完整的任务数据模型
/// 
/// 用途：表示数据库中的完整任务记录
/// 特点：包含所有字段（id + title）
/// 应用场景：
/// - GET 请求返回数据：作为 API 响应体返回给客户端
/// - 数据库查询结果：从数据库表中查询得到的完整记录
/// - 内部数据传递：在应用程序各层之间传递任务信息
/// 
/// derive 宏说明：
/// - Debug: 支持调试输出
/// - Clone: 支持克隆操作
/// - FromRow: 用于从数据库行转换（sqlx）
/// - Serialize: 用于序列化为 JSON 响应（serde）
#[derive(Debug, Clone, Fields, FromRow, Serialize)]
pub struct Task {
    pub id: i64,
    pub title: String,
    // #[field(name = "description")]
    // #[sqlx(rename = "description")]
    pub desc: String,
}

/// 创建任务时的数据模型
/// 
/// 用途：POST 请求创建新任务时的输入数据
/// 特点：不包含 id（由数据库自动生成）
/// 应用场景：
/// - POST 请求创建新任务时的输入数据：接收客户端提交的任务创建请求
/// - 验证创建任务的必需字段：确保所有必要信息都已提供
/// 
/// derive 宏说明：
/// - Deserialize: 用于从 JSON 请求反序列化（serde）
#[derive(Fields, Deserialize)]
pub struct TaskForCreate {
    pub title: String,
}

/// 更新任务时的数据模型
/// 
/// 用途：PUT/PATCH 请求更新任务时的输入数据
/// 特点：字段为 Option 类型，支持部分更新
/// 应用场景：
/// - PUT/PATCH 请求更新任务时的输入数据：处理任务修改请求
/// - 允许只更新部分字段（部分更新）：灵活支持字段级别的更新
/// - None 值表示该字段不需要更新：保持原有值不变
/// 
/// derive 宏说明：
/// - Deserialize: 用于从 JSON 请求反序列化（serde）
#[derive(Fields, Deserialize)]
pub struct TaskForUpdate {
    pub title: Option<String>,
}


/// 任务模型控制器（Task Business Model Controller）
/// 
/// 负责处理任务实体的数据库操作和业务逻辑
/// 实现了 DbBmc trait，提供表名等元数据
/// 
/// # 设计说明
/// - 这是一个无状态的结构体，仅作为命名空间使用
/// - 所有方法都是静态方法，通过 TaskBmc::method() 调用
/// - 遵循业务模型控制器模式，集中管理任务相关的数据操作
pub struct TaskBmc;

/// 为 TaskBmc 实现 DbBmc trait
/// 
/// 通过实现 DbBmc trait，TaskBmc 可以：
/// 1. 提供表名常量，用于构建 SQL 查询
/// 2. 作为泛型参数传递给通用数据库函数（如 base::get）
/// 
/// # 实现说明
/// - TABLE 常量值为 "task"，对应数据库中的任务表
/// - 在调用 base::get::<Self, Task>() 时，Self 指代 TaskBmc
/// - 这使得通用函数能够访问 TaskBmc::TABLE 构建正确的 SQL 查询
impl DbBmc for TaskBmc {
    const TABLE: &'static str = "task";
}

impl TaskBmc {
    /*
    架构设计说明：上下文（Context）与安全层设计
    
    这将接收 ctx（上下文），它是我们创建的 ctx 的一部分，包含了请求此操作的用户信息。
    在 Web 应用程序的情况下，Web 层会创建它，但关键在于 ctx 与框架（如 Axum 或其他框架）解耦合。
    这样，一旦进入模型层，它就不需要知道请求是如何发出的，它知道总是可以期待一个 ctx，
    其中包含确保操作可以执行所需的上下文信息。
    
    这个设计的最终目标（将在未来的章节中实现）是将安全层放在模型层而不是 Web 层。
    这样你就可以在不同类型的服务中重用模型，比如作业服务或 Web 服务等。
    然后 Web 层只负责身份验证和创建 ctx，但权限和其他一切都在模型层。
    这样可以大大简化未来的设计，这就是为什么我们在系统早期就引入这个概念的原因。
    
    核心设计理念：
    - Web 层职责：身份验证（Authentication）+ 创建上下文
    - 模型层职责：业务逻辑 + 权限控制（Authorization）+ 数据访问
    - 优势：模型层可以独立于 Web 框架运行，在多种服务类型中重用
    */
    /// 创建新任务
    /// 
    /// # 参数
    /// * `_ctx` - 上下文对象，包含请求相关信息
    /// * `mm` - 模型管理器，持有数据库连接池等资源
    /// * `task_c` - 要创建的任务数据
    /// 
    /// # 返回值
    /// * `Result<i64>` - 成功时返回新创建任务的ID，失败时返回错误
    /// 
    /// # 实现说明
    /// 这个方法是对 base::create 通用函数的封装，通过指定具体的泛型参数简化调用：
    /// - `Self` 作为第一个泛型参数，指代 TaskBmc（提供表名）
    /// - `_` 作为第二个泛型参数，让编译器自动推导类型（对应 TaskForCreate）
    /// - 使用 `::<Self, _>` 语法显式指定部分泛型参数，让编译器推导其余部分
    /// 
    /// 调用 base::create 时会使用 TaskBmc::TABLE ("task") 构建 SQL 插入语句
    /// 并将 task_c 中的字段转换为 SQL 插入语句中的列名和值
    pub async fn create(
            _ctx: &Ctx,
            mm: &ModelManager,
            task_c: TaskForCreate,) 
        -> crate::model::Result<i64> {

            create::<Self, _>(_ctx, mm, task_c).await

    }

    /// 根据ID获取任务
    /// 
    /// # 参数
    /// * `ctc` - 上下文对象，包含请求相关信息
    /// * `mm` - 模型管理器，持有数据库连接池等资源
    /// * `id` - 要获取的任务ID
    /// 
    /// # 返回值
    /// * `Result<Task>` - 成功时返回任务对象，失败时返回错误
    /// 
    /// # 实现说明
    /// 这个方法是对 base::get 通用函数的封装，通过指定具体的泛型参数简化调用：
    /// - `Self` 作为第一个泛型参数，指代 TaskBmc（提供表名）
    /// - `Task` 作为第二个泛型参数，指定返回的实体类型
    /// - 涡轮鱼语法 `::<Self, Task>` 显式指定泛型参数
    /// 
    /// 调用 base::get 时会使用 TaskBmc::TABLE ("task") 构建 SQL 查询
    /// 并将查询结果转换为 Task 类型返回
    pub async fn get(ctc: &Ctx, mm:&ModelManager, id: i64) -> crate::model::Result<Task> {
       // 调用 base 模块中的通用 get 函数，显式指定泛型参数
       // - Self 对应 base::get 中的 MC 参数，指代 TaskBmc
       // - Task 对应 base::get 中的 E 参数，指定返回类型
       // 这样 base::get 函数就能使用 TaskBmc::TABLE 构建查询
       // 并将结果转换为 Task 类型返回
       get::<Self, Task>(ctc, mm, id).await
    }

    /// 获取所有任务列表
    /// 
    /// # 参数
    /// * `_ctx` - 上下文对象，包含请求相关信息
    /// * `mm` - 模型管理器，持有数据库连接池等资源
    /// 
    /// # 返回值
    /// * `Result<Vec<Task>>` - 成功时返回任务列表，失败时返回错误
    /// 
    /// # 实现说明
    /// 这个方法是对 base::list 通用函数的封装，通过指定具体的泛型参数简化调用：
    /// - `Self` 作为第一个泛型参数，指代 TaskBmc（提供表名）
    /// - `_` 作为第二个泛型参数，让编译器自动推导类型（对应 Task）
    /// - 使用 `::<Self, _>` 语法显式指定部分泛型参数，让编译器推导其余部分
    /// 
    /// 调用 base::list 时会使用 TaskBmc::TABLE ("task") 构建 SQL 查询
    /// 并将查询结果转换为 Vec<Task> 类型返回
    pub async fn list(_ctx: &Ctx, mm: &ModelManager) -> crate::model::Result<Vec<Task>> {
        list::<Self, _>(_ctx, mm).await

    }

    /// 更新指定ID的任务
    /// 
    /// # 参数
    /// * `_ctx` - 上下文对象，包含请求相关信息
    /// * `mm` - 模型管理器，持有数据库连接池等资源
    /// * `id` - 要更新的任务ID
    /// * `task_u` - 包含更新字段的任务数据
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功时返回空元组，失败时返回错误
    /// 
    /// # 实现说明
    /// 这个方法是对 base::update 通用函数的封装，通过指定具体的泛型参数简化调用：
    /// - `Self` 作为第一个泛型参数，指代 TaskBmc（提供表名）
    /// - `_` 作为第二个泛型参数，让编译器自动推导类型（对应 TaskForUpdate）
    /// - 使用 `::<Self, _>` 语法显式指定部分泛型参数，让编译器推导其余部分
    /// 
    /// 调用 base::update 时会使用 TaskBmc::TABLE ("task") 构建 SQL 更新语句
    /// 并将 task_u 中的非空字段转换为 SQL 更新语句中的列名和值
    pub async fn update(_ctx: &Ctx, mm: &ModelManager, id: i64, task_u: TaskForUpdate) -> crate::model::Result<()> {
        update::<Self, _>(_ctx, mm, id, task_u).await
    }


    /// 删除指定ID的任务
    /// 
    /// # 参数
    /// * `_ctx` - 上下文对象，包含请求相关信息
    /// * `mm` - 模型管理器，持有数据库连接池等资源
    /// * `id` - 要删除的任务ID
    /// 
    /// # 返回值
    /// * `Result<()>` - 成功时返回空元组，失败时返回错误
    /// 
    /// # 实现说明
    /// 这个方法是对 base::delete 通用函数的封装，通过指定具体的泛型参数简化调用：
    /// - `Self` 作为唯一的泛型参数，指代 TaskBmc（提供表名）
    /// - 使用 `::<Self>` 语法显式指定泛型参数
    /// - 与其他函数不同，delete 只需要一个泛型参数，因为它只执行删除操作
    ///   不需要处理实体数据，所以不需要第二个泛型参数
    /// 
    /// 调用 base::delete 时会使用 TaskBmc::TABLE ("task") 构建 SQL 删除语句
    /// 并根据提供的 id 删除对应的记录
    pub async fn delete(_ctx: &Ctx, mm:&ModelManager, id: i64) -> crate::model::Result<()> {
        delete::<Self>(_ctx, mm, id).await

    }


}

// region: --- Tests
#[cfg(test)]
mod tests {
    #![allow(unused)]
    use std::panic::resume_unwind;
    use serial_test::serial;

    use crate::_dev_utils;

    use super::*;
    // 使用 crate::model::Result 而不是 anyhow::Result
    // use anyhow::Result;

    #[serial]
    #[tokio::test]
    async fn test_create_ok() -> crate::Result<()> {

        // -- Setup & Fixtures
        let mm = crate::_dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_create_ok title";

        // --- Exec 
        let task_c = TaskForCreate {
            title: fx_title.to_string(),
        };
        let id = TaskBmc::create(&ctx, &mm, task_c).await?;

        // --- Check
        // let (title,): (String,) =
        //     sqlx::query_as("SELECT title from task where id = $1")
        //     .bind(id)
        //     .fetch_one(mm.db())
        //     .await?;
        let task = TaskBmc::get(&ctx, &mm, id).await?;
        assert_eq!(task.title, fx_title);

        // --- Clean
        // let count = sqlx::query("DELETE FROM task WHERE id = $1")
        //     .bind(id)
        //     .execute(mm.db())
        //     .await?
        //     .rows_affected(); // rows_affected() 是 SQLx 库中 QueryResult 类型的方法
        //                       // 作用 ：返回 SQL 操作实际影响的行数（类型为 u64 ）
        // assert_eq!(count, 1, "Did not delete 1 row?");
        TaskBmc::delete(&ctx, &mm, id).await?;

        
        Ok(())
    }
    
    #[serial]
    #[tokio::test]
    async fn test_get_error_not_found() -> crate::Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_id = 999999;

        // -- Exec
        let res = TaskBmc::get(&ctx, &mm, fx_id).await;

        // -- Check
        assert!(
            matches!(
                res,
                Err(Error::EntityNotFound { entity: "task", id }) if id == fx_id
            ),
            "EntityNotFound not matching"
        );
        
        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_delete_error_not_found() -> crate::Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_id = 999998;

        // -- Exec
        let res = TaskBmc::delete(&ctx, &mm, fx_id).await;

        // -- Check
        assert!(
            matches!(
                res,
                Err(Error::EntityNotFound { entity: "task", id }) if id == fx_id
            ),
            "EntityNotFound not matching"
        );
        
        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_update_ok() -> crate::Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_update_ok original title";
        let fx_title_new = "test_update_ok updated title";

        // -- Exec
        let task_c = TaskForCreate {
            title: fx_title.to_string(),
        };
        let id = TaskBmc::create(&ctx, &mm, task_c).await?;
        
        let task_u = TaskForUpdate {
            title: Some(fx_title_new.to_string()),
        };
        TaskBmc::update(&ctx, &mm, id, task_u).await?;

        // -- Check
        let task = TaskBmc::get(&ctx, &mm, id).await?;
        assert_eq!(task.title, fx_title_new);

        // -- Clean
        TaskBmc::delete(&ctx, &mm, id).await?;
        
        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_update_error_not_found() -> crate::Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_id = 999997;
        let fx_title_new = "test_update_error_not_found title";

        // -- Exec
        let task_u = TaskForUpdate {
            title: Some(fx_title_new.to_string()),
        };
        let res = TaskBmc::update(&ctx, &mm, fx_id, task_u).await;

        // -- Check
        assert!(
            matches!(
                res,
                Err(Error::EntityNotFound { entity: "task", id }) if id == fx_id
            ),
            "EntityNotFound not matching"
        );
        
        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_list_ok() -> crate::Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_titles = &["test_list_task_01", "test_list_task_02"];

        // -- Exec
        let tasks = _dev_utils::seed_tasks(&mm, &ctx, fx_titles).await?;
        let list_tasks = TaskBmc::list(&ctx, &mm).await?;

        // -- Check
        assert!(list_tasks.len() >= 2, "Should have at least 2 tasks");
        
        // 验证创建的任务在列表中
        for task in &tasks {
            assert!(list_tasks.iter().any(|t| t.id == task.id && t.title == task.title));
        }

        // -- Clean
        for task in tasks {
            TaskBmc::delete(&ctx, &mm, task.id).await?;
        }
        
        Ok(())
    }
}

// endregion: --- Tests
