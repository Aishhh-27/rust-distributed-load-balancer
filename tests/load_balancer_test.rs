use std::sync::Arc;

use rust_distributed_load_balancer::backend::Backend;
use rust_distributed_load_balancer::balancer::{LoadBalancer, Strategy};

async fn start_test_backend() -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap();

    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        loop {
            let _ = listener.accept().await;
        }
    });

    addr
}

#[tokio::test]
async fn round_robin_routes_to_healthy_backends() {
    let addr_a = start_test_backend().await;
    let addr_b = start_test_backend().await;
    let addr_c = start_test_backend().await;

    let backends = vec![
        Arc::new(Backend::new(
            "backend-a".to_string(),
            addr_a.to_string(),
        )),
        Arc::new(Backend::new(
            "backend-b".to_string(),
            addr_b.to_string(),
        )),
        Arc::new(Backend::new(
            "backend-c".to_string(),
            addr_c.to_string(),
        )),
    ];

    let balancer = LoadBalancer::new(backends, Strategy::RoundRobin);

    let (_, backend1) = balancer.connect().await.unwrap();
    let (_, backend2) = balancer.connect().await.unwrap();
    let (_, backend3) = balancer.connect().await.unwrap();

    assert_eq!(backend1.name, "backend-a");
    assert_eq!(backend2.name, "backend-b");
    assert_eq!(backend3.name, "backend-c");
}

#[tokio::test]
async fn unhealthy_backend_is_skipped() {
    let addr_a = start_test_backend().await;
    let addr_b = start_test_backend().await;

    let backend_a = Arc::new(Backend::new(
        "backend-a".to_string(),
        addr_a.to_string(),
    ));

    let backend_b = Arc::new(Backend::new(
        "backend-b".to_string(),
        addr_b.to_string(),
    ));

    backend_a.set_healthy(false);

    let balancer = LoadBalancer::new(
        vec![backend_a, backend_b],
        Strategy::RoundRobin,
    );

    let (_, selected) = balancer.connect().await.unwrap();

    assert_eq!(selected.name, "backend-b");
}

#[tokio::test]
async fn least_connections_prefers_backend_with_fewer_connections() {
    let addr_a = start_test_backend().await;
    let addr_b = start_test_backend().await;

    let backend_a = Arc::new(Backend::new(
        "backend-a".to_string(),
        addr_a.to_string(),
    ));

    let backend_b = Arc::new(Backend::new(
        "backend-b".to_string(),
        addr_b.to_string(),
    ));

    backend_a.increment_connections();
    backend_a.increment_connections();

    let balancer = LoadBalancer::new(
        vec![backend_a, backend_b],
        Strategy::LeastConnections,
    );

    let (_, selected) = balancer.connect().await.unwrap();

    assert_eq!(selected.name, "backend-b");
}
