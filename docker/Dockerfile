# Ambiente de desenvolvimento: Rust, Node, WebKitGTK, MinGW (executável Windows) e Chromium.
FROM node:24-trixie-slim AS node

FROM rust:1-trixie
RUN apt-get update && apt-get install -y --no-install-recommends \
      libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev \
      gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 nsis \
      xvfb xauth x11-utils xdotool imagemagick procps dbus-x11 fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/*
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && rustup component add clippy rustfmt \
    && rustup target add x86_64-pc-windows-gnu
ENV PLAYWRIGHT_BROWSERS_PATH=/ms-playwright
RUN npx --yes playwright@1.66.1 install --with-deps chromium && chmod -R a+rX /ms-playwright
# O container roda com o usuário do host; o cache do Cargo precisa ser gravável por ele.
RUN mkdir -p /cache/cargo /cache/home && chmod -R 777 /cache
ENV HOME=/cache/home CARGO_HOME=/cache/cargo PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
WORKDIR /app
