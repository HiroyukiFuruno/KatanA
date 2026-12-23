FROM rust:1.100.1-slim

# Install required dependencies for Katana Linux
RUN apt-get update && apt-get install -y \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxkbcommon-dev \
    libssl-dev \
    libfreetype-dev \
    libfontconfig-dev \
    gcc \
    g++ \
    lld \
    pkg-config \
    libdbus-1-dev \
    fonts-dejavu-core \
    fonts-noto-cjk \
    fonts-noto-color-emoji \
    curl \
    ca-certificates \
    python3 \
    procps \
    && rm -rf /var/lib/apt/lists/*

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
CMD cargo sweep --time 7 --dry-run && cargo test --workspace
