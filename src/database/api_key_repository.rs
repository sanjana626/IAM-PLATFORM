use sqlx::{Pool, Postgres};

use crate::models::api_key::ApiKey;

pub async fn create_api_key(
    pool: &Pool<Postgres>,
    api_key: &ApiKey,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO api_keys (id, organization_id, key, created_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(api_key.id)
    .bind(api_key.organization_id)
    .bind(&api_key.key)
    .bind(api_key.created_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_api_keys(
    pool: &Pool<Postgres>,
) -> Result<Vec<ApiKey>, sqlx::Error> {
    sqlx::query_as::<_, ApiKey>(
        "SELECT * FROM api_keys",
    )
    .fetch_all(pool)
    .await
}