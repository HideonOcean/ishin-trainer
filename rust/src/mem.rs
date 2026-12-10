use crate::data;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

type Handle = isize;
const INVALID_HANDLE_VALUE: Handle = -1;

const PROCESS_VM_OPERATION: u32 = 0x0008;
const PROCESS_VM_READ: u32 = 0x0010;
const PROCESS_VM_WRITE: u32 = 0x0020;
const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
const PROCESS_ALL_ACCESS: u32 = 0x1F0FFF;

const TH32CS_SNAPPROCESS: u32 = 0x00000002;
const TH32CS_SNAPMODULE: u32 = 0x00000008;
const TH32CS_SNAPMODULE32: u32 = 0x00000010;

const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_READWRITE: u32 = 0x04;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
const TOKEN_QUERY: u32 = 0x0008;
const SE_PRIVILEGE_ENABLED: u32 = 0x0002;
const STILL_ACTIVE: u32 = 259;

#[repr(C)]
#[derive(Clone, Copy)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ModuleEntry32W {
    dw_size: u32,
    th32_module_id: u32,
    th32_process_id: u32,
    glblcnt_usage: u32,
    proccnt_usage: u32,
    mod_base_addr: *mut u8,
    mod_base_size: u32,
    h_module: isize,
    sz_module: [u16; 256],
    sz_exe_path: [u16; 260],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Luid {
    low_part: u32,
    high_part: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct TokenPrivileges {
    privilege_count: u32,
    luid: Luid,
    attributes: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn CloseHandle(h: Handle) -> i32;
    fn GetCurrentProcess() -> Handle;
    fn GetLastError() -> u32;
    fn ReadProcessMemory(h: Handle, addr: *const c_void, buf: *mut c_void, size: usize, read: *mut usize) -> i32;
    fn WriteProcessMemory(h: Handle, addr: *const c_void, buf: *const c_void, size: usize, written: *mut usize) -> i32;
    fn VirtualProtectEx(h: Handle, addr: *mut c_void, size: usize, new_protect: u32, old: *mut u32) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Process32FirstW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
    fn Module32FirstW(snap: Handle, entry: *mut ModuleEntry32W) -> i32;
    fn Module32NextW(snap: Handle, entry: *mut ModuleEntry32W) -> i32;
    fn GetExitCodeProcess(h: Handle, code: *mut u32) -> i32;
    fn VirtualAllocEx(h: Handle, addr: *const c_void, size: usize, alloc_type: u32, protect: u32) -> *mut c_void;
    fn VirtualFreeEx(h: Handle, addr: *mut c_void, size: usize, free_type: u32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn GetDpiForSystem() -> u32;
}

/// 系统 DPI 缩放（96 DPI = 1.0）。用于按物理像素指定窗口大小。
pub fn system_dpi_scale() -> f32 {
    let dpi = unsafe { GetDpiForSystem() };
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(h: Handle, access: u32, token: *mut Handle) -> i32;
    fn LookupPrivilegeValueW(host: *const u16, name: *const u16, luid: *mut Luid) -> i32;
    fn AdjustTokenPrivileges(
        token: Handle,
        disable_all: i32,
        new_state: *const TokenPrivileges,
        len: u32,
        prev: *mut c_void,
        ret_len: *mut u32,
    ) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_eq(buf: &[u16], s: &str) -> bool {
    let mut i = 0;
    for c in s.encode_utf16() {
        if i >= buf.len() || buf[i] != c {
            return false;
        }
        i += 1;
    }
    i < buf.len() && buf[i] == 0
}

fn enable_debug_privilege() {
    unsafe {
        let mut token: Handle = 0;
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return;
        }
        let name = to_wide("SeDebugPrivilege");
        let mut luid = Luid { low_part: 0, high_part: 0 };
        if LookupPrivilegeValueW(ptr::null(), name.as_ptr(), &mut luid) != 0 {
            let tp = TokenPrivileges {
                privilege_count: 1,
                luid,
                attributes: SE_PRIVILEGE_ENABLED,
            };
            AdjustTokenPrivileges(token, 0, &tp, 0, ptr::null_mut(), ptr::null_mut());
        }
        CloseHandle(token);
    }
}

fn find_pid(exe_name: &str) -> Option<u32> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == 0 || snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut pe: ProcessEntry32W = std::mem::zeroed();
        pe.dw_size = size_of::<ProcessEntry32W>() as u32;
        let mut found = None;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                if wide_eq(&pe.sz_exe_file, exe_name) {
                    found = Some(pe.th32_process_id);
                    break;
                }
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

fn find_module_base(pid: u32, module_name: &str) -> Option<u64> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
        if snap == 0 || snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut me: ModuleEntry32W = std::mem::zeroed();
        me.dw_size = size_of::<ModuleEntry32W>() as u32;
        let mut found = None;
        if Module32FirstW(snap, &mut me) != 0 {
            loop {
                if module_name.is_empty() || wide_eq(&me.sz_module, module_name) {
                    found = Some(me.mod_base_addr as u64);
                    break;
                }
                if Module32NextW(snap, &mut me) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

pub struct Mem {
    handle: Handle,
    pub pid: u32,
    pub base: u64,
    pub edition: data::Edition,
    pub off: data::Offsets,
}

fn open_game(pid: u32) -> Result<Handle, u32> {
    let masks = [
        PROCESS_ALL_ACCESS,
        PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_QUERY_INFORMATION,
        PROCESS_VM_READ | PROCESS_QUERY_INFORMATION,
    ];
    for m in masks {
        let handle = unsafe { OpenProcess(m, 0, pid) };
        if handle != 0 {
            return Ok(handle);
        }
    }
    Err(unsafe { GetLastError() })
}

impl Mem {
    /// Steam / Xbox 两个版本合并：依次查找两个进程名，命中哪个就用哪套偏移。
    pub fn attach(lang: crate::i18n::Lang) -> Result<Self, String> {
        enable_debug_privilege();
        let mut found_any = false;
        let mut open_error = 0u32;
        for edition in data::EDITIONS {
            let exe_name = format!("{}.exe", edition.process);
            let Some(pid) = find_pid(&exe_name) else { continue; };
            found_any = true;
            let handle = match open_game(pid) {
                Ok(h) => h,
                Err(e) => {
                    open_error = e;
                    continue;
                }
            };
            match find_module_base(pid, edition.module) {
                Some(base) => {
                    return Ok(Self {
                        handle,
                        pid,
                        base,
                        edition,
                        off: edition.off,
                    })
                }
                None => {
                    unsafe { CloseHandle(handle) };
                    return Err(crate::i18n::fill(
                        crate::i18n::text(lang, "ui.msg.module-not-found"),
                        &[
                            exe_name.clone(),
                            pid.to_string(),
                            edition.module.to_owned(),
                        ],
                    ));
                }
            }
        }

        if !found_any {
            return Err(crate::i18n::text(lang, "ui.msg.process-not-found")
            .to_owned());
        }
        Err(crate::i18n::fill(
            crate::i18n::text(lang, "ui.msg.open-failed"),
            &[open_error.to_string()],
        ))
    }

    pub fn attach_test(pid: u32) -> Result<Self, String> {
        let handle = unsafe { OpenProcess(PROCESS_ALL_ACCESS, 0, pid) };
        if handle == 0 {
            return Err(format!("OpenProcess({}) failed: {}", pid, unsafe { GetLastError() }));
        }
        match find_module_base(pid, "") {
            Some(base) => Ok(Self {
                handle,
                pid,
                base,
                edition: data::DEFAULT_EDITION,
                off: data::DEFAULT_EDITION.off,
            }),
            None => {
                unsafe { CloseHandle(handle) };
                Err("module base not found".to_owned())
            }
        }
    }

    pub fn read_at(&self, addr: u64, len: usize) -> Option<Vec<u8>> {
        if self.handle == 0 || len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len];
        let mut got: usize = 0;
        let ok = unsafe {
            ReadProcessMemory(
                self.handle,
                addr as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                len,
                &mut got,
            )
        };
        if ok == 0 || got != len { None } else { Some(buf) }
    }

    pub fn write_at(&self, addr: u64, data: &[u8]) -> bool {
        if self.handle == 0 || data.is_empty() {
            return false;
        }
        let mut old = 0u32;
        unsafe {
            VirtualProtectEx(
                self.handle,
                addr as *mut c_void,
                data.len(),
                PAGE_EXECUTE_READWRITE,
                &mut old,
            );
        }
        let mut written: usize = 0;
        let ok = unsafe {
            WriteProcessMemory(
                self.handle,
                addr as *const c_void,
                data.as_ptr() as *const c_void,
                data.len(),
                &mut written,
            )
        };
        if old != 0 {
            let mut dummy = 0u32;
            unsafe {
                VirtualProtectEx(self.handle, addr as *mut c_void, data.len(), old, &mut dummy);
            }
        }
        ok != 0 && written == data.len()
    }

    pub fn alloc_rw(&self, size: usize) -> u64 {
        let p = unsafe {
            VirtualAllocEx(
                self.handle,
                ptr::null(),
                size,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_READWRITE,
            )
        };
        p as u64
    }

    pub fn free_mem(&self, addr: u64) {
        if addr != 0 {
            unsafe { VirtualFreeEx(self.handle, addr as *mut c_void, 0, MEM_RELEASE) };
        }
    }

    pub fn alive(&self) -> bool {
        if self.handle == 0 {
            return false;
        }
        let mut code: u32 = 0;
        let ok = unsafe { GetExitCodeProcess(self.handle, &mut code) };
        ok != 0 && code == STILL_ACTIVE
    }

    pub fn read(&self, offset: usize, len: usize) -> Option<Vec<u8>> {
        if self.handle == 0 || len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len];
        let mut got: usize = 0;
        let ok = unsafe {
            ReadProcessMemory(
                self.handle,
                (self.base + offset as u64) as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                len,
                &mut got,
            )
        };
        if ok == 0 || got != len {
            None
        } else {
            Some(buf)
        }
    }

    pub fn write(&self, offset: usize, data: &[u8]) -> bool {
        if self.handle == 0 || data.is_empty() {
            return false;
        }
        let addr = (self.base + offset as u64) as *mut c_void;
        let mut old = 0u32;
        unsafe {
            VirtualProtectEx(
                self.handle,
                addr,
                data.len(),
                PAGE_EXECUTE_READWRITE,
                &mut old,
            );
        }
        let mut written: usize = 0;
        let ok = unsafe {
            WriteProcessMemory(
                self.handle,
                addr,
                data.as_ptr() as *const c_void,
                data.len(),
                &mut written,
            )
        };
        if old != 0 {
            let mut dummy = 0u32;
            unsafe {
                VirtualProtectEx(self.handle, addr, data.len(), old, &mut dummy);
            }
        }
        ok != 0 && written == data.len()
    }

    pub fn u8(&self, offset: usize) -> Option<u8> {
        self.read(offset, 1).map(|b| b[0])
    }

    pub fn u16(&self, offset: usize) -> Option<u16> {
        self.read(offset, 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    }

    pub fn u32(&self, offset: usize) -> Option<u32> {
        self.read(offset, 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn f32(&self, offset: usize) -> Option<f32> {
        self.read(offset, 4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn write_u8(&self, offset: usize, v: u8) -> bool {
        self.write(offset, &[v])
    }

    pub fn write_u16(&self, offset: usize, v: u16) -> bool {
        self.write(offset, &v.to_le_bytes())
    }

    pub fn write_u32(&self, offset: usize, v: u32) -> bool {
        self.write(offset, &v.to_le_bytes())
    }

    pub fn write_f32(&self, offset: usize, v: f32) -> bool {
        self.write(offset, &v.to_le_bytes())
    }
}

impl Drop for Mem {
    fn drop(&mut self) {
        if self.handle != 0 {
            unsafe { CloseHandle(self.handle) };
            self.handle = 0;
        }
    }
}
