use axum::Router;
use refugio_api::api::user_routes::user_routes;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new().merge(user_routes());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", 3000)).await.expect("bind");
    println!("Servidor iniciado en http://localhost:3000");
    axum::serve(listener, app).await.expect("server error");
}
