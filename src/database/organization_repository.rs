use sqlx::{Pool, Postgres};

use crate::models::organization::Organization;

pub async fn create_organization(
    pool: &Pool<Postgres>,
    organization: &Organization,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO organizations (id, name)
        VALUES ($1, $2)
        "#,
    )
    .bind(organization.id)
    .bind(&organization.name)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_organizations(
    pool: &Pool<Postgres>,
) -> Result<Vec<Organization>, sqlx::Error> {
    sqlx::query_as::<_, Organization>(
        "SELECT * FROM organizations",
    )
    .fetch_all(pool)
    .await
}