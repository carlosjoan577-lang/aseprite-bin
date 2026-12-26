#!/bin/sh
# Regenerates engine/src/hs_shaders.{c,h}: GLSL -> SPIR-V (glslangValidator) -> Xenos microcode (xost).
# usage: tools/build_xenon_shaders.sh <xsdk> <vulkan4xenon> [glslang]     needs: make -C <xsdk> build/host/libxsc.so
set -e
X=$(realpath "$1"); V=$(realpath "$2"); G=${3:-$(command -v glslangValidator)}
cd "$(dirname "$0")/../engine"
python3 "$V/tools/build_shaders.py" --xost "$X/xenos-toolchain" --glslang "$G" --optimize --output src/hs_shaders $(ls shaders/*.vert shaders/*.frag)
