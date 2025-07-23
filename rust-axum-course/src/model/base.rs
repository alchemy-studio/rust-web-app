use crate::ctx::Ctx;
use crate::model::ModelManager;
use crate::model::{Error, Result};
use sqlx::FromRow;
use sqlx::postgres::PgRow;
use sqlb::SqlBuilder;
use sqlb::HasFields;
use tracing::field::FieldSet;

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

pub async fn create<MC, E>(_ctx: &Ctx, mm: &ModelManager, data: E) -> Result<i64>
where
    MC: DbBmc,
    E: HasFields,
{
    let db = mm.db();

    // 调用 HasFields trait 的 not_none_fields() 方法获取非空字段列表
    // 该方法会消费 self (data) 并返回 Vec<Field<'a>> 类型的字段集合
    // 每个 Field 包含字段名(name)和值(value)，只返回非 None 的字段
    let fields = data.not_none_fields();
    
    // 使用 sqlb 构建器创建 SQL INSERT 语句
    let (id,) = sqlb::insert()
        .table(MC::TABLE)  // 设置表名
        .data(fields)      // 设置要插入的数据字段列表
                           // fields 会被转换为 SQL 插入语句中的列名和值对
        .returning(&["id"]) // 指定插入后要返回的列
        .fetch_one::<_, (i64,)>(db) // 执行 SQL 并获取返回的单行结果
        .await?;           // 等待异步操作完成并处理可能的错误
    
    Ok(id)
}

pub async fn get<MC, E>(_ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<E> 
where
    MC: DbBmc,
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
    E: HasFields,
{
       let db = mm.db();

       //let sql = format!("SELECT id, title, description FROM {} WHERE id = $1", MC::TABLE);
       let entity: E = sqlb::select()
           .table(MC::TABLE) 
           .columns(E::field_names())
           .and_where("id", "=", id)
           .fetch_optional(db)
           .await?
           .ok_or(Error::EntityNotFound {entity: MC::TABLE, id})?;

        Ok(entity)
}

pub async fn list<MC, E>(_ctx: &Ctx, mm: &ModelManager) -> Result<Vec<E>> 
where
    MC: DbBmc,
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
    E: HasFields,
{
       let db = mm.db();

       let entities: Vec<E> = sqlb::select()
           .table(MC::TABLE) 
           .columns(E::field_names())
           .order_by("id")
           .fetch_all(db)
           .await?;

        Ok(entities)
}

pub async fn update<MC, E>(_ctx: &Ctx, mm: &ModelManager, id: i64, data: E) -> Result<()>
where
    MC: DbBmc,
    E: HasFields,
{
    let db = mm.db();

    // 调用 HasFields trait 的 not_none_fields() 方法获取非空字段列表
    // 该方法会消费 self (data) 并返回 Vec<Field<'a>> 类型的字段集合
    // 每个 Field 包含字段名(name)和值(value)，只返回非 None 的字段
    let fields = data.not_none_fields();
    
    // 使用 sqlb 构建器创建 SQL INSERT 语句
    let count = sqlb::update()
        .table(MC::TABLE)  // 设置表名
        .and_where("id", "=", id)
        .data(fields)      // 设置要插入的数据字段列表
                           // fields 会被转换为 SQL 插入语句中的列名和值对
        .exec(db) // 执行 SQL 并获取返回的单行结果
        .await?;           // 等待异步操作完成并处理可能的错误
    
    if count == 0 {
        Err(Error::EntityNotFound { entity: MC::TABLE, id })
    } else {
        Ok(())
    }
}

pub async fn delete<MC>(_ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<()>
where
    MC: DbBmc,
{
    let db = mm.db();

    let count = sqlb::delete()
    .table(MC::TABLE)
    .and_where("id", "=", id)
    .exec(db)
    .await?;

    if count == 0 {
        Err(Error::EntityNotFound { entity: MC::TABLE, id })
    } else {
        Ok(())
    }

}