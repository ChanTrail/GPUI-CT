# GPUI-CT

[简体中文](README.md) | [English](README.en.md)

[![CI](https://github.com/ChanTrail/GPUI-CT/actions/workflows/ci.yml/badge.svg)](https://github.com/ChanTrail/GPUI-CT/actions/workflows/ci.yml)

ChanTrail 的 GPUI 修改版 —— 上游 [zed-industries/gpui](https://github.com/zed-industries/gpui) 的通用下游补丁集。GPUI-CT 不是某个应用的专用分叉：补丁尽量保持跨平台契约一致，平台专有能力用 `cfg` 隔离，并在改动处以 `GPUI-CT 补丁 / GPUI-CT patch` 中英双语注释标明。

> 上游原版 README 完整保留于 [README.upstream.md](README.upstream.md)；GPUI 本身的介绍、快速上手、文档与生态信息以该文件和 [gpui.rs](https://gpui.rs) 为准。

## 基线

上游提交 / Upstream baseline：

```
9b5c8f975d1888f4d4c343af726f7a463d027bba
```

## 与上游的主要差异

逐条补丁记录、迁移状态、明确退役项与验证记录见 [GPUI_CT_PATCHES.md](GPUI_CT_PATCHES.md)；对外行为变化在 `release_notes/` 配有 fragment。摘要：

### 渲染与纹理

- **版本化 `RenderImage` 与 atlas 原地更新**：流式图片（如视频帧）复用稳定 `ImageId`，按单调 `content_version` 原地刷新像素，同版本命中缓存、非法上传保留最后有效版本，不再逐帧销毁重建整张纹理
- **Windows 外部 D3D11 surface**：同设备 `ID3D11Texture2D` 不经 CPU 拷贝直接交给 GPUI 采样——GPU 解码视频/采集卡直渲的平台前提；含共享设备获取（`gpu_context`）、设备丢失恢复与逐帧 surface 错误反馈（`gpu_surface_error`）
- **SVG 级联文本色回退**：未显式着色的 svg 不再因上游移除回退而消失

### Windows 平台

- **PerMonitorV2 DPI 系列修复**：`WM_DPICHANGED` 编程式 placement 二次缩放、逐 DPI 双击容差、IME/最小尺寸取整、还原最小化渲染器尺寸、触控板跨 DPI 滚动跳变等
- **窗口控制命中测试**：按 Windows 真实查询坐标与顶层优先顺序匹配，缓存帧 hitbox 进入 paint-record 树
- **隐藏标题栏 Dialog 粗边框修复**、最大化顶部内缩垂直度量修正
- **`windows-manifest` 改为显式 opt-in**：进程清单是应用级声明，库不再强制内嵌

### 交互 API

- `Styled::refine_style`：链式构建中合并既有 `StyleRefinement`
- 低层 `on_mouse_down_all` / `on_mouse_move_all` / `on_mouse_up_all`：不做阶段/按钮/悬停预过滤，供分割条、窗口拖拽等自行判定命中
- `deferred` 嵌套弹层自动 priority（`priority_auto`）
- `on_prepaint` 几何探针：元素 prepaint 开始时携带实测 `bounds`/`content_size`

## 不包含什么

- **`editable_text` 输入组件**：gpui-ce 的应用组件 crate，不属于通用 vendor；需要的应用请自行实现或复制兼容层
- **绘制期相对圆角**（`border-radius: N%`）：已退役，语义应由应用构建期换算为绝对像素

## 使用

与上游相同的工作区结构：`gpui` 提供 UI 类型，`gpui_platform` 连接操作系统，两者一起升级。需要 GPUI 内嵌清单的 Windows 应用须显式启用 `gpui_platform_windows/windows-manifest`；自带进程清单的应用无需任何额外操作。

## 持续集成

GitHub Actions `CI` 使用 Rust 1.101.0 在五类本家桌面 runner（Windows x86_64/ARM64、Linux x86_64/ARM64、macOS ARM64）执行锁定编译、release 模式 Clippy 与测试；常规工作区测试使用 `cargo-nextest` 进程隔离，Windows/macOS runner 固定到上游真实测试的主版本以避免 `latest` 静默迁移。常规测试按上游契约排除 `gpui_visual_tests`（其每日视觉基线设施未在本仓库恢复）。Linux 额外隔离检查 X11/Wayland 后端，并在私有 Xvfb/Openbox 与 headless Sway 中运行真实窗口集成测试；Windows 额外检查无默认特性配置与真实剪贴板回环。WebAssembly job 在 stable 工具链上检查关闭 `multithreaded` 的 `wasm32-unknown-unknown` 构建，并使用固定哈希的 Trunk、wasm-bindgen CLI 与 Chrome for Testing 构建/运行 atomic shared-memory 画廊冒烟，覆盖 wasm-bindgen 装载、worker 队列、HTTP client、Canvas 字体回退与 waker 生命周期。Ubuntu 质量门统一执行 rustfmt、`bench-support`/`test-support` 特性边界核验、警告即错误的 API 文档构建，以及 release-note fragment 校验和单元测试。仓库根部 `rust-toolchain.toml` 与 CI 使用同一版本；`CI pass` 聚合 job 可作为分支保护的唯一必填检查。

## 同步上游

按 [GPUI_CT_PATCHES.md](GPUI_CT_PATCHES.md) 的「更新方法 / Updating」执行：逐项核对补丁记录，重放仍需要的补丁，退役已被上游根治的补丁，并同步更新 release-note fragment 与验证记录。

## 许可证

与上游一致：[Apache-2.0](LICENSE-APACHE)。下游补丁修改同样以 Apache-2.0 发布。
