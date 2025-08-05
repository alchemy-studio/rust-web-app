use crate::{web, Error, Result};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use tower_cookies::{Cookie, Cookies};
use tracing::debug;

/// 创建登录相关的路由
/// 
/// 这个函数不需要应用状态，因为登录处理不依赖于ModelController
/// 登录成功后会设置认证cookie，供上下文解析器中间件使用
pub fn routes() -> Router {
	Router::new().route("/api/login", post(api_login_handler))
}

/// 处理登录请求的函数
/// 
/// 验证用户凭据，如果有效则设置认证cookie
/// 这个函数展示了如何在不使用应用状态的情况下处理认证
async fn api_login_handler(
	// 从请求中提取cookies，用于设置认证cookie
	cookies: Cookies,
	// 从请求体中提取登录信息
	payload: Json<LoginPayload>,
) -> Result<Json<Value>> {
	debug!(" {:<12} - api_login_handler", "HANDLER");

	// TODO: 实现真实的数据库/认证逻辑。
	if payload.username != "demo1" || payload.pwd != "welcome" {
		return Err(Error::LoginFail);
	}

	// FIXME: 实现真实的认证令牌生成/签名。
	// 创建认证cookie，包含用户ID、过期时间和签名
	// 这个cookie将被上下文解析器中间件用于创建上下文
	// --- Demo
	// let mut cookie = Cookie::new(web::AUTH_TOKEN, "user-1.exp.sign");
	// // 设置为HTTP-only，防止客户端JavaScript访问
	// cookie.set_http_only(true);
	// // 设置cookie路径为根路径，使其对所有请求可用
	// cookie.set_path("/");
	// // 添加cookie到响应
	// cookies.add(cookie);
	// --- Release
	web::set_token_cookie(&cookies, &payload.username, "demo-salt")?;

	// 创建成功响应体。
	let body = Json(json!({
		"result": {
			"success": true
		}
	}));

	Ok(body)
}

/// 登录请求的负载结构体
/// 
/// 用于从JSON请求体中提取用户名和密码
#[derive(Debug, Deserialize)]
struct LoginPayload {
	/// 用户名
	username: String,
	/// 密码
	pwd: String,
}
