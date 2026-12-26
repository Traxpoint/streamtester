# ---------------------------------------------------------------------------
# StreamTest – Image für Docker-Hosts und den NETGEAR Align Controller (linux/amd64)
#
# Der Prüfling (StreamAnalyzer) wird aus seinem Projektordner mitgebaut:
#   docker build --build-context streamanalyzer=../streamanalyzer -t streamtest .
# oder einfach ./build-app.sh
# ---------------------------------------------------------------------------
FROM ubuntu:24.04 AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates cargo-1.97 rustc-1.97 gcc pkg-config clang \
      libavcodec-dev libavformat-dev libavutil-dev libswscale-dev libswresample-dev \
    && rm -rf /var/lib/apt/lists/*
ENV PATH=/usr/lib/rust-1.97/bin:$PATH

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
LABEL org.opencontainers.image.title="StreamTest" \
      org.opencontainers.image.description="Schnelltest für den StreamAnalyzer: ein Test je Video-, Audio- und Containerstandard" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.licenses="GPL-3.0-or-later"
COPY --from=build /rootfs/ /
COPY --chmod=755 testdaten /opt/streamtest/testdaten
COPY --chmod=644 LICENSE LIZENZEN-TESTDATEN.md /opt/streamtest/
ENV PORT=8080 DATA_DIR=/data ANALYZER=/usr/bin/stream-analyzer \
    TEST_DIRS=/testdaten,/opt/streamtest/testdaten
USER 10001:10001
VOLUME /data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=10s --start-period=10s --retries=3 CMD ["/usr/bin/streamtest", "healthcheck"]
ENTRYPOINT ["/usr/bin/streamtest"]
CMD ["serve"]
