# 上手指南

[项目首页](../../README-cn.md) · [English](../en/getting-started.md)

## 目录

1. [准备宿主机](#1-准备宿主机)
2. [构建镜像并启动容器](#2-构建镜像并启动容器)
3. [进入容器并构建程序](#3-进入容器并构建程序)

## 1. 准备宿主机

准备一台带 Docker 和本地 X11 会话的 x86_64 Linux 主机，推荐 Ubuntu 22.04。使用 USB 数据线把 PS5 手柄接到宿主机，再启动容器。以下流程仅用于 MuJoCo 仿真。所有 ROS 进程都在同一个容器内运行。不要连接实体机器人、启动宿主机 ROS 或官方 `mc`。

在桌面终端确认 `echo "$DISPLAY"` 有输出，且 `command -v xhost` 能找到命令。Ubuntu 上缺少 `xhost` 时，安装 `x11-xserver-utils`。

## 2. 构建镜像并启动容器

在宿主机的交付包根目录执行。镜像使用 Ubuntu 22.04、ROS 2 Humble、CycloneDDS 和固定版本 `1.23.2` 的 ONNX Runtime。

**首次使用：构建镜像。** 已包含 `ros-humble-sros2` 的镜像可跳过。旧镜像请重新构建。

```bash
bash container/build_image.sh
```

**启动容器。** 接好手柄后执行：

```bash
bash container/run.sh
```

需要硬件渲染时加 `--gpu`：

```bash
bash container/run.sh --gpu
```

默认方式使用软件渲染，不需要 NVIDIA 显卡；`--gpu` 通过 NVIDIA Container Toolkit 把宿主机 GPU 透传进容器供 MuJoCo 使用。两种方式都会创建同名容器 `x2-rl-deploy`。

| 参数 | 行为 | 前提 |
| --- | --- | --- |
| 无参数 | 软件渲染 | 无需 NVIDIA 显卡 |
| `--gpu` | 通过 NVIDIA Container Toolkit 透传 GPU | 宿主机需 `nvidia-smi` 和 `nvidia` 容器运行时 |

`--gpu` 会先检查宿主机是否有 `nvidia-smi` 以及 Docker 是否注册了 `nvidia` 运行时，缺失时直接报错，不会静默退化为 CPU。GPU 是否生效可用以下命令确认：

```bash
docker exec -it x2-rl-deploy nvidia-smi -L
```

有输出说明 GPU 已透传。容器镜像本身不含 NVIDIA 用户态库，这些库由容器运行时在 `--gpu` 时注入，因此用默认参数启动的容器里看不到 `nvidia-smi` 输出。

看到 `/workspace` 下的容器提示符后，**保留这个终端**。退出该 shell 会停止并自动删除容器，但不会删除镜像。若 `docker exec` 提示 `No such container`，先重新执行上面的启动命令，不用重建镜像。若提示 Docker 权限不足且已加入 `docker` 组，可先在该宿主机终端单独执行 `newgrp docker`。

如需使用阿里云 APT 镜像，在宿主机的同一目录执行 `APT_MIRROR=mirrors.aliyun.com bash container/build_image.sh`。`BASE_IMAGE` 可独立设置，用于选择基础镜像。

ONNX Runtime C++ CPU 包默认先尝试 GitHub，失败则尝试 PhotoPrism 镜像。若两者均不可达，可用 `ONNXRUNTIME_URL` 指定可信的 HTTPS 下载地址，并同时按需设置 `APT_MIRROR`。所有来源必须提供相同的压缩包，构建会校验固定的 SHA-256。

**下载超时请自行换源。** 构建镜像会从 APT 源和 GitHub（或备用镜像）下载依赖。若出现下载超时、连接被重置或长时间无响应，说明当前网络无法访问默认源，需要使用者自行更换为可访问的镜像源或下载地址：APT 源通过 `APT_MIRROR` 更换，ONNX Runtime 通过 `ONNXRUNTIME_URL` 更换。上述镜像并非本交付包提供的服务，其可用性取决于实际网络环境。

启动脚本会在 `/dev/input/by-id/*-event-joystick` 中查找设备，只有唯一匹配时才自动选择。需要手动选择时，在宿主机的同一目录执行 `JOYSTICK_DEVICE=/dev/input/eventN bash container/run.sh`，把 `/dev/input/eventN` 换成该手柄对应的实际事件设备路径。容器默认名称为 `x2-rl-deploy`，使用隔离的桥接网络和 `ROS_LOCALHOST_ONLY=1`，无需 host 网络或 `--privileged`。图形显示沿用宿主机的 X11 会话，宿主机需提供有效的 `DISPLAY`。

## 3. 进入容器并构建程序

在宿主机新开一个终端，进入已启动的容器：

```bash
docker exec -it x2-rl-deploy bash
```

在容器内构建，然后加载 ROS 与工作区环境。构建完成后，每个新容器 shell 都要执行下面两条 `source` 命令。

```bash
cd /workspace
bash container/build.sh
source /opt/ros/humble/setup.bash
source /workspace/install/local_setup.bash
```

构建成功后，保留容器运行，前往[使用示例](usage-examples.md#1-运行舞蹈示例)启动仿真和控制器。
