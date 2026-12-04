FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

# Runtime libraries for ffmpeg and the waifu2x-ncnn-vulkan binaries.
# build-essential supplies gcc, which the Rust crate uses to compile its stb shim.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        curl \
        ffmpeg \
        git \
        libvulkan1 \
        pkg-config \
        unzip \
        wget \
    && rm -rf /var/lib/apt/lists/*

# Edition 2024 needs a current stable toolchain. Ubuntu packages are too old.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
ENV PATH="/root/.cargo/bin:${PATH}"

# Move Dandere2x's files to /dandere2x/
RUN mkdir /dandere2x/
RUN git clone --recurse-submodules --progress https://github.com/aka-katto/dandere2x.git /dandere2x/dandere2x

# Build dandere2x_rust and download the waifu2x binaries into src/externals.
RUN cd /dandere2x/dandere2x/src/ && bash /dandere2x/dandere2x/src/unix_setup.sh

COPY --from=ghcr.io/astral-sh/uv:0.13.12 /uv /uvx /bin/
WORKDIR /dandere2x/dandere2x/src
RUN uv sync --frozen --no-dev

ENTRYPOINT ["uv", "run", "python", "main.py"]

ENV NVIDIA_DRIVER_CAPABILITIES=all
