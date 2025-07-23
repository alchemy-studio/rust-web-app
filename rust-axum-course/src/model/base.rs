use crate::ctx::Ctx;
use crate::model::ModelManager;
use crate::model::{Error, Result};
use sqlx::FromRow;
use sqlx::postgres::PgRow;

/// 数据库模型控制器（Database Business Model Controller）trait
/// 
/// 这个 trait 定义了数据库模型控制器的基本要求
/// 实现此 trait 的类型需要提供表名常量，用于构建 SQL 查询
/// 
/// # 设计说明
/// - 这是一个标记 trait，用于在泛型函数中约束类型
/// - 通过将表名定义为常量，避免了硬编码表名，提高了代码的可维护性
/// - 在泛型函数中使用此 trait 可以实现对多种实体类型的统一操作
pub trait DbBmc {
    /// 数据库表名常量
    /// 实现此 trait 的类型必须提供对应的表名
    /// 例如：TaskBmc 实现时提供 "task" 作为表名
    const TABLE: &'static str;
}

/// 通用数据库获取函数，用于根据ID获取实体数据
/// 
/// # 类型参数
/// * `MC` - 模型控制器类型，必须实现 `DbBmc` trait，提供表名等元数据
/// * `E` - 返回的实体类型，必须能从PostgreSQL查询结果行构建
/// 
/// # 参数
/// * `_ctx` - 上下文对象，包含请求相关信息（如用户认证）
/// * `mm` - 模型管理器，持有数据库连接池等资源
/// * `id` - 要获取的实体ID
/// 
/// # 返回值
/// * `Result<E>` - 成功时返回实体对象，失败时返回错误
pub async fn get<MC, E>(_ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<E> 
where
    // MC 必须实现 DbBmc trait，这样才能访问 MC::TABLE 常量
    // 在 TaskBmc::get 调用时，MC 被指定为 Self（即 TaskBmc）
    MC: DbBmc,
    // `for<'r>` 是高阶生命周期语法（Higher-Ranked Trait Bounds）
    // 表示对于任何生命周期 'r，类型 E 都必须实现 FromRow<'r, PgRow> trait
    // 这允许从数据库查询结果行直接构建类型 E 的实例
    // 可以通过 #[derive(sqlx::FromRow)] 或手动实现此trait
    // 在 TaskBmc::get 调用时，E 被指定为 Task
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
{
       let db = mm.db();

       // 构建 SQL 查询语句，使用 MC::TABLE 作为表名
       // 这里的 MC::TABLE 会根据泛型参数的具体类型而变化
       // 例如：当 MC 是 TaskBmc 时，MC::TABLE 就是 "task"
       let sql = format!("SELECT * FROM {} WHERE id = $1", MC::TABLE);
       let entity: E = sqlx::query_as(&sql)
           .bind(id)
           .fetch_optional(db)
           .await?
           .ok_or(Error::EntityNotFound {entity: MC::TABLE, id})?;


        Ok(entity)
}
