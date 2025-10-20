FROM rust:1.90.0-alpine AS rust-builder

RUN apk add --no-cache musl-dev
WORKDIR /build

COPY ./Cargo.toml ./
RUN mkdir ./src && echo 'fn main() { panic!("Dummy Image Called!")}' > ./src/main.rs && \
    cargo build --release

RUN rm -rf ./src
COPY ./src ./src
RUN touch -a -m ./src/main.rs && \
    cargo build --release

FROM alpine:latest AS rclone-builder

RUN apk add --no-cache curl unzip
WORKDIR /build

RUN curl -OfsS "https://downloads.rclone.org/rclone-current-linux-amd64.zip" && \
    unzip -a "rclone-current-linux-amd64.zip" -d "unzip" && \
    cd unzip/* && \
    cp rclone /build

FROM alpine:latest
RUN apk add --no-cache \
    ca-certificates \
    fuse3 \
    tzdata && \
    echo "Enable user_allow_other in fuse" && \
    echo "user_allow_other" >> /etc/fuse.conf

COPY --from=rust-builder /build/target/release/s-backup /app/
COPY --from=rclone-builder /build/rclone /usr/bin/

ENTRYPOINT ["/app/s-backup"]
