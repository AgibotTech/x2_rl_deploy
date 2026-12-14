# 许可与再分发说明

[English](LICENSES.md)

## 目录

1. [权利状态](#1-权利状态)
2. [随包材料授权](#2-随包材料授权)
3. [上游组件](#3-上游组件)

## 1. 权利状态

本仓库原创代码与文档采用[木兰宽松许可证第 2 版](LICENSE)。随包的预编译模拟器、策略模型和第三方依赖适用各自许可，具体授权状态见下文第 2、3 节。

## 2. 随包材料授权

以下随包材料由 AgiBot 自行开发或训练，随本交付包一并授权客户使用、修改与再分发，条款与仓库根目录 [LICENSE](LICENSE) 一致（木兰宽松许可证第 2 版）。

| 材料 | 位置 | 授权 |
| --- | --- | --- |
| 示例控制器和 ROS 消息定义 | `x2_rl_deploy_controller/`、`aimdk_msgs/` | 木兰宽松许可证第 2 版（MulanPSL-2.0），见各自 `package.xml` 的 `<license>` 字段 |
| 随包舞蹈策略 `kuailechongbai.onnx` | `x2_rl_deploy_controller/config/rl_model/` | AgiBot 自研训练模型，随包授权用于仿真运行、复现与二次开发；可再分发，需保留本说明 |
| X2 T2.5 机器人配置、场景与网格资源 | `x2_rl_deploy_mujoco/configuration/robot/lx2501_3_t2d5/` | AgiBot 原创资产，随包授权 |
| 仿真器本体（`aima-sim-*`、`aimrte-*` 系列库与 `aima-sim-app`）、MuJoCo 插件 | `x2_rl_deploy_mujoco/lib/`、`x2_rl_deploy_mujoco/bin/` | AgiBot 原创，随包授权 |
| 容器构建脚本与安全凭据脚本 | `container/` | 木兰宽松许可证第 2 版（MulanPSL-2.0） |

再分发上述材料时，须随附本说明和仓库根目录的 [LICENSE](LICENSE)；修改后的版本需注明修改。

## 3. 上游组件

以下组件来自第三方，适用其自身许可证，本仓库不再单独授予权利。

| 组件 | 版本 | 许可 | 在本交付中的形态 |
| --- | --- | --- | --- |
| [MuJoCo](https://github.com/google-deepmind/mujoco) | 3.3.7 / 3.3.8 | Apache-2.0 | `x2_rl_deploy_mujoco/lib/libmujoco.so.*` |
| [ROS 2 Humble](https://github.com/ros2) 及 `ros-humble-*` 包 | Humble | Apache-2.0 等 | 容器基础镜像 |
| [CycloneDDS](https://github.com/eclipse-cyclonedds/cyclonedds) | 随镜像 | EPL-2.0 / EDL-1.0 | 容器基础镜像 |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | 1.23.2 | MIT | 容器内 `/opt/onnxruntime` |
| `osrf/ros:humble-desktop-full` 基础镜像 | — | 按其上游声明 | `container/Containerfile` 的默认 `BASE_IMAGE` |
| [yaml-cpp](https://github.com/jbeder/yaml-cpp)、[Eigen](https://gitlab.com/libeigen/eigen)、[fmt](https://github.com/fmtlib/fmt) 等构建期依赖 | — | MIT / MPL-2.0 / BSD | 容器内系统包 |

上述组件的许可证原文由各自的发行包提供，容器镜像内可直接查阅。若需在交付物中附带全文，请从对应上游发行版获取。

