use std::{net::SocketAddr, sync::Arc, time::Duration};
use axum::{
    Router,
    routing::get,
    http::{Method, StatusCode, header::{AUTHORIZATION, CONTENT_TYPE}},
    response::IntoResponse,
};
use tower_http::{
    cors::{Any, CorsLayer},
    limit::RequestBodyLimitLayer,
    services::{ServeDir, ServeFile},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tokio::{signal, net::TcpListener};
use tracing::info;

use crate::{
    config::config_model::DotEnvyConfig,
    infrastructure::database::postgresql_connection::PgPoolSquad,
};

fn static_serve() -> Router {
    let dir = "frontend";
    let service = ServeDir::new(dir)
        .not_found_service(ServeFile::new(format!("{}/index.html", dir)));
    Router::new().fallback_service(service)
}

fn api_serve() -> Router {
    Router::new()
        .route("/v1/xxxx", get(|| async {
        }))
        .fallback(|| async {
            (StatusCode::NOT_FOUND, "API route not found")
        })
}


async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "All Right, I'am Good")
}

pub async fn start(config: Arc<DotEnvyConfig>, _db_pool: Arc<PgPoolSquad>) -> anyhow::Result<()> {
    let app = Router::new()
        .merge(static_serve())
        .nest("/api", api_serve())
        .route("/health-check", get(health_check))
        .layer(TimeoutLayer::new(Duration::from_secs(config.server.timeout)))
        .layer(RequestBodyLimitLayer::new(
            (config.server.body_limit * 1024 * 1024).try_into()?,
        ))
        .layer(
            CorsLayer::new()
                .allow_methods([
                    Method::GET, Method::POST, Method::PUT,
                    Method::PATCH, Method::DELETE, Method::OPTIONS
                ])
                .allow_origin(Any)
                .allow_headers([AUTHORIZATION, CONTENT_TYPE]),
        )
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    info!(" Server starting on port {}", config.server.port);

    // Axum 0.7+ ใช้ TcpListener + axum::serve()
    let listener = TcpListener::bind(addr).await?;
    
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    signal::ctrl_c().await.expect("Failed to listen for ctrl_c");
    info!(" Receive ctrl + c signal");
}
