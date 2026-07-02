use sqlx::{Pool, Postgres};

use crate::models::role::Role;

pub async fn create_role(
    pool: &Pool<Postgres>,
    role: &Role,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO roles (id, name)
        VALUES ($1, $2)
        "#,
    )
    .bind(role.id)
    .bind(&role.name)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_roles(
    pool: &Pool<Postgres>,
) -> Result<Vec<Role>, sqlx::Error> {
    sqlx::query_as::<_, Role>(
        "SELECT * FROM roles",
    )
    .fetch_all(pool)
    .await
}