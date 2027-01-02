# ---------------------------------------------------------------------------
# StreamTest – Image für Docker-Hosts und den NETGEAR Align Controller (linux/amd64)
#
# Der Prüfling (StreamAnalyzer) wird aus seinem Projektordner mitgebaut:
#   docker build --build-context streamanalyzer=../streamanalyzer -t streamtest .
# oder einfach ./build-app.sh
# ---------------------------------------------------------------------------
# Immer linux/amd64 (Vorgabe für Align-Apps). Basis-Images wie bei AV Pilot per Prüfsumme festgelegt,
# Dependabot schlägt neue vor. Rust: aktuelles Release aus dem offiziellen Image.
FROM --platform=linux/amd64 rust:1.101.0-slim-bookworm@sha256:caa025454039d15b7ee1b7b546feda744fd691614fb9a9299c92b33459e0d7de AS rust

FROM --platform=linux/amd64 ubuntu:24.04@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09 AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates git make nasm zlib1g-dev libdav1d-dev \
      gcc pkg-config clang \
    && rm -rf /var/lib/apt/lists/*
COPY --from=rust /usr/local/rustup /usr/local/rustup
COPY --from=rust /usr/local/cargo /usr/local/cargo
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN rustc --version && cargo --version

# Aktuelles FFmpeg-Release aus dem Quelltext (Ubuntu liefert 6.1). Beim Anheben Tag und Commit ändern.
ARG FFMPEG_VERSION=9.1
ARG FFMPEG_COMMIT=74e4393595cf2b5857f0da925c4e0dd74ea306e5
RUN git clone -q --depth 1 -b "n$FFMPEG_VERSION" https://github.com/FFmpeg/FFmpeg /ffmpeg \
    && cd /ffmpeg && test "$(git rev-parse HEAD)" = "$FFMPEG_COMMIT" \
    && ./configure --prefix=/usr/local --enable-shared --disable-static --disable-programs --disable-doc \
         --disable-debug --disable-autodetect --enable-zlib --enable-libdav1d \
    && make -j"$(nproc)" && make install && ldconfig \
    && mkdir -p /lizenzen && cp COPYING.LGPLv2.1 /lizenzen/FFmpeg-LGPL-2.1.txt \
    && cp /usr/share/doc/libdav1d-dev/copyright /lizenzen/dav1d.txt

WORKDIR /analyzer
COPY --from=streamanalyzer Cargo.toml Cargo.lock ./
COPY --from=streamanalyzer src src
COPY --from=streamanalyzer static static
COPY --from=streamanalyzer extension/manifest.json extension/manifest.json
RUN cargo build --release --locked

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY static static
COPY tests tests
RUN cargo build --release --locked
COPY scripts/rootfs.sh scripts/rootfs.sh
RUN scripts/rootfs.sh /rootfs /app/target/release/streamtest /analyzer/target/release/stream-analyzer

# Laufzeit ohne Betriebssystem-Werkzeuge: keine Shell, kein apt (wie AV Pilot)
FROM scratch
ARG VERSION=dev
ARG FFMPEG_VERSION=9.1
LABEL org.opencontainers.image.title="StreamTest" \
      org.opencontainers.image.description="Schnelltest für den StreamAnalyzer: ein Test je Video-, Audio- und Containerstandard" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.licenses="GPL-3.0-or-later"
COPY --from=build /rootfs/ /
COPY --chmod=755 testdaten /opt/streamtest/testdaten
COPY --chmod=644 LICENSE LIZENZEN-TESTDATEN.md /opt/streamtest/
COPY --from=build --chmod=755 /lizenzen /opt/streamtest/lizenzen
ENV PORT=8080 DATA_DIR=/data ANALYZER=/usr/bin/stream-analyzer ANALYZER_INFO="FFmpeg ${FFMPEG_VERSION}" \
    TEST_DIRS=/testdaten,/opt/streamtest/testdaten
USER 10001:10001
VOLUME /data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=10s --start-period=10s --retries=3 CMD ["/usr/bin/streamtest", "healthcheck"]
ENTRYPOINT ["/usr/bin/streamtest"]
CMD ["serve"]
