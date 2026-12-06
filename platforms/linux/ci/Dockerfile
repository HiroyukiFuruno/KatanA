FROM rust:1.96.1-slim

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
    curl \
    ca-certificates \
    python3 \
    procps \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-sweep

WORKDIR /app
CMD cargo sweep --time 7 --dry-run && cargo test --workspace
