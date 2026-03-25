FROM rust:1.89 AS build

# create a new empty shell project
RUN USER=root cargo new --bin rest-api
WORKDIR /rest-api

RUN mkdir src/bin
RUN cp src/main.rs src/bin/api.rs
RUN cp src/main.rs src/bin/rabbit_consumer.rs
RUN rm src/main.rs

# copy over your manifests
COPY ./Cargo.lock ./Cargo.lock
COPY ./Cargo.toml ./Cargo.toml

# this build step will cache your dependencies
RUN cargo build --release --bin rabbit_consumer
RUN rm -rf src/*

# copy your source tree
COPY ./src ./src
RUN mkdir ./migrations

# build for release
RUN rm ./target/release/deps/rabbit_consumer*
RUN cargo build --release --bin rabbit_consumer

# our final base
FROM ubuntu:24.04

# copy the build artifact from the build stage
COPY --from=build /rest-api/target/release/rabbit_consumer .

# set the startup command to run your binary
CMD ["./rabbit_consumer"]