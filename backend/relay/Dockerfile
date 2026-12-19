# Build from the repository root: docker build -f backend/relay/Dockerfile -t regia-relay .
FROM rust:1.98.1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p regia-relay

FROM debian:bookworm-slim
COPY --from=build /src/target/release/regia-relay /usr/local/bin/regia-relay
RUN useradd --system --uid 10001 relay && mkdir /data && chown relay /data
USER relay
ENV REGIA_RELAY_DB=/data/relay.db REGIA_RELAY_LISTEN=0.0.0.0:8787
VOLUME /data
EXPOSE 8787
ENTRYPOINT ["regia-relay"]
