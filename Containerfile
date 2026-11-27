# builder
FROM rust:latest AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

# runner
FROM debian:latest

WORKDIR /app

COPY --from=builder /app/target/release/png-of-testosterone-vial ./png-of-testosterone-vial
COPY testosterone.webp ./testosterone.webp

CMD ["./png-of-testosterone-vial"]
