use std::sync::Arc;

use tokio::io::copy_bidirectional;
use tokio::net::TcpStream;

use crate::balancer::LoadBalancer;
use crate::metrics::Metrics;

pub async fn handle_connection(
    mut client: TcpStream,
    balancer: Arc<LoadBalancer>,
    metrics: Arc<Metrics>,
) {
    metrics.requests_total.with_label_values(&[]).inc();

    match balancer.connect().await {
        Ok((mut backend, backend_info)) => {
            let backend_name = backend_info.name.clone();

            metrics
                .backend_selection_total
                .with_label_values(&[&backend_name])
                .inc();

            backend_info.increment_connections();

            metrics
                .active_connections
                .with_label_values(&[&backend_name])
                .set(backend_info.active_connections() as i64);

            println!(
                "Connection started: {} (active: {})",
                backend_name,
                backend_info.active_connections()
            );

            match copy_bidirectional(&mut client, &mut backend).await {
                Ok((client_to_backend, backend_to_client)) => {
                    println!(
                        "Connection finished: {} ({} bytes client→backend, {} bytes backend→client)",
                        backend_name,
                        client_to_backend,
                        backend_to_client
                    );
                }

                Err(error) => {
                    eprintln!(
                        "Connection error on {}: {error}",
                        backend_name
                    );
                }
            }

            backend_info.decrement_connections();

            metrics
                .active_connections
                .with_label_values(&[&backend_name])
                .set(backend_info.active_connections() as i64);

            println!(
                "Connection drained: {} (active: {})",
                backend_name,
                backend_info.active_connections()
            );
        }

        Err(error) => {
            eprintln!("Failed to select backend: {error}");
        }
    }
}
