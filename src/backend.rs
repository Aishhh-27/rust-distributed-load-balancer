use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub struct Backend {
    pub name: String,
    pub address: String,
    healthy: AtomicBool,
    active_connections: AtomicUsize,
}

impl Backend {
    pub fn new(name: String, address: String) -> Self {
        Self {
            name,
            address,
            healthy: AtomicBool::new(true),
            active_connections: AtomicUsize::new(0),
        }
    }

    pub fn is_healthy(&self) -> bool {
        self.healthy.load(Ordering::Relaxed)
    }

    pub fn set_healthy(&self, healthy: bool) {
        self.healthy.store(healthy, Ordering::Relaxed);
    }

    pub fn active_connections(&self) -> usize {
        self.active_connections.load(Ordering::Relaxed)
    }

    pub fn increment_connections(&self) {
        self.active_connections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn decrement_connections(&self) {
        self.active_connections.fetch_sub(1, Ordering::Relaxed);
    }
}
