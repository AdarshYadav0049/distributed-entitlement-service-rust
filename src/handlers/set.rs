use axum::extract::{Path, State};
use axum::http::StatusCode;
use sqlx::{PgPool, Row};

pub async fn setter(State(pool):State<PgPool>,Path((key,value)): Path<(i64,String)>) -> Result<(),StatusCode>{
    let row = sqlx::query(
        "INSERT INTO kv (key, value)
     VALUES ($1, $2)
     ON CONFLICT (key) DO UPDATE
     SET value = EXCLUDED.value",
    )
        .bind(key)
        .bind(value)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if row.rows_affected() < 1 {
        return Err(StatusCode::NOT_MODIFIED);
    }
    Ok(())
}