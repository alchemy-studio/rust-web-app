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
#[derive(Clone)]
pub struct ModelController {
	tickets_store: Arc<Mutex<Vec<Option<Ticket>>>>,
}

// 构造函数
impl ModelController {
	pub async fn new() -> Result<Self> {
		Ok(Self {
			tickets_store: Arc::default(),
		})
	}
}

// CRUD 实现
impl ModelController {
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

	pub async fn list_tickets(&self, _ctx: Ctx) -> Result<Vec<Ticket>> {
		let store = self.tickets_store.lock().unwrap();

		let tickets = store.iter().filter_map(|t| t.clone()).collect();

		Ok(tickets)
	}

	pub async fn delete_ticket(&self, _ctx: Ctx, id: u64) -> Result<Ticket> {
		let mut store = self.tickets_store.lock().unwrap();

		let ticket = store.get_mut(id as usize).and_then(|t| t.take());

		ticket.ok_or(Error::TicketDeleteFailIdNotFound { id })
	}
}

// endregion: --- 模型控制器
