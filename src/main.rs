mod backend;
mod balancer;
mod config;
mod connection;
mod health;
mod metrics;

use std::fs;
use std::sync::Arc;

use axum::{
    http::header,
    response::IntoResponse,
    routing::get,
    Router,
};
use tokio::net::TcpListener;

use balancer::{create_balancer, Strategy};
use config::Config;
use connection::handle_connection;
use health::run_health_checks;
use metrics::Metrics;

async fn metrics_handler(
    metrics: Arc<Metrics>,
) -> impl IntoResponse {
    let body = metrics.gather();

    (
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4")],
        body,
    )
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration.
    let config_text = fs::read_to_string("config.yaml")?;
    let config: Config = serde_yaml::from_str(&config_text)?;

    // Parse the configured load-balancing strategy.
    let strategy = Strategy::from_string(&config.strategy)?;

    println!("Using strategy: {:?}", strategy);

    // Create the client-facing listener.
    let listener = TcpListener::bind(&config.listen_addr).await?;

    println!(
        "Load balancer listening on {}",
        config.listen_addr
    );

    // Create shared Prometheus metrics.
    let metrics = Arc::new(Metrics::new());

    // Initialize metrics for every configured backend.
    for backend in &config.backends {
        metrics
            .backend_health
            .with_label_values(&[&backend.name])
            .set(1);

        metrics
            .active_connections
            .with_label_values(&[&backend.name])
            .set(0);

        metrics
            .connection_failures
            .with_label_values(&[&backend.name])
            .inc_by(0);

        metrics
            .backend_selection_total
            .with_label_values(&[&backend.name])
            .inc_by(0);
    }

    // Create the load balancer.
    let balancer = create_balancer(
        &config.backends,
        strategy,
    );

    // Start background health checks.
    let health_balancer = balancer.clone();
    let health_metrics = metrics.clone();
    let health_interval = config.health_check_interval_secs;

    tokio::spawn(async move {
        run_health_checks(
            health_balancer,
            health_metrics,
            health_interval,
        )
        .await;
    });

    // Start Prometheus metrics HTTP server.
    let metrics_for_http = metrics.clone();

    tokio::spawn(async move {
        let app = Router::new().route(
            "/metrics",
            get(move || {
                metrics_handler(
                    metrics_for_http.clone(),
                )
            }),
        );

        let listener =
            tokio::net::TcpListener::bind("0.0.0.0:9091")
                .await
                .unwrap();

        println!(
            "Metrics server listening on 0.0.0.0:9091"
        );

        axum::serve(listener, app)
            .await
            .unwrap();
    });

    // Accept client connections forever.
    loop {
        let (client, address) = listener.accept().await?;

        println!(
            "Accepted connection from {address}"
        );

        let balancer = balancer.clone();
        let metrics = metrics.clone();

        tokio::spawn(async move {
            handle_connection(
                client,
                balancer,
                metrics,
            )
            .await;
        });
    }
}
