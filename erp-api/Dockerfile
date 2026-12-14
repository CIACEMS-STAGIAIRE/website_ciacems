# syntax=docker/dockerfile:1
FROM rust:1.97-alpine3.23 AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY assets ./assets
COPY src ./src
RUN cargo build --release --locked

FROM alpine:3.23
RUN apk add --no-cache ca-certificates postgresql18-client tar && adduser -D -H -u 10001 erp \
    && mkdir -p /data/documents && chown erp:erp /data/documents
COPY --from=build /src/target/release/erp-api /usr/local/bin/erp-api
USER erp
EXPOSE 8080
ENV BIND_ADDR=0.0.0.0:8080 DOCUMENTS_DIR=/data/documents
# Documents déposés dans l'ERP : à monter sur un volume persistant (et à sauvegarder).
VOLUME /data/documents
ENTRYPOINT ["erp-api"]
