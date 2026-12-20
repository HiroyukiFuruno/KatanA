FROM rust:1.100.1-slim

# Install dependencies required to download and build cross-compilation toolchains
RUN apt-get update && apt-get install -y \
    curl \
    ca-certificates \
    pkg-config \
    libssl-dev \
    gcc \
    clang \
    lld \
    llvm \
    && ln -s /usr/bin/clang /usr/bin/clang-cl \
    && rm -rf /var/lib/apt/lists/*

# Install cargo-xwin using pre-built binary dynamically based on architecture to save compilation time
RUN XWIN_VERSION=0.25.0 && \
    ARCH=$(uname -m) && \
    case "$ARCH" in \
      x86_64) XWIN_ARCH="x86_64"; XWIN_SHA256="0f09f9df77889309550cf868f38172b3adc103f6509078c1130c145fc3016a85" ;; \
      aarch64|arm64) XWIN_ARCH="aarch64"; XWIN_SHA256="879a31f9ca6b6384a2ceb5f041265487d1e26bf73beb482e9b756ff52a8fe706" ;; \
      *) echo "Unsupported architecture: $ARCH" && exit 1 ;; \
    esac && \
    XWIN_ASSET="cargo-xwin-v${XWIN_VERSION}.${XWIN_ARCH}-unknown-linux-musl.tar.gz" && \
    curl -fsSL --retry 2 "https://github.com/rust-cross/cargo-xwin/releases/download/v${XWIN_VERSION}/${XWIN_ASSET}" -o /tmp/cargo-xwin.tar.gz && \
    printf '%s  %s\n' "$XWIN_SHA256" /tmp/cargo-xwin.tar.gz | sha256sum -c - && \
    tar xzf /tmp/cargo-xwin.tar.gz -C /usr/local/cargo/bin && \
    rm /tmp/cargo-xwin.tar.gz

# Add windows target
RUN rustup target add x86_64-pc-windows-msvc

# Install cargo-sweep
RUN cargo install cargo-sweep --version 0.8.0 --locked
RUN set -eu; \
    case "$(uname -m)" in \
      aarch64) sum=cacd62d3ca19167f6ab9a0aeb571bef7b1da368ef008817f3f40074ffa5aceb0 ;; \
      x86_64) sum=4b3f16ecc0fb2062961848ec79443fe1a925be80b9d1f9a6985a4fbd839e357c ;; \
      *) echo "Unsupported architecture" >&2; exit 1 ;; \
    esac; \
    asset="sccache-v0.22.0-$(uname -m)-unknown-linux-musl"; \
    curl -fsSL --retry 3 "https://github.com/mozilla/sccache/releases/download/v0.22.0/$asset.tar.gz" -o /tmp/cache.tgz; \
    echo "$sum  /tmp/cache.tgz" | sha256sum --check -; \
    tar -xzf /tmp/cache.tgz -C /usr/local/cargo/bin --strip-components=1 "$asset/sccache"; \
    rm /tmp/cache.tgz; \
    sccache --version; flock --version

WORKDIR /app
CMD cargo sweep --time 7 --dry-run && cargo xwin check --workspace --target x86_64-pc-windows-msvc --tests
