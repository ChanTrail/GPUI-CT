# GPUI-CT

[简体中文](README.md) | [English](README.en.md)

[![CI](https://github.com/ChanTrail/GPUI-CT/actions/workflows/ci.yml/badge.svg)](https://github.com/ChanTrail/GPUI-CT/actions/workflows/ci.yml)

ChanTrail's modified version of GPUI — a generic downstream patch set on top of upstream [zed-industries/gpui](https://github.com/zed-industries/gpui). GPUI-CT is not an application-specific fork: patches keep cross-platform contracts coherent, isolate platform-specific capabilities behind `cfg`, and are marked in place with bilingual `GPUI-CT 补丁 / GPUI-CT patch` comments.

> The original upstream README is preserved verbatim in [README.upstream.md](README.upstream.md); for GPUI's own introduction, quick start, documentation and ecosystem, refer to that file and [gpui.rs](https://gpui.rs).

## Baseline

Upstream revision:

```
9b5c8f975d1888f4d4c343af726f7a463d027bba
```

## Key differences from upstream

See [GPUI_CT_PATCHES.md](GPUI_CT_PATCHES.md) for the full per-patch log, migration states, explicit retirements and verification records; user-facing behavior changes carry fragments in `release_notes/`. Summary:

### Rendering and textures

- **Versioned `RenderImage` with in-place atlas updates**: streaming images (e.g. video frames) reuse a stable `ImageId` and refresh pixels in place through monotonic `content_version` values — equal versions hit the cache, invalid uploads preserve the last valid version, and textures are no longer destroyed and rebuilt every frame
- **External D3D11 surfaces on Windows**: a same-device `ID3D11Texture2D` is handed to GPUI sampling without any CPU copy — the platform prerequisite for GPU-decoded video/capture direct rendering; includes shared-device access (`gpu_context`), device-loss recovery and per-frame surface error feedback (`gpu_surface_error`)
- **Cascaded SVG text-color fallback**: svgs without an explicit color no longer disappear after upstream removed the fallback

### Windows platform

- **PerMonitorV2 DPI fix series**: `WM_DPICHANGED` double-scaling on programmatic placement, per-DPI double-click tolerances, IME/minimum-size rounding, renderer resize on restore-from-minimized, touchpad scroll jumps across DPI changes, and more
- **Window-control hit testing**: matched by the real coordinate Windows is querying in topmost-first order, with cached-frame hitboxes entering the paint-record tree
- **Hidden-titlebar Dialog thick-border fix** and the maximized top-inset vertical-metric correction
- **`windows-manifest` is now explicit opt-in**: a process manifest is application-level configuration and the library no longer force-embeds one

### Interaction APIs

- `Styled::refine_style`: merge an existing `StyleRefinement` in builder chains
- Low-level `on_mouse_down_all` / `on_mouse_move_all` / `on_mouse_up_all`: no phase/button/hover prefiltering, letting split panes and window dragging make their own hit decisions
- Automatic nested priorities for `deferred` popovers (`priority_auto`)
- `on_prepaint` geometry probe: measured `bounds`/`content_size` delivered when an element's prepaint begins

## What is not included

- **The `editable_text` input component**: an application-component crate from gpui-ce that does not belong in a generic vendor tree; applications needing it should implement or copy their own compatibility layer
- **Paint-time relative corner radii** (`border-radius: N%`): retired; the semantics should be resolved to absolute pixels by the application at build time

## Usage

Same workspace structure as upstream: `gpui` provides the UI types, `gpui_platform` connects them to the operating system, and the two are upgraded together. Windows applications that want GPUI's embedded manifest must explicitly enable `gpui_platform_windows/windows-manifest`; applications shipping their own process manifest need no extra steps.

## Continuous integration

GitHub Actions `CI` uses Rust 1.101.0 to run locked compilation, release-mode Clippy and tests on five native desktop runners (Windows x86_64/ARM64, Linux x86_64/ARM64 and macOS ARM64). Regular workspace tests use `cargo-nextest` process isolation, and the Windows/macOS runners are pinned to the major versions upstream genuinely tests so `latest` cannot migrate silently. Regular tests follow upstream's contract and exclude `gpui_visual_tests`, whose daily visual-baseline infrastructure is not restored in this repository. Linux additionally checks the X11 and Wayland backends in isolation and runs real window integration tests inside private Xvfb/Openbox and headless Sway instances, while Windows additionally checks the no-default-features configuration and real clipboard round trips. The WebAssembly job checks the `wasm32-unknown-unknown` build with `multithreaded` disabled on the stable toolchain, then uses hash-pinned Trunk, wasm-bindgen CLI and Chrome for Testing builds to build and run the atomic shared-memory gallery smoke suite, covering wasm-bindgen loading, the worker queue, HTTP client, Canvas font fallback and waker lifecycle. The Ubuntu quality gate runs rustfmt, verifies the `bench-support`/`test-support` feature boundary, builds API documentation with warnings fatal, and validates the release-note fragments plus their unit tests. The repository-root `rust-toolchain.toml` pins the same version as CI; the aggregate `CI pass` job can be the single required branch-protection check.

## Syncing with upstream

Follow "更新方法 / Updating" in [GPUI_CT_PATCHES.md](GPUI_CT_PATCHES.md): review every patch entry, reapply the patches that are still needed, retire those fixed upstream, and update release-note fragments and verification records alongside.

## License

Same as upstream: [Apache-2.0](LICENSE-APACHE). Downstream patches are published under Apache-2.0 as well.
