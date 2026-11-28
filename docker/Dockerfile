# Builds debloatx on Linux and runs its tests, so a change that breaks the portable code fails
# here too. The Windows tweaks can't run in a Linux container, so the image only runs the command
# line's help and the non-Windows code paths.

FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked --bin debloatx \
 && cargo test --all-targets --locked

FROM debian:bookworm-slim
COPY --from=build /src/target/release/debloatx /usr/local/bin/debloatx
ENTRYPOINT ["debloatx"]
CMD ["--help"]
