use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use tracing::debug;

/// 应用的Result类型，用于简化错误处理
/// 
/// 在整个应用中使用这个类型，可以统一错误处理方式
/// 这对于处理应用状态和上下文相关的错误特别有用
pub type Result<T> = core::result::Result<T, Error>;

/// 应用的错误枚举
/// 
/// 包含所有可能的错误类型，包括认证、配置和模型错误
/// 这些错误可能在处理应用状态和上下文时发生
#[derive(Clone, Debug, Serialize, strum_macros::AsRefStr)]
#[serde(tag = "type", content = "data")]
pub enum Error {
	/// 登录失败错误，当用户名或密码不正确时发生
	LoginFail,

	// -- 认证错误。
	/// 没有认证令牌cookie错误，当请求中没有认证cookie时发生
	AuthFailNoAuthTokenCookie,
	/// 令牌格式错误，当认证令牌格式不正确时发生
	AuthFailTokenWrongFormat,
	/// 上下文不在请求扩展中错误，当中间件没有正确设置上下文时发生
	AuthFailCtxNotInRequestExt,
	/// 不能创建根上下文错误，当尝试用user_id=0创建上下文时发生
	CtxCannotNewRootCtx,

	// -- 配置
	/// 缺少环境变量错误，当必要的环境变量未设置时发生
	ConfigMissingEnv(&'static str),
	ConfigWrongFormat(&'static str),

	// -- 模型错误。
	/// 票据删除失败错误，当尝试删除不存在的票据时发生
	/// 这个错误与应用状态直接相关，因为它涉及到数据存储操作
	TicketDeleteFailIdNotFound { id: i64 },

	/// Model layer error
	Model(crate::model::Error),
	/// Crypt layer error
	Crypt(crate::crypt::Error),
}

// region:    --- 错误样板代码
impl core::fmt::Display for Error {
	fn fmt(
		&self,
		fmt: &mut core::fmt::Formatter,
	) -> core::result::Result<(), core::fmt::Error> {
		write!(fmt, "{self:?}")
	}
}

impl std::error::Error for Error {}

// region: --- Error Conversions

impl From<crate::model::Error> for Error {
	fn from(val: crate::model::Error) -> Self {
		Self::Model(val)
	}
}

impl From<crate::crypt::Error> for Error {
	fn from(val: crate::crypt::Error) -> Self {
		Self::Crypt(val)
	}
}

// endregion: --- Error Conversions
// endregion: --- 错误样板代码

/// 实现IntoResponse trait，使Error可以直接转换为HTTP响应
/// 
/// 这使得处理函数可以直接返回Error，而不需要手动构建错误响应
/// 这简化了错误处理，特别是在处理应用状态和上下文相关的错误时
impl IntoResponse for Error {
	fn into_response(self) -> Response {
		debug!(" {:<12} - {self:?}", "INTO_RES");

		// 创建一个占位符 Axum 响应。
		// 实际的状态码和错误信息将由响应映射器设置
		let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response();

		// 将错误插入到响应扩展中。
		// 这允许响应映射器访问错误信息
		response.extensions_mut().insert(self);

		response
	}
}

impl Error {
	/// 将内部错误映射为HTTP状态码和客户端错误类型
	/// 
	/// 这个方法由响应映射器调用，用于构建客户端友好的错误响应
	/// 它处理各种错误类型，包括应用状态和上下文相关的错误
	pub fn client_status_and_error(&self) -> (StatusCode, ClientError) {
		#[allow(unreachable_patterns)]
		match self {
			// 登录失败映射为FORBIDDEN和LOGIN_FAIL
			Self::LoginFail => (StatusCode::FORBIDDEN, ClientError::LOGIN_FAIL),

			// -- 认证。
			// 所有认证错误映射为FORBIDDEN和NO_AUTH
			// 这些错误与上下文直接相关
			Self::AuthFailNoAuthTokenCookie
			| Self::AuthFailTokenWrongFormat
			| Self::AuthFailCtxNotInRequestExt
			| Self::CtxCannotNewRootCtx => {
				(StatusCode::FORBIDDEN, ClientError::NO_AUTH)
			}

			// -- 模型。
			// 票据删除失败映射为BAD_REQUEST和INVALID_PARAMS
			// 这个错误与应用状态直接相关
			Self::TicketDeleteFailIdNotFound { .. } => {
				(StatusCode::BAD_REQUEST, ClientError::INVALID_PARAMS)
			}

			// Model layer errors
			Self::Model(_) => {
				(StatusCode::INTERNAL_SERVER_ERROR, ClientError::SERVICE_ERROR)
			}

			// -- 回退。
			// 其他所有错误映射为INTERNAL_SERVER_ERROR和SERVICE_ERROR
			_ => (
				StatusCode::INTERNAL_SERVER_ERROR,
				ClientError::SERVICE_ERROR,
			),
		}
	}
}

/// 客户端错误枚举
/// 
/// 定义了可以返回给客户端的错误类型
/// 这些错误类型比内部错误更简单，更适合客户端处理
#[derive(Debug, strum_macros::AsRefStr)]
#[allow(non_camel_case_types)]
pub enum ClientError {
	/// 登录失败错误
	LOGIN_FAIL,
	/// 没有认证错误
	NO_AUTH,
	/// 无效参数错误
	INVALID_PARAMS,
	/// 服务错误
	SERVICE_ERROR,
}
