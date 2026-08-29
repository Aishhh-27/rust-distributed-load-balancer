# Rust Distributed Load Balancer

A small TCP load balancer I built in Rust using Tokio.

The load balancer accepts TCP connections on port `7000` and forwards them to one of three backend servers. It supports round-robin and least-connections routing, along with basic health checks and Prometheus metrics.

## How it works

```text
                    TCP Client
                        |
                        v
               +-------------------+
               |  Load Balancer    |
               |      :7000         |
               +---------+---------+
                         |
             +-----------+-----------+
             |           |           |
             v           v           v
          backend-a   backend-b   backend-c
            :8001       :8002       :8003
```

Each backend is a small Rust test server. Docker Compose runs the load balancer and all three backends on the same network.

## Features

* TCP connection forwarding
* Round-robin routing
* Least-connections routing
* Backend health checks
* Unhealthy backends are skipped
* Backend recovery detection
* Active connection tracking
* Prometheus metrics
* Docker Compose setup
* YAML configuration

## Configuration

The backends and routing strategy are configured in `config.yaml`.

```yaml
listen_addr: "0.0.0.0:7000"

strategy: "least_connections"

health_check_interval_secs: 3

backends:
  - name: "backend-a"
    address: "backend-a:8001"

  - name: "backend-b"
    address: "backend-b:8002"

  - name: "backend-c"
    address: "backend-c:8003"
```

The default strategy is `least_connections`.

It can also be changed to:

```yaml
strategy: "round_robin"
```

## Running it

### With Docker Compose

Build and start everything:

```bash
docker compose up --build
```

Check the containers:

```bash
docker compose ps
```

The load balancer is available on:

```text
127.0.0.1:7000
```

### Sending a test request

Since this is a TCP load balancer, I use `nc` to send a simple message:

```bash
printf "hello\n" | nc 127.0.0.1 7000
```

You should get a response from one of the backends:

```text
Hello from backend-a
```

You can send multiple connections:

```bash
for i in {1..10}; do
    printf "hello\n" | nc -w 2 127.0.0.1 7000
done
```

## Health checks

The load balancer periodically checks whether each backend is reachable.

For example, stopping backend B:

```bash
docker compose stop backend-b
```

causes the health checker to mark it unhealthy. New connections are then routed only to the remaining healthy backends.

Starting it again:

```bash
docker compose start backend-b
```

allows the health checker to detect the recovery.

## Metrics

Metrics are available on port `9091`:

```bash
curl http://127.0.0.1:9091/metrics
```

The metrics include:

```text
active_connections
backend_health
backend_selection_total
connection_failures
requests_total
```

These are useful for seeing which backends are being selected and whether any backend is currently unhealthy.

## Tests

The project has tests for the main routing behavior:

* round-robin selection
* least-connections selection
* skipping unhealthy backends
* backend failure and recovery

Run them with:

```bash
cargo test
```

Current test result:

```text
4 passed; 0 failed
```

I also use:

```bash
cargo check
```

to make sure the project compiles cleanly.

## Performance

I added a small TCP benchmark to get a baseline for the load balancer.

The benchmark opens 1,000 connections with a concurrency of 50 against the local Docker setup.

Latest run:

```text
Requests:        1000
Concurrency:     50
Total time:      0.558 s
Requests/sec:    1791.86
Average latency: 21.78 ms
P95 latency:     43.58 ms
```

The benchmark can be run with:

```bash
python3 benchmarks/tcp_benchmark.py
```

These numbers are from my local machine, so they are mainly useful as a baseline rather than a general performance claim.


## Project structure

```text
rust-distributed-load-balancer/
├── src/
├── tests/
├── backends/
│   └── test-server/
├── config.yaml
├── Dockerfile
├── docker-compose.yml
├── Cargo.toml
└── README.md
```

## Built with

* Rust
* Tokio
* TCP
* Docker
* Docker Compose
* Prometheus metrics

This is a small project, but I built it to get more hands-on experience with TCP networking, asynchronous Rust, backend health checking, and load-balancing logic.
