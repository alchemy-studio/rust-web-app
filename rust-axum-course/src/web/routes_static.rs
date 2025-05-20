use axum::handler::HandlerWithoutStateExt;
pub use config::config;

// const WEB_FOLDER: &str = "web-folder";

// Nodte:: Here we just return a MethodRouter rather than a full Router
//         since ServeDir is a serice.
pub fn serve_dir() -> MethodRouter {
    async fn handle_404() -> (StatusCode, &'static str) {
        (StatusCode::NOT_FOUND, "Resouce not found.")
    }

    any_service(
        // ServeDir::new(WEB_FOLDER).not_found_service(handle_404.into_service()),
        ServeDir::new(&config().WEB_FOLDER).not_found_service(handle_404.into_service()),
    )

}