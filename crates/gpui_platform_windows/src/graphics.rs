use std::rc::Rc;

use anyhow::Result;
use gpui::{DevicePixels, GpuSpecs, PlatformAtlas, Scene, Size, WindowBackgroundAppearance};
use windows::Win32::Foundation::HWND;

pub(crate) const WINDOWING_REQUIRES_D3D11: &str = "Windows windowing requires the `d3d11` feature";

#[cfg(feature = "d3d11")]
pub(crate) use gpui_renderer_d3d11::D3D11Session as GraphicsSession;

#[cfg(not(feature = "d3d11"))]
#[derive(Clone)]
pub(crate) enum GraphicsSession {}

#[cfg(not(feature = "d3d11"))]
impl GraphicsSession {
    pub(crate) fn new(_disable_direct_composition: bool) -> Result<Self> {
        anyhow::bail!(WINDOWING_REQUIRES_D3D11)
    }

    pub(crate) fn device_monitor(
        &self,
        _on_recovered: impl Fn(&Self) + Send + 'static,
    ) -> fn() -> Result<()> {
        match *self {}
    }

    fn uses_direct_composition(&self) -> bool {
        match *self {}
    }
}

/// Hidden Win32 tests use the real window procedure without creating a swap chain.
#[derive(Clone)]
pub(crate) enum WindowGraphics {
    D3D11(GraphicsSession),
    #[cfg(test)]
    Unrendered,
}

impl WindowGraphics {
    pub(crate) fn uses_direct_composition(&self) -> bool {
        match *self {
            Self::D3D11(ref session) => session.uses_direct_composition(),
            #[cfg(test)]
            Self::Unrendered => false,
        }
    }

    pub(crate) fn create_renderer(&self, _hwnd: HWND) -> Result<GraphicsRenderer> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref session) => {
                let params = crate::direct_write::system_font_rendering_params();
                Ok(GraphicsRenderer::D3D11(
                    session.create_renderer(_hwnd, params.into())?,
                ))
            }
            #[cfg(not(feature = "d3d11"))]
            Self::D3D11(ref session) => match *session {},
            #[cfg(test)]
            Self::Unrendered => Ok(GraphicsRenderer::Unrendered),
        }
    }
}

pub(crate) enum GraphicsRenderer {
    #[cfg(feature = "d3d11")]
    D3D11(gpui_renderer_d3d11::D3D11Renderer),
    #[cfg(test)]
    Unrendered,
}

impl GraphicsRenderer {
    #[cfg(feature = "d3d11")]
    pub(crate) fn recover(&mut self, session: &GraphicsSession) -> Option<Result<()>> {
        match self {
            Self::D3D11(renderer) => Some(session.recover_renderer(renderer)),
            #[cfg(test)]
            Self::Unrendered => None,
        }
    }

    pub(crate) fn mark_drawable(&mut self) {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref mut renderer) => renderer.mark_drawable(),
            #[cfg(test)]
            Self::Unrendered => {}
        }
    }

    pub(crate) fn resize(&mut self, _size: Size<DevicePixels>) {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref mut renderer) => renderer.resize(_size),
            #[cfg(test)]
            Self::Unrendered => {}
        }
    }

    pub(crate) fn draw(
        &mut self,
        _scene: &Scene,
        _background: WindowBackgroundAppearance,
    ) -> Result<()> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref mut renderer) => renderer.draw(_scene, _background),
            #[cfg(test)]
            Self::Unrendered => Ok(()),
        }
    }

    #[cfg(feature = "test-support")]
    pub(crate) fn render_to_image(
        &mut self,
        _scene: &Scene,
        _background: WindowBackgroundAppearance,
    ) -> Result<gpui::BgraImage> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref mut renderer) => renderer.render_to_image(_scene, _background),
            #[cfg(test)]
            Self::Unrendered => anyhow::bail!("Cannot capture an unrendered test window"),
        }
    }

    pub(crate) fn sprite_atlas(&self) -> Rc<dyn PlatformAtlas> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref renderer) => renderer.sprite_atlas(),
            #[cfg(test)]
            Self::Unrendered => Rc::new(gpui::HeadlessAtlas::default()),
        }
    }

    pub(crate) fn gpu_specs(&self) -> Option<GpuSpecs> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref renderer) => gpui_util::ResultExt::log_err(renderer.gpu_specs()),
            #[cfg(test)]
            Self::Unrendered => None,
        }
    }

    /// 克隆渲染器当前 GPU 上下文并擦除具体类型。GPUI-CT 补丁。 / Clone the
    /// renderer's current GPU context with its concrete type erased. GPUI-CT patch.
    pub(crate) fn gpu_context(&self) -> Option<Box<dyn std::any::Any>> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref renderer) => renderer
                .gpu_context()
                .map(|context| Box::new(context) as Box<dyn std::any::Any>),
            #[cfg(test)]
            Self::Unrendered => None,
        }
    }

    /// 报告渲染设备是否缺失/已被移除。GPUI-CT 补丁。 / Report whether the render
    /// device is missing or has been removed. GPUI-CT patch.
    pub(crate) fn gpu_device_lost(&self) -> Option<bool> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref renderer) => Some(renderer.device_missing_or_removed()),
            #[cfg(test)]
            Self::Unrendered => None,
        }
    }

    /// 报告最近一帧外部 surface 是否导入/绘制失败。GPUI-CT 补丁。 / Report
    /// whether importing or drawing an external surface failed in the latest
    /// frame. GPUI-CT patch.
    pub(crate) fn gpu_surface_error(&self) -> Option<bool> {
        match *self {
            #[cfg(feature = "d3d11")]
            Self::D3D11(ref renderer) => Some(renderer.external_surface_error()),
            #[cfg(test)]
            Self::Unrendered => None,
        }
    }
}
