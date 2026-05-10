# Stage 1: Build (Modern Stable Rust 1.86+)
FROM rust:1.86-alpine as builder
RUN apk add --no-cache musl-dev gcc pkgconfig openssl-dev

WORKDIR /app
# We copy everything in the monorepo context to resolve local dependencies if any
COPY . .

# Build only the dispatcher
WORKDIR /app/aegis-dispatch
RUN cargo build --release

# Stage 2: Runtime (Ultra-Lightweight Alpine)
FROM alpine:3.18
RUN apk add --no-cache ca-certificates libgcc libstdc++

WORKDIR /app
COPY --from=builder /app/aegis-dispatch/target/release/aegis-dispatch /app/dispatch

# Standard ports and health check
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s \
  CMD wget --no-verbose --tries=1 --spider http://localhost:8080/healthz || exit 1

CMD ["/app/dispatch"]
