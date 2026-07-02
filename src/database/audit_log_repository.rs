use sqlx::{Pool, Postgres};

use crate::models::audit_log::AuditLog;

pub async fn create_audit_log(
    pool: &Pool<Postgres>,
    audit_log: &AuditLog,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs (id, user_id, action, created_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(audit_log.id)
    .bind(audit_log.user_id)
    .bind(&audit_log.action)
    .bind(audit_log.created_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_audit_logs(
    pool: &Pool<Postgres>,
) -> Result<Vec<AuditLog>, sqlx::Error> {
    sqlx::query_as::<_, AuditLog>(
        "SELECT * FROM audit_logs",
    )
    .fetch_all(pool)
    .await
}