use sqlx::{Pool, Postgres};

use crate::models::user::User;

pub async fn create_user(
    pool: &Pool<Postgres>,
    user: &User,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO users (id, name, email, password)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(user.id)
    .bind(&user.name)
    .bind(&user.email)
    .bind(&user.password)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_user_by_email(
    pool: &Pool<Postgres>,
    email: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_one(pool)
    .await
}

pub async fn get_all_users(
    pool: &Pool<Postgres>,
) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT * FROM users",
    )
    .fetch_all(pool)
    .await
}