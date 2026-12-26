//! Windows D3D11 外部纹理帧。
//!
//! Windows D3D11 external texture frame.
//!
//! 本类型为嵌入方拥有的同设备 `ID3D11Texture2D` 提供 GPUI surface
//! 承载契约：纹理像素不由 GPUI 上传或复制，渲染器只在绘制时创建或
//! 复用着色器资源视图。 / This type is the GPUI surface contract for
//! embedder-owned same-device `ID3D11Texture2D` objects: GPUI neither
//! uploads nor copies their pixels, while the renderer only creates or
//! reuses a shader-resource view at draw time.

use crate::{DevicePixels, Size};
use std::sync::Arc;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::core::{IUnknown, Interface};

/// 一张可被 GPUI 直接采样的 Windows D3D11 纹理帧。
///
/// A Windows D3D11 texture frame that GPUI can sample directly.
///
/// 调用方必须保证纹理创建于 GPUI 当前使用的同一 D3D11 设备，并具备
/// `D3D11_BIND_SHADER_RESOURCE`。跨设备纹理不会被自动导入；如需跨设备
/// 共享，调用方应先自行打开或复制到当前设备。生产者还必须在提交 surface
/// 前把写入命令排到 GPUI 同一 immediate context（或自行完成等价同步），
/// 并保证像素为不透明或预乘 alpha——GPUI surface 管线按预乘 alpha 混合。
/// / The caller must create the texture on the same D3D11 device currently
/// used by GPUI and with `D3D11_BIND_SHADER_RESOURCE`. Cross-device
/// textures are not imported automatically; when cross-device sharing is
/// required, the caller must open or copy them onto the current device
/// first. The producer must also enqueue its writes on GPUI's same
/// immediate context before submitting the surface (or perform equivalent
/// synchronization itself), and pixels must be opaque or premultiplied
/// alpha — GPUI's surface pipeline blends as premultiplied alpha.
#[derive(Clone)]
pub struct WindowsD3d11TextureFrame {
    /// 外部拥有的 D3D11 纹理 / externally owned D3D11 texture
    texture: Arc<ID3D11Texture2D>,
    /// 纹理像素尺寸 / texture dimensions in device pixels
    size: Size<DevicePixels>,
}

impl WindowsD3d11TextureFrame {
    /// 构造外部纹理帧。
    ///
    /// Construct an external texture frame.
    ///
    /// Params：
    /// - `texture`（`ID3D11Texture2D`）：同设备、可着色器采样的纹理 /
    ///   same-device shader-sampleable texture
    /// - `size`（`Size<DevicePixels>`）：纹理像素尺寸 / texture size in
    ///   device pixels
    #[must_use]
    pub fn new(texture: ID3D11Texture2D, size: Size<DevicePixels>) -> Self {
        Self {
            texture: Arc::new(texture),
            size,
        }
    }

    /// 返回原生 D3D11 纹理。 / Return the native D3D11 texture.
    #[must_use]
    pub fn texture(&self) -> &ID3D11Texture2D {
        &self.texture
    }

    /// 返回纹理尺寸（设备像素）。 / Return the texture size in device pixels.
    #[must_use]
    pub fn size(&self) -> Size<DevicePixels> {
        self.size
    }

    /// 返回按 COM 身份计算的纹理键。 / Return the texture key by COM identity.
    pub(crate) fn texture_identity(&self) -> Option<usize> {
        texture_identity(self.texture())
    }
}

/// 按 COM `IUnknown` 身份而非某个具体接口指针计算纹理键。 / Compute a
/// texture key by COM `IUnknown` identity rather than by one concrete
/// interface pointer.
///
/// Params：
/// - `texture`（`&ID3D11Texture2D`）：待识别纹理 / texture to identify
pub(crate) fn texture_identity(texture: &ID3D11Texture2D) -> Option<usize> {
    texture
        .cast::<IUnknown>()
        .ok()
        .map(|unknown| unknown.as_raw().addr())
}

impl PartialEq for WindowsD3d11TextureFrame {
    /// 比较两帧的 COM 纹理身份与声明尺寸。 / Compare two frames by COM
    /// texture identity and declared size.
    ///
    /// Params：
    /// - `other`（`&Self`）：另一帧 / other frame
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size
            && (Arc::ptr_eq(&self.texture, &other.texture)
                || match (self.texture_identity(), other.texture_identity()) {
                    (Some(left), Some(right)) => left == right,
                    _ => false,
                })
    }
}

impl Eq for WindowsD3d11TextureFrame {}

impl std::fmt::Debug for WindowsD3d11TextureFrame {
    /// 输出调试信息。 / Format debug information.
    ///
    /// Params：
    /// - `formatter`（`&mut std::fmt::Formatter<'_>`）：格式化器 / formatter
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WindowsD3d11TextureFrame")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}
