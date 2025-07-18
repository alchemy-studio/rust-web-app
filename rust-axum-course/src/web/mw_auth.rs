use crate::ctx::Ctx;
use crate::model::ModelController;
use crate::web::AUTH_TOKEN;
use crate::{Error, Result};
use async_trait::async_trait;
use axum::body::Body;
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;
use lazy_regex::regex_captures;
use tower_cookies::{Cookie, Cookies};
use tracing::debug;

/// 要求认证的中间件
/// 
/// 检查请求上下文是否有效，如果无效则返回错误
/// 这个中间件用于保护需要认证的路由
pub async fn mw_require_auth(
	// 从请求扩展中获取上下文结果
	ctx: Result<Ctx>,
	req: Request<Body>,
	next: Next,
) -> Result<Response> {
	
	debug!(" {:<12} - mw_require_auth - {ctx:?}", "MIDDLEWARE");

	// 如果上下文无效，则返回错误，阻止请求继续处理
	ctx?;

	// 上下文有效，继续处理请求
	Ok(next.run(req).await)
}

/// 上下文解析器中间件
/// 
/// 从cookie中提取认证令牌，验证并创建上下文
/// 将上下文结果存储在请求扩展中，供后续中间件和处理函数使用
/// 这个中间件展示了如何在中间件中使用应用状态
pub async fn mw_ctx_resolver(
	// 从请求中提取应用状态
	// 虽然当前实现没有使用应用状态，但保留参数以便未来扩展
	_mc: State<ModelController>,
	// 通过Axum提取器获取已解析的cookies对象
	// Cookies 是通过 Axum 的依赖注入机制 自动传入的
	cookies: Cookies,
	mut req: Request<Body>,
	next: Next,
) -> Result<Response> {
	debug!(" {:<12} - mw_ctx_resolver", "MIDDLEWARE");

	let auth_token = cookies.get(AUTH_TOKEN).map(|c| c.value().to_string());

	// 计算 Result<Ctx>。
	let result_ctx = match auth_token
		.ok_or(Error::AuthFailNoAuthTokenCookie)
		.and_then(parse_token)
	{
		Ok((user_id, _exp, _sign)) => {
			// TODO: Token 组件验证。
			Ok(Ctx::new(user_id))
		}
		Err(e) => Err(e),
	};

	// 如果出现除 NoAuthTokenCookie 之外的错误，则删除 cookie。
	if result_ctx.is_err()
		&& !matches!(result_ctx, Err(Error::AuthFailNoAuthTokenCookie))
	{
		cookies.remove(Cookie::from(AUTH_TOKEN))
	}

	// 将 ctx_result 存储在请求扩展中。
	req.extensions_mut().insert(result_ctx);

	Ok(next.run(req).await)
}

// region:    --- Ctx 提取器
/// 实现FromRequestParts trait，使Ctx可以作为请求提取器使用
/// 
/// 这使得处理函数可以直接接收Ctx参数，而不需要手动从请求扩展中提取
/// 这是Axum中实现自定义提取器的标准方式
#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for Ctx {
	type Rejection = Error;

	/// 从请求部分中提取上下文
	/// 
	/// 从请求扩展中获取上下文结果，如果不存在则返回错误
	/// 这个方法由Axum框架在处理请求时自动调用
	async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
		debug!(" {:<12} - Ctx", "EXTRACTOR");

		// 从请求扩展中获取上下文结果
		// 这个结果是由mw_ctx_resolver中间件设置的
		parts
			.extensions
			.get::<Result<Ctx>>()
			.ok_or(Error::AuthFailCtxNotInRequestExt)?
			.clone()
	}
}

// endregion: --- Ctx 提取器

/// 解析格式为 `user-[user-id].[expiration].[signature]` 的 token
/// 返回 (user_id, expiration, signature)
/// 
/// 这个函数由mw_ctx_resolver中间件调用，用于从认证令牌中提取用户ID
/// 在实际应用中，这里应该包含更复杂的令牌验证逻辑
fn parse_token(token: String) -> Result<(u64, String, String)> {
	let (_whole, user_id, exp, sign) = regex_captures!(
		r#"^user-(\d+)\.(.+)\.(.+)"#, // 字面量正则表达式
		&token
	)
	.ok_or(Error::AuthFailTokenWrongFormat)?;

	let user_id: u64 = user_id
		.parse()
		.map_err(|_| Error::AuthFailTokenWrongFormat)?;

	Ok((user_id, exp.to_string(), sign.to_string()))
}
