//! 简化的模型层
//! (带有模拟存储层)

use crate::ctx::Ctx;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// region:    --- Ticket 类型
#[derive(Clone, Debug, Serialize)]
pub struct Ticket {
	pub id: u64,
	pub cid: u64, // 创建者用户ID
	pub title: String,
}

#[derive(Deserialize)]
pub struct TicketForCreate {
	pub title: String,
}
// endregion: --- Ticket 类型

// region:    --- 模型控制器
/// ModelController 是应用的核心状态管理器
/// 它使用 Arc<Mutex<...>> 包装数据存储，确保线程安全
/// 在 Axum 中，这个结构体将作为应用状态在不同处理器间共享
#[derive(Clone)]
pub struct ModelController {
	/// 使用 Arc<Mutex<...>> 包装票据存储，确保线程安全
	/// 这允许多个处理器并发访问和修改数据
	tickets_store: Arc<Mutex<Vec<Option<Ticket>>>>,
}

// 构造函数
impl ModelController {
	/// 创建一个新的 ModelController 实例
	/// 这个函数在应用启动时被调用，初始化应用状态
	/// 返回值被包装在 Result 中，允许未来扩展为处理初始化错误
	pub async fn new() -> Result<Self> {
		Ok(Self {
			tickets_store: Arc::default(),
		})
	}
}

// CRUD 实现
impl ModelController {
	/// 创建新票据
	/// 
	/// 接收上下文(ctx)和创建票据的数据(ticket_fc)
	/// 上下文包含用户ID，用于标识票据创建者
	/// 这个方法展示了如何在处理函数中使用应用状态和上下文
	pub async fn create_ticket(
		&self,
		ctx: Ctx,
		ticket_fc: TicketForCreate,
	) -> Result<Ticket> {
		let mut store = self.tickets_store.lock().unwrap();

		let id = store.len() as u64;
		let ticket = Ticket {
			id,
			cid: ctx.user_id(),
			title: ticket_fc.title,
		};
		store.push(Some(ticket.clone()));

		Ok(ticket)
	}

	/// 列出所有票据
	/// 
	/// 接收上下文(ctx)用于授权检查
	/// 返回所有非空票据的列表
	/// 这个方法展示了如何在只读操作中使用应用状态
	pub async fn list_tickets(&self, _ctx: Ctx) -> Result<Vec<Ticket>> {
		let store = self.tickets_store.lock().unwrap();

		let tickets = store.iter().filter_map(|t| t.clone()).collect();

		Ok(tickets)
	}

	/// 删除指定ID的票据
	/// 
	/// 接收上下文(ctx)用于授权检查和票据ID
	/// 如果找到票据则返回被删除的票据，否则返回错误
	/// 这个方法展示了如何在修改操作中使用应用状态并处理错误
	pub async fn delete_ticket(&self, _ctx: Ctx, id: u64) -> Result<Ticket> {
		let mut store = self.tickets_store.lock().unwrap();

		let ticket = store.get_mut(id as usize).and_then(|t| t.take());

		ticket.ok_or(Error::TicketDeleteFailIdNotFound { id })
	}
}

// endregion: --- 模型控制器
