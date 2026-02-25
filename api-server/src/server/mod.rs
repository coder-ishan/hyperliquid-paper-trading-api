pub mod routes;

use crate::exchange::ExchangeState;
use actix_web::{web, App, HttpServer};
use std::sync::Arc;

pub async fn start_server(
    state: Arc<ExchangeState>,
    host: &str,
    port: u16,
) -> std::io::Result<()> {
    tracing::info!("Starting HTTP server on {host}:{port}");

    let state_data = web::Data::new(state);

    HttpServer::new(move || {
        App::new()
            .app_data(state_data.clone())
            .route("/info", web::post().to(routes::handle_info))
    })
    .bind((host, port))?
    .run()
    .await
}
