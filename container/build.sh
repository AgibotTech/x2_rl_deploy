#!/usr/bin/env bash
set -eo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
source /opt/ros/humble/setup.bash
colcon build --merge-install --base-paths aimdk_msgs x2_rl_deploy_controller \
    --cmake-args -DBUILD_TESTING=OFF
