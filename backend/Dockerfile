# ---- Этап 1: сборка на musl ----
FROM rust:1-alpine AS builder
WORKDIR /app

# build-base нужен только на этапе сборки (в частности для крипто-либы ring внутри rustls)
RUN apk add --no-cache build-base

COPY Cargo.toml Cargo.lock* ./
RUN mkdir src \
    && echo "pub fn _dummy() {}" > src/lib.rs \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release --bin server \
    && rm -rf src

COPY src ./src
RUN touch src/lib.rs src/main.rs \
    && cargo build --release --bin server

# ---- Этап 2: минимальный Alpine (~15 MB вместе с бинарником) ----
FROM alpine:3

RUN apk add --no-cache ca-certificates \
    && adduser -D -H -s /sbin/nologin appuser

COPY --from=builder /app/target/release/server /usr/local/bin/server

USER appuser
EXPOSE 8080

CMD ["/usr/local/bin/server"]