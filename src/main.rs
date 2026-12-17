extern crate core;

mod adapters;
mod application;
mod handlers;
mod domain;

use std::net::TcpListener;
use axum::Router;
use axum::routing::{get, post};
use sqlx::PgPool;

use adapters::postgres_company_repository::PostgresCompanyRepository;
use adapters::postgres_user_repository::PostgresUserRepository;
use sqlx::postgres::PgPoolOptions;
use tokio as tokio1;

#[tokio1::main(crate = "tokio1")]

async fn main() {
    dotenvy::dotenv().expect("Could not load .env");
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is missing");
    // let db_url = std::env::var(db_url).expect("DATABASE_URL is not set in .env file");
    let pool = PgPool::connect(db_url.as_str()).await.unwrap();
    let users = Router::new()
        .route("/users", post(handlers::users::post_user))
        .with_state((
            PostgresUserRepository::new(pool.clone()),
            PostgresCompanyRepository::new(pool.clone()),
        ));
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/set/key/{key}/value/{value}", post(handlers::set::setter))
        .route("/delete", post(|| async { "delete request" }))
        .with_state(pool)
        .merge(users);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on: {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
