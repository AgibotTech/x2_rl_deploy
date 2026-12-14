#!/usr/bin/env bash
set -eo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
keystore="$HOME/.x2-sros2/keystore"
role=${1:-}

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

case "$role" in
    init|sim|joy|controller|diagnostics) ;;
    *) fail "Usage: bash container/secure_demo.sh {init|sim|joy|controller [config]|diagnostics}" ;;
esac
if [[ "$role" == controller ]]; then
    (( $# <= 2 )) || fail 'controller accepts at most one configuration path.'
else
    (( $# == 1 )) || fail "$role accepts no additional arguments."
fi

check_artifacts() {
    local checked_role=$1 artifact path
    for artifact in cert.pem key.pem identity_ca.cert.pem permissions_ca.cert.pem governance.p7s permissions.p7s; do
        path="$keystore/enclaves/x2/$checked_role/$artifact"
        [[ -s "$path" && -r "$path" ]] || fail "Missing security artifact: $path. Run the init command first."
    done
}

if [[ "$role" != init ]]; then
    check_artifacts "$role"
fi

[[ -r /opt/ros/humble/setup.bash ]] || fail 'Run this inside the x2-rl-deploy container.'
source /opt/ros/humble/setup.bash
export RMW_IMPLEMENTATION=rmw_cyclonedds_cpp ROS_LOCALHOST_ONLY=1 ROS_DOMAIN_ID=0
unset CYCLONEDDS_URI

if [[ "$role" == init ]]; then
    umask 077
    mkdir -p -- "${keystore%/*}"
    [[ ! -e "$keystore" && ! -L "$keystore" ]] || fail "Keystore already exists: $keystore"
    staging=$(mktemp -d -- "${keystore%/*}/.staging.XXXXXXXX")
    trap 'rm -rf -- "$staging"' EXIT
    ros2 security create_keystore "$staging"
    ros2 security generate_artifacts -k "$staging" -p "$root/container/security_policy.xml" \
        -e /x2/joy /x2/controller /x2/sim /x2/diagnostics
    for enclave in joy controller sim diagnostics; do
        for artifact in cert.pem key.pem identity_ca.cert.pem permissions_ca.cert.pem governance.p7s permissions.p7s; do
            [[ -s "$staging/enclaves/x2/$enclave/$artifact" ]] || fail "Incomplete security artifacts for $enclave."
        done
    done
    # Launching needs only the signed files, public CAs and enclave identities.
    rm -rf -- "$staging/private"
    mv -T -- "$staging" "$keystore"
    trap - EXIT
    printf 'Created secure demo keystore at %s\n' "$keystore"
    exit 0
fi

export ROS_SECURITY_ENABLE=true ROS_SECURITY_STRATEGY=Enforce
export ROS_SECURITY_KEYSTORE="$keystore" ROS_SECURITY_ENCLAVE_OVERRIDE="/x2/$role"

case "$role" in
    sim|controller)
        [[ -r "$root/install/local_setup.bash" ]] || fail 'Build the workspace with bash container/build.sh first.'
        source "$root/install/local_setup.bash"
        ;;
esac
case "$role" in
    sim)
        cd "$root/x2_rl_deploy_mujoco/bin"
        exec bash ./start_sim.sh -s
        ;;
    joy) exec ros2 run joy joy_node ;;
    controller)
        cd "$root"
        exec ros2 run x2_rl_deploy_controller x2_rl_deploy_controller "${2:-x2_rl_deploy_controller/config/motion_control.yaml}"
        ;;
    diagnostics) exec ros2 topic echo /joy sensor_msgs/msg/Joy --no-daemon --field buttons ;;
esac
