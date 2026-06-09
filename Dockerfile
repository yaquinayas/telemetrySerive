FROM rust:1.86 as builder

WORKDIR /app

COPY . .

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/telemetry-tracking-service .

COPY config ./config

EXPOSE 8080

CMD ["./telemetry-tracking-service"]