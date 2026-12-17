# syntax=docker/dockerfile:1
#
# Fily in a container. Build:   docker build -t fily .
# Run (see docker/fily-docker): the window is drawn on the host's Wayland or X11 display.

FROM archlinux:base-devel AS build
RUN pacman -Syu --noconfirm --needed rust pkgconf wayland && pacman -Scc --noconfirm
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY vendor ./vendor
RUN cargo build --release --locked

FROM archlinux:latest
# GUI libraries are loaded at run time (Wayland, X11, OpenGL), plus the tools Fily shells out to
RUN pacman -Syu --noconfirm --needed \
      wayland libxkbcommon libxkbcommon-x11 libx11 libxcursor libxi libxrandr \
      libglvnd mesa fontconfig \
      xdg-utils shared-mime-info \
      tar xz bzip2 zstd 7zip libarchive \
 && pacman -Scc --noconfirm
COPY --from=build /src/target/release/fily /usr/local/bin/fily
# Run as the caller's uid (`--user`) with their home mounted, so settings and the trash are the real ones
ENV HOME=/tmp
ENTRYPOINT ["fily"]
