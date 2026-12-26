#![cfg(target_os = "windows")]
#![doc = include_str!("../README.md")]

mod directx_atlas;
mod directx_devices;
mod directx_renderer;
#[cfg(any(test, feature = "headless-renderer"))]
mod headless;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use anyhow::{Context, Result};
use windows::Win32::Foundation::HWND;

use directx_devices::{DirectXDevices, try_to_recover_from_device_lost};
pub use directx_renderer::D3D11Renderer;
#[cfg(any(test, feature = "headless-renderer"))]
pub use headless::D3D11HeadlessRenderer;

/// Text rendering preferences used by the D3D11 glyph shaders.
#[derive(Clone, Copy)]
pub struct FontRenderingParams {
    pub gamma_ratios: [f32; 4],
    pub grayscale_enhanced_contrast: f32,
    pub subpixel_enhanced_contrast: f32,
    pub is_bgr: bool,
}

/// Shared D3D11 devices for windows in one graphics session.
#[derive(Clone)]
pub struct D3D11Session {
    devices: DirectXDevices,
    disable_direct_composition: bool,
    invalidate_devices: Arc<AtomicBool>,
}

impl D3D11Session {
    /// Creates the device set shared by the windows of a platform instance.
    pub fn new(disable_direct_composition: bool) -> Result<Self> {
        Ok(Self {
            devices: DirectXDevices::new().context("Creating DirectX devices")?,
            disable_direct_composition,
            invalidate_devices: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Whether windows need a DirectComposition presentation target.
    pub fn uses_direct_composition(&self) -> bool {
        !self.disable_direct_composition
    }

    /// Creates the renderer for a window with the platform's font preferences.
    pub fn create_renderer(
        &self,
        hwnd: HWND,
        font_params: FontRenderingParams,
    ) -> Result<D3D11Renderer> {
        D3D11Renderer::new(
            hwnd,
            &self.devices,
            self.disable_direct_composition,
            font_params,
            self.invalidate_devices.clone(),
        )
        .context("Creating DirectX renderer")
    }

    /// Rebuilds one window's resources using the recovered session's devices.
    pub fn recover_renderer(&self, renderer: &mut D3D11Renderer) -> Result<()> {
        renderer.handle_device_lost(&self.devices)
    }

    /// 重新武装设备失效标志，使下个 vsync 周期重试恢复。GPUI-CT 补丁。
    /// / Re-arm device invalidation so the next vsync cycle retries recovery.
    /// GPUI-CT patch.
    pub fn rearm_device_invalidation(&self) {
        self.invalidate_devices.store(true, Ordering::Release);
    }

    /// True for snapshots of the same session, including after device replacement.
    pub fn same_session(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.invalidate_devices, &other.invalidate_devices)
    }

    /// Returns a check for the frame thread. On device loss the callback receives
    /// the replacement session snapshot to install before drawing again.
    pub fn device_monitor(
        &self,
        on_recovered: impl Fn(&D3D11Session) + Send + 'static,
    ) -> impl FnMut() -> Result<()> + Send + 'static {
        let mut graphics = self.clone();
        move || {
            let device_lost = unsafe { graphics.devices.device.GetDeviceRemovedReason() };
            if let Err(error) = device_lost {
                log::error!("DirectX device lost detected: {error:?}");
            } else if !graphics.invalidate_devices.swap(false, Ordering::Acquire) {
                return Ok(());
            }

            // Recreating the device too soon after loss can leave windows blank.
            std::thread::sleep(Duration::from_millis(350));
            graphics.devices = match try_to_recover_from_device_lost(|| {
                DirectXDevices::new()
                    .context("Failed to recreate new DirectX devices after device lost")
            }) {
                Ok(devices) => devices,
                Err(error) => {
                    // GPUI-CT 补丁 / GPUI-CT patch：恢复失败会消耗失效标志；重新武装，
                    // 否则 removed-reason 已恢复为 Ok 的设备可能永远不再重试。
                    // / A failed recovery consumes the invalidation flag; re-arm it,
                    // or a device whose removed reason has returned to Ok may never
                    // retry again.
                    graphics.invalidate_devices.store(true, Ordering::Release);
                    return Err(error);
                }
            };
            log::info!("DirectX devices successfully recreated.");

            on_recovered(&graphics);
            Ok(())
        }
    }
}
