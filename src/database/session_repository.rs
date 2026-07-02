use sqlx::{Pool, Postgres};

use crate::models::session::Session;

pub async fn create_session(
    pool: &Pool<Postgres>,
    session: &Session,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO sessions (id, user_id, token, expires_at, created_at)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(session.id)
    .bind(session.user_id)
    .bind(&session.token)
    .bind(session.expires_at)
    .bind(session.created_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_sessions(
    pool: &Pool<Postgres>,
) -> Result<Vec<Session>, sqlx::Error> {
    sqlx::query_as::<_, Session>(
        "SELECT * FROM sessions",
    )
    .fetch_all(pool)
    .await
}