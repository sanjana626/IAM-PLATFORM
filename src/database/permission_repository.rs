use sqlx::{Pool, Postgres};

use crate::models::permission::Permission;

pub async fn create_permission(
    pool: &Pool<Postgres>,
    permission: &Permission,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO permissions (id, name)
        VALUES ($1, $2)
        "#,
    )
    .bind(permission.id)
    .bind(&permission.name)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_permissions(
    pool: &Pool<Postgres>,
) -> Result<Vec<Permission>, sqlx::Error> {
    sqlx::query_as::<_, Permission>(
        "SELECT * FROM permissions",
    )
    .fetch_all(pool)
    .await
}