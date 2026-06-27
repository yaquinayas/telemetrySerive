FROM rust:1.88.0-slim AS builder

WORKDIR /app


RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./

RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build   # ⬅️ Compila en debug para cachear dependencias

RUN rm -rf src
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app1

COPY --from=builder /app/target/release/telemetrytrack_service .

ENV RUST_LOG=info
ENV PORT=8080

EXPOSE 8080

CMD ["./telemetrytrack_service"]