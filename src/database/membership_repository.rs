use sqlx::{Pool, Postgres};

use crate::models::membership::Membership;

pub async fn create_membership(
    pool: &Pool<Postgres>,
    membership: &Membership,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO memberships (id, user_id, organization_id, role_id)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(membership.id)
    .bind(membership.user_id)
    .bind(membership.organization_id)
    .bind(membership.role_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_memberships(
    pool: &Pool<Postgres>,
) -> Result<Vec<Membership>, sqlx::Error> {
    sqlx::query_as::<_, Membership>(
        "SELECT * FROM memberships",
    )
    .fetch_all(pool)
    .await
}