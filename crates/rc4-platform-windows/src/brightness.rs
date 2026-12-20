//! Brightness of the built-in screen through WMI (`root\WMI`), the same
//! interface the Windows brightness slider uses. External monitors are not
//! listed there; a desktop PC answers with no instances and loses the slider.

use std::cell::RefCell;

use rc4_platform::PlatformError;
use rc4_proto::BrightnessState;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::{
    VARENUM, VARIANT, VT_I4, VT_UI1, VariantClear, VariantToInt32,
};
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WBEM_FLAG_FORWARD_ONLY,
    WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_GENERIC_FLAG_TYPE, WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, PCWSTR, w};

use crate::brightness_scale::{from_percent, to_percent};
use crate::win::{com_init, internal};

const READ: &str = "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE";
const METHODS: &str = "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE";

thread_local! {
    /// COM proxies belong to the thread that made them; each thread keeps its own.
    static SERVICES: RefCell<Option<IWbemServices>> = const { RefCell::new(None) };
}

fn connect() -> Result<IWbemServices, PlatformError> {
    com_init();
    // SAFETY: COM is initialised on this thread; the interfaces are reference counted.
    unsafe {
        let locator: IWbemLocator =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).map_err(internal)?;
        let empty = BSTR::new();
        let services = locator
            .ConnectServer(
                &BSTR::from(r"ROOT\WMI"),
                &empty,
                &empty,
                &empty,
                0,
                &empty,
                None,
            )
            .map_err(|_| PlatformError::Unsupported)?;
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )
        .map_err(internal)?;
        Ok(services)
    }
}

fn services() -> Result<IWbemServices, PlatformError> {
    SERVICES.with(|cell| {
        if let Some(s) = cell.borrow().as_ref() {
            return Ok(s.clone());
        }
        let s = connect()?;
        *cell.borrow_mut() = Some(s.clone());
        Ok(s)
    })
}

/// A broken connection (WMI restarted) is dropped so the next call reconnects.
fn forget_services() {
    SERVICES.with(|cell| cell.borrow_mut().take());
}

fn first(services: &IWbemServices, query: &str) -> Result<IWbemClassObject, PlatformError> {
    let flags = WBEM_GENERIC_FLAG_TYPE(WBEM_FLAG_FORWARD_ONLY.0 | WBEM_FLAG_RETURN_IMMEDIATELY.0);
    // SAFETY: the enumerator and objects are reference counted COM interfaces.
    unsafe {
        let rows = services
            .ExecQuery(&BSTR::from("WQL"), &BSTR::from(query), flags, None)
            .map_err(|e| {
                forget_services();
                internal(e)
            })?;
        let mut found = [None];
        let mut count = 0u32;
        rows.Next(WBEM_INFINITE, &mut found, &raw mut count)
            .ok()
            .map_err(internal)?;
        found[0].take().ok_or(PlatformError::Unsupported)
    }
}

fn read_i32(object: &IWbemClassObject, name: PCWSTR) -> Result<i32, PlatformError> {
    let mut value = VARIANT::default();
    // SAFETY: value is a valid out VARIANT; it is cleared after reading.
    unsafe {
        object
            .Get(name, 0, &raw mut value, None, None)
            .map_err(internal)?;
        let n = VariantToInt32(&raw const value).map_err(internal);
        let _ = VariantClear(&raw mut value);
        n
    }
}

fn read_path(object: &IWbemClassObject) -> Result<BSTR, PlatformError> {
    let mut value = VARIANT::default();
    // SAFETY: `__PATH` is always a BSTR; it is copied before the VARIANT is cleared.
    unsafe {
        object
            .Get(w!("__PATH"), 0, &raw mut value, None, None)
            .map_err(internal)?;
        let path = BSTR::clone(&value.Anonymous.Anonymous.Anonymous.bstrVal);
        let _ = VariantClear(&raw mut value);
        Ok(path)
    }
}

fn number(vt: VARENUM, n: i32) -> VARIANT {
    let mut value = VARIANT::default();
    // SAFETY: writing the tag and the matching union member of a zeroed VARIANT.
    unsafe {
        let inner = &mut *value.Anonymous.Anonymous;
        inner.vt = vt;
        if vt == VT_UI1 {
            inner.Anonymous.bVal = u8::try_from(n).unwrap_or(u8::MAX);
        } else {
            inner.Anonymous.lVal = n;
        }
    }
    value
}

/// `None` where there is no built-in screen WMI can drive.
pub fn get() -> Option<BrightnessState> {
    let services = services().ok()?;
    let row = first(&services, READ).ok()?;
    let percent = read_i32(&row, w!("CurrentBrightness")).ok()?;
    Some(BrightnessState {
        level: from_percent(u8::try_from(percent).ok()?),
    })
}

pub fn set(level: f64) -> Result<(), PlatformError> {
    let services = services()?;
    let target = first(&services, METHODS)?;
    let path = read_path(&target)?;
    // SAFETY: COM calls on live interfaces; the VARIANTs hold no owned data.
    unsafe {
        let mut class = None;
        services
            .GetObject(
                &BSTR::from("WmiMonitorBrightnessMethods"),
                WBEM_GENERIC_FLAG_TYPE(0),
                None,
                Some(&raw mut class),
                None,
            )
            .map_err(internal)?;
        let class: IWbemClassObject = class.ok_or(PlatformError::Unsupported)?;
        let mut signature = None;
        class
            .GetMethod(
                w!("WmiSetBrightness"),
                0,
                &raw mut signature,
                std::ptr::null_mut(),
            )
            .map_err(internal)?;
        let signature: IWbemClassObject = signature.ok_or(PlatformError::Unsupported)?;
        let args = signature.SpawnInstance(0).map_err(internal)?;
        let timeout = number(VT_I4, 0);
        let brightness = number(VT_UI1, i32::from(to_percent(level)));
        args.Put(w!("Timeout"), 0, &raw const timeout, 0)
            .map_err(internal)?;
        args.Put(w!("Brightness"), 0, &raw const brightness, 0)
            .map_err(internal)?;
        services
            .ExecMethod(
                &path,
                &BSTR::from("WmiSetBrightness"),
                WBEM_GENERIC_FLAG_TYPE(0),
                None,
                &args,
                None,
                None,
            )
            .map_err(internal)
    }
}
