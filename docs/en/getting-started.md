# Getting started

[Project home](../../README.md) · [简体中文](../cn/getting-started.md)

## Contents

1. [Prepare the host](#1-prepare-the-host)
2. [Build the image and start the container](#2-build-the-image-and-start-the-container)
3. [Enter the container and build the workspace](#3-enter-the-container-and-build-the-workspace)

## 1. Prepare the host

Use an x86_64 Linux host with Docker and a local X11 session. Ubuntu 22.04 is recommended. Connect a PS5 controller to the host using a USB data cable before starting the container. This workflow is for MuJoCo simulation only. Run all ROS processes inside the same container. Keep any physical robot disconnected and leave host ROS and the official `mc` stopped.

In a desktop terminal, confirm that `echo "$DISPLAY"` prints a value and that `command -v xhost` finds the command. On Ubuntu, install `x11-xserver-utils` if `xhost` is missing.

## 2. Build the image and start the container

Run these commands from the delivery directory on the host. The image uses Ubuntu 22.04, ROS 2 Humble with CycloneDDS, and ONNX Runtime pinned to `1.23.2`.

**First use: build the image.** Skip this step if your image already includes `ros-humble-sros2`. Rebuild older images.

```bash
bash container/build_image.sh
```

**Start the container.** With the controller connected, run:

```bash
bash container/run.sh
```

Add `--gpu` for hardware rendering:

```bash
bash container/run.sh --gpu
```

The default uses software rendering and needs no NVIDIA GPU; `--gpu` passes the host GPU into the container through the NVIDIA Container Toolkit for MuJoCo. Both modes create the same container name, `x2-rl-deploy`.

| Option | Behaviour | Requirement |
| --- | --- | --- |
| No option | Software rendering | No NVIDIA GPU needed |
| `--gpu` | Passes the GPU through the NVIDIA Container Toolkit | `nvidia-smi` and the `nvidia` container runtime on the host |

`--gpu` first checks for `nvidia-smi` on the host and for the `nvidia` runtime registered with Docker, and fails instead of silently falling back to CPU. Confirm the GPU is visible with:

```bash
docker exec -it x2-rl-deploy nvidia-smi -L
```

Output means the GPU was passed through. The image itself does not contain NVIDIA user-space libraries; the container runtime injects them under `--gpu`, so a container started with the default options shows no `nvidia-smi` output.

When you see the container shell prompt at `/workspace`, **leave that terminal open**. Exiting the shell stops and removes the container, not the image. If `docker exec` reports `No such container`, rerun the start command above; you do not need to rebuild the image. If Docker reports a permission error and your account is already in the `docker` group, run `newgrp docker` as a separate command in that host terminal.

To use the Aliyun APT mirror, run `APT_MIRROR=mirrors.aliyun.com bash container/build_image.sh` from the same host directory. Set `BASE_IMAGE` independently to select the base image.

The build downloads the ONNX Runtime C++ CPU archive from GitHub first and falls back to the PhotoPrism mirror. If neither is reachable, set `ONNXRUNTIME_URL` to a trusted HTTPS download URL; `APT_MIRROR` remains independent. Every source must serve the same archive, which is checked against a pinned SHA-256 digest.

**Change mirrors yourself if downloads time out.** Building the image downloads dependencies from APT sources and GitHub (or a fallback mirror). If a download times out, the connection resets, or it stalls for a long time, the current network cannot reach the default source. In that case, switch to a reachable mirror or download URL yourself: use `APT_MIRROR` for APT sources and `ONNXRUNTIME_URL` for ONNX Runtime. These mirrors are not services provided by this delivery package; their availability depends on your actual network environment.

The run script selects a device automatically when exactly one path matches `/dev/input/by-id/*-event-joystick`. To select the device manually, run `JOYSTICK_DEVICE=/dev/input/eventN bash container/run.sh` from the same host directory. Replace `/dev/input/eventN` with the controller's actual input event device path. The default container name is `x2-rl-deploy`. The container uses an isolated bridge network and `ROS_LOCALHOST_ONLY=1` without host networking or `--privileged`. The GUI uses the host's X11 session, which must provide a valid `DISPLAY`.

## 3. Enter the container and build the workspace

Open a new host terminal and enter the running container:

```bash
docker exec -it x2-rl-deploy bash
```

Build the workspace inside the container, then source ROS and the workspace. After building, run both `source` commands in each new container shell.

```bash
cd /workspace
bash container/build.sh
source /opt/ros/humble/setup.bash
source /workspace/install/local_setup.bash
```

After the build succeeds, keep the container running and follow the [usage examples](usage-examples.md#1-run-the-dance-demo) to start the simulator and controller.
