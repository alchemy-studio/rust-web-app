use crate::ctx::Ctx;
use crate::model::{ModelController, Ticket, TicketForCreate};
use crate::Result;
use axum::extract::{Path, State};
use axum::routing::{delete, post};
use axum::{Json, Router};
use tracing::debug;

/// 创建票据相关的路由
/// 
/// 接收ModelController作为参数，并通过with_state方法将其设置为应用状态
/// 这使得所有路由处理函数都可以通过State提取器访问ModelController
pub fn routes(mc: ModelController) -> Router {
	Router::new()
		.route("/tickets", post(create_ticket).get(list_tickets))
		.route("/tickets/:id", delete(delete_ticket))
		// with_state方法将ModelController设置为应用状态
		// 这是Axum中共享应用状态的关键步骤
		.with_state(mc)
}

// region:    --- REST 处理器
/// 创建票据的处理函数
/// 
/// 使用State提取器获取ModelController应用状态
/// 使用Ctx提取器获取请求上下文
/// 使用Json提取器解析请求体
async fn create_ticket(
	// State提取器从请求中提取应用状态
	// 这是访问共享ModelController的标准方式
	State(mc): State<ModelController>,
	// Ctx提取器从请求扩展中提取上下文
	ctx: Ctx,
	// Json提取器解析请求体为TicketForCreate结构体
	Json(ticket_fc): Json<TicketForCreate>,
) -> Result<Json<Ticket>> {
	debug!(" {:<12} - create_ticket", "HANDLER");

	let ticket = mc.create_ticket(ctx, ticket_fc).await?;

	Ok(Json(ticket))
}

/// 列出所有票据的处理函数
/// 
/// 使用State提取器获取ModelController应用状态
/// 使用Ctx提取器获取请求上下文
async fn list_tickets(
	// State提取器从请求中提取应用状态
	State(mc): State<ModelController>,
	// Ctx提取器从请求扩展中提取上下文
	ctx: Ctx,
) -> Result<Json<Vec<Ticket>>> {
	debug!(" {:<12} - list_tickets", "HANDLER");

	let tickets = mc.list_tickets(ctx).await?;

	Ok(Json(tickets))
}

/// 删除指定ID票据的处理函数
/// 
/// 使用State提取器获取ModelController应用状态
/// 使用Ctx提取器获取请求上下文
/// 使用Path提取器获取URL路径参数
async fn delete_ticket(
	// State提取器从请求中提取应用状态
	State(mc): State<ModelController>,
	// Ctx提取器从请求扩展中提取上下文
	ctx: Ctx,
	// Path提取器从URL路径中提取ID参数
	Path(id): Path<u64>,
) -> Result<Json<Ticket>> {
	debug!("{:<12} - delete_ticket", "HANDLER");

	let ticket = mc.delete_ticket(ctx, id).await?;

	Ok(Json(ticket))
}
// endregion: --- REST 处理器
