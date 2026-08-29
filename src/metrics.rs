    use prometheus::{
    Encoder,
    IntCounterVec,
    IntGaugeVec,
    Registry,
    TextEncoder,
};

pub struct Metrics {
    pub registry: Registry,

    pub backend_health: IntGaugeVec,

    pub active_connections: IntGaugeVec,

    pub requests_total: IntCounterVec,

    pub connection_failures: IntCounterVec,

    pub backend_selection_total: IntCounterVec,
}

impl Metrics {
    pub fn new() -> Self {
        let registry = Registry::new();

        let backend_health = IntGaugeVec::new(
            prometheus::Opts::new(
                "backend_health",
                "Health status of each backend",
            ),
            &["backend"],
        )
        .unwrap();

        let active_connections = IntGaugeVec::new(
            prometheus::Opts::new(
                "active_connections",
                "Number of active connections per backend",
            ),
            &["backend"],
        )
        .unwrap();

        let requests_total = IntCounterVec::new(
            prometheus::Opts::new(
                "requests_total",
                "Total number of client connections",
            ),
            &[],
        )
        .unwrap();

        let connection_failures = IntCounterVec::new(
            prometheus::Opts::new(
                "connection_failures",
                "Total backend connection failures",
            ),
            &["backend"],
        )
        .unwrap();

        let backend_selection_total = IntCounterVec::new(
            prometheus::Opts::new(
                "backend_selection_total",
                "Number of times each backend was selected",
            ),
            &["backend"],
        )
        .unwrap();

        registry
            .register(Box::new(backend_health.clone()))
            .unwrap();

        registry
            .register(Box::new(active_connections.clone()))
            .unwrap();

        registry
            .register(Box::new(requests_total.clone()))
            .unwrap();

        registry
            .register(Box::new(connection_failures.clone()))
            .unwrap();

        registry
            .register(Box::new(backend_selection_total.clone()))
            .unwrap();

        Self {
            registry,
            backend_health,
            active_connections,
            requests_total,
            connection_failures,
            backend_selection_total,
        }
    }

    pub fn gather(&self) -> String {
        let metric_families = self.registry.gather();

        let encoder = TextEncoder::new();

        let mut buffer = Vec::new();

        encoder
            .encode(&metric_families, &mut buffer)
            .unwrap();

        String::from_utf8(buffer).unwrap()
    }
}
