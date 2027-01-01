# Deco in the browser (README.md, "In a browser"). Build it with `docker build -t deco-server .`
# The base images are pinned by digest; the names say what the digests are.

FROM node:22.23.5-bookworm-slim@sha256:be979e5523c76fa4d5ca4ebd3099078f220aa47ec39c48ad5b5df9314debd6eb AS interface
WORKDIR /w
COPY package.json package-lock.json ./
RUN npm ci --no-fund --no-audit
COPY index.html tsconfig.json vite.config.ts ./
COPY src src
RUN npm run build

FROM rust:1.95.0-slim-bookworm@sha256:d7482085ff5b415f84dba5647ae71606650bdef00db7aeb69f4b3d170c3e4082 AS server
WORKDIR /w
COPY . .
COPY --from=interface /w/dist dist
RUN cargo build --release --locked -p deco-server && mkdir /data

# No shell and no package manager. Debian 12, like the image that builds the program.
FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
COPY --from=server /w/target/release/deco-server /deco-server
# A new volume takes the owner of this folder.
COPY --from=server --chown=65532:65532 --chmod=700 /data /data
ENV DECO_DATA=/data
VOLUME /data
USER 65532:65532
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s CMD ["/deco-server", "health"]
ENTRYPOINT ["/deco-server"]
