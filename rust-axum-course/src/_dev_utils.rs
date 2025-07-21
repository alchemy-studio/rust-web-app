pub mod dev_db;

use tokio::sync::OnceCell;
use tracing::info;
use crate::model::ModelManager;
use crate::model::ticket::{TicketBmc, TicketForCreate};
use crate::ctx::Ctx;

/// 初始化本地开发环境。
/// (用于早期开发，将从 main() 调用)
pub async fn init_dev() {
    static INIT: OnceCell<()> = OnceCell::const_new();

    println!("DEBUG: About to initialize dev environment"); // 添加 println! 确保能看到
    
    INIT.get_or_init(|| async {
        info!("{:<12} - init_dev_all()", "FOR-DEV-ONLY");
        println!("DEBUG: Inside init_dev_all"); // 添加调试信息
        
        dev_db::init_dev_db().await.unwrap();
    })
    .await;
    
    println!("DEBUG: Dev environment initialization completed");
}

/// Initialize test environment.
pub async fn init_test() -> ModelManager {
    
    static INIT: OnceCell<ModelManager> = OnceCell::const_new();

    let mm = INIT
        .get_or_init(|| async { 
            init_dev().await;
            ModelManager::new().await.unwrap()
        })
        .await;

    mm.clone()
}

/// Seed tickets for testing.
pub async fn seed_tickets(
    mm: &ModelManager,
    ctx: &Ctx,
    titles: &[&str],
) -> crate::Result<Vec<crate::model::ticket::Ticket>> {
    let mut tickets = Vec::new();

    for title in titles {
        let ticket_fc = TicketForCreate {
            title: title.to_string(),
        };
        let ticket = TicketBmc::create(ctx.clone(), mm, ticket_fc).await?;
        tickets.push(ticket);
    }

    Ok(tickets)
}
