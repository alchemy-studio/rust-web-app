pub use self::error::{Error, Result};
pub use config::config;

use crate::ctx::Ctx;
use crate::log::log_request;
use crate::model::ModelManager;
use axum::extract::{Path, Query};
use axum::http::{Method, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, get_service};
use axum::{middleware, Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tower_cookies::CookieManagerLayer;
use tower_http::services::ServeDir;
use uuid::Uuid;

use tracing_subscriber::EnvFilter;
use tracing::info;
use tracing::debug;

mod config;
mod crypt;
mod ctx;
mod error;
mod log;
#[path = "model.rs"]
mod model;
mod web;
mod utils;

// #[cfg(test)] // 在早期开发期间注释掉。
pub mod _dev_utils;

#[tokio::main]
async fn main() -> Result<()> {
	// 配置和初始化日志系统
	tracing_subscriber::fmt() // 创建一个格式化的日志订阅器，用于处理和格式化日志输出
		.without_time() // 禁用日志中的时间戳显示，用于早期本地开发，生产环境通常需要时间戳
		.with_target(false) // 禁用日志中的目标(target)信息显示，目标通常是生成日志的模块路径
		.with_env_filter(
			// 设置环境过滤器，用于控制哪些日志会被显示
			EnvFilter::try_from_default_env() // 尝试从环境变量(通常是RUST_LOG)获取日志级别配置
				.unwrap_or_else(|_| EnvFilter::new("info")) // 如果环境变量未设置或无效，则默认使用info级别的日志
		)
		.init(); // 初始化日志系统，使配置生效

	// -- 仅用于开发
	_dev_utils::init_dev().await;

	// 初始化 ModelManager。
	// 创建应用状态，这个状态将在所有路由处理器之间共享
	// ModelManager 包含应用的核心数据和业务逻辑
	let mm = ModelManager::new().await?;

	// 将应用状态(mm)传递给票据路由
	// 通过clone()创建Arc的新引用，允许多个组件共享同一状态
	// 这是Axum中共享应用状态的标准模式
	let routes_apis = web::routes_tickets::routes(mm.clone())
		.route_layer(middleware::from_fn(web::mw_auth::mw_require_auth));

	let routes_all = Router::new()
		.merge(routes_hello())
		.merge(web::routes_login::routes())
		.nest("/api", routes_apis)
		.layer(middleware::map_response(main_response_mapper))
		// 将应用状态(mm)传递给上下文解析器中间件
		// 中间件可以访问应用状态来执行认证和授权
		// from_fn_with_state允许中间件访问应用状态
		.layer(middleware::from_fn_with_state(
			mm.clone(),
			web::mw_auth::mw_ctx_resolver,
		))
		.layer(CookieManagerLayer::new())
		.fallback_service(routes_static());

	// region:    --- 启动服务器
	let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
	info!("LISTENING on {:?}\n", listener.local_addr());
	axum::serve(listener, routes_all.into_make_service())
		.await
		.unwrap();
	// endregion: --- 启动服务器

	Ok(())
}

async fn main_response_mapper(
	ctx: Option<Ctx>,
	uri: Uri,
	req_method: Method,
	res: Response,
) -> Response {
	debug!(" {:<12} - main_response_mapper", "RES_MAPPER");
	let uuid = Uuid::new_v4();

	// -- 获取最终的响应错误。
	let service_error = res.extensions().get::<Error>();
	let client_status_error = service_error.map(|se| se.client_status_and_error());

	// -- 如果是客户端错误，构建新的响应。
	let error_response =
		client_status_error
			.as_ref()
			.map(|(status_code, client_error)| {
				let client_error_body = json!({
					"error": {
						"type": client_error.as_ref(),
						"req_uuid": uuid.to_string(),
					}
				});

				debug!("client_error_body: {client_error_body}");

				// 从 client_error_body 构建新的响应
				(*status_code, Json(client_error_body)).into_response()
			});

	// 构建并记录服务器日志行。
	let client_error = client_status_error.unzip().1;
	// TODO: 需要处理 log_request 失败的情况（但不应该导致请求失败）
	let _ =
		log_request(uuid, req_method, uri, ctx, service_error, client_error).await;

	debug!("\n");

	error_response.unwrap_or(res)
}

fn routes_static() -> Router {
	Router::new().nest_service("/", get_service(ServeDir::new("web-folder")))
}

// region:    --- Hello 路由
fn routes_hello() -> Router {
	Router::new()
		.route("/hello", get(handler_hello))
		.route("/hello2/:name", get(handler_hello2))
}

#[derive(Debug, Deserialize)]
struct HelloParams {
	name: Option<String>,
}

// 例如，`/hello?name=Jen`
async fn handler_hello(Query(params): Query<HelloParams>) -> impl IntoResponse {
	debug!(" {:<12} - handler_hello - {params:?}", "HANDLER");

	let name = params.name.as_deref().unwrap_or("World!");
	Html(format!("Hello <strong>{name}</strong>"))
}

// 例如，`/hello2/Mike`
async fn handler_hello2(Path(name): Path<String>) -> impl IntoResponse {
	debug!(" {:<12} - handler_hello2 - {name:?}", "HANDLER");

	Html(format!("Hello2 <strong>{name}</strong>"))
}

// endregion: --- Hello 路由
