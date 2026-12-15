# RustMotion Studio headless rendering / CI image
# (RM-0986, RM-1976). Built and smoke-run in CI; not
# published to any registry by this recipe.
FROM rust:1.87-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p rm-cli --bin rustmotion

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ffmpeg ca-certificates libvulkan1 mesa-vulkan-drivers \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --create-home --uid 10001 rustmotion
COPY --from=build /src/target/release/rustmotion /usr/local/bin/rustmotion
USER rustmotion
WORKDIR /home/rustmotion
ENTRYPOINT ["rustmotion"]
CMD ["--help"]
