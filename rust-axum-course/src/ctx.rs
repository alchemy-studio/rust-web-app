#[derive(Clone, Debug)]
pub struct Ctx {
	user_id: u64,
}

// 构造函数。
impl Ctx {
	pub fn new(user_id: u64) -> Self {
		Self { user_id }
	}
}

// 属性访问器。
impl Ctx {
	pub fn user_id(&self) -> u64 {
		self.user_id
	}
}
