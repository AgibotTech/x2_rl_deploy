#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
docker build --platform linux/amd64 \
    --build-arg "BASE_IMAGE=${BASE_IMAGE:-osrf/ros:humble-desktop-full}" \
    --build-arg "APT_MIRROR=${APT_MIRROR:-}" \
    --build-arg "ONNXRUNTIME_URL=${ONNXRUNTIME_URL:-}" \
    -f "$root/container/Containerfile" \
    -t "${IMAGE:-x2-rl-deploy:1.1}" "$root"
