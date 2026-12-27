# GPUI-CT vendored GPUI / GPUI-CT 内置 GPUI

上游 / Upstream: https://github.com/zed-industries/gpui

基线提交 / Base revision:

```
9b5c8f975d1888f4d4c343af726f7a463d027bba
```

本目录是上游仓库在上述提交的工作区副本（不含 `.git`），随后承载
**GPUI-CT** 的通用下游修改。GPUI-CT 不是某个应用的专用分叉；补丁应
尽量保持跨平台契约一致，平台专有能力用 `cfg` 隔离，并在代码旁以
`GPUI-CT 补丁 / GPUI-CT patch` 中英双语注释标明。
This directory is a working-tree copy of upstream at the revision above
(without `.git`) plus the generic downstream modifications branded
**GPUI-CT**. GPUI-CT is not an application-specific fork; patches should
keep cross-platform contracts coherent, isolate platform-specific
capabilities with `cfg`, and carry bilingual `GPUI-CT 补丁 / GPUI-CT patch`
comments at the change site.

## 迁移总览 / Migration overview

旧 `gpui-ce` 分叉的单体 Windows/WGPU/Apple 架构在上游独立仓库中已经拆分为
`gpui_platform_windows`、`gpui_renderer_d3d11`、`gpui_renderer_metal`、
`gpui_renderer_wgpu` 等 crate。本补丁组不是逐行照搬旧补丁，而是在新架构上
重新实现同一契约；上游已经根治或架构含义已经消失的旧补丁明确退役。
The old `gpui-ce` fork's monolithic Windows/WGPU/Apple architecture has been
split in the standalone upstream repository into crates such as
`gpui_platform_windows`, `gpui_renderer_d3d11`, `gpui_renderer_metal` and
`gpui_renderer_wgpu`. This patch set is not a line-by-line transplant: it
reimplements the same contracts on the new architecture, while patches whose
root cause was fixed upstream or whose architectural meaning disappeared are
explicitly retired.

## 补丁记录 / Patch log

| 状态 / Status | 说明 / Description |
|---------------|--------------------|
| 已迁移 / migrated | `crates/gpui/src/elements/svg.rs`：svg 未显式着色时回退到级联 `window.text_style().color`，三条 SVG 绘制路径（含动画路径）统一使用继承透明度后的颜色；未着色图标不再因上游移除回退而消失。 / `svg.rs`: fall back to the cascaded `window.text_style().color` when an svg has no explicit color; all three SVG paint paths, including the animated path, consistently use the opacity-adjusted color, so uncolored icons do not disappear after upstream removed the fallback. |
| 已适配 / adapted | `crates/gpui_platform_windows/Cargo.toml` + `crates/gpui_platform/Cargo.toml`：上游已把 `windows-manifest` 移到 Windows 平台 crate；GPUI-CT 进一步把它从默认特性与 `gpui_platform` 的强制启用中移除。进程清单是应用级声明，需要 GPUI 内嵌清单的应用必须显式启用 `gpui_platform_windows/windows-manifest`。 / Upstream already moved `windows-manifest` into the Windows platform crate; GPUI-CT additionally removes it from default features and from `gpui_platform`'s forced enablement. A process manifest is application-level configuration, and applications that want GPUI's embedded manifest must explicitly enable `gpui_platform_windows/windows-manifest`. |
| 已迁移并重构 / migrated and redesigned | 版本化 `RenderImage` 与 `PlatformAtlas::get_or_update_with` 流媒体图片更新组：`crates/gpui/src/assets.rs`、`assets/image_adapter.rs`、`atlas.rs`、`platform.rs`、`window/image_atlas.rs` 以及 D3D11/Metal/WGPU/headless atlas。图片可跨帧复用稳定 `ImageId` 并以单调 `content_version` 刷新像素；同版本命中缓存，同尺寸覆盖原图块，尺寸变化或显式移除才重新分配，非法上传保留最后有效版本。共享 `AtlasState` 统一版本记账与严格上传长度校验，避免各后端行为分叉；Metal 分配前测试同步到共享校验错误契约；旧式非版本化图片插入按内容版本 0 记账，保持默认单帧图片与既有 `get_or_insert_with` 调用方兼容；`live_images` 跟踪当前绘制的最新 `Arc`，避免稳定 id 复用后保留失效弱引用。公开入口包括 `RenderImage::new_image_id`、`RenderImage::from_frames_with_id` 与兼容旧调用形态的 `RenderImage::new_with_id`。 / Versioned `RenderImage` plus the `PlatformAtlas::get_or_update_with` streaming-image update group: `crates/gpui/src/assets.rs`, `assets/image_adapter.rs`, `atlas.rs`, `platform.rs`, `window/image_atlas.rs` and the D3D11/Metal/WGPU/headless atlases. Streaming images can reuse a stable `ImageId` across frames and refresh pixels through monotonic `content_version` values; equal versions hit the cache, equal dimensions overwrite the existing tile, reallocation happens only on resize or explicit removal, and invalid uploads preserve the last valid version. The shared `AtlasState` centralizes version accounting and strict upload-size validation so backends do not diverge, and the Metal pre-allocation test follows the shared validation error contract; legacy unversioned image inserts are accounted as content version 0, preserving compatibility with default single-frame images and existing `get_or_insert_with` callers; `live_images` tracks the newest painted `Arc` instead of a potentially dead first weak reference. Public entry points include `RenderImage::new_image_id`, `RenderImage::from_frames_with_id`, and the legacy-shaped compatible `RenderImage::new_with_id`. |
| 已新增 / added | 通用交互 API 兼容组（`crates/gpui/src/styled.rs`、`elements/interactivity.rs`、`elements/deferred.rs`、`window.rs`）：`Styled::refine_style` 在链式构建中合并既有 `StyleRefinement`；`on_mouse_down_all`/`on_mouse_move_all`/`on_mouse_up_all` 暴露不按阶段、按钮或 hitbox 悬停状态预过滤的低层鼠标监听，供分割条、窗口拖拽等自行判定命中区域；`Deferred::priority_auto` 以 prepaint 嵌套栈把嵌套弹层自动抬高一级，避免调用方手工分配全局 priority；`on_prepaint` 恢复轻量几何探针能力，在元素 prepaint 开始时携带实测 `bounds`/`content_size`，供嵌入坐标换算、覆盖层视口钳制与布局观测使用。四者均非应用专有逻辑，且附带覆盖 hitbox 外事件、多层嵌套顺序与逐帧 prepaint 几何的测试。 / Generic interaction API compatibility group (`crates/gpui/src/styled.rs`, `elements/interactivity.rs`, `elements/deferred.rs`, `window.rs`): `Styled::refine_style` merges an existing `StyleRefinement` in builder chains; `on_mouse_down_all`/`on_mouse_move_all`/`on_mouse_up_all` expose low-level mouse listeners not prefiltered by phase, button or hitbox hover state for split panes, window dragging and similar interactions that make their own hit decisions; `Deferred::priority_auto` uses the prepaint nesting stack to raise nested popovers one level automatically, avoiding hand-allocated global priorities; `on_prepaint` restores the lightweight geometry-probe capability by carrying measured `bounds`/`content_size` when element prepaint begins, serving embedded coordinate conversion, overlay viewport clamping and layout observation. None is application-specific, and tests cover outside-hitbox events, multi-level nested ordering and per-frame prepaint geometry. |
| 已迁移并增强 / migrated and enhanced | 跨平台 `SurfaceSource` 负载契约：`PaintSurface` 不再直接携带 macOS-only 图像缓冲字段，而是在支持平台携带穷尽匹配的 `SurfaceSource`。Metal 继续消费 CoreVideo buffer；Windows 新增 `SurfaceSource::WindowsD3d11Texture`；不支持外部 surface 的平台不携带源字段，WGPU 对 surfaces batch 显式忽略但不伪装支持。 / Cross-platform `SurfaceSource` payload contract: `PaintSurface` no longer directly carries a macOS-only image-buffer field; on supported platforms it carries an exhaustively matched `SurfaceSource`. Metal continues to consume CoreVideo buffers, Windows adds `SurfaceSource::WindowsD3d11Texture`, platforms without external-surface sources omit the field, and WGPU explicitly ignores surface batches without pretending to support them. |
| 已迁移并增强 / migrated and enhanced | D3D11 共享设备/外部纹理 surface 组：`crates/gpui/src/platform/windows_d3d11_texture.rs`、`elements/surface.rs`、`scene.rs`、`window.rs`、`crates/gpui_renderer_d3d11/src/directx_devices.rs`、`directx_renderer.rs`、`build.rs`、`shaders.hlsl`、`crates/gpui_platform_windows/src/graphics.rs` 与 `window.rs`。嵌入方可把同一 D3D11 设备上的 `ID3D11Texture2D` 包装为 `WindowsD3d11TextureFrame`，不经 CPU 像素或图集上传直接交给 GPUI 采样。渲染器在导入前验证同设备 COM 身份、非零尺寸、单纹理非 MSAA、`D3D11_BIND_SHADER_RESOURCE`、BGRA/RGBA8（含对应 sRGB）格式与调用方声明尺寸；SRV 按 COM `IUnknown` 身份缓存、按帧驱逐，并用 RAII 守卫在成功/失败路径统一解绑像素着色器槽位。surface 使用独立管线与每绘制常数缓冲，按不透明/预乘 alpha 契约以 One/InvSrcAlpha 预乘混合；硬件设备创建包含 `D3D11_CREATE_DEVICE_VIDEO_SUPPORT`，并强制启用、读回验证 `ID3D11Multithread` 保护；没有硬件 DXGI 适配器时，窗口与无头渲染回退到 WARP 软件适配器，WARP 因拒绝视频创建标志而仅按渲染设备创建。公开契约要求生产者在提交 surface 前把写入排在 GPUI 同一 immediate context（或做等价同步）。 / D3D11 shared-device/external-texture surface group: `crates/gpui/src/platform/windows_d3d11_texture.rs`, `elements/surface.rs`, `scene.rs`, `window.rs`, `crates/gpui_renderer_d3d11/src/directx_devices.rs`, `directx_renderer.rs`, `build.rs`, `shaders.hlsl`, `crates/gpui_platform_windows/src/graphics.rs` and `window.rs`. Embedders can wrap an `ID3D11Texture2D` created on GPUI's own D3D11 device as a `WindowsD3d11TextureFrame` and hand it to GPUI sampling without CPU pixels or atlas upload. Before import the renderer validates same-device COM identity, non-zero dimensions, single-texture non-MSAA shape, `D3D11_BIND_SHADER_RESOURCE`, BGRA/RGBA8 formats (including corresponding sRGB forms) and caller-declared dimensions. SRVs are cached by COM `IUnknown` identity, evicted frame-by-frame, and unbound through an RAII guard on success and failure paths alike. Surfaces use a dedicated pipeline and per-draw constant buffer and blend as opaque/premultiplied alpha with One/InvSrcAlpha. Hardware-device creation includes `D3D11_CREATE_DEVICE_VIDEO_SUPPORT` and forcibly enables plus read-back-verifies `ID3D11Multithread` protection; when no hardware DXGI adapter exists, windowed and headless rendering fall back to the WARP software adapter, which is created as a rendering-only device because WARP rejects the video creation flag. The public contract requires producers to enqueue writes on GPUI's same immediate context before submitting a surface (or perform equivalent synchronization). |
| 已迁移 / migrated | GPU 上下文、设备丢失与 surface 错误反馈：`PlatformWindow::gpu_context()` 在 Windows/D3D11 下返回按值克隆 COM 引用的 `(ID3D11Device, ID3D11DeviceContext)`；`gpu_device_lost()` 报告设备缺失/移除状态；`gpu_surface_error()` 报告最近一帧外部 surface 校验、SRV 创建或绘制失败。设备重建后快照必须重新获取，嵌入方可把 surface 拒绝计入自身连续失败阈值并回退。 / GPU context, device-loss and surface-error feedback: `PlatformWindow::gpu_context()` returns `(ID3D11Device, ID3D11DeviceContext)` with by-value cloned COM references on Windows/D3D11; `gpu_device_lost()` reports a missing/removed device; `gpu_surface_error()` reports validation, SRV-creation or draw failure for external surfaces in the latest frame. Snapshots must be reacquired after device recreation, and embedders can count surface rejection toward their own consecutive-failure threshold and fall back. |
| 已迁移 / migrated | D3D11 设备丢失恢复韧性：`crates/gpui_platform_windows/src/window/events.rs`、`vsync_worker.rs`。设备/渲染器恢复失败不再跨 wndproc panic，也不再杀死 vsync 线程；失败重新置位设备失效标志，后续 vsync 周期持续重试，成功恢复后才安排强制重绘。 / D3D11 device-loss recovery resilience: `crates/gpui_platform_windows/src/window/events.rs` and `vsync_worker.rs`. Device/renderer recovery failure neither panics across the wndproc boundary nor kills the vsync thread; failure re-arms device invalidation and later vsync cycles keep retrying, while a forced redraw is scheduled only after successful recovery. |
| 已迁移 / migrated | `ClickState` 逐 DPI 化：`crates/gpui_platform_windows/src/window.rs` 与 `window/events.rs`。构造、`WM_SETTINGCHANGE` 与 `WM_DPICHANGED` 都使用 `GetSystemMetricsForDpi(SM_CX/CYDOUBLECLK, dpi)` 刷新双击空间容差；测试模块显式导入 `USER_DEFAULT_SCREEN_DPI`。 / Per-DPI `ClickState`: `crates/gpui_platform_windows/src/window.rs` and `window/events.rs`. Construction, `WM_SETTINGCHANGE` and `WM_DPICHANGED` all refresh double-click spatial tolerances through `GetSystemMetricsForDpi(SM_CX/CYDOUBLECLK, dpi)`; the test module explicitly imports `USER_DEFAULT_SCREEN_DPI`. |
| 已适配 / adapted | `WM_DPICHANGED` 组：`crates/gpui_platform_windows/src/window.rs` 与 `window/events.rs` 在新上游架构上用 `pending_dpi_change_frame` 取代旧布尔抑制标志。编程式 placement 记录目标 frame，`WM_DPICHANGED` 据此避免系统建议矩形造成二次缩放；全屏窗口只用建议矩形定位目标显示器，再按新 DPI 重新铺满显示器物理范围；最大化窗口经 `place_maximized` 按真实边框外延工作区；缩放因子变化时刷新缓存的 `WindowsDisplay`。 / `WM_DPICHANGED` group: `crates/gpui_platform_windows/src/window.rs` and `window/events.rs` replace the old boolean suppression flag with `pending_dpi_change_frame` in the new upstream architecture. Programmatic placements record their intended frame so `WM_DPICHANGED` does not double-scale through the suggested rectangle; fullscreen windows use the suggestion only to locate their target monitor and then re-cover that monitor's physical bounds at the new DPI; maximized windows use `place_maximized` to dilate the work area by the real border thickness; cached `WindowsDisplay` snapshots refresh when scale factors change. |
| 已迁移 / migrated | IME 坐标取整：`window/events.rs` 的组合串 caret 与 `window.rs` 的 `update_ime_position` 在逻辑到物理转换中取整而非截断，避免分数倍缩放下候选窗偏移近一个物理像素。 / IME coordinate rounding: composition-carets in `window/events.rs` and `update_ime_position` in `window.rs` round logical-to-physical coordinates instead of truncating, preventing nearly one physical pixel of candidate-window displacement at fractional scale factors. |
| 已迁移 / migrated | `WM_GETMINMAXINFO` 最小尺寸向上取整：`window/events.rs` 使用 ceil，分数倍缩放下不会把窗口最小逻辑尺寸向下截断近一个物理像素。 / `WM_GETMINMAXINFO` minimum-size ceiling: `window/events.rs` uses ceil so fractional scale factors cannot truncate the logical minimum by almost one physical pixel. |
| 已退役 / retired | `WM_GETMINMAXINFO` 最大化裁剪到工作区：旧补丁存在的原因是旧分叉移除了 `WS_CAPTION`，Windows 因此把无边框窗口最大化到整个屏幕并覆盖任务栏。新上游架构始终保留 `WS_CAPTION` 并经 `WM_NCCALCSIZE` 隐藏标题栏，系统默认最大化行为已经落在工作区；GPUI-CT 不再重写 `ptMaxSize`/`ptMaxPosition`。残余边界情况：owner 窗口会带 `WS_POPUP`，若未来允许其最大化仍需人工复核。 / Maximize-to-work-area rewriting in `WM_GETMINMAXINFO`: the old patch existed because the old fork removed `WS_CAPTION`, causing Windows to maximize borderless windows over the whole screen and taskbar. The new upstream architecture always keeps `WS_CAPTION` and hides the titlebar through `WM_NCCALCSIZE`, so the system's default maximization already targets the work area; GPUI-CT no longer rewrites `ptMaxSize`/`ptMaxPosition`. Remaining edge case: owned windows receive `WS_POPUP`, so if they ever become maximizable the behavior should be manually revisited. |
| 已迁移 / migrated | 还原最小化时总是调整渲染器：`window/events.rs` 不再因为该尺寸消息同时负责恢复 placement 而跳过 renderer resize；最小化期间交换链有意保持过期，尺寸、DPI 或最大化状态可能已变化。尺寸未变时 renderer resize 自身空转。 / Always resize the renderer on restore-from-minimized: `window/events.rs` no longer skips renderer resize merely because the same size message restores placement; the swap chain is deliberately stale while minimized, and size, DPI or maximize state may have changed. Renderer resize is a no-op when the size is unchanged. |
| 已迁移并改进 / migrated and improved | `WM_NCCALCSIZE` 最大化顶部内缩：`window/events.rs` 使用 `DefWindowProc` 实际计算出的底部垂直内缩量，而不是借用水平方向内缩量；该度量在垂直方向严格正确。 / `WM_NCCALCSIZE` maximized top inset: `window/events.rs` uses the actual bottom vertical inset computed by `DefWindowProc` rather than borrowing the horizontal inset, making the metric correct for the vertical axis. |
| 已迁移并重构 / migrated and redesigned | 命中测试补丁组：`crates/gpui/src/platform.rs`、`window.rs`、`platform/test/window.rs`、`platform/test/window/simulation.rs`、`frame_records.rs` 与 `crates/gpui_platform_windows/src/window/events.rs`。平台回调现在接收 Windows 正在询问的客户区逻辑坐标，而不是复用上一次鼠标事件位置；GPUI 按 hit-test 返回的顶层优先顺序匹配窗口控制 hitbox。缓存帧的窗口控制 hitbox 进入 paint-record 树并随缓存重放收集，替代旧的独立索引；Windows 无主题 fallback 使用逐轴/逐边真实边框厚度。其他平台不再需要逐一补空实现，因为 trait 提供默认 no-op。 / Hit-test patch group: `crates/gpui/src/platform.rs`, `window.rs`, `platform/test/window.rs`, `platform/test/window/simulation.rs`, `frame_records.rs` and `crates/gpui_platform_windows/src/window/events.rs`. The platform callback now receives the client logical coordinate Windows is querying rather than reusing the last mouse-event position; GPUI matches window-control hitboxes in the topmost-first order returned by hit testing. Window-control hitboxes for cached frames enter the paint-record tree and are collected during replay, replacing the old separate index; the Windows no-theme fallback uses the real per-axis/per-side frame thicknesses. Other backends no longer need individual empty stubs because the trait provides a default no-op. |
| 已迁移 / migrated | DirectManipulation DPI 重置：`crates/gpui_platform_windows/src/window/direct_manipulation.rs` 将触控板手势记住的逻辑滚动偏移通过 `Rc<Cell<_>>` 与外层处理器共享，并在 `set_scale_factor` 时清零，避免跨 DPI 手势用不同除数的新旧值做差产生滚动跳变。 / DirectManipulation DPI reset: `crates/gpui_platform_windows/src/window/direct_manipulation.rs` shares remembered logical touchpad-scroll offsets with the outer handler through `Rc<Cell<_>>` and zeroes them in `set_scale_factor`, preventing an in-flight cross-DPI gesture from diffing values computed with different divisors into a spurious scroll jump. |
| 已适配 / adapted | 隐藏标题栏 Dialog 样式：`crates/gpui_platform_windows/src/window.rs`。旧补丁把隐藏标题栏 Dialog 改到 `WS_EX_TOOLWINDOW` 家族；新上游普通隐藏标题栏窗口并非该家族，而是保留 `WS_CAPTION`/`WS_THICKFRAME` 并用 `WM_NCCALCSIZE` 与 DWM 可见边框测量管理外观。GPUI-CT 因架构差异只移除隐藏标题栏 Dialog 的 `WS_EX_DLGMODALFRAME`，避免约 10px 可见粗边框，同时保留 `WS_THICKFRAME` 边框度量；不迁移 `WS_EX_TOOLWINDOW`，因为它会让新架构跳过可见边框厚度测量并改变任务栏/工作区语义。 / Hidden-titlebar Dialog styling: `crates/gpui_platform_windows/src/window.rs`. The old patch moved hidden-titlebar dialogs into the `WS_EX_TOOLWINDOW` family; in the new upstream architecture normal hidden-titlebar windows are not tool windows — they retain `WS_CAPTION`/`WS_THICKFRAME` while `WM_NCCALCSIZE` and DWM visible-border measurement own the appearance. Because of that architectural difference GPUI-CT only removes `WS_EX_DLGMODALFRAME` for hidden-titlebar dialogs, avoiding the roughly 10px visible thick border while retaining `WS_THICKFRAME` frame metrics. It deliberately does not migrate `WS_EX_TOOLWINDOW`, which would make the new architecture skip visible-frame measurement and alter taskbar/work-area semantics. |
| 已退役 / retired | svg 原点取消取整的旧隐藏补丁：旧分叉让 svg 浮点原点不经 `round_half_toward_zero` 对齐，以优先保证视觉居中；上游独立仓库已改用固有宽高比居中计算，并用 `monochrome_svg_bounds_are_independent_of_mask_resolution` 明确保护像素对齐行为。直接移植会破坏该上游不变量，GPUI-CT 因此保留上游取整实现。若未来仍观察到图标居中问题，应先用视觉回归证据重新评估，而不是恢复旧补丁。 / Old hidden patch removing svg-origin rounding: the old fork left fractional svg origins unrounded by `round_half_toward_zero` to prioritize visual centering; standalone upstream now centers through intrinsic aspect-ratio calculation and explicitly protects pixel snapping with `monochrome_svg_bounds_are_independent_of_mask_resolution`. Porting the old patch would violate that upstream invariant, so GPUI-CT keeps upstream rounding. If icon-centering problems are still observed, they should be re-evaluated with visual regression evidence rather than blindly restoring the old patch. |
| 外移适配 / adapted outside the vendor tree | `gpui_elements/editable_text` 组件与文本对齐补丁组：上游独立 GPUI 仓库没有 `gpui_elements` crate，也没有等价 editable text element；GPUI-CT 作为通用 vendor 仍不保留这个应用组件 crate。本仓库已在应用侧新增 `crates/gpui-ct-elements`，把该输入引擎移植到上游 cosmic-text 文本系统与元素/输入处理契约，同时保留单行/多行、IME、撤销重做、剪贴板、鼠标框选与居中/右对齐能力；其他应用不能假设 vendor 本身提供该兼容层。 / `gpui_elements/editable_text` component and text-alignment patch group: the standalone upstream GPUI repository has neither a `gpui_elements` crate nor an equivalent editable-text element, and GPUI-CT as a generic vendor tree still does not carry that application-component crate. This repository instead adds the application-side `crates/gpui-ct-elements`, porting the input engine to upstream's cosmic-text text system and element/input-handler contracts while preserving single/multiline editing, IME, undo/redo, clipboard, mouse selection and center/right alignment. Other applications must not assume the vendor tree itself provides this compatibility layer. |
| 已退役 / retired | 逐后端命中测试空实现：新 `PlatformWindow::on_hit_test_window_control` trait 方法带默认 no-op，实现与类型系统契约由编译器集中约束，Linux/macOS/web/headless 不再需要空补丁。 / Per-backend hit-test no-op stubs: the new `PlatformWindow::on_hit_test_window_control` trait method has a default no-op, so Linux/macOS/web/headless no longer require individual empty patches and the contract is centrally enforced by the type system. |
| 保持回退 / remains reverted | 相对圆角（CSS `border-radius: N%`）绘制期支持：旧分叉已整体回退；语义改由应用构建期按标准控件高度换算为绝对像素。GPUI-CT 继续不携带该补丁。 / Paint-time relative corner radii (CSS `border-radius: N%`): the old fork fully reverted this patch; its semantics are instead converted by the application at build time into absolute pixels using the standard control height. GPUI-CT continues not to carry it. |
| 已新增 / added | Rust 1.100+ rustdoc/Clippy 兼容组（`crates/gpui_macros/src/gpui_macros.rs`、`crates/bench_metrics/src/bench_metrics.rs`、`crates/gpui/src/elements/text.rs`、`elements/interactivity.rs`、`elements/list.rs`、`platform.rs`、`window.rs` 与 `crates/gpui_renderer_d3d11/src/directx_renderer.rs`）：把宏与外部文档链接改成新版 rustdoc 可解析的形式，公开文档不再链接私有、特性门控或平台门控不可见的项目（包括 Windows 专有 `win32` 模块在 Linux 文档目标下的提及），并让 Linux 专有解析 API 的提及跨平台可文档化；同时清理新版 Clippy 指出的冗余 `clone`/`into` 与嵌套 `Ok(...?)` 返回。仅修正文档链接、措辞与无副作用 lint，不改变运行行为。 / Rust 1.100+ rustdoc/Clippy compatibility group (`crates/gpui_macros/src/gpui_macros.rs`, `crates/bench_metrics/src/bench_metrics.rs`, `crates/gpui/src/elements/text.rs`, `elements/interactivity.rs`, `elements/list.rs`, `platform.rs`, `window.rs` and `crates/gpui_renderer_d3d11/src/directx_renderer.rs`): convert macro and external documentation links into forms accepted by current rustdoc, stop linking public documentation to private, feature-gated or platform-gated invisible items (including the mention of the Windows-only `win32` module when documenting for Linux), make the mention of the Linux-only parsing API documentable on every host, and remove redundant `clone`/`into` calls plus nested `Ok(...?)` returns reported by current Clippy. This only repairs documentation links, wording and side-effect-free lints without changing runtime behavior. |
| 已新增 / added | Web 画廊 `build-std` 配置规范化（`crates/gpui_platform_web/examples/hello_web/.cargo/config.toml`）：`["std,panic_abort"]` 改为两个数组元素 `["std", "panic_abort"]`，按 Cargo 文档明确表达 build-std crate 列表，避免依赖配置数组到逗号参数转换的非规范行为；不改变启用的 std crate 集合。 / Web gallery `build-std` configuration normalization (`crates/gpui_platform_web/examples/hello_web/.cargo/config.toml`): change `["std,panic_abort"]` into the two array elements `["std", "panic_abort"]`, explicitly expressing the build-std crate list in Cargo's documented form instead of relying on noncanonical config-array-to-comma-argument conversion; the enabled std crates are unchanged. |

## 验证记录 / Verification record

以下验证已在本次迁移工作区执行；需要 GPU/窗口系统的测试使用本机 Windows
环境，跨平台检查为交叉编译 `cargo check`（不链接、不运行目标二进制）。
The following verification ran in this migration workspace. GPU/window-system
tests used the local Windows environment; cross-platform checks are
cross-compilation `cargo check` runs (they neither link nor run target
binaries).

- `./script/release-notes check`：通过 / passed.
- `cargo test -p gpui --lib`：901 项通过、3 项忽略；其中 `prepaint_listeners_observe_measured_geometry_every_frame` 已按 GPUI 规则临时移除回调调用确认失败 / 901 passed and 3 ignored; `prepaint_listeners_observe_measured_geometry_every_frame` was additionally break-the-code verified by temporarily removing the callback invocation.
- `cargo test -p gpui_renderer_d3d11 --lib`：8 项通过，包括外部 surface 预乘 alpha、尺寸不匹配拒绝、异设备拒绝与 WARP 共享设备创建契约；预乘混合测试已按 GPUI 规则做过反向破坏验证 / 8 passed, including external-surface premultiplied alpha, size-mismatch rejection, foreign-device rejection and the WARP shared-device creation contract; the premultiplied-blend test was also break-the-code verified as required by GPUI rules.
- `cargo test -p gpui_platform_windows --lib`：131 项通过、1 项忽略；隐藏标题栏 Dialog 回归在修复前已确认失败 / 131 passed and 1 ignored; the hidden-titlebar Dialog regression was confirmed failing before its fix.
- `cargo check -p gpui --target x86_64-unknown-linux-gnu` 与 `cargo check -p gpui --target aarch64-apple-darwin`：核心跨平台契约可编译 / the core cross-platform contract compiles.
- 下游消费验证：FFmpegGUI 根工作区 `cargo check`、`cargo test --workspace`（411 项单元测试 + 11 项 doctest 通过）以及 FFmpegSplit 独立工作区 `cargo check`、`cargo test --workspace`（649 项单元测试 + 11 项 doctest 通过） / downstream consumer validation: FFmpegGUI root-workspace `cargo check` and `cargo test --workspace` (411 unit tests + 11 doctests passed), plus FFmpegSplit independent-workspace `cargo check` and `cargo test --workspace` (649 unit tests + 11 doctests passed).

Rust 1.101.0 与重建 CI 的本次核验在 Windows x86_64 本机完成；Linux compositor、macOS 与 ARM runner 腿只能在 GitHub-hosted runner 上最终实证。
The Rust 1.101.0 and rebuilt-CI verification below ran on the local Windows x86_64 host; the Linux compositor, macOS and ARM runner legs can only receive final empirical coverage on GitHub-hosted runners.

- `cargo +1.101.0 fmt --all -- --check`：通过 / passed.
- `cargo +1.101.0 check --locked --workspace`：通过 / passed.
- `cargo +1.101.0 clippy --locked --workspace --release --all-targets --all-features -- --deny warnings`：通过 / passed.
- `cargo +1.101.0 nextest run --locked --workspace --exclude gpui_visual_tests --lib --bins --tests --no-fail-fast`：34 个测试二进制在本机 Windows 环境下合计 1399 项通过、0 项失败、26 项跳过；CI 桌面会话通常额外运行 4 项窗口管理用例 / 34 test binaries passed 1399 tests in aggregate on the local Windows host, with 0 failures and 26 skipped; CI desktop sessions normally run four additional window-manager cases.
- `cargo +1.101.0 test --locked --workspace --exclude gpui_visual_tests --doc --no-fail-fast`：23 个 doctest 目标合计 88 项通过、0 项失败、11 项忽略 / 23 doctest targets passed 88 tests in aggregate, with 0 failures and 11 ignored.
- `cargo +1.101.0 check --locked -p gpui_platform --no-default-features`：通过，覆盖 Windows 无默认特性契约 / passed, covering the Windows no-default-features contract.
- `cargo tree --locked -p gpui_platform --features bench-support -e normal,build,dev,features`：未引入 `test-support` 特性 / did not pull in the `test-support` feature.
- `RUSTDOCFLAGS='-D warnings' cargo +1.101.0 doc --locked --workspace --no-deps`：通过 / passed.
- `node script/release-notes check`：346 个 fragment 通过；`node --test script/lib/release-notes.test.mjs`：8 项通过 / 346 fragments passed; the release-notes unit suite passed 8 tests.
- `cargo +1.101.0 check --locked -p gpui_renderer_metal --all-targets --target aarch64-apple-darwin`：通过，覆盖 Metal atlas 分配前校验测试的 macOS 编译 / passed, covering macOS compilation of the Metal atlas pre-allocation validation test.
- `actionlint` v1.7.12 校验 `.github/workflows/ci.yml` 通过；`bash -n .github/scripts/linux-window-tests.sh`、`.github/scripts/web-browser-smoke.sh` 与 `script/sync-lockfile` 通过 / actionlint v1.7.12 passed for `.github/workflows/ci.yml`; the Linux window-test script, WebAssembly browser-smoke script and lockfile-sync script passed Bash syntax validation.
- `cargo +1.101.0 check --locked -p gpui_platform_web --no-default-features --target wasm32-unknown-unknown` 与 `cargo +1.101.0 check --locked -p gpui_platform --no-default-features --target wasm32-unknown-unknown`：通过，覆盖 stable 单线程 Wasm 契约 / both passed, covering the stable single-threaded Wasm contract.
- `script/sync-lockfile crates/gpui_platform_web/examples/hello_web` 后，`cargo +nightly-2026-11-30 build --locked --target wasm32-unknown-unknown --bins`：通过，覆盖画廊 atomic/shared-memory 构建 / after deriving the gallery lockfile, the nightly atomic/shared-memory gallery build passed for all bins.
- 本机以 Trunk 0.21.14 offline 模式、动态端口与 wasm-bindgen 0.2.130 实证裁剪后的画廊可被服务：HTTP 200、`Cross-Origin-Embedder-Policy: require-corp`、`Cross-Origin-Opener-Policy: same-origin`，并生成 input/font-fallback/queue/http-client/waker 五组 wasm-bindgen 产物 / locally verified with Trunk 0.21.14 offline mode, a dynamic port and wasm-bindgen 0.2.130 that the pruned gallery serves HTTP 200 with `Cross-Origin-Embedder-Policy: require-corp` and `Cross-Origin-Opener-Policy: same-origin`, and produces the input, font-fallback, queue, HTTP-client and waker wasm-bindgen artifacts.
- 本机 Chrome 159 对同一服务执行浏览器测试：worker 队列 8 workers × 128 rounds × 4096 items 通过，waker 生命周期 256 次投递与 listener 清理通过；HTTP client 的 8 个 worker 响应、3 个中止请求、超时与 dropped-request abort 通过；Canvas emoji/变体/ZWJ/CJK/阿拉伯语策略、剪贴板镜像、焦点外光标与截图诊断路径通过。Linux + Chrome for Testing 158 的最终组合仍由 CI runner 实证 / the local Chrome 159 browser tests against the same server passed the worker queue (8 workers × 128 rounds × 4096 items), waker lifecycle (256 deliveries and listener cleanup), HTTP client (8 worker responses, 3 aborted requests, timeouts and dropped-request aborts), and Canvas fallback checks (emoji, variation selectors, ZWJ, CJK/Arabic policy, clipboard mirror, unfocused cursor and screenshot diagnostics). The final Linux + Chrome for Testing 158 combination remains validated by CI runners.

## 更新方法 / Updating

在本仓库根目录执行（解包前先把 `README.md`/`README.en.md`/`README.upstream.md`
与本文件挪到临时位置，解包后再按下方 README 安排合并还原）：
Run in the repository root (move `README.md`/`README.en.md`/`README.upstream.md`
and this file aside first, then merge them back per the README arrangement
below):

```sh
curl -L -o gpui.tar.gz https://github.com/zed-industries/gpui/archive/<new-rev>.tar.gz
tar -xzf gpui.tar.gz -C . --strip-components=1
```

更新后必须逐项核对本文件，重新应用仍需要的 GPUI-CT 补丁并退役已被上游
根治的补丁；涉及渲染/平台行为的变化应同步更新 release-note fragment，
并按 `AGENTS.md` 要求先写回归测试、确认失败，再修复并确认通过。
After updating, review every entry in this file, reapply the GPUI-CT patches
that are still needed and retire those fixed upstream. Rendering/platform
behavior changes should update release-note fragments as well and follow
`AGENTS.md`: write the regression test first, confirm it fails, then fix it
and confirm it passes.

### 内容清理 / Content cleanup

GPUI-CT 是下游补丁仓库，上游的仓库治理设施对本仓库没有意义。以下内容
已自仓库删除（同步上游 tarball 会全部带回，每次更新后必须重新删除）：
As a downstream patch repository, upstream's repository-governance
facilities mean nothing here. The following content has been removed from
this repository (syncing an upstream tarball brings all of it back, so the
removal must be repeated after every update):

| 路径 / Path | 删除理由 / Removal rationale |
|-------------|------------------------------|
| `.github/` | 上游 zed 的 CI workflows、PR 模板与 actions——下游不使用 zed 的 CI 基础设施；当前 `.github/workflows/ci.yml`、`.github/scripts/linux-window-tests.sh` 与 `.github/scripts/web-browser-smoke.sh` 是 GPUI-CT 刻意重建/保留的最小质量门、Linux 窗口测试入口与 WebAssembly 浏览器冒烟入口，不属于应删除的上游设施 / upstream zed's CI workflows, PR template and actions — downstream does not use zed's CI infrastructure; the current `.github/workflows/ci.yml`, `.github/scripts/linux-window-tests.sh` and `.github/scripts/web-browser-smoke.sh` are GPUI-CT's deliberately rebuilt/kept minimal quality gate, Linux window-test entry point and WebAssembly browser-smoke entry point, not removable upstream facilities |
| `website/` | gpui 宣传网站（astro 项目），与库无关 / the gpui promotional website (an astro project), unrelated to the library |
| `docs/`（保留 `docs/src/reference/`） | 上游设计/概念/教程文档，在线可查；`docs/src/reference/` 保留是因为 `migrations.md` 是 release-notes 体系的 fragment 聚合写入目标 / upstream design/concept/tutorial documents, available online; `docs/src/reference/` stays because `migrations.md` is the fragment-aggregation write target of the release-notes system |
| `.agents/`、`.claude/` | 上游 AI 代理工作流技能（gpui-bench/merge/pr-review 等 zed 流程） / upstream AI-agent workflow skills (zed-specific processes) |
| `.delta/` | 上游社区 issue/PR triage 自动化 / upstream community issue/PR triage automation |
| `.config/` | nextest/typos 上游 CI 配置（本地验证使用 cargo test） / nextest/typos upstream CI configuration (local verification uses cargo test) |
| `.cargo/ci-config.toml` | CI 专用配置；`.cargo/config.toml` 保留（macOS 部署目标是跨平台编译正确性要件） / CI-only configuration; `.cargo/config.toml` stays (the macOS deployment target is a cross-platform compilation correctness requirement) |
| `CODE_OF_CONDUCT.md`、`CONTRIBUTING.md`、`RELEASING.md` | 上游社区治理与 zed 内部发布流程 / upstream community governance and zed-internal release process |
| `script/check-licenses`、`check-todos`、`gpui-bench-compare`、`setup-sccache*`、`licenses/` | 上游 CI 配套脚本；`script/release-notes` 与 `script/lib/` 保留（补丁 fragment 校验体系），`script/sync-lockfile` 也保留（Web 画廊独立工作区的锁定文件派生前提） / upstream CI companion scripts; `script/release-notes` and `script/lib/` stay (the patch-fragment check system), and `script/sync-lockfile` also stays (it derives the web gallery standalone workspace's lockfile) |

刻意保留的非显然项 / Deliberately kept non-obvious items:

- `assets/fonts/`：`crates/gpui/src/svg_renderer.rs` 以 `include_bytes!`
  编译期内嵌，删除即编译失败 / compile-time embedded by
  `crates/gpui/src/svg_renderer.rs` through `include_bytes!` — removing it
  breaks compilation
- `AGENTS.md`：本文件更新流程引用其「先写回归测试」规范 / referenced by
  this file's updating procedure for its regression-test-first discipline
- `RELEASE_NOTES.md` 与 `docs/src/reference/`：`script/release-notes`
  的读取/聚合目标 / the read/aggregation targets of `script/release-notes`
- `script/sync-lockfile`：`crates/gpui_platform_web/examples/hello_web`
  是不提交自身 `Cargo.lock` 的独立工作区；WebAssembly CI 必须从根锁定文件
  派生同一依赖图后才能使用 `--locked` 构建 / the web gallery is a standalone
  workspace that does not commit its own `Cargo.lock`; WebAssembly CI must derive
  the same dependency graph from the root lockfile before building with `--locked`
- `release_notes/` 全部 fragment：GPUI-CT 自有补丁条目与上游在途条目
  混杂且无机械可分前缀，整体保留并随同步自然更替 / all fragments —
  GPUI-CT's own patch entries are intermixed with upstream pending entries
  without any mechanically separable prefix, so the set is kept whole and
  naturally rotates with each sync
- `Cargo.lock`、`rust-toolchain.toml`、`rustfmt.toml`、`clippy.toml`：
  可复现构建与风格一致性要件 / reproducible-build and style-consistency
  requirements

### README 安排 / README arrangement

仓库根部的 `README.md` / `README.en.md` 是 GPUI-CT 自己的中英双语说明；
上游原版 README 保留在 `README.upstream.md`。同步上游时 tarball 会带回
新的上游 `README.md`——它必须并入/替换 `README.upstream.md`，绝不可
覆盖 GPUI-CT 的门面文件。
The repository-root `README.md` / `README.en.md` pair is GPUI-CT's own
bilingual documentation; the original upstream README is preserved in
`README.upstream.md`. Syncing upstream brings back a new upstream `README.md`
in the tarball — it must be merged into/replace `README.upstream.md` and must
never overwrite GPUI-CT's front-page files.
