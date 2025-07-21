use crate::ctx::Ctx;
use crate::model::ticket::{Ticket, TicketBmc, TicketForCreate};
use crate::model::ModelManager;
use crate::Result;
use axum::extract::{Path, State};
use axum::routing::{delete, post};
use axum::{Json, Router};
use tracing::debug;

/// 创建票据相关的路由
/// 
/// 接收ModelManager作为参数，并通过with_state方法将其设置为应用状态
/// 这使得所有路由处理函数都可以通过State提取器访问ModelManager
pub fn routes(mm: ModelManager) -> Router {
	Router::new()
		// 为 /tickets 路径配置多个HTTP方法处理函数：
		// - POST方法：当客户端发送POST请求到/tickets路径时，调用create_ticket函数处理创建票据
		// - GET方法：当客户端发送GET请求到/tickets路径时，调用list_tickets函数处理获取票据列表
		// 这是Axum框架的链式API设计，允许在同一路径上为不同HTTP方法配置不同的处理函数
		.route("/tickets", post(create_ticket).get(list_tickets))
		.route("/tickets/:id", delete(delete_ticket))
		// with_state方法将ModelManager设置为应用状态
		// 这是Axum中共享应用状态的关键步骤
		.with_state(mm)
}

// region:    --- REST 处理器
/// 创建票据的处理函数
/// 
/// 使用State提取器获取ModelManager应用状态
/// 使用Ctx提取器获取请求上下文
/// 使用Json提取器解析请求体
async fn create_ticket(
	// State提取器从请求中提取应用状态
	// 这是访问共享ModelManager的标准方式
	State(mm): State<ModelManager>,
	// Ctx提取器从请求扩展中提取上下文
	ctx: Ctx,
	// Json提取器解析请求体为TicketForCreate结构体
	Json(ticket_fc): Json<TicketForCreate>,
) -> Result<Json<Ticket>> {
	debug!(" {:<12} - create_ticket", "HANDLER");

	let ticket = TicketBmc::create(ctx, &mm, ticket_fc).await?;

	Ok(Json(ticket))
}

/// 列出所有票据的处理函数
/// 
/// 使用State提取器获取ModelManager应用状态
/// 使用Ctx提取器获取请求上下文
async fn list_tickets(
	// State提取器从请求中提取应用状态
	State(mm): State<ModelManager>,
	// Ctx提取器从请求扩展中提取上下文
	ctx: Ctx,
) -> Result<Json<Vec<Ticket>>> {
	debug!(" {:<12} - list_tickets", "HANDLER");

	let tickets = TicketBmc::list(ctx, &mm).await?;

	Ok(Json(tickets))
}

/// 删除指定ID票据的处理函数
/// 
/// 使用State提取器获取ModelManager应用状态
/// 使用Ctx提取器获取请求上下文
/// 使用Path提取器获取URL路径参数
async fn delete_ticket(
	// State提取器从请求中提取应用状态
	State(mm): State<ModelManager>,
	// Ctx提取器从请求扩展中提取上下文
	ctx: Ctx,
	// Path提取器从URL路径中提取ID参数
	Path(id): Path<i64>,
) -> Result<Json<Ticket>> {
	debug!("{:<12} - delete_ticket", "HANDLER");

	let ticket = TicketBmc::delete(ctx, &mm, id).await?;

	Ok(Json(ticket))
}
// endregion: --- REST 处理器
