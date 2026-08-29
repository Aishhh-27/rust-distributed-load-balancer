use std::sync::Arc;
use std::time::Duration;

use rust_distributed_load_balancer::backend::Backend;
use rust_distributed_load_balancer::balancer::{LoadBalancer, Strategy};
use rust_distributed_load_balancer::health::run_health_checks;
use rust_distributed_load_balancer::metrics::Metrics;
use tokio::net::TcpListener;
use tokio::time::sleep;

#[tokio::test]
async fn backend_failure_and_recovery_is_detected() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();

    let backend = Arc::new(Backend::new(
        "test-backend".to_string(),
        address,
    ));

    let balancer = Arc::new(LoadBalancer::new(
        vec![Arc::clone(&backend)],
        Strategy::RoundRobin,
    ));

    let metrics = Arc::new(Metrics::new());

    let health_task = tokio::spawn(run_health_checks(
        Arc::clone(&balancer),
        Arc::clone(&metrics),
        1,
    ));

    // Give the first health check time to see the backend.
    sleep(Duration::from_millis(100)).await;

    assert!(backend.is_healthy());

    // Drop the listener to simulate a backend failure.
    drop(listener);

    // Wait for the next health check.
    sleep(Duration::from_millis(1200)).await;

    assert!(!backend.is_healthy());

    // Start the backend again on the same address.
    let listener = TcpListener::bind(&backend.address).await.unwrap();

    // Wait for the health checker to detect recovery.
    sleep(Duration::from_millis(1200)).await;

    assert!(backend.is_healthy());

    health_task.abort();

    drop(listener);
}
