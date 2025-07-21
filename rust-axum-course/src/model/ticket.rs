use crate::ctx::Ctx;
use crate::model::{Error, ModelManager, Result};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// region: --- Ticket Types

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Ticket {
    pub id: i64,
    pub cid: i64, // creator user id
    pub title: String,
}

#[derive(Deserialize)]
pub struct TicketForCreate {
    pub title: String,
}

#[derive(Deserialize)]
pub struct TicketForUpdate {
    pub title: Option<String>,
}

// endregion: --- Ticket Types

// region: --- TicketBmc

pub struct TicketBmc;

impl TicketBmc {
    pub async fn create(
        ctx: Ctx,
        mm: &ModelManager,
        ticket_fc: TicketForCreate,
    ) -> Result<Ticket> {
        let db = mm.db();

        let ticket = sqlx::query_as::<_, Ticket>(
            "INSERT INTO ticket (cid, title) VALUES ($1, $2) RETURNING id, cid, title"
        )
        .bind(ctx.user_id() as i64)
        .bind(ticket_fc.title)
        .fetch_one(db)
        .await?;

        Ok(ticket)
    }

    pub async fn get(ctx: Ctx, mm: &ModelManager, id: i64) -> Result<Ticket> {
        let db = mm.db();

        let ticket = sqlx::query_as::<_, Ticket>(
            "SELECT id, cid, title FROM ticket WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(Error::EntityNotFound {
            entity: "ticket",
            id,
        })?;

        Ok(ticket)
    }

    pub async fn list(ctx: Ctx, mm: &ModelManager) -> Result<Vec<Ticket>> {
        let db = mm.db();

        let tickets = sqlx::query_as::<_, Ticket>(
            "SELECT id, cid, title FROM ticket ORDER BY id"
        )
        .fetch_all(db)
        .await?;

        Ok(tickets)
    }

    pub async fn update(
        ctx: Ctx,
        mm: &ModelManager,
        id: i64,
        ticket_fu: TicketForUpdate,
    ) -> Result<Ticket> {
        let db = mm.db();

        let ticket = sqlx::query_as::<_, Ticket>(
            "UPDATE ticket SET title = COALESCE($1, title) WHERE id = $2 RETURNING id, cid, title"
        )
        .bind(ticket_fu.title)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(Error::EntityNotFound {
            entity: "ticket",
            id,
        })?;

        Ok(ticket)
    }

    pub async fn delete(ctx: Ctx, mm: &ModelManager, id: i64) -> Result<Ticket> {
        let db = mm.db();

        let ticket = sqlx::query_as::<_, Ticket>(
            "DELETE FROM ticket WHERE id = $1 RETURNING id, cid, title"
        )
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(Error::EntityNotFound {
            entity: "ticket",
            id,
        })?;

        Ok(ticket)
    }
}

// endregion: --- TicketBmc

// region: --- Tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::_dev_utils;
    use anyhow::Result;
    use serial_test::serial;

    #[serial]
    #[tokio::test]
    async fn test_create_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_create_ok title";

        // -- Exec
        let ticket_fc = TicketForCreate {
            title: fx_title.to_string(),
        };
        let ticket = TicketBmc::create(ctx.clone(), &mm, ticket_fc).await?;

        // -- Check
        assert!(ticket.id >= 1000);
        assert_eq!(ticket.cid, ctx.user_id() as i64);
        assert_eq!(ticket.title, fx_title);

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_get_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_get_ok title";

        // -- Exec
        let ticket_fc = TicketForCreate {
            title: fx_title.to_string(),
        };
        let ticket_created = TicketBmc::create(ctx.clone(), &mm, ticket_fc).await?;
        let ticket = TicketBmc::get(ctx, &mm, ticket_created.id).await?;

        // -- Check
        assert_eq!(ticket.id, ticket_created.id);
        assert_eq!(ticket.title, fx_title);

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_list_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_titles = &["test_list_ok-01", "test_list_ok-02"];
        _dev_utils::seed_tickets(&mm, &ctx, fx_titles).await?;

        // -- Exec
        let tickets = TicketBmc::list(ctx, &mm).await?;

        // -- Check
        let tickets: Vec<Ticket> = tickets
            .into_iter()
            .filter(|t| t.title.starts_with("test_list_ok"))
            .collect();
        assert_eq!(tickets.len(), 2, "number of seeded tickets.");

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_update_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_update_ok - title 01";
        let fx_title_new = "test_update_ok - title 02";

        // -- Exec
        let ticket_fc = TicketForCreate {
            title: fx_title.to_string(),
        };
        let ticket_created = TicketBmc::create(ctx.clone(), &mm, ticket_fc).await?;
        let ticket_fu = TicketForUpdate {
            title: Some(fx_title_new.to_string()),
        };
        let ticket_updated = TicketBmc::update(ctx, &mm, ticket_created.id, ticket_fu).await?;

        // -- Check
        assert_eq!(ticket_updated.title, fx_title_new);

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_delete_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_delete_ok title";

        // -- Exec
        let ticket_fc = TicketForCreate {
            title: fx_title.to_string(),
        };
        let ticket_created = TicketBmc::create(ctx.clone(), &mm, ticket_fc).await?;
        let ticket_deleted = TicketBmc::delete(ctx.clone(), &mm, ticket_created.id).await?;

        // -- Check
        assert_eq!(ticket_deleted.id, ticket_created.id);
        assert_eq!(ticket_deleted.title, fx_title);

        // -- Check - list
        let tickets = TicketBmc::list(ctx, &mm).await?;
        let tickets: Vec<Ticket> = tickets
            .into_iter()
            .filter(|t| t.id == ticket_created.id)
            .collect();
        assert_eq!(tickets.len(), 0, "Should not have deleted ticket.");

        Ok(())
    }
}

// endregion: --- Tests