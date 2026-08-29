use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::time::sleep;

use crate::balancer::LoadBalancer;
use crate::metrics::Metrics;

pub async fn run_health_checks(
    balancer: Arc<LoadBalancer>,
    metrics: Arc<Metrics>,
    interval_secs: u64,
) {
    let interval = Duration::from_secs(interval_secs);

    loop {
        check_all_backends(&balancer, &metrics).await;

        sleep(interval).await;
    }
}

async fn check_all_backends(
    balancer: &LoadBalancer,
    metrics: &Metrics,
) {
    for backend in &balancer.backends {
        let healthy = TcpStream::connect(&backend.address).await.is_ok();

        let previous = backend.is_healthy();

        backend.set_healthy(healthy);

        metrics
            .backend_health
            .with_label_values(&[&backend.name])
            .set(if healthy { 1 } else { 0 });

        if healthy != previous {
            if healthy {
                println!(
                    "Health check: {} recovered",
                    backend.name
                );
            } else {
                println!(
                    "Health check: {} became unhealthy",
                    backend.name
                );
            }
        }
    }
}
