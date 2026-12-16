FROM rust:1-bookworm AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p gfy --locked

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tar \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /src/target/release/gfy /usr/local/bin/gfy

WORKDIR /work
EXPOSE 8080
ENTRYPOINT ["gfy"]
CMD ["demo", "--no-open", "--host", "0.0.0.0", "--port", "8080"]
