use serde::{Deserialize, Serialize};
use std::sync::RwLock;
use uuid::Uuid;

pub struct AppState {
    pub products: RwLock<Vec<Product>>,
    pub users: RwLock<Vec<User>>, // Добавлено поле для пользователей
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub price: f64,
}

#[derive(Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub price: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Uuid,
    pub nickname: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct CreateUser {
    pub nickname: String,
    pub status: String,
}