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

/// 创建测试环境专用的数据库连接池
/// 
/// # 返回
/// * `Result<Db>` - 成功返回数据库连接池，失败返回应用错误
///
/// # 特点
/// * 使用10个连接 - 适合测试环境的并发需求
/// * 从环境配置获取连接URL
/// * 专门为测试设计，避免连接池耗尽
pub async fn new_db_pool_for_test() -> Result<Db> {
    use std::time::Duration;
    
    PgPoolOptions::new()
        .max_connections(50) // 共享模式需要更多连接
        .acquire_timeout(Duration::from_secs(60)) // 更长的超时时间
        .idle_timeout(Duration::from_secs(300)) // 空闲连接超时
        .max_lifetime(Duration::from_secs(1800)) // 连接最大生命周期
        .connect(&config().DB_URL) // 从应用配置获取数据库URL
        .await
        .map_err(|ex| Error::StoreFailToCreatePool(ex.to_string())) // 转换为应用的错误类型
}