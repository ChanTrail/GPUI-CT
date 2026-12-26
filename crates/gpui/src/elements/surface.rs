#[cfg(target_os = "windows")]
use crate::WindowsD3d11TextureFrame;
use crate::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, ObjectFit,
    Pixels, Style, StyleRefinement, Styled, Window,
};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use objc2_core_foundation::CFRetained;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use objc2_core_video::{CVPixelBuffer, CVPixelBufferGetHeight, CVPixelBufferGetWidth};
use refineable::Refineable;

/// A source of a surface's content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurfaceSource {
    /// A CoreVideo image buffer
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    Surface(CFRetained<CVPixelBuffer>),
    /// GPUI-CT 补丁 / GPUI-CT patch：嵌入方提供的同设备 D3D11 纹理。
    /// 该变体让视频解码器/视频处理器能把 GPU 纹理直接交给 GPUI 采样，
    /// 无需经过 CPU 像素或图集上传。 / An embedder-owned same-device
    /// D3D11 texture. This variant lets video decoders/video processors hand
    /// GPU textures directly to GPUI sampling without CPU pixels or atlas uploads.
    #[cfg(target_os = "windows")]
    WindowsD3d11Texture(WindowsD3d11TextureFrame),
}

impl SurfaceSource {
    /// 返回源内容的设备像素尺寸。 / Return the source content size in device pixels.
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
    fn size(&self) -> crate::Size<crate::DevicePixels> {
        match self {
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            SurfaceSource::Surface(surface) => crate::size(
                CVPixelBufferGetWidth(surface).into(),
                CVPixelBufferGetHeight(surface).into(),
            ),
            #[cfg(target_os = "windows")]
            SurfaceSource::WindowsD3d11Texture(frame) => frame.size(),
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
impl From<CFRetained<CVPixelBuffer>> for SurfaceSource {
    fn from(value: CFRetained<CVPixelBuffer>) -> Self {
        SurfaceSource::Surface(value)
    }
}

#[cfg(target_os = "windows")]
impl From<WindowsD3d11TextureFrame> for SurfaceSource {
    /// 从嵌入方 D3D11 纹理帧构造 surface 源。 / Construct a surface source
    /// from an embedder-owned D3D11 texture frame.
    ///
    /// Params：
    /// - `value`（`WindowsD3d11TextureFrame`）：D3D11 纹理帧 / D3D11 texture frame
    fn from(value: WindowsD3d11TextureFrame) -> Self {
        SurfaceSource::WindowsD3d11Texture(value)
    }
}

/// A surface element.
pub struct Surface {
    // GPUI-CT 补丁 / GPUI-CT patch：无可用平台源的平台不存储源字段；该类型在
    // 这些平台本就无法构造。 / Platforms without an available platform source do
    // not store the source field; the type cannot be constructed there anyway.
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
    source: SurfaceSource,
    object_fit: ObjectFit,
    style: StyleRefinement,
}

/// Create a new surface element.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
pub fn surface(source: impl Into<SurfaceSource>) -> Surface {
    Surface {
        source: source.into(),
        object_fit: ObjectFit::Contain,
        style: Default::default(),
    }
}

impl Surface {
    /// Set the object fit for the image.
    pub fn object_fit(mut self, object_fit: ObjectFit) -> Self {
        self.object_fit = object_fit;
        self
    }
}

impl Element for Surface {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.refine(&self.style);
        let layout_id = window.request_layout(style, [], cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        #[cfg_attr(
            not(any(target_os = "macos", target_os = "ios", target_os = "windows")),
            allow(unused_variables)
        )]
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        #[cfg_attr(
            not(any(target_os = "macos", target_os = "ios", target_os = "windows")),
            allow(unused_variables)
        )]
        window: &mut Window,
        _: &mut App,
    ) {
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
        {
            let new_bounds = self.object_fit.get_bounds(bounds, self.source.size());
            // TODO: Add support for corner_radii
            window.paint_surface(new_bounds, self.source.clone());
        }
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
