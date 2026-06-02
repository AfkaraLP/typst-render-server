FROM rust:1.96.0-slim AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src/ src/

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/typst-render-server /usr/local/bin/typst-render-server

EXPOSE 8080

ENTRYPOINT ["typst-render-server"]
CMD ["8080"]
