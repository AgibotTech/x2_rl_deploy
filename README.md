# X2 RL Deployment 1.1

[简体中文](README-cn.md)

## Contents

1. [Overview](#1-overview)
2. [Requirements](#2-requirements)
3. [Documentation](#3-documentation)
4. [License](#4-license)

## 1. Overview

Run a bundled dance policy for the Lingxi X2 in MuJoCo, then use the example controller and ONNX inference code as a starting point for your own reinforcement learning (RL) policy. This delivery is for simulation only.

**Supported model: Lingxi X2 T2.5 (lx2501, 29-DoF humanoid).** The bundled robot configuration, mesh assets, joint ordering, and policy model are all calibrated for this model. The configuration lives in `x2_rl_deploy_mujoco/configuration/robot/lx2501_3_t2d5/`; select `lx2501_3_t2d5` when starting the simulator. For any other model, replace the robot configuration, meshes, and policy, then re-check the joint ordering and default pose.

[![X2 reinforcement learning dance demo](docs/assets/demo-cover.png)](docs/assets/demo.mp4)

Click the cover image to play the demo video (about 33 seconds, 3072×1728): the bundled policy loaded in MuJoCo running the dance motion.

## 2. Requirements

**We recommend running in a Docker container on an x86_64 Ubuntu 22.04 desktop.** The host needs a local X11 session and a PS5 controller connected via USB, but does not need ROS 2. The container uses Ubuntu 22.04, ROS 2 Humble with CycloneDDS, and ONNX Runtime `1.23.2`. Rendering uses the CPU by default; `bash container/run.sh --gpu` passes the host NVIDIA GPU through instead. End-to-end validation in a clean environment is pending.

## 3. Documentation

- [Getting started](docs/en/getting-started.md) covers host preparation, building the image, starting and entering the container, and building the workspace.
- [Usage examples](docs/en/usage-examples.md) cover credential setup, simulator startup, joystick verification, running the dance demo, and replacing the ONNX policy.
- [Communication topology](rl_deploy_topology.png) shows the reference message flow.
- [Licenses and redistribution](LICENSES.md) lists the grant for bundled AgiBot materials and the upstream license obligations.

## 4. License

Original code and documentation in this repository are licensed under [Mulan PSL v2](LICENSE). The bundled prebuilt simulator, policy model, and robot assets were developed or trained by AgiBot and are granted to customers with this delivery for use, modification, and redistribution; third-party dependencies remain under their own licenses. See [Licenses and redistribution](LICENSES.md).
