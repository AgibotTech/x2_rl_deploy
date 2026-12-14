# Licenses and redistribution

[简体中文](LICENSES-cn.md)

## Contents

1. [Permission status](#1-permission-status)
2. [Bundled materials](#2-bundled-materials)
3. [Upstream components](#3-upstream-components)

## 1. Permission status

Original code and documentation in this repository are licensed under [Mulan PSL v2](LICENSE). The bundled prebuilt simulator, policy model, and third-party dependencies each carry their own status, described in sections 2 and 3 below.

## 2. Bundled materials

The following bundled materials were developed or trained by AgiBot and are granted to customers together with this delivery, under the same terms as the repository-root [LICENSE](LICENSE) (Mulan PSL v2).

| Material | Location | Grant |
| --- | --- | --- |
| Example controller and ROS message definitions | `x2_rl_deploy_controller/`, `aimdk_msgs/` | Mulan PSL v2, as declared in each `package.xml` `<license>` field |
| Bundled dance policy `kuailechongbai.onnx` | `x2_rl_deploy_controller/config/rl_model/` | AgiBot-trained model, granted with this delivery for simulation runs, reproduction, and further development; redistribution is permitted provided this notice is retained |
| X2 T2.5 robot configuration, scenes, and mesh assets | `x2_rl_deploy_mujoco/configuration/robot/lx2501_3_t2d5/` | Original AgiBot assets, granted with this delivery |
| Simulator binaries (`aima-sim-*`, `aimrte-*` libraries, `aima-sim-app`) and MuJoCo plugins | `x2_rl_deploy_mujoco/lib/`, `x2_rl_deploy_mujoco/bin/` | Original AgiBot work, granted with this delivery |
| Container build scripts and security credential scripts | `container/` | Mulan PSL v2 |

When redistributing the materials above, include this notice and the repository-root [LICENSE](LICENSE). Modified versions must state the modifications.

## 3. Upstream components

The following components come from third parties and remain under their own licenses. This repository grants no additional rights over them.

| Component | Version | License | Form in this delivery |
| --- | --- | --- | --- |
| [MuJoCo](https://github.com/google-deepmind/mujoco) | 3.3.7 / 3.3.8 | Apache-2.0 | `x2_rl_deploy_mujoco/lib/libmujoco.so.*` |
| [ROS 2 Humble](https://github.com/ros2) and `ros-humble-*` packages | Humble | Apache-2.0 and others | Container base image |
| [CycloneDDS](https://github.com/eclipse-cyclonedds/cyclonedds) | As shipped in the image | EPL-2.0 / EDL-1.0 | Container base image |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | 1.23.2 | MIT | `/opt/onnxruntime` inside the container |
| `osrf/ros:humble-desktop-full` base image | — | Per upstream notices | Default `BASE_IMAGE` in `container/Containerfile` |
| Build-time dependencies such as [yaml-cpp](https://github.com/jbeder/yaml-cpp), [Eigen](https://gitlab.com/libeigen/eigen), and [fmt](https://github.com/fmtlib/fmt) | — | MIT / MPL-2.0 / BSD | System packages inside the container |

Full license texts for the components above are provided by their respective distribution packages and can be read directly inside the container image. To ship the texts with a deliverable, obtain them from the corresponding upstream release.
