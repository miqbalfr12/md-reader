use std::ffi::c_void;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_INVALIDARG, E_NOTIMPL, E_POINTER,
    HMODULE, S_FALSE, S_OK,
};
use windows::Win32::System::Com::{
    CoTaskMemFree, IBindCtx, IClassFactory, IClassFactory_Impl, IServiceProvider,
};
use windows::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows::Win32::System::Ole::{IObjectWithSite, IObjectWithSite_Impl};
use windows::Win32::UI::Shell::{
    ECF_DEFAULT, ECS_ENABLED, ECS_HIDDEN, IEnumExplorerCommand, IExplorerCommand,
    IExplorerCommand_Impl, IFolderView, IPersistFolder2, IShellBrowser, IShellItemArray,
    SHGetNameFromIDList, SHStrDupW, SID_STopLevelBrowser, SIGDN_FILESYSPATH,
};
use windows::core::{BOOL, GUID, HRESULT, Interface, PCWSTR, PWSTR, Ref, Result, implement, w};

// {B6E8B2D4-9F4C-4B6E-8B5F-6E9D8A21A101}
const CLSID_MD_READER_CMD: GUID = GUID::from_u128(0xb6e8b2d4_9f4c_4b6e_8b5f_6e9d8a21a101);

static DLL_LOCKS: AtomicU32 = AtomicU32::new(0);

#[implement(IExplorerCommand, IObjectWithSite)]
struct MdReaderCommand {
    site: Mutex<Option<windows::core::IUnknown>>,
}

impl MdReaderCommand {
    fn new() -> Self {
        Self {
            site: Mutex::new(None),
        }
    }

    fn resolve_target_path(&self, psiitemarray: Ref<IShellItemArray>) -> Option<PathBuf> {
        // 1. Folder or .md file selected directly
        if let Some(arr) = psiitemarray.as_ref() {
            let count = unsafe { arr.GetCount() }.unwrap_or(0);
            if count > 0
                && let Ok(item) = unsafe { arr.GetItemAt(0) }
                && let Ok(pwstr) = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }
            {
                let s = unsafe { pwstr_to_string(pwstr) };
                unsafe { CoTaskMemFree(Some(pwstr.as_ptr().cast())) };
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }

        // 2. Empty folder background (`Directory\Background`) via IObjectWithSite
        let site_opt = self.site.lock().ok().and_then(|g| g.clone());
        let site = site_opt?;
        let sp: IServiceProvider = site.cast().ok()?;
        let browser: IShellBrowser = unsafe { sp.QueryService(&SID_STopLevelBrowser) }.ok()?;
        let view = unsafe { browser.QueryActiveShellView() }.ok()?;
        let folder_view: IFolderView = view.cast().ok()?;
        let persist_folder: IPersistFolder2 = unsafe { folder_view.GetFolder() }.ok()?;
        let pidl = unsafe { persist_folder.GetCurFolder() }.ok()?;

        let res = unsafe { SHGetNameFromIDList(pidl, SIGDN_FILESYSPATH) };
        unsafe { CoTaskMemFree(Some(pidl.cast())) };
        if let Ok(pwstr) = res {
            let s = unsafe { pwstr_to_string(pwstr) };
            unsafe { CoTaskMemFree(Some(pwstr.as_ptr().cast())) };
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
        None
    }
}

impl IExplorerCommand_Impl for MdReaderCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Ref<IShellItemArray>) -> Result<PWSTR> {
        unsafe { SHStrDupW(w!("Open with MD Reader")) }
    }

    fn GetIcon(&self, _psiitemarray: Ref<IShellItemArray>) -> Result<PWSTR> {
        let exe = find_md_reader_exe().ok_or_else(|| windows::core::Error::from(E_NOTIMPL))?;
        let icon_spec = format!("{},0", exe.display());
        let wide: Vec<u16> = icon_spec.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { SHStrDupW(PCWSTR(wide.as_ptr())) }
    }

    fn GetToolTip(&self, _psiitemarray: Ref<IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(CLSID_MD_READER_CMD)
    }

    fn GetState(&self, psiitemarray: Ref<IShellItemArray>, _foktobeslow: BOOL) -> Result<u32> {
        if let Some(arr) = psiitemarray.as_ref() {
            let count = unsafe { arr.GetCount() }.unwrap_or(0);
            if count > 1 {
                return Ok(ECS_HIDDEN.0 as u32);
            }
        }
        Ok(ECS_ENABLED.0 as u32)
    }

    fn Invoke(&self, psiitemarray: Ref<IShellItemArray>, _pbc: Ref<IBindCtx>) -> Result<()> {
        let exe = find_md_reader_exe().ok_or_else(|| windows::core::Error::from(E_FAIL))?;
        let target = self.resolve_target_path(psiitemarray);

        let mut cmd = Command::new(exe);
        if let Some(path) = target {
            cmd.arg(path);
        }
        cmd.spawn()
            .map(|_| ())
            .map_err(|_| windows::core::Error::from(E_FAIL))
    }

    fn GetFlags(&self) -> Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }

    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

impl IObjectWithSite_Impl for MdReaderCommand_Impl {
    fn SetSite(&self, punksite: Ref<windows::core::IUnknown>) -> Result<()> {
        if let Ok(mut guard) = self.site.lock() {
            *guard = punksite.cloned();
        }
        Ok(())
    }

    fn GetSite(&self, riid: *const GUID, ppvsite: *mut *mut c_void) -> Result<()> {
        if ppvsite.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { *ppvsite = std::ptr::null_mut() };
        let guard = self
            .site
            .lock()
            .map_err(|_| windows::core::Error::from(E_FAIL))?;
        if let Some(site) = &*guard {
            unsafe { site.query(riid, ppvsite).ok() }
        } else {
            Err(E_FAIL.into())
        }
    }
}

#[implement(IClassFactory)]
struct MdReaderFactory;

impl IClassFactory_Impl for MdReaderFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<windows::core::IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> Result<()> {
        if ppvobject.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { *ppvobject = std::ptr::null_mut() };
        if punkouter.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }

        let cmd: IExplorerCommand = MdReaderCommand::new().into();
        unsafe { cmd.query(riid, ppvobject).ok() }
    }

    fn LockServer(&self, flock: BOOL) -> Result<()> {
        if flock.as_bool() {
            DLL_LOCKS.fetch_add(1, Ordering::Relaxed);
        } else {
            DLL_LOCKS
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
                    Some(v.saturating_sub(1))
                })
                .ok();
        }
        Ok(())
    }
}

/// COM class factory entrypoint for the MD Reader Explorer command.
///
/// # Safety
/// `rclsid`, `riid`, and `ppv` must be valid pointers provided by the COM runtime.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    unsafe { *ppv = std::ptr::null_mut() };
    if rclsid.is_null() || riid.is_null() {
        return E_INVALIDARG;
    }

    let clsid = unsafe { *rclsid };
    if clsid != CLSID_MD_READER_CMD {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    let factory: IClassFactory = MdReaderFactory.into();
    unsafe { factory.query(riid, ppv) }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if DLL_LOCKS.load(Ordering::Relaxed) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

unsafe fn pwstr_to_string(pwstr: PWSTR) -> String {
    if pwstr.is_null() {
        return String::new();
    }
    unsafe { pwstr.to_string().unwrap_or_default() }
}

fn current_dll_dir() -> Option<PathBuf> {
    let mut hmod = HMODULE::default();
    let addr = DllGetClassObject as *const () as *const u16;
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    unsafe {
        GetModuleHandleExW(flags, PCWSTR(addr), &mut hmod).ok()?;
    }
    let mut buf = [0u16; 1024];
    let len = unsafe { GetModuleFileNameW(Some(hmod), &mut buf) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    path.parent().map(PathBuf::from)
}

fn find_md_reader_exe() -> Option<PathBuf> {
    if let Some(dir) = current_dll_dir() {
        let sibling = dir.join("md-reader.exe");
        if sibling.is_file() {
            return Some(sibling);
        }
        if let Some(parent) = dir.parent() {
            let up = parent.join("md-reader.exe");
            if up.is_file() {
                return Some(up);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dll_can_unload_when_unlocked_and_handles_null_pointers() {
        assert_eq!(DllCanUnloadNow(), S_OK);
        let hr =
            unsafe { DllGetClassObject(std::ptr::null(), std::ptr::null(), std::ptr::null_mut()) };
        assert_eq!(hr, E_POINTER);
    }
}
