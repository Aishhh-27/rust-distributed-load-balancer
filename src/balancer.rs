use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use tokio::net::TcpStream;

use crate::backend::Backend;
use crate::config::BackendConfig;

#[derive(Debug, Clone, Copy)]
pub enum Strategy {
    RoundRobin,
    LeastConnections,
}

impl Strategy {
    pub fn from_string(value: &str) -> Result<Self, String> {
        match value {
            "round_robin" => Ok(Self::RoundRobin),
            "least_connections" => Ok(Self::LeastConnections),
            _ => Err(format!("Unknown strategy: {value}")),
        }
    }
}

pub struct LoadBalancer {
    pub backends: Vec<Arc<Backend>>,
    strategy: Strategy,
    next_index: AtomicUsize,
}

impl LoadBalancer {
    pub fn new(backends: Vec<Arc<Backend>>, strategy: Strategy) -> Self {
        Self {
            backends,
            strategy,
            next_index: AtomicUsize::new(0),
        }
    }

    pub async fn connect(&self) -> Result<(TcpStream, Arc<Backend>), String> {
        match self.strategy {
            Strategy::RoundRobin => self.connect_round_robin().await,
            Strategy::LeastConnections => self.connect_least_connections().await,
        }
    }

    async fn connect_round_robin(&self) -> Result<(TcpStream, Arc<Backend>), String> {
        let count = self.backends.len();

        if count == 0 {
            return Err("No backends configured".to_string());
        }

        for _ in 0..count {
            let index = self.next_index.fetch_add(1, Ordering::Relaxed) % count;
            let backend = &self.backends[index];

            if !backend.is_healthy() {
                continue;
            }

            match TcpStream::connect(&backend.address).await {
                Ok(stream) => {
                    return Ok((stream, Arc::clone(backend)));
                }
                Err(_) => {
                    continue;
                }
            }
        }

        Err("No healthy backends available".to_string())
    }

    async fn connect_least_connections(&self) -> Result<(TcpStream, Arc<Backend>), String> {
        let mut candidates: Vec<Arc<Backend>> = self
            .backends
            .iter()
            .filter(|backend| backend.is_healthy())
            .cloned()
            .collect();

        if candidates.is_empty() {
            return Err("No healthy backends available".to_string());
        }

        candidates.sort_by_key(|backend| backend.active_connections());

        for backend in candidates {
            match TcpStream::connect(&backend.address).await {
                Ok(stream) => {
                    return Ok((stream, backend));
                }
                Err(_) => {
                    continue;
                }
            }
        }

        Err("No healthy backends available".to_string())
    }
}

pub fn create_balancer(
    configs: &[BackendConfig],
    strategy: Strategy,
) -> Arc<LoadBalancer> {
    let backends = configs
        .iter()
        .map(|config| {
            Arc::new(Backend::new(
                config.name.clone(),
                config.address.clone(),
            ))
        })
        .collect();

    Arc::new(LoadBalancer::new(backends, strategy))
}
