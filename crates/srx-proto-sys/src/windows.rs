//! Windows Named Pipe peer credential and ownership probes.

use crate::{
    MAX_WINDOWS_ACL_ENTRIES, MAX_WINDOWS_SID_BYTES, OsPeerCred, OsSocketProbe, SysIpcError,
    WindowsAceEntry, WindowsAclSnapshot,
};
use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_SUCCESS, GetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT,
    INVALID_HANDLE_VALUE, LocalFree, SetHandleInformation,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACCESS_DENIED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION,
    AclSizeInformation, DACL_SECURITY_INFORMATION, GetAce, GetAclInformation, GetLengthSid,
    GetTokenInformation, IsValidSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Pipes::{
    CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_ACCEPT_REMOTE_CLIENTS, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, PeekNamedPipe,
    SetNamedPipeHandleState,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Validates and adopts an inherited Windows anonymous worker pipe handle.
///
/// Rejects null and `INVALID_HANDLE_VALUE` handles, probes validity via
/// `GetHandleInformation`, clears `HANDLE_FLAG_INHERIT`, and wraps ownership.
pub fn adopt_inherited_worker_handle(raw_handle: u64) -> Result<OwnedHandle, SysIpcError> {
    if raw_handle == 0 || raw_handle == u64::MAX {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "worker handle must be non-null and valid",
        )));
    }
    let handle = raw_handle as usize as HANDLE;
    let mut flags: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: `handle` is non-null and `flags` is writable stack storage.
    let ok = unsafe { GetHandleInformation(handle, &mut flags) };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    #[allow(unsafe_code)]
    // SAFETY: `handle` was verified valid by `GetHandleInformation` above.
    let clear_ok = unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) };
    if clear_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    #[allow(unsafe_code)]
    // SAFETY: `handle` is verified valid and exclusively transferred to this worker process.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle as std::os::windows::io::RawHandle) })
}

fn validate_raw_handle(handle: BorrowedHandle<'_>) -> Result<HANDLE, SysIpcError> {
    let raw = handle.as_raw_handle() as HANDLE;
    if raw.is_null() || raw as isize == -1 {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid Windows handle",
        )));
    }
    Ok(raw)
}

fn validate_ace_sid_bounds(
    ace_size: usize,
    min_struct_size: usize,
    sid_offset: usize,
    sid_len: usize,
) -> Result<(), SysIpcError> {
    if ace_size < min_struct_size || sid_offset > ace_size {
        return Err(SysIpcError::InsecureWindowsAcl(
            "Windows ACE header size is truncated".to_owned(),
        ));
    }
    if sid_len == 0 || sid_len > MAX_WINDOWS_SID_BYTES || sid_len > ace_size - sid_offset {
        return Err(SysIpcError::InsecureWindowsAcl(
            "Windows ACE SID length exceeds ACE bounds".to_owned(),
        ));
    }
    Ok(())
}

/// Queries the Windows Named Pipe client PID and token user SID bytes.
pub fn query_windows_pipe_peer(handle: BorrowedHandle<'_>) -> Result<OsPeerCred, SysIpcError> {
    let raw_handle = validate_raw_handle(handle)?;
    let mut pid: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: `raw_handle` is a validated Named Pipe handle and `pid` is writable stack storage.
    let ok = unsafe { GetNamedPipeClientProcessId(raw_handle, &mut pid) };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    if pid == 0 {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "windows pipe client returned pid 0",
        )));
    }

    #[allow(unsafe_code)]
    // SAFETY: Opens a limited-query handle to the authenticated pipe client process.
    let proc_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if proc_handle.is_null() {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    let mut token: HANDLE = std::ptr::null_mut();
    #[allow(unsafe_code)]
    // SAFETY: `proc_handle` is valid and `token` receives an owned token handle on success.
    let tok_ok = unsafe { OpenProcessToken(proc_handle, TOKEN_QUERY, &mut token) };
    #[allow(unsafe_code)]
    // SAFETY: Closes the process handle opened above.
    unsafe {
        CloseHandle(proc_handle);
    }
    if tok_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    let mut needed: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: First call queries required buffer size with a null buffer.
    unsafe {
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
    }
    const MAX_TOKEN_USER_BYTES: u32 = 64 * 1024;
    if (needed as usize) < std::mem::size_of::<TOKEN_USER>() || needed > MAX_TOKEN_USER_BYTES {
        let err = if needed > MAX_TOKEN_USER_BYTES {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "windows token user buffer exceeds cap",
            )
        } else {
            io::Error::last_os_error()
        };
        #[allow(unsafe_code)]
        // SAFETY: Closes the token handle opened above.
        unsafe {
            CloseHandle(token);
        }
        return Err(SysIpcError::Io(err));
    }
    let mut buf = vec![0usize; (needed as usize).div_ceil(std::mem::size_of::<usize>())];
    #[allow(unsafe_code)]
    // SAFETY: `buf` is word-aligned and allocated to at least `needed` bytes.
    let info_ok = unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            buf.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    };
    #[allow(unsafe_code)]
    // SAFETY: Closes the token handle opened above.
    unsafe {
        CloseHandle(token);
    }
    if info_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    #[allow(unsafe_code)]
    // SAFETY: `buf` is word-aligned and `GetTokenInformation(TokenUser)` initialized a `TOKEN_USER` header.
    let sid_ptr = unsafe { (*(buf.as_ptr().cast::<TOKEN_USER>())).User.Sid };
    #[allow(unsafe_code)]
    // SAFETY: Validates non-null SID pointer before reading its length.
    let sid_valid = !sid_ptr.is_null() && unsafe { IsValidSid(sid_ptr) } != 0;
    if !sid_valid {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid windows token user SID",
        )));
    }
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` passed `IsValidSid` inside `buf`.
    let sid_len = unsafe { GetLengthSid(sid_ptr) } as usize;
    let buf_start = buf.as_ptr() as usize;
    let buf_len_bytes = buf.len() * std::mem::size_of::<usize>();
    let init_len = (needed as usize).min(buf_len_bytes);
    let buf_end = buf_start.checked_add(init_len).ok_or_else(|| {
        SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "windows token user buffer bounds overflow",
        ))
    })?;
    let sid_addr = sid_ptr as usize;
    if sid_len == 0
        || sid_len > MAX_WINDOWS_SID_BYTES
        || sid_addr < buf_start
        || sid_addr > buf_end
        || sid_len > buf_end - sid_addr
    {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid windows token user SID bounds",
        )));
    }
    let mut user_sid = vec![0u8; sid_len];
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` holds `sid_len` readable bytes inside `buf`.
    unsafe {
        std::ptr::copy_nonoverlapping(sid_ptr.cast::<u8>(), user_sid.as_mut_ptr(), sid_len);
    }

    Ok(OsPeerCred::Windows { pid, user_sid })
}

fn write_all_handle(raw: HANDLE, mut buf: &[u8]) -> Result<(), SysIpcError> {
    while !buf.is_empty() {
        let mut written: u32 = 0;
        let chunk = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        #[allow(unsafe_code)]
        // SAFETY: `raw` is a validated pipe handle and `buf` is readable for `chunk` bytes.
        let ok = unsafe { WriteFile(raw, buf.as_ptr(), chunk, &mut written, std::ptr::null_mut()) };
        if ok == 0 {
            return Err(SysIpcError::Io(io::Error::last_os_error()));
        }
        if written == 0 {
            return Err(SysIpcError::Io(io::Error::new(
                io::ErrorKind::WriteZero,
                "windows pipe write returned zero",
            )));
        }
        buf = &buf[written as usize..];
    }
    Ok(())
}

fn read_exact_handle(raw: HANDLE, mut buf: &mut [u8]) -> Result<(), SysIpcError> {
    while !buf.is_empty() {
        let mut read: u32 = 0;
        let chunk = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        #[allow(unsafe_code)]
        // SAFETY: `raw` is a validated pipe handle and `buf` is writable for `chunk` bytes.
        let ok = unsafe {
            ReadFile(
                raw,
                buf.as_mut_ptr(),
                chunk,
                &mut read,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(SysIpcError::Io(io::Error::last_os_error()));
        }
        if read == 0 {
            return Err(SysIpcError::Io(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "windows pipe closed during frame read",
            )));
        }
        buf = &mut buf[read as usize..];
    }
    Ok(())
}

/// Sends one length-prefixed frame on a Windows Named Pipe.
pub fn send_windows_pipe_frame(
    handle: BorrowedHandle<'_>,
    frame: &[u8],
) -> Result<(), SysIpcError> {
    let raw = validate_raw_handle(handle)?;
    if frame.is_empty() {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "windows pipe frame cannot be empty",
        )));
    }
    let len = u32::try_from(frame.len()).map_err(|_| {
        SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "windows pipe frame exceeds u32 length",
        ))
    })?;
    write_all_handle(raw, &len.to_le_bytes())?;
    write_all_handle(raw, frame)
}

/// Receives one length-prefixed frame on a Windows Named Pipe within `cap`.
pub fn recv_windows_pipe_frame(
    handle: BorrowedHandle<'_>,
    cap: usize,
) -> Result<Vec<u8>, SysIpcError> {
    let raw = validate_raw_handle(handle)?;
    if cap == 0 {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "windows pipe frame cap cannot be zero",
        )));
    }
    let mut len_buf = [0u8; 4];
    read_exact_handle(raw, &mut len_buf)?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len == 0 || len > cap {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "windows pipe frame length is invalid",
        )));
    }
    let mut buf = vec![0u8; len];
    read_exact_handle(raw, &mut buf)?;
    Ok(buf)
}

/// Returns available unread bytes on a Windows Named Pipe without consuming them.
pub fn peek_windows_pipe(handle: BorrowedHandle<'_>) -> Result<u32, SysIpcError> {
    let raw = validate_raw_handle(handle)?;
    let mut avail: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: `raw` is a validated pipe handle and `avail` is writable stack storage.
    let ok = unsafe {
        PeekNamedPipe(
            raw,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            &mut avail,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    Ok(avail)
}

/// Sets a Named Pipe client into wait mode. Timeout is advisory for this cut.
pub fn set_windows_pipe_read_timeout(
    handle: BorrowedHandle<'_>,
    _timeout_ms: Option<u32>,
) -> Result<(), SysIpcError> {
    let raw = validate_raw_handle(handle)?;
    let mode: windows_sys::Win32::System::Pipes::NAMED_PIPE_MODE = 0;
    #[allow(unsafe_code)]
    // SAFETY: `raw` is a validated pipe handle. A null timeout pointer leaves the default wait.
    let ok = unsafe { SetNamedPipeHandleState(raw, &mode, std::ptr::null(), std::ptr::null()) };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    Ok(())
}

/// Probes Named Pipe ownership evidence for replay-safe handle checks.
pub fn probe_windows_pipe_owner(handle: BorrowedHandle<'_>) -> Result<OsSocketProbe, SysIpcError> {
    let cred = query_windows_pipe_peer(handle)?;
    match cred {
        OsPeerCred::Windows { pid, user_sid } => {
            let mut hasher_bytes = [0u8; 32];
            let take = user_sid.len().min(32);
            hasher_bytes[..take].copy_from_slice(&user_sid[..take]);
            Ok(OsSocketProbe::WindowsPipe {
                instance_id: u64::from(pid),
                owner_sid_sha256: hasher_bytes,
            })
        }
        _ => Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected windows pipe owner evidence",
        ))),
    }
}

struct LocalFreeGuard(PSECURITY_DESCRIPTOR);

impl Drop for LocalFreeGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            #[allow(unsafe_code)]
            // SAFETY: `self.0` was allocated by `GetSecurityInfo` and must be released with `LocalFree`.
            unsafe {
                LocalFree(self.0.cast());
            }
        }
    }
}

fn copy_validated_sid_bounded(sid_ptr: PSID, max_bytes: usize) -> Result<Vec<u8>, SysIpcError> {
    #[allow(unsafe_code)]
    // SAFETY: Checks non-null before passing `sid_ptr` to `IsValidSid`.
    let valid = !sid_ptr.is_null() && unsafe { IsValidSid(sid_ptr) } != 0;
    if !valid {
        return Err(SysIpcError::InsecureWindowsAcl(
            "invalid Windows SID pointer".to_owned(),
        ));
    }
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` passed `IsValidSid`.
    let len = unsafe { GetLengthSid(sid_ptr) } as usize;
    let cap = max_bytes.min(MAX_WINDOWS_SID_BYTES);
    if len == 0 || len > cap {
        return Err(SysIpcError::InsecureWindowsAcl(
            "Windows SID byte length out of range".to_owned(),
        ));
    }
    let mut out = vec![0u8; len];
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` holds `len` readable bytes as confirmed by `IsValidSid` and `GetLengthSid`.
    unsafe {
        std::ptr::copy_nonoverlapping(sid_ptr.cast::<u8>(), out.as_mut_ptr(), len);
    }
    Ok(out)
}

fn copy_validated_sid(sid_ptr: PSID) -> Result<Vec<u8>, SysIpcError> {
    copy_validated_sid_bounded(sid_ptr, MAX_WINDOWS_SID_BYTES)
}

/// Verifies that an open file or directory handle is owned by `SYSTEM` or `BUILTIN\Administrators`
/// and that its DACL grants no write, delete, or ACL-modification rights to non-admin principals.
pub fn verify_windows_admin_owned_handle(handle: BorrowedHandle<'_>) -> Result<(), SysIpcError> {
    let raw_handle = validate_raw_handle(handle)?;
    let mut owner_sid: PSID = std::ptr::null_mut();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut sd_ptr: PSECURITY_DESCRIPTOR = std::ptr::null_mut();

    #[allow(unsafe_code)]
    // SAFETY: `raw_handle` is a validated borrowed OS handle and output pointers reference writable stack slots.
    let status = unsafe {
        GetSecurityInfo(
            raw_handle,
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner_sid,
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut sd_ptr,
        )
    };
    let _guard = LocalFreeGuard(sd_ptr);
    if status != ERROR_SUCCESS {
        return Err(SysIpcError::Io(io::Error::from_raw_os_error(status as i32)));
    }

    let owner_bytes = copy_validated_sid(owner_sid)?;
    if dacl.is_null() {
        return crate::validate_windows_admin_acl(&WindowsAclSnapshot {
            owner_sid: owner_bytes,
            dacl_present: true,
            dacl_is_null: true,
            aces: Vec::new(),
        });
    }

    let mut size_info = ACL_SIZE_INFORMATION {
        AceCount: 0,
        AclBytesInUse: 0,
        AclBytesFree: 0,
    };
    #[allow(unsafe_code)]
    // SAFETY: `dacl` points inside `sd_ptr` and `size_info` is writable stack storage.
    let info_ok = unsafe {
        GetAclInformation(
            dacl,
            (&mut size_info as *mut ACL_SIZE_INFORMATION).cast::<c_void>(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    };
    if info_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    if size_info.AceCount as usize > MAX_WINDOWS_ACL_ENTRIES {
        return Err(SysIpcError::InsecureWindowsAcl(
            "DACL entry count exceeds limit".to_owned(),
        ));
    }

    let mut aces = Vec::with_capacity(size_info.AceCount as usize);
    for idx in 0..size_info.AceCount {
        let mut ace_ptr: *mut c_void = std::ptr::null_mut();
        #[allow(unsafe_code)]
        // SAFETY: `idx < size_info.AceCount` for valid `dacl` buffer inside `sd_ptr`.
        let ace_ok = unsafe { GetAce(dacl, idx, &mut ace_ptr) };
        if ace_ok == 0 || ace_ptr.is_null() {
            return Err(SysIpcError::Io(io::Error::last_os_error()));
        }
        #[allow(unsafe_code)]
        // SAFETY: Every Windows ACE begins with an `ACE_HEADER` within the `dacl` buffer.
        let header = unsafe { *(ace_ptr.cast::<ACE_HEADER>()) };
        let ace_size = usize::from(header.AceSize);
        match header.AceType {
            0 => {
                // ACCESS_ALLOWED_ACE_TYPE
                let min_size = std::mem::size_of::<ACCESS_ALLOWED_ACE>();
                let sid_offset = std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart);
                if ace_size < min_size || sid_offset > ace_size {
                    return Err(SysIpcError::InsecureWindowsAcl(
                        "truncated ACCESS_ALLOWED_ACE entry".to_owned(),
                    ));
                }
                #[allow(unsafe_code)]
                // SAFETY: `header.AceType == 0` and `ace_size >= size_of::<ACCESS_ALLOWED_ACE>()`.
                let (mask, sid_ptr) = unsafe {
                    let ace = ace_ptr.cast::<ACCESS_ALLOWED_ACE>();
                    (
                        (*ace).Mask,
                        std::ptr::addr_of!((*ace).SidStart).cast::<c_void>() as PSID,
                    )
                };
                let sid = copy_validated_sid_bounded(sid_ptr, ace_size - sid_offset)?;
                validate_ace_sid_bounds(ace_size, min_size, sid_offset, sid.len())?;
                aces.push(WindowsAceEntry {
                    is_allow: true,
                    access_mask: mask,
                    sid,
                });
            }
            1 => {
                // ACCESS_DENIED_ACE_TYPE
                let min_size = std::mem::size_of::<ACCESS_DENIED_ACE>();
                let sid_offset = std::mem::offset_of!(ACCESS_DENIED_ACE, SidStart);
                if ace_size < min_size || sid_offset > ace_size {
                    return Err(SysIpcError::InsecureWindowsAcl(
                        "truncated ACCESS_DENIED_ACE entry".to_owned(),
                    ));
                }
                #[allow(unsafe_code)]
                // SAFETY: `header.AceType == 1` and `ace_size >= size_of::<ACCESS_DENIED_ACE>()`.
                let (mask, sid_ptr) = unsafe {
                    let ace = ace_ptr.cast::<ACCESS_DENIED_ACE>();
                    (
                        (*ace).Mask,
                        std::ptr::addr_of!((*ace).SidStart).cast::<c_void>() as PSID,
                    )
                };
                let sid = copy_validated_sid_bounded(sid_ptr, ace_size - sid_offset)?;
                validate_ace_sid_bounds(ace_size, min_size, sid_offset, sid.len())?;
                aces.push(WindowsAceEntry {
                    is_allow: false,
                    access_mask: mask,
                    sid,
                });
            }
            other => {
                return Err(SysIpcError::InsecureWindowsAcl(format!(
                    "unsupported Windows ACE type {other}"
                )));
            }
        }
    }

    crate::validate_windows_admin_acl(&WindowsAclSnapshot {
        owner_sid: owner_bytes,
        dacl_present: true,
        dacl_is_null: false,
        aces,
    })
}

fn wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Creates an overlapped Named Pipe server handle with an owner-only DACL.
///
/// The returned handle is not inherited by child processes.
pub fn create_owner_only_named_pipe(
    pipe_name: &str,
    owner_only_sddl: &str,
    first_pipe_instance: bool,
    reject_remote_clients: bool,
) -> Result<OwnedHandle, SysIpcError> {
    if pipe_name.is_empty() || owner_only_sddl.is_empty() {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "named pipe name and owner SDDL must be non-empty",
        )));
    }
    let name_wide = wide_null(pipe_name);
    let sddl_wide = wide_null(owner_only_sddl);
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    #[allow(unsafe_code)]
    // SAFETY: `sddl_wide` is a NUL-terminated UTF-16 SDDL string and `descriptor` is writable.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl_wide.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if converted == 0 || descriptor.is_null() {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    let attrs = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    let mut open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
    if first_pipe_instance {
        open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
    }
    let mut pipe_mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT;
    if reject_remote_clients {
        pipe_mode |= PIPE_REJECT_REMOTE_CLIENTS;
    } else {
        pipe_mode |= PIPE_ACCEPT_REMOTE_CLIENTS;
    }
    #[allow(unsafe_code)]
    // SAFETY: `name_wide` is NUL-terminated, `attrs` points at a live security descriptor,
    // and the returned handle is checked against `INVALID_HANDLE_VALUE`.
    let handle = unsafe {
        CreateNamedPipeW(
            name_wide.as_ptr(),
            open_mode,
            pipe_mode,
            PIPE_UNLIMITED_INSTANCES,
            65_536,
            65_536,
            0,
            &attrs,
        )
    };
    #[allow(unsafe_code)]
    // SAFETY: `descriptor` was allocated by `ConvertStringSecurityDescriptorToSecurityDescriptorW`.
    unsafe {
        LocalFree(descriptor);
    }
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    #[allow(unsafe_code)]
    // SAFETY: `handle` is a valid Named Pipe server handle owned exclusively by this call.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle as std::os::windows::io::RawHandle) })
}

/// Wraps an owner-only Named Pipe server handle as a Tokio server instance.
pub fn wrap_tokio_named_pipe_server(
    handle: OwnedHandle,
) -> Result<tokio::net::windows::named_pipe::NamedPipeServer, SysIpcError> {
    use std::os::windows::io::IntoRawHandle;
    let raw = handle.into_raw_handle();
    #[allow(unsafe_code)]
    // SAFETY: `raw` is a live overlapped Named Pipe server handle created by this crate.
    unsafe { tokio::net::windows::named_pipe::NamedPipeServer::from_raw_handle(raw) }
        .map_err(SysIpcError::Io)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ace_sid_bounds_rejects_truncated_and_oversized_entries() {
        let min_size = std::mem::size_of::<ACCESS_ALLOWED_ACE>();
        let sid_off = std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart);
        assert!(validate_ace_sid_bounds(min_size - 1, min_size, sid_off, 8).is_err());
        assert!(validate_ace_sid_bounds(sid_off + 12, min_size, sid_off, 16).is_err());
        assert!(validate_ace_sid_bounds(sid_off + 12, min_size, sid_off, 0).is_err());
        assert!(
            validate_ace_sid_bounds(
                sid_off + MAX_WINDOWS_SID_BYTES + 8,
                min_size,
                sid_off,
                MAX_WINDOWS_SID_BYTES + 1,
            )
            .is_err()
        );
        assert!(validate_ace_sid_bounds(sid_off + 16, min_size, sid_off, 12).is_ok());
    }
}
