use crate::config;
use crate::model::{Error, Result};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres};

pub type Db = Pool<Postgres>;

/// 创建应用正常运行时使用的主数据库连接池
/// 
/// # 返回
/// * `Result<Db>` - 成功返回数据库连接池，失败返回应用错误
///
/// # 特点
/// * 使用5个连接 - 适合处理应用的并发请求
/// * 从环境配置获取连接URL
/// * 持久性质 - 伴随整个应用生命周期
/// * 使用应用的错误处理机制
pub async fn new_db_pool() -> Result<Db> {
    PgPoolOptions::new()
        .max_connections(5) // 应用运行时使用更多连接以支持并发
        .connect(&config().DB_URL) // 从应用配置获取数据库URL
        .await
        .map_err(|ex| Error::StoreFailToCreatePool(ex.to_string())) // 转换为应用的错误类型
}