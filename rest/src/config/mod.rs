use sea_orm::{Database, DatabaseConnection};
use dotenvy::dotenv;
use std::env;

pub async fn connect_db() -> DatabaseConnection {
    dotenv().ok();
    let url = env::var("DATABASE_URL").expect("DATABASE_URL not set");
    Database::connect(&url).await.expect("Error al conectar a la DB")
}
