#!/usr/bin/env bash
# 在 x86_64 Docker 宿主机上创建并进入 MuJoCo 仿真容器。
#
# 用法：
#   bash container/run.sh          # CPU 软件渲染（默认）
#   bash container/run.sh --gpu    # 透传宿主机 NVIDIA GPU
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
name=${NAME:-x2-rl-deploy}
image=${IMAGE:-x2-rl-deploy:1.1}
enable_gpu=false

for arg in "$@"; do
    case "$arg" in
        --gpu) enable_gpu=true ;;
        -h|--help)
            printf '%s\n' 'Usage: bash container/run.sh [--gpu]'
            printf '%s\n' '  (no option)  CPU rendering, works without an NVIDIA GPU'
            printf '%s\n' '  --gpu        pass the host NVIDIA GPU via the NVIDIA Container Toolkit'
            exit 0
            ;;
        *)
            printf 'Unknown argument: %s\n' "$arg" >&2
            printf '%s\n' 'Usage: bash container/run.sh [--gpu]' >&2
            exit 1
            ;;
    esac
done

: "${DISPLAY:?Run this from the host X11 desktop session}"

device=${JOYSTICK_DEVICE:-}
if [[ -z "$device" ]]; then
    shopt -s nullglob
    devices=(/dev/input/by-id/*-event-joystick)
    if (( ${#devices[@]} != 1 )); then
        echo 'Connect the PS5 controller and set JOYSTICK_DEVICE=/dev/input/eventN.' >&2
        exit 1
    fi
    device=${devices[0]}
fi
device=$(readlink -f -- "$device")
if [[ "$device" != /dev/input/event* || ! -c "$device" ]]; then
    echo "Not a joystick event device: $device" >&2
    exit 1
fi

docker_args=(
    run --rm -it --name "$name"
    --env "DISPLAY=$DISPLAY" --env QT_X11_NO_MITSHM=1
    --mount "type=bind,source=$root,target=/workspace"
    --mount type=bind,source=/tmp/.X11-unix,target=/tmp/.X11-unix,readonly
    --device "$device:$device:r"
    --workdir /workspace
)

# 渲染后端：默认软件渲染，不需要 NVIDIA 显卡；--gpu 通过 NVIDIA Container
# Toolkit 注入驱动库，供 MuJoCo 使用硬件 GL/EGL。
if ${enable_gpu}; then
    command -v nvidia-smi >/dev/null 2>&1 || {
        echo 'ERROR: --gpu requires nvidia-smi on the host.' >&2
        exit 1
    }
    docker info --format '{{range $k, $v := .Runtimes}}{{$k}} {{end}}' 2>/dev/null \
        | grep -qw nvidia || {
        echo 'ERROR: --gpu requires the NVIDIA Container Toolkit runtime (nvidia).' >&2
        echo 'Install it, then rerun, or start without --gpu for CPU rendering.' >&2
        exit 1
    }
    docker_args+=(--gpus all --env NVIDIA_DRIVER_CAPABILITIES=all --env NVIDIA_VISIBLE_DEVICES=all)
fi

xhost +si:localuser:root >/dev/null
trap 'xhost -si:localuser:root >/dev/null' EXIT
docker "${docker_args[@]}" "$image" bash
