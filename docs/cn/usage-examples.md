# 使用示例

[项目首页](../../README-cn.md) · [English](../en/usage-examples.md)

## 目录

1. [运行舞蹈示例](#1-运行舞蹈示例)
2. [PS5 手柄验收 SOP](#2-ps5-手柄验收-sop)
3. [替换 ONNX 策略](#3-替换-onnx-策略)

## 1. 运行舞蹈示例

本示例仅用于仿真。先按[上手指南](getting-started.md)接好 PS5 手柄、启动 `x2-rl-deploy` 容器并构建程序。保留容器启动终端（不计入下面的编号），**从上到下依次新开终端 1 → 2 → 3 → 4**。每组命令的第一行在宿主机执行，其余命令在进入容器后执行。

在已启动的容器终端初始化一次安全凭证。凭证保存在容器内，重建容器后需要重新初始化。

```bash
cd /workspace
bash container/secure_demo.sh init
```

### 终端 1：启动 MuJoCo

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh sim
```

选择 `lx2501_3_t2d5`。窗口打开后保持终端运行。`-s` 会清除上次的型号选择缓存。

### 终端 2：发布手柄数据

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh joy
```

看到 `Opened joystick` 后保持终端 2 运行，不要按 `Ctrl+C`。镜像已预装 `ros-humble-joy`，宿主机不用安装 ROS 手柄节点。

### 终端 3：监听并核对按键

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh diagnostics
```

按[手柄验收 SOP](#2-ps5-手柄验收-sop)逐个核对四个面键。确认后可关闭终端 3，保留终端 2。

### 终端 4：启动控制器

从 `/workspace` 启动，避免相对路径找不到配置和模型。默认策略为 `kuailechongbai.onnx`。

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh controller
```

### 运行舞蹈并退出

保持终端 **1、2、4** 运行。需要重置初始位姿时，在 MuJoCo 窗口按 `Backspace`。

手柄四个面键的含义：**叉键（×）** 零力矩、**圆键（○）** 阻尼、**三角键（△）** 关节位控、**方键（□）** RL 策略。

1. 按**三角键（△）**进入关节位控，松开并在首次按下后 2 秒内再按一次，等待回到默认姿态。
2. 按同样的方式按**方键（□）**进入 RL 策略，确认终端 4 打印 `Switch to RL_DEFAULT`，并观察舞蹈动作。
3. 按**圆键（○）**退出舞蹈，确认终端 4 打印 `Switch to DAMPING_DEFAULT`。阻尼不是急停。
4. 需要彻底卸力时按**叉键（×）**，进入 `PASSIVE_DEFAULT`（零力矩）——机器人会失去支撑力，慎用。

结束时，在各自终端按 `Ctrl+C` 停止进程，再退出容器启动终端，或在宿主机执行 `docker stop x2-rl-deploy`。

### 鉴权自测

初始化后，在容器中查看 `~/.x2-sros2/keystore/enclaves/x2/*/permissions.xml`。确认各角色的 `<default>` 均为 `DENY`。只有 `joy` 允许发布 `/joy`，只有 `controller` 允许发布四组关节命令。仿真和控制器都启动后，检查日志是否有安全配置或 DDS 权限错误，再用手柄确认位控、RL 和阻尼流程。一次按下或持续按住位控／RL 键不应切换模式。

安全配置将容器内能读取角色私钥的进程视为受信任。只在仿真容器中运行受信任的程序。

## 2. PS5 手柄验收 SOP

每次只按一个面键，在终端 3 看哪一项从 `0` 变 `1`；松开后该项应回到 `0`。下面第一行未按键，第二行第 3 项响应，即 `buttons[2]`（索引从 `0` 开始）。

```text
array('i', [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
array('i', [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
```

控制器启动后默认处于 `PASSIVE_DEFAULT`。模式见[控制器源码](../../x2_rl_deploy_controller/src/motion_control_node.cc)，实体键映射以本机实测为准。

| `/joy` 零起始索引 | 模式 | 源码注释中的 PS5 面键 |
| --- | --- | --- |
| `buttons[0]` | `PASSIVE_DEFAULT`（零力矩） | 叉键（×） |
| `buttons[1]` | `DAMPING_DEFAULT`（阻尼） | 圆键（○） |
| `buttons[2]` | `JOINT_DEFAULT`（关节位控） | 三角键（△） |
| `buttons[3]` | `RL_DEFAULT`（RL 策略） | 方键（□） |

- **没有 `/joy` 数据**：先确认终端 2 没被停掉。若没有 `Opened joystick`，在宿主机执行 `ls -l /dev/input/by-id/*-event-joystick`，按[上手指南](getting-started.md#2-构建镜像并启动容器)核对设备映射。
- **索引不符**：先核对映射，不要试舞蹈；如果控制器已启动，先停止它。

## 3. 替换 ONNX 策略

1. 停止容器内的示例控制器。在宿主机上的交付包根目录，将自行训练并导出的 ONNX 模型放入 `x2_rl_deploy_controller/config/rl_model/`。本例使用文件名 `my_policy.onnx`。
2. 在宿主机编辑 `x2_rl_deploy_controller/config/motion_control.yaml`，更新 `rl_config.policy.path`，保留同一 `rl_config` 下的其他配置。路径从控制器启动目录 `/workspace` 解析。[控制器配置](../../x2_rl_deploy_controller/config/motion_control.yaml)

   ```yaml
   rl_config:
     policy:
       type: "onnx"
       device: "cpu"
       path: "x2_rl_deploy_controller/config/rl_model/my_policy.onnx"
   ```

3. 对照训练时的设置，核对模型输入输出的名称和形状，以及观测顺序、缩放、帧堆叠、关节顺序、默认位姿与动作转换。若策略契约与示例不同，在宿主机按需修改 `motion_control_node.cc` 的 `RlDefault()` 及相关配置。仅替换模型路径无法适配不同的策略契约。[控制器源码](../../x2_rl_deploy_controller/src/motion_control_node.cc)
4. 如果改过 C++，先[在容器内重新构建](getting-started.md#3-进入容器并构建程序)。然后按[终端 4 的步骤](#终端-4启动控制器)重启控制器，检查模型加载日志，再验证仿真动作。回退时恢复原配置和代码；改过代码则重新构建后再启动。
