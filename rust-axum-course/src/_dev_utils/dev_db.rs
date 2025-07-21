use sqlx::{Pool, Postgres};
use sqlx::postgres::{PgPoolOptions};
use std::path::PathBuf;
use std::time::Duration;
use tracing::info;
use std::fs;

type Db = Pool<Postgres>;

// 注意: 硬编码以防止部署系统数据源更新。
const PG_DEV_POSTGRES_URL: &str = "postgres://postgres:welcome@localhost/postgres";
const PG_DEV_APP_URL: &str = "postgres://app_user:dev_only_pwd@localhost/app_db";

// sql 文件
const SQL_RECREATE_DB: &str = "sql/dev_initial/00-recreate-db.sql";
const SQL_DIR: &str = "sql/dev_initial/";

pub async fn init_dev_db() -> Result<(), Box<dyn std::error::Error>> {
    info!("{:<12} - init_dev_db()", "FOR-DEV-ONLY");
    
    // -- 使用 postgres 用户创建 app_db/app_user。
    {
        let root_db = new_db_pool(PG_DEV_POSTGRES_URL).await?;
        info!("{:<12} - Executing recreate db script", "FOR-DEV-ONLY");
        pexec(&root_db, SQL_RECREATE_DB).await?;
    }

    // -- 获取 sql 文件。
    let mut paths: Vec<PathBuf> = fs::read_dir(SQL_DIR)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();

    paths.sort();
    info!("{:<12} - Found {} files in {}", "FOR-DEV-ONLY", paths.len(), SQL_DIR);

    // -- SQL 执行每个文件
    let app_db = new_db_pool(PG_DEV_APP_URL).await?;
    for path in paths {
        if let Some(path_str) = path.to_str() {
            let path_str = path_str.replace("\\", "/"); // 适用于 windows。
            info!("{:<12} - Processing file: {}", "FOR-DEV-ONLY", path_str);

            // 只处理 .sql 文件并跳过 SQL_RECREATE_DB。
            if path_str.ends_with(".sql") && path_str != SQL_RECREATE_DB {
                match pexec(&app_db, &path_str).await {
                    Ok(_) => info!("{:<12} - Successfully executed: {}", "FOR-DEV-ONLY", path_str),
                    Err(e) => {
                        eprintln!("Error executing {}: {}", path_str, e);
                        return Err(e.into());
                    }
                }
            } else {
                info!("{:<12} - Skipping file: {}", "FOR-DEV-ONLY", path_str);
            }
        }
    }

    Ok(())
}

async fn pexec(db: &Db, file: &str) -> Result<(), sqlx::Error> {
    info!("{:<12} - pexec: {file}", "FOR-DEV-ONLY");

    // -- 读取文件
    let content = fs::read_to_string(file)?;

    // FIXME: 使分割更加 SQL 安全。
    let sqls: Vec<&str> = content.split(";").collect();

    for sql in sqls {
        let sql = sql.trim();
        if !sql.is_empty() {
            sqlx::query(sql).execute(db).await?;
        }
    }

    Ok(())
}

/// 创建开发环境专用的数据库连接池
/// 
/// # 参数
/// * `db_con_url` - 数据库连接URL，可能是超级用户URL或应用用户URL
///
/// # 特点
/// * 仅使用1个连接 - 适合开发环境初始化任务
/// * 设置较短的获取超时时间(500ms)
/// * 临时性质 - 仅在开发环境初始化时使用
/// * 根据传入的URL决定权限级别(超级用户或应用用户)
async fn new_db_pool(db_con_url: &str) -> Result<Db, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(1) // 开发环境只需要一个连接
        .acquire_timeout(Duration::from_millis(500)) // 设置较短的超时时间
        .connect(db_con_url) // 连接到指定的数据库
        .await
}