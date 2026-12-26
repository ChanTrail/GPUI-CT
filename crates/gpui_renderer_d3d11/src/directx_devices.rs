use anyhow::{Context, Result};
use gpui_util::ResultExt;
use itertools::Itertools;
use windows::Win32::{
    Foundation::HMODULE,
    Graphics::{
        Direct3D::{
            D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL, D3D_FEATURE_LEVEL_10_1,
            D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
        },
        Direct3D11::{
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_DEBUG,
            D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS,
            D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS, D3D11_SDK_VERSION, D3D11CreateDevice,
            ID3D11Device, ID3D11DeviceContext, ID3D11Multithread,
        },
        Dxgi::{
            CreateDXGIFactory2, DXGI_CREATE_FACTORY_DEBUG, DXGI_CREATE_FACTORY_FLAGS,
            DXGI_ERROR_NOT_FOUND, IDXGIAdapter1, IDXGIFactory6,
        },
    },
};
use windows::core::Interface;

pub(crate) fn try_to_recover_from_device_lost<T>(mut f: impl FnMut() -> Result<T>) -> Result<T> {
    (0..5)
        .map(|i| {
            if i > 0 {
                // Add a small delay before retrying
                std::thread::sleep(std::time::Duration::from_millis(100 + i * 10));
            }
            f()
        })
        .find_or_last(Result::is_ok)
        .unwrap()
        .context("Failed to recover from lost DirectX device after multiple attempts")
}

#[derive(Clone)]
pub(crate) struct DirectXDevices {
    pub(crate) adapter: IDXGIAdapter1,
    pub(crate) dxgi_factory: IDXGIFactory6,
    pub(crate) device: ID3D11Device,
    pub(crate) device_context: ID3D11DeviceContext,
}

impl DirectXDevices {
    pub(crate) fn new() -> Result<Self> {
        let debug_layer_available = check_debug_layer_available();
        let dxgi_factory =
            get_dxgi_factory(debug_layer_available).context("Creating DXGI factory")?;
        let (adapter, device, device_context, feature_level) =
            get_adapter(&dxgi_factory, debug_layer_available).context("Getting DXGI adapter")?;
        match feature_level {
            D3D_FEATURE_LEVEL_11_1 => {
                log::info!("Created device with Direct3D 11.1 feature level.")
            }
            D3D_FEATURE_LEVEL_11_0 => {
                log::info!("Created device with Direct3D 11.0 feature level.")
            }
            D3D_FEATURE_LEVEL_10_1 => {
                log::info!("Created device with Direct3D 10.1 feature level.")
            }
            _ => unreachable!(),
        }

        Ok(Self {
            adapter,
            dxgi_factory,
            device,
            device_context,
        })
    }
}

#[inline]
fn check_debug_layer_available() -> bool {
    #[cfg(debug_assertions)]
    {
        use windows::Win32::Graphics::Dxgi::{DXGIGetDebugInterface1, IDXGIInfoQueue};

        unsafe { DXGIGetDebugInterface1::<IDXGIInfoQueue>(0) }
            .log_err()
            .is_some()
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[inline]
fn get_dxgi_factory(debug_layer_available: bool) -> Result<IDXGIFactory6> {
    let factory_flag = if debug_layer_available {
        DXGI_CREATE_FACTORY_DEBUG
    } else {
        #[cfg(debug_assertions)]
        log::warn!(
            "Failed to get DXGI debug interface. DirectX debugging features will be disabled."
        );
        DXGI_CREATE_FACTORY_FLAGS::default()
    };
    unsafe { Ok(CreateDXGIFactory2(factory_flag)?) }
}

/// 适配器、设备、立即上下文与特性级别的组合。 / Adapter, device, immediate
/// context and feature-level tuple.
type AdapterDeviceSet = (
    IDXGIAdapter1,
    ID3D11Device,
    ID3D11DeviceContext,
    D3D_FEATURE_LEVEL,
);

/// 选择可用的 DXGI 适配器；没有硬件适配器时回退到 WARP。 / Select a usable
/// DXGI adapter, falling back to WARP when no hardware adapter is available.
///
/// Params:
///     dxgi_factory (&IDXGIFactory6): DXGI 工厂。 / DXGI factory.
///     debug_layer_available (bool): 是否启用 Direct3D 调试层。 / Whether the
///         Direct3D debug layer is enabled.
///
/// Returns:
///     Result<AdapterDeviceSet>: 已创建的设备组合。 / Created device tuple.
#[inline]
fn get_adapter(
    dxgi_factory: &IDXGIFactory6,
    debug_layer_available: bool,
) -> Result<AdapterDeviceSet> {
    match get_hardware_adapter(dxgi_factory, debug_layer_available) {
        Ok(Some(devices)) => return Ok(devices),
        Ok(None) => {
            log::warn!(
                "No DXGI hardware adapter supports GPUI; falling back to the WARP software adapter"
            );
        }
        Err(error) => {
            // GPUI-CT 补丁 / GPUI-CT patch：CI 与远程/服务会话可能完全没有显示
            // 适配器，甚至枚举本身也会失败。只要 WARP 可用，窗口与无头渲染仍应
            // 继续工作。 / CI and remote/service sessions may have no display
            // adapter at all, and enumeration itself can fail. Windowed and
            // headless rendering should still continue whenever WARP is usable.
            log::warn!(
                "Failed to enumerate DXGI hardware adapters: {error:#}; falling back to the WARP software adapter"
            );
        }
    }
    get_warp_adapter(dxgi_factory, debug_layer_available).context("Getting DXGI WARP adapter")
}

/// 枚举并创建第一个满足 GPUI 要求的硬件设备。 / Enumerate hardware adapters
/// and create the first device satisfying GPUI's requirements.
///
/// Params:
///     dxgi_factory (&IDXGIFactory6): DXGI 工厂。 / DXGI factory.
///     debug_layer_available (bool): 是否启用 Direct3D 调试层。 / Whether the
///         Direct3D debug layer is enabled.
///
/// Returns:
///     Result<Option<AdapterDeviceSet>>: 找到时为设备组合；没有适配器或均不满足
///     要求时为 ``None``。 / The device tuple when found, or ``None`` when no
///     adapter exists or none satisfies the requirements.
fn get_hardware_adapter(
    dxgi_factory: &IDXGIFactory6,
    debug_layer_available: bool,
) -> Result<Option<AdapterDeviceSet>> {
    for adapter_index in 0.. {
        let adapter = match unsafe { dxgi_factory.EnumAdapters1(adapter_index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => return Err(error.into()),
        };
        if let Ok(desc) = unsafe { adapter.GetDesc1() } {
            let gpu_name = String::from_utf16_lossy(&desc.Description)
                .trim_matches(char::from(0))
                .to_string();
            log::info!("Using GPU: {}", gpu_name);
        }
        // 检查该适配器是否支持 Direct3D 11，支持时立即创建设备。 / Check
        // whether this adapter supports Direct3D 11 and create the device if so.
        let mut context: Option<ID3D11DeviceContext> = None;
        let mut feature_level = D3D_FEATURE_LEVEL::default();
        if let Some(device) = get_device(
            &adapter,
            Some(&mut context),
            Some(&mut feature_level),
            debug_layer_available,
            true,
        )
        .log_err()
        {
            return Ok(Some((adapter, device, context.unwrap(), feature_level)));
        }
    }

    Ok(None)
}

/// 创建 WARP 软件适配器上的 Direct3D 设备。 / Create the Direct3D device on the
/// WARP software adapter.
///
/// Params:
///     dxgi_factory (&IDXGIFactory6): DXGI 工厂。 / DXGI factory.
///     debug_layer_available (bool): 是否启用 Direct3D 调试层。 / Whether the
///         Direct3D debug layer is enabled.
///
/// Returns:
///     Result<AdapterDeviceSet>: 已创建的 WARP 设备组合。 / Created WARP device tuple.
fn get_warp_adapter(
    dxgi_factory: &IDXGIFactory6,
    debug_layer_available: bool,
) -> Result<AdapterDeviceSet> {
    let adapter: IDXGIAdapter1 =
        unsafe { dxgi_factory.EnumWarpAdapter() }.context("Enumerating the DXGI WARP adapter")?;
    if let Ok(desc) = unsafe { adapter.GetDesc1() } {
        let gpu_name = String::from_utf16_lossy(&desc.Description)
            .trim_matches(char::from(0))
            .to_string();
        log::info!("Using WARP software adapter: {}", gpu_name);
    }
    let mut context: Option<ID3D11DeviceContext> = None;
    let mut feature_level = D3D_FEATURE_LEVEL::default();
    let device = get_device(
        &adapter,
        Some(&mut context),
        Some(&mut feature_level),
        debug_layer_available,
        false,
    )
    .context("Creating a Direct3D 11 device on the DXGI WARP adapter")?;
    Ok((adapter, device, context.unwrap(), feature_level))
}

/// 在指定适配器上创建满足 GPUI 要求的 Direct3D 设备。 / Create a Direct3D
/// device satisfying GPUI's requirements on the given adapter.
///
/// Params:
///     adapter (&IDXGIAdapter1): 目标 DXGI 适配器。 / Target DXGI adapter.
///     context (Option<*mut Option<ID3D11DeviceContext>>): Direct3D immediate
///         context 输出指针。 / Output pointer for the Direct3D immediate context.
///     feature_level (Option<*mut D3D_FEATURE_LEVEL>): 特性级别输出指针。 / Output
///         pointer for the selected feature level.
///     debug_layer_available (bool): 是否启用 Direct3D 调试层。 / Whether the
///         Direct3D debug layer is enabled.
///     video_support (bool): 是否请求 D3D11 视频 API 支持；WARP 拒绝该标志，因此
///         软件回退必须传 ``false``。 / Whether to request D3D11 video API support;
///         WARP rejects that flag, so the software fallback must pass ``false``.
///
/// Returns:
///     Result<ID3D11Device>: 已启用多线程保护且具备所需 compute/structured-buffer
///     能力的设备。 / A device with multithread protection and the required
///     compute/structured-buffer capability.
#[inline]
fn get_device(
    adapter: &IDXGIAdapter1,
    context: Option<*mut Option<ID3D11DeviceContext>>,
    feature_level: Option<*mut D3D_FEATURE_LEVEL>,
    debug_layer_available: bool,
    video_support: bool,
) -> Result<ID3D11Device> {
    let mut device: Option<ID3D11Device> = None;
    // GPUI-CT 补丁 / GPUI-CT patch：硬件进程共享设备同时服务视频解码/视频处理器。
    // `VIDEO_SUPPORT` 是 DXVA 与 D3D11 视频 API 在同一设备上协作的创建期前提；
    // WARP 不支持该创建标志，软件回退只承担渲染，不请求视频设备能力。
    // / The process-wide hardware device also serves video decoding/video
    // processing. `VIDEO_SUPPORT` is a creation-time prerequisite for DXVA
    // cooperation with the D3D11 video APIs; WARP does not support that creation
    // flag, so the software fallback only renders and does not request video-device
    // capability.
    let base_device_flags = if video_support {
        D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT
    } else {
        D3D11_CREATE_DEVICE_BGRA_SUPPORT
    };
    let device_flags = if debug_layer_available {
        base_device_flags | D3D11_CREATE_DEVICE_DEBUG
    } else {
        base_device_flags
    };
    unsafe {
        D3D11CreateDevice(
            adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            device_flags,
            // 4x MSAA is required for Direct3D Feature Level 10.1 or better
            Some(&[
                D3D_FEATURE_LEVEL_11_1,
                D3D_FEATURE_LEVEL_11_0,
                D3D_FEATURE_LEVEL_10_1,
            ]),
            D3D11_SDK_VERSION,
            Some(&mut device),
            feature_level,
            context,
        )?;
    }
    let device = device.unwrap();
    // GPUI-CT 补丁 / GPUI-CT patch：Media Foundation 解码线程与 GPUI 渲染线程
    // 共享该设备。D3D11 device 接口本身可自由线程化，但 immediate context 与视频
    // 上下文的并发入口必须串行；启用运行时多线程保护比把解码知识泄漏进渲染器锁
    // 更稳。 / Media Foundation decoder threads share this device with the GPUI
    // render thread. The D3D11 device interface itself is free-threaded, but
    // concurrent entry into the immediate context and video contexts must be
    // serialised; runtime multithread protection is safer than leaking decoder
    // knowledge into renderer locks.
    let multithread = device
        .cast::<ID3D11Multithread>()
        .context("ID3D11Multithread is unavailable on the shared D3D11 device")?;
    unsafe {
        // 返回值是此前状态而非成败，必须读回验证。 / The return value is the
        // previous state, not success or failure, so verify by reading it back.
        let _ = multithread.SetMultithreadProtected(true);
        if !multithread.GetMultithreadProtected().as_bool() {
            anyhow::bail!("failed to enable multithread protection on the shared D3D11 device");
        }
    }
    let mut data = D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS::default();
    unsafe {
        device
            .CheckFeatureSupport(
                D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS,
                &mut data as *mut _ as _,
                std::mem::size_of::<D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS>() as u32,
            )
            .context("Checking GPU device feature support")?;
    }
    if data
        .ComputeShaders_Plus_RawAndStructuredBuffers_Via_Shader_4_x
        .as_bool()
    {
        Ok(device)
    } else {
        Err(anyhow::anyhow!(
            "Required feature StructuredBuffer is not supported by GPU/driver"
        ))
    }
}

/// DirectX 设备选择的单元测试。 / Unit tests for DirectX device selection.
#[cfg(test)]
mod tests {
    use super::*;

    /// WARP 必须满足 GPUI 的共享设备创建契约。 / WARP must satisfy GPUI's
    /// shared-device creation contract.
    #[test]
    fn warp_adapter_creates_required_device() {
        let factory = get_dxgi_factory(false).expect("DXGI factory should be creatable");
        let (_adapter, _device, _context, feature_level) = get_warp_adapter(&factory, false)
            .expect("WARP should provide the required Direct3D 11 device features");
        assert_ne!(feature_level, D3D_FEATURE_LEVEL::default());
    }
}
