FROM rust:1-slim AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY static ./static
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/neorealx-bingo-server /usr/local/bin/server
RUN mkdir -p /data
ENV DATA_DIR=/data
CMD ["server"]
