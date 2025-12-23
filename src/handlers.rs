use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;
use uuid::Uuid;
// Импортируем все необходимое из моделей
use crate::models::{AppState, Product, CreateProduct, CreateUser, User};

// --- ТОВАРЫ ---

pub async fn list_products(State(state): State<Arc<AppState>>) -> Json<Vec<Product>> {
    let p = state.products.read().unwrap();
    Json(p.clone())
}

pub async fn create_product(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateProduct>, // Исправлено: берем CreateProduct
) -> (StatusCode, Json<Product>) {      // Исправлено: возвращаем Product
    let new_product = Product {
        id: Uuid::new_v4(),
        name: payload.name,
        price: payload.price,
    };
    state.products.write().unwrap().push(new_product.clone());
    (StatusCode::CREATED, Json(new_product))
}

pub async fn get_product(
    Path(id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Product>, StatusCode> {
    let p = state.products.read().unwrap();
    p.iter()
        .find(|item| item.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn update_product(
    Path(id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateProduct>,
) -> StatusCode {
    let mut p = state.products.write().unwrap();
    if let Some(product) = p.iter_mut().find(|item| item.id == id) {
        product.name = payload.name;
        product.price = payload.price;
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

pub async fn delete_product(Path(id): Path<Uuid>, State(state): State<Arc<AppState>>) -> StatusCode {
    let mut p = state.products.write().unwrap();
    let len_before = p.len();
    p.retain(|item| item.id != id);

    if p.len() < len_before {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

// --- ПОЛЬЗОВАТЕЛИ ---

pub async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUser>, // Исправлено: берем CreateUser
) -> (StatusCode, Json<User>) {      // Исправлено: возвращаем User
    let new_user = User {
        id: Uuid::new_v4(),
        nickname: payload.nickname,
        status: payload.status,
    };
    state.users.write().unwrap().push(new_user.clone());
    (StatusCode::CREATED, Json(new_user))
}

pub async fn list_users(State(state): State<Arc<AppState>>) -> Json<Vec<User>> {
    let p = state.users.read().unwrap();
    Json(p.clone())
}