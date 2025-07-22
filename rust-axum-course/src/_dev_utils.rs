pub mod dev_db;

use tokio::sync::OnceCell;
use tracing::info;
use crate::model::ModelManager;
use crate::model::ticket::{TicketBmc, TicketForCreate};
use crate::model::task::{TaskBmc, TaskForCreate};
use crate::ctx::Ctx;

/// 初始化本地开发环境。
/// (用于早期开发，将从 main() 调用)
pub async fn init_dev() {
    // 使用OnceCell确保开发环境只被初始化一次
    // OnceCell<()>存储单元类型，我们只关心初始化状态而非存储的值
    // 这是并发安全的，即使多个异步任务同时调用init_dev()，初始化代码也只会执行一次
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
    
    // // 共享连接池
    // static INIT: OnceCell<ModelManager> = OnceCell::const_new();
    // let mm = INIT
    //     .get_or_init(|| async { 
    //         init_dev().await;
    //         ModelManager::new_for_test().await.unwrap()
    //     })
    //     .await;
    // mm.clone()

    /////////////////////////////////////////////////////////////
    
    // 为每个测试创建独立的ModelManager实例，避免连接池共享问题
    static INIT: OnceCell<()> = OnceCell::const_new();
    INIT.get_or_init(|| async {
        init_dev().await;
    })
    .await;
    ModelManager::new_for_test().await.unwrap()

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

/// Seed tasks for testing.
pub async fn seed_tasks(
    mm: &ModelManager,
    ctx: &Ctx,
    titles: &[&str],
) -> crate::Result<Vec<crate::model::task::Task>> {
    let mut tasks = Vec::new();

    for title in titles {
        let task_fc = TaskForCreate {
            title: title.to_string(),
        };
        let id = TaskBmc::create(ctx, mm, task_fc).await?;
        let task = TaskBmc::get(ctx, mm, id).await?;
        tasks.push(task);
    }

    Ok(tasks)
}
