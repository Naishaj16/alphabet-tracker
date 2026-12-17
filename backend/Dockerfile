FROM rust:1-slim AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/alphabet-tracker-backend /usr/local/bin/alphabet-tracker-backend
COPY --from=builder /app/migrations ./migrations

EXPOSE 8080
CMD ["alphabet-tracker-backend"]
