#!/usr/bin/env bash
# 构建 GPUI Web 画廊的 atomic/shared-memory Wasm 产物，并用 headless
# Chromium 执行真实浏览器冒烟测试。脚本会先核验 stable 单线程 Wasm 依赖
# 特性边界，再由 Trunk 以跨源隔离头服务画廊，最后运行 worker 队列、HTTP
# client、Canvas 字体回退与 waker 生命周期测试。 / Build the GPUI web
# gallery's atomic/shared-memory Wasm artifacts and run real browser smoke
# tests in headless Chromium. The script first verifies the stable
# single-threaded Wasm dependency-feature boundary, then serves the gallery
# through Trunk with cross-origin-isolation headers, and finally exercises the
# worker queue, HTTP client, Canvas font fallback and waker lifecycle tests.
#
# Params：
# - 无位置参数 / no positional arguments
#
# Environment:
# - `CHROME_BINARY`（string）：Chromium/Chrome 可执行文件路径 / path to the
#   Chromium or Chrome executable
# - `RUNNER_TEMP`（string，可选）：CI 临时目录 / optional CI temporary directory

set -euo pipefail

workspace="$(pwd -P)"
diagnostics="$workspace/target/ci-web"
mkdir -p "$diagnostics"
bash "$workspace/script/sync-lockfile" "$workspace/crates/gpui_platform_web/examples/hello_web"
cd "$workspace/crates/gpui_platform_web/examples/hello_web"
: "${CHROME_BINARY:?Set CHROME_BINARY to the Chromium executable path}"
export CHROME_BINARY
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_INCREMENTAL=false

# wasm-bindgen 主库与 CLI 必须逐版本一致；CI 预置带哈希的 CLI，本地运行也
# 用同一检查暴露 PATH 缺失或版本漂移。 / The wasm-bindgen library and CLI
# must match exactly; CI preinstalls a hash-pinned CLI, and local runs use the
# same check to expose a missing PATH entry or version drift.
if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo 'wasm-bindgen CLI is required on PATH' >&2
    exit 1
fi
lock_wasm_bindgen="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)"
cli_wasm_bindgen="$(wasm-bindgen --version | awk 'NR == 1 { print $2 }')"
if [[ -z "$lock_wasm_bindgen" || "$cli_wasm_bindgen" != "$lock_wasm_bindgen" ]]; then
    echo "wasm-bindgen CLI $cli_wasm_bindgen does not match Cargo.lock $lock_wasm_bindgen" >&2
    exit 1
fi

# HTTP 测试要求浏览器主线程使用非阻塞 event-listener 后端。 / The HTTP test
# requires the nonblocking event-listener backend on the browser main thread.
cargo tree --locked --target wasm32-unknown-unknown -e features,no-dev > "$diagnostics/wasm-features.txt"
if grep -F 'event-listener feature "std"' "$diagnostics/wasm-features.txt"; then
    echo 'event-listener/std must not be enabled in the Wasm gallery' >&2
    exit 1
fi

# 先用画廊自己的 atomic/shared-memory Cargo 配置构建全部示例二进制；Trunk
# 随后复用这些产物，只对浏览器测试实际使用的二进制运行 wasm-bindgen。 /
# Build all gallery binaries first with the gallery's atomic/shared-memory
# Cargo configuration. Trunk then reuses these artifacts and only runs
# wasm-bindgen for the binaries exercised by the browser tests.
cargo build --locked --target wasm32-unknown-unknown --bins --message-format=json-render-diagnostics |
    node -e '
let input = "";
process.stdin.on("data", chunk => { input += chunk; });
process.stdin.on("end", () => {
    let fresh = 0;
    let rebuilt = 0;
    for (const line of input.split(/\r?\n/)) {
        if (!line.trim()) continue;
        const message = JSON.parse(line);
        if (message.reason === "compiler-artifact") {
            if (message.fresh) fresh += 1;
            else rebuilt += 1;
        }
    }
    if (fresh + rebuilt === 0) {
        console.error("Cargo produced no compiler artifacts");
        process.exit(1);
    }
    console.log(`Gallery Cargo artifacts: ${fresh} fresh, ${rebuilt} rebuilt`);
});
'

scratch="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/gpui-web-smoke.XXXXXXXX")"
index="$(mktemp "$PWD/.smoke-index.XXXXXXXX")"
trunk_pid=''

# 停止 Trunk、保存浏览器诊断并删除临时目录；退出状态原样返回。 / Stop
# Trunk, preserve browser diagnostics and remove temporary files while
# returning the original exit status.
#
# Params：
# - 无 / none
cleanup() {
    local status=$?
    if [[ -n "$trunk_pid" ]]; then
        kill "$trunk_pid" 2>/dev/null || true
        wait "$trunk_pid" 2>/dev/null || true
    fi
    for file in "$scratch"/test_*/{chrome.log,input.png}; do
        if [[ -f "$file" ]]; then
            fixture=$(basename "$(dirname "$file")")
            cp "$file" "$diagnostics/$fixture-${file##*/}"
        fi
    done
    rm -rf "$scratch"
    rm -f "$index"
    return "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# 保留真实画廊路由与 JS，只裁剪测试不需要的 Rust pipeline；Trunk.toml 已
# 禁用自动启动脚本。`input` 在页面主线程运行，因此移除 worker 标记。 /
# Keep the real gallery routes and JavaScript while pruning Rust pipelines not
# needed by the tests; Trunk.toml already disables auto-start scripts. `input`
# runs on the page main thread, so its worker marker is removed.
awk '
    /data-trunk.*data-bin=/ && !/data-bin="(input|font-fallback-test|queue-test|http-client-test|waker-lifecycle-test)"/ { next }
    /data-bin="input"/ { sub(/ data-type="worker"/, "") }
    { print }
' index.html > "$index"

# 在不关闭 Chromium sandbox 的情况下限定使用软件 WebGL2 回退。Windows 本机
# 验证中的 Node 不能直接 spawn POSIX shell 包装器；MSYS/Cygwin 下改为直接
# 使用 Windows 可执行文件路径（本机 GPU/ANGLE 已满足这些测试），Linux CI
# 仍通过包装器固定 SwiftShader。 / Qualify the software WebGL2 fallback
# without disabling Chromium's sandbox. Node in local Windows verification
# cannot spawn a POSIX shell wrapper directly; under MSYS/Cygwin use the
# Windows executable path instead (the host GPU/ANGLE already satisfies these
# tests), while Linux CI still pins SwiftShader through the wrapper.
case "$OSTYPE" in
    msys*|cygwin*)
        if command -v cygpath >/dev/null 2>&1; then
            export CHROME="$(cygpath -w "$CHROME_BINARY")"
        else
            export CHROME="$CHROME_BINARY"
        fi
        ;;
    *)
        cat > "$scratch/chromium" <<'SH'
#!/usr/bin/env bash
exec "$CHROME_BINARY" --use-gl=angle --use-angle=swiftshader \
    --enable-unsafe-swiftshader --disable-dev-shm-usage "$@"
SH
        chmod +x "$scratch/chromium"
        export CHROME="$scratch/chromium"
        ;;
esac

# GitHub-hosted runner 是独占 VM，但固定 8080 仍会把环境假设硬编码进测试；
# 先由内核分配空闲端口再交给 Trunk。Node 已经是浏览器测试依赖，这里不再
# 额外假设 python3 存在。分配后释放存在理论竞态，bookkeeping 简单且失败
# 会表现为立即退出，比静默连接错误服务更容易诊断。 / Although a
# GitHub-hosted runner is a dedicated VM, hard-coding 8080 embeds an
# environment assumption into the test. Ask the kernel for a free port and
# pass it to Trunk. Node is already a browser-test dependency, so this does
# not additionally assume python3 exists. There is a theoretical race after
# releasing the probe socket, but the bookkeeping is simple and a conflict
# fails immediately instead of silently connecting to the wrong service.
port="$(node - <<'JS'
import("node:net").then(({ createServer }) => {
    const probe = createServer();
    probe.listen(0, "127.0.0.1", () => {
        console.log(probe.address().port);
        probe.close();
    });
});
JS
)"
case "$port" in
    ''|*[!0-9]*)
        echo "Node did not allocate a numeric loopback port: '$port'" >&2
        exit 1
        ;;
esac
origin="http://127.0.0.1:${port}"
# offline 防止 Trunk 在工具版本不匹配时静默下载未经哈希核验的替代二进制；
# 它也会让 Trunk 内部的 Cargo 调用转为离线，因此前面必须显式预构建全部
# 示例二进制，先完成依赖获取并暴露任何缺失。 / Offline mode prevents Trunk
# from silently downloading an unverified substitute binary when a tool version
# mismatches; it also makes Trunk's internal Cargo invocation offline, so the
# explicit prebuild of all example binaries above must first fetch dependencies
# and expose anything missing.
trunk serve --config Trunk.toml "$index" --html-output index.html --locked --dist "$scratch/dist" \
    --open=false --no-autoreload --skip-version-check --offline --watch "$index" --port "$port" \
    > >(tee "$diagnostics/trunk.log") 2>&1 &
trunk_pid=$!
for (( attempt = 0; attempt < 900; attempt++ )); do
    if ! kill -0 "$trunk_pid" 2>/dev/null; then
        echo 'Trunk exited before the gallery was ready' >&2
        exit 1
    fi
    if http_status=$(curl --silent --max-time 2 --dump-header "$diagnostics/headers.txt" --output /dev/null --write-out '%{http_code}' "$origin/"); then
        # Trunk 即使首次构建失败也可能开始监听；必须同时要求 HTTP 200 与
        # 非空 HTML 产物。 / Trunk may start listening even after a failed
        # first build, so require both HTTP 200 and a non-empty HTML artifact.
        if [[ "$http_status" != 200 || ! -s "$scratch/dist/index.html" ]]; then
            echo "Trunk started without a usable gallery (HTTP $http_status)" >&2
            exit 1
        fi
        if ! grep -Eiq '^cross-origin-opener-policy: *same-origin[[:space:]]*$' "$diagnostics/headers.txt" ||
           ! grep -Eiq '^cross-origin-embedder-policy: *require-corp[[:space:]]*$' "$diagnostics/headers.txt"; then
            echo 'Trunk served the gallery without its shared-memory isolation headers' >&2
            cat "$diagnostics/headers.txt" >&2
            exit 1
        fi
        break
    fi
    sleep 2
done
if (( attempt == 900 )); then
    echo 'Timed out waiting for the locked Trunk build and server' >&2
    exit 1
fi

for test in test_queue.mjs test_http_client.mjs test_canvas_fallback.mjs; do
    output="$scratch/${test%.mjs}"
    # `timeout` 先给 Node 正常退出窗口，再强制杀死失控进程。若外层 timeout
    # 越过 Node 自己的 finally 清理，则按本 fixture 独占的 user-data-dir
    # 路径补杀遗留浏览器；路径每次随机，不会匹配其他任务。 / Give Node a
    # normal exit window first, then forcibly kill a runaway process. If the
    # outer timeout bypasses Node's own finally cleanup, kill leftover browser
    # processes by this fixture's exclusive user-data-dir path; the path is
    # randomized per run and cannot match another task.
    if GPUI_BROWSER_OUTPUT="$output" timeout --kill-after=10s 180s node "$test" "$origin"; then
        :
    else
        # 不能用 `if ! command` 包住测试：`!` 会把失败取反成 0，导致此处
        # 读取不到原始退出码并把 CI 误报为成功。 / Do not wrap the test in
        # `if ! command`: `!` negates failure into 0, so this block would lose
        # the original exit status and report the CI failure as success.
        status=$?
        pkill -f "$output" 2>/dev/null || true
        exit "$status"
    fi
done
