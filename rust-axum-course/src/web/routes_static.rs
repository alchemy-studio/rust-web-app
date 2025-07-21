use axum::handler::HandlerWithoutStateExt;
use axum::http::StatusCode;
use axum::routing::{any_service, MethodRouter};
use tower_http::services::ServeDir;
pub use crate::config::config;

// const WEB_FOLDER: &str = "web-folder";

// 注意:: 这里我们只返回一个 MethodRouter 而不是完整的 Router
//        因为 ServeDir 是一个服务。
pub fn serve_dir() -> MethodRouter {
    async fn handle_404() -> (StatusCode, &'static str) {
        (StatusCode::NOT_FOUND, "资源未找到。")
    }

    any_service(
        // ServeDir::new(WEB_FOLDER).not_found_service(handle_404.into_service()),
        ServeDir::new(&config().WEB_FOLDER).not_found_service(handle_404.into_service()),
    )

}