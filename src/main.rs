mod models;
mod handlers;

use axum::{
    routing::{get},
    Router,
};
use std::sync::{Arc, RwLock};
use axum::routing::post;
use crate::models::AppState;
use crate::handlers::*;

#[tokio::main]
async fn main() {
    let shared_state = Arc::new(AppState {
        products: RwLock::new(vec![]),
        users: RwLock::new(vec![]),
    });

    let app = Router::new()
        .route("/products", get(list_products).post(create_product))
        .route(
            "/products/:id",
            get(get_product).put(update_product).delete(delete_product)
        )
        .route("/create_user", post(create_user))
        .route("/get_users", get(list_users))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Server ready on http://0.0.0.0:3000/products");
    axum::serve(listener, app).await.unwrap();
}