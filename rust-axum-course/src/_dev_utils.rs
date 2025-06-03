pub mod dev_db;

use tokio::sync::OnceCell;
use tracing::info;

/// Initialize enviroment for local development.
/// (for early development, will be called from main())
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