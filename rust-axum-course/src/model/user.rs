use crate::ctx::Ctx;
use crate::model::base::{self, DbBmc};
use crate::model::ModelManager;
use crate::model::{Error, Result};
use serde::{Deserialize, Serialize};
use sqlb::{Fields, HasFields};
use sqlx::postgres::PgRow;
use sqlx::FromRow;
use uuid::Uuid;

/// 基础用户结构体
/// 
/// 用途: 用于一般的用户数据展示和API响应
/// 特点: 只包含基本的公开信息，实现了Serialize用于JSON序列化
#[derive(Clone, Fields, FromRow, Debug, Serialize)]
pub struct User {
    pub id: i64,
    pub username: String,
}

/// 用户创建结构体
/// 
/// 用途: 接收来自客户端的用户创建请求
/// 特点: 包含明文密码，实现了Deserialize用于接收JSON数据
/// 使用场景: UserBmc::create方法的参数
#[derive(Deserialize)]
pub struct UserForCreate {
    pub username: String,
    pub pwd_clear: String,
}

/// 数据库插入结构体
/// 
/// 用途: 内部使用，用于数据库插入操作
/// 特点: 私有结构体，不包含敏感信息如密码
/// 使用场景: UserBmc::create方法内部实现
#[derive(Fields)]
struct UserForInsert {
    username: String,
}

/// 登录验证结构体
/// 
/// 用途: 用于用户登录验证过程
/// 特点: 包含加密密码和盐值信息，确保登录安全性
#[derive(Clone, FromRow, Fields, Debug)]
pub struct UserForLogin {
    pub id: i64,
    pub username: String,

    // --- pwd and token info
    pub pwd: Option<String>, //encrypted, #_scheme_id_#...
    pub pwd_salt: Uuid,
    pub token_salt: Uuid,
}

/// 认证结构体
/// 
/// 用途: 用于token验证和授权
/// 特点: 只包含token验证所需的最小信息，遵循最小权限原则
#[derive(Clone, FromRow, Fields, Debug)]
pub struct UserForAuth {
    pub id: i64,
    pub username: String,

    // --- token info
    pub token_salt: Uuid,
}

/// 用户相关结构体的标记trait
/// 
/// 设计目的:
/// 1. 泛型约束标记: 用于约束哪些类型可以作为用户相关的数据库查询结果
/// 2. 统一接口: 为所有用户相关结构体提供统一的trait约束，确保它们都具备:
///    - HasFields: 支持字段操作（来自sqlb库）
///    - FromRow<'r, PgRow>: 可以从PostgreSQL行数据转换
///    - Unpin: 支持异步操作
///    - Send: 可以在线程间安全传递
/// 3. 泛型函数支持: 在get和first_by_username方法中使用，实现代码复用和类型安全
/// 
/// 实际效果: 可以用同一个函数查询不同类型的用户数据:
/// - UserBmc::get::<User>() - 获取基础用户信息
/// - UserBmc::get::<UserForLogin>() - 获取登录所需信息
/// - UserBmc::get::<UserForAuth>() - 获取认证所需信息
pub trait UserBy: HasFields + for<'r> FromRow<'r, PgRow> + Unpin + Send {}

impl UserBy for User {}
impl UserBy for UserForLogin {}
impl UserBy for UserForAuth {}

/// 用户业务模型控制器(Business Model Controller)
/// 
/// 设计模式说明:
/// - 遵循DTO(数据传输对象)模式和最小权限原则
/// - 每个结构体都有特定用途，提供安全性、性能和类型安全的优势:
///   * 安全性: 不同场景暴露不同字段，避免敏感信息泄露
///   * 性能: 只查询和传输必要的字段
///   * 类型安全: 编译时确保数据结构的正确使用
///   * 可维护性: 职责分离，便于后续修改
pub struct UserBmc;

impl DbBmc for UserBmc {
    const TABLE: &'static str = "user";
}

impl UserBmc {
    pub async fn get<E>(ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<E>
    where 
        E: UserBy,
    {
        base::get::<Self, _>(ctx, mm, id).await
    }

    pub async fn first_by_username<E>(
        _ctx: &Ctx,
        mm: &ModelManager,
        username: &str,
    ) -> Result<Option<E>>
    where 
        E: UserBy,
    {
        let db = mm.db();

        let user = sqlb::select()
            .table(Self::TABLE)
            .and_where("username", "=", username)
            .fetch_optional::<_, E>(db)
            .await?;

        Ok(user)

    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::_dev_utils;
    use anyhow::Context;
    use serial_test::serial;
    use anyhow::Result;

    #[serial]
    #[tokio::test]
    async fn test_first_ok_demo1() -> Result<()>
    {
        // --- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_username = "demo1";

        /// -- Exec 
        let user: User = UserBmc::first_by_username(&ctx, &mm, fx_username)
            .await?
            .context("Should have user 'demo1'")?;

        // --- Check
        assert_eq!(user.username, fx_username);

        Ok(())
    }

    
}




