FROM rust:1.88-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/rust-distributed-load-balancer /usr/local/bin/rust-distributed-load-balancer
COPY config.yaml /app/config.yaml

CMD ["rust-distributed-load-balancer"]
