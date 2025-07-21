use crate::Error;

/// Ctx（上下文）结构体用于在请求处理过程中传递用户信息
/// 
/// 在Axum应用中，上下文与应用状态配合使用，提供认证和授权功能
/// 上下文由中间件创建并存储在请求扩展中，然后由处理函数通过提取器获取
#[derive(Clone, Debug)]
pub struct Ctx {
	/// 用户ID，用于标识当前请求的用户
	user_id: u64,
}

// 构造函数。
impl Ctx {

    pub fn root_ctx() -> Self {
		Self { user_id: 0 }
    }


	/// 创建一个新的上下文实例
	/// 
	/// 由认证中间件调用，用于在成功认证后创建上下文
	/// 参数user_id是已认证用户的ID
	pub fn new(user_id: u64) -> Result<Self, Error> {
		if user_id == 0 {
            Err(Error::CtxCannotNewRootCtx)
        }
        else {
            Ok(Self {user_id})
        }
	}
}

// 属性访问器。
impl Ctx {
	/// 获取上下文中的用户ID
	/// 
	/// 由模型控制器和处理函数调用，用于获取当前请求的用户ID
	/// 这个方法在执行需要用户身份的操作时非常有用
	pub fn user_id(&self) -> u64 {
		self.user_id
	}
}
