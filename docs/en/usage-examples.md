# Usage examples

[Project home](../../README.md) · [简体中文](../cn/usage-examples.md)

## Contents

1. [Run the dance demo](#1-run-the-dance-demo)
2. [Verify PS5 controller input](#2-verify-ps5-controller-input)
3. [Replace the ONNX policy](#3-replace-the-onnx-policy)

## 1. Run the dance demo

This demo is for simulation only. Follow the [getting started guide](getting-started.md) to connect the PS5 controller, start `x2-rl-deploy`, and build the workspace. Keep the container launch terminal open; it does not count toward the four terminals below. **Open terminals 1 → 2 → 3 → 4 in order.** Run the first line of each block on the host and the remaining lines inside the container.

Initialize credentials once in the running container. They are stored inside the container. Initialize them again after recreating it.

```bash
cd /workspace
bash container/secure_demo.sh init
```

### Terminal 1: Start MuJoCo

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh sim
```

Select `lx2501_3_t2d5`. Leave this terminal running after the window opens. The `-s` option clears the saved model selection.

### Terminal 2: Publish joystick input

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh joy
```

After `Opened joystick` appears, leave terminal 2 running. Do not press `Ctrl+C`. The image includes `ros-humble-joy`; no ROS joystick node is needed on the host.

### Terminal 3: Monitor button input

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh diagnostics
```

[Verify all four face buttons](#2-verify-ps5-controller-input). Once verified, you can close terminal 3, but leave terminal 2 running.

### Terminal 4: Start the controller

Start from `/workspace` so the controller can find the configuration and model using relative paths. The default policy is `kuailechongbai.onnx`.

```bash
docker exec -it x2-rl-deploy bash
cd /workspace
bash container/secure_demo.sh controller
```

### Run the dance and shut down

Keep terminals **1, 2, and 4** running. To reset the initial pose, press `Backspace` in the MuJoCo window.

The four face buttons mean: **Cross (×)** zero torque, **Circle (○)** damping, **Triangle (△)** joint position control, **Square (□)** RL policy.

1. Press **Triangle (△)** for joint position control, release it, and press it again within two seconds. Wait for the default pose.
2. Use the same two-press confirmation on **Square (□)** for the RL policy. Check terminal 4 for `Switch to RL_DEFAULT` and watch the simulated robot dance.
3. Press **Circle (○)** to exit the dance. Check terminal 4 for `Switch to DAMPING_DEFAULT`. Damping is not an emergency stop.
4. Press **Cross (×)** to cut all torque and enter `PASSIVE_DEFAULT` (zero torque). The robot loses support force, so use this with care.

When finished, press `Ctrl+C` in each terminal to stop its process. Then exit the container launch terminal or run `docker stop x2-rl-deploy` on the host.

### Verify DDS access control

After initializing credentials, inspect `~/.x2-sros2/keystore/enclaves/x2/*/permissions.xml` inside the container. Each grant should default to `DENY`. Only `joy` can publish `/joy`, and only `controller` can publish the four joint command topics. Check both application logs for security setup and DDS permission errors, then verify position control, RL, and damping with the joystick. A single press or a held button should leave the current mode unchanged when requesting position control or RL.

Processes with access to the enclave private keys are trusted. Run only trusted programs inside this simulation container.

## 2. Verify PS5 controller input

Press one face button at a time. In terminal 3, look for a value that changes from `0` to `1` when pressed and back to `0` when released. In the example below, no button is pressed on the first line. The third entry changes on the second line, so the index is `buttons[2]` (indices start at `0`).

```text
array('i', [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
array('i', [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
```

The controller starts in `PASSIVE_DEFAULT`. Mode assignments come from the [controller source](../../x2_rl_deploy_controller/src/motion_control_node.cc). Verify the physical button mapping on your device.

| Zero-based `/joy` index | Mode | PS5 face button in source comments |
| --- | --- | --- |
| `buttons[0]` | `PASSIVE_DEFAULT` (zero torque) | Cross (×) |
| `buttons[1]` | `DAMPING_DEFAULT` (damping) | Circle (○) |
| `buttons[2]` | `JOINT_DEFAULT` (joint position control) | Triangle (△) |
| `buttons[3]` | `RL_DEFAULT` (RL policy) | Square (□) |

- **No `/joy` messages:** Check that terminal 2 is still running. If `Opened joystick` never appears, run `ls -l /dev/input/by-id/*-event-joystick` on the host and [check the device mapping](getting-started.md#2-build-the-image-and-start-the-container).
- **Unexpected indices:** Verify the mapping before trying the dance. If the controller is already running, stop it first.

## 3. Replace the ONNX policy

1. Stop the example controller inside the container. From the delivery directory on the host, place your exported ONNX model in `x2_rl_deploy_controller/config/rl_model/`. This example uses `my_policy.onnx`.
2. On the host, edit `x2_rl_deploy_controller/config/motion_control.yaml`. Update `rl_config.policy.path` and keep the remaining settings under `rl_config`. The path is relative to `/workspace`, where the controller starts. [Controller configuration](../../x2_rl_deploy_controller/config/motion_control.yaml)

   ```yaml
   rl_config:
     policy:
       type: "onnx"
       device: "cpu"
       path: "x2_rl_deploy_controller/config/rl_model/my_policy.onnx"
   ```

3. Check model input and output names and shapes, observation order, scaling, frame stacking, joint order, default pose, and action conversion against the training setup. If the policy expects a different interface, adapt `RlDefault()` in `motion_control_node.cc` and its configuration on the host as needed. A path change alone cannot adapt a different policy interface. [Controller source](../../x2_rl_deploy_controller/src/motion_control_node.cc)
4. If you changed C++, [rebuild inside the container](getting-started.md#3-enter-the-container-and-build-the-workspace). Then follow the [terminal 4 instructions](#terminal-4-start-the-controller) to restart the controller, check that the model loads, and verify the motion in simulation. To revert, restore the original configuration and code. Rebuild before restarting if you changed code.
