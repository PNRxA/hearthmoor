# Dedicated server only; the game itself is not built here.
FROM rust:1.100.1-slim-trixie AS build
WORKDIR /src
COPY . .
# The client crate pulls in Godot, which a server has no use for.
RUN rm -rf crates/client
# The Lilypad server that --join-code uses. Released images have one; without it, set LILYPAD_SERVER when the server runs.
ARG LILYPAD_SERVER=""
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    cargo build --release --package hm-server --bin hearthmoor-server \
    && cp target/release/hearthmoor-server /hearthmoor-server \
    && mkdir /saves

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /hearthmoor-server /usr/local/bin/hearthmoor-server
COPY LICENSE /usr/share/doc/hearthmoor/LICENSE
COPY tools/licences/server.txt /usr/share/doc/hearthmoor/LICENSE-THIRD-PARTY.txt
COPY --from=build --chown=nonroot:nonroot /saves /saves
ENV HEARTHMOOR_BIND=0.0.0.0:7777 HEARTHMOOR_SAVE=/saves/world.hearth HEARTHMOOR_LIBRARY=/library
VOLUME /saves
EXPOSE 7777
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=30s --timeout=5s --start-period=30s CMD ["/usr/local/bin/hearthmoor-server", "--healthcheck"]
ENTRYPOINT ["/usr/local/bin/hearthmoor-server"]
