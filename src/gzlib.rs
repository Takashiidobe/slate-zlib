
//! gzlib.c -- zlib functions common to reading and writing gzip files
//! Copyright (C) 2004-2026 Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
//! default i/o buffer size -- double this for output when reading (this and
//! twice this must be able to fit in an unsigned type)
#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

#[cfg(all(target_pointer_width = "64", windows))]
unsafe extern "C" {
    fn __va_start(arg0: *mut *mut c_char, ...);
}

#[cfg(windows)]
unsafe extern "C" {
    fn __stdio_common_vsprintf(
        arg0: u64,
        arg1: *mut c_char,
        arg2: size_t,
        arg3: *const c_char,
        arg4: *mut __crt_locale_pointers,
        arg5: *mut c_char,
    ) -> i32;
    fn _wopen(arg0: *const wchar_t, arg1: i32, ...) -> i32;
    fn _lseeki64(arg0: i32, arg1: i64, arg2: i32) -> i64;
}

#[cfg(all(target_arch = "arm", windows, feature = "no-vsnprintf"))]
unsafe extern "C" {
    fn strcat(arg0: *mut c_char, arg1: *const c_char) -> *mut c_char;
    fn strcpy(arg0: *mut c_char, arg1: *const c_char) -> *mut c_char;
}

#[cfg(all(target_arch = "arm", windows))]
unsafe extern "C" {
    fn strlen(arg0: *const c_char) -> size_t;
    fn free(arg0: *mut ());
    fn malloc(arg0: size_t) -> *mut ();
    fn wcstombs(arg0: *mut c_char, arg1: *const wchar_t, arg2: size_t) -> size_t;
}

#[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
unsafe extern "C" {
    fn lseek64(arg0: i32, arg1: c_long, arg2: i32) -> c_long;
}

#[cfg(all(target_pointer_width = "32", unix))]
unsafe extern "C" {
    fn lseek64(arg0: i32, arg1: i64, arg2: i32) -> i64;
    fn fcntl(arg0: i32, arg1: i32, ...) -> i32;
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    #[link_name = "_open"]
    fn open(arg0: *const c_char, arg1: i32, ...) -> i32;
    #[link_name = "_fcntl"]
    fn fcntl(arg0: i32, arg1: i32, ...) -> i32;
}

#[cfg(any(target_pointer_width = "32", windows))]
unsafe extern "C" {
    fn open(arg0: *const c_char, arg1: i32, ...) -> i32;
}

use core::ffi::c_char;
#[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
use core::ffi::c_long;
use core::ffi::c_ulong;
#[cfg(target_env = "gnu")]
use slate_support::off64_t;
#[cfg(unix)]
use slate_support::off_t;
use slate_support::size_t;
#[cfg(windows)]
use slate_support::wchar_t;

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy)]
struct __crt_locale_pointers {
    locinfo: *mut __crt_locale_data,
    mbcinfo: *mut __crt_multibyte_data,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy)]
struct __crt_locale_data {}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy)]
struct __crt_multibyte_data {}

#[repr(C)]
#[derive(Clone, Copy)]
struct internal_state {}

#[cfg(windows)]
#[inline(never)]
#[unsafe(export_name = "__slate_odr___local_stdio_printf_options")]
extern "C-unwind" fn __local_stdio_printf_options() -> *mut u64 {
    core::ptr::addr_of_mut!(_OptionsStorage)
}

#[cfg(windows)]
static mut _OptionsStorage: u64 = unsafe { core::mem::zeroed() };

#[cfg(all(windows, feature = "no-vsnprintf"))]
fn _vsnprintf_l(
    _Buffer: *mut c_char,
    _BufferCount: size_t,
    _Format: *const c_char,
    _Locale: *mut __crt_locale_pointers,
    _ArgList: *mut c_char,
) -> i32 {
    let _Result: i32 = unsafe {
        __stdio_common_vsprintf(
            *__local_stdio_printf_options() | 1u64 << 0i32,
            _Buffer,
            _BufferCount,
            _Format,
            _Locale,
            _ArgList,
        )
    };
    if _Result < 0 { -1 } else { _Result }
}

#[cfg(all(windows, feature = "no-vsnprintf"))]
fn _vsprintf_l(
    _Buffer: *mut c_char,
    _Format: *const c_char,
    _Locale: *mut __crt_locale_pointers,
    _ArgList: *mut c_char,
) -> i32 {
    _vsnprintf_l(_Buffer, -1i32 as size_t, _Format, _Locale, _ArgList)
}

#[cfg(all(windows, not(feature = "no-vsnprintf")))]
fn vsnprintf(
    _Buffer: *mut c_char,
    _BufferCount: size_t,
    _Format: *const c_char,
    _ArgList: *mut c_char,
) -> i32 {
    let _Result: i32 = unsafe {
        __stdio_common_vsprintf(
            *__local_stdio_printf_options() | 1u64 << 1i32,
            _Buffer,
            _BufferCount,
            _Format,
            core::ptr::null_mut::<__crt_locale_pointers>(),
            _ArgList,
        )
    };
    if _Result < 0 { -1 } else { _Result }
}

#[cfg(all(windows, not(feature = "no-vsnprintf")))]
unsafe extern "C-unwind" fn snprintf(
    _Buffer: *mut c_char,
    _BufferCount: size_t,
    mut _Format: *const c_char,
    mut __va_args: ...,
) -> i32 {
    #[cfg(target_pointer_width = "64")]
    let mut _ArgList: *mut c_char = unsafe { core::mem::zeroed() };
    #[cfg(target_pointer_width = "64")]
    {
        unsafe {
            *core::ptr::addr_of_mut!(_ArgList) = core::mem::transmute::<core::ffi::VaList<'_>, *mut i8>(
                __va_args.clone(),
            );
        }
    }
    #[cfg(target_arch = "arm")]
    let mut _ArgList: *mut c_char = unsafe {
        (core::ptr::addr_of!(_Format) as *mut c_char)
            .add(
                ((core::mem::size_of::<*const c_char>() as size_t)
                    .wrapping_add(4)
                    .wrapping_sub(1) & (!(4i32 - 1i32) as size_t)) as usize,
            )
    };
    #[cfg(target_arch = "x86")]
    let mut _ArgList: *mut c_char = unsafe {
        (core::ptr::addr_of!(_Format) as *mut c_char)
            .add(
                ((core::mem::size_of::<*const c_char>() as size_t)
                    .wrapping_add(core::mem::size_of::<i32>() as size_t)
                    .wrapping_sub(1)
                    & !(core::mem::size_of::<i32>() as size_t).wrapping_sub(1)) as usize,
            )
    };
    let _Result: i32 = vsnprintf(_Buffer, _BufferCount, _Format, _ArgList);
    _ArgList = core::ptr::null_mut::<c_char>();
    _Result
}

#[repr(C)]
#[derive(Clone, Copy)]
struct z_stream_s {
    next_in: *mut u8,
    avail_in: u32,
    total_in: c_ulong,
    next_out: *mut u8,
    avail_out: u32,
    total_out: c_ulong,
    msg: *mut c_char,
    state: *mut internal_state,
    zalloc: Option<unsafe extern "C-unwind" fn(*mut (), u32, u32) -> *mut ()>,
    zfree: Option<unsafe extern "C-unwind" fn(*mut (), *mut ())>,
    opaque: *mut (),
    data_type: i32,
    adler: c_ulong,
    reserved: c_ulong,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct gzFile_s {
    have: u32,
    next: *mut u8,
    #[cfg(all(not(target_env = "gnu"), unix))]
    pos: off_t,
    #[cfg(target_env = "gnu")]
    pos: off64_t,
    #[cfg(windows)]
    pos: i64,
}

// gzip modes, also provide a little integrity check on the passed structure
// mode set to GZ_WRITE after the file is opened
// values for gz_state how
// look for a gzip header
// copy input directly
#[repr(C)]
#[derive(Clone, Copy)]
struct __SlateRecord_gzguts_h_170 {
    x: gzFile_s,
    mode: i32,
    fd: i32,
    path: *mut c_char,
    size: u32,
    want: u32,
    r#in: *mut u8,
    out: *mut u8,
    direct: i32,
    junk: i32,
    how: i32,
    again: i32,
    #[cfg(all(not(target_env = "gnu"), unix))]
    start: off_t,
    #[cfg(target_env = "gnu")]
    start: off64_t,
    #[cfg(windows)]
    start: i64,
    eof: i32,
    past: i32,
    level: i32,
    strategy: i32,
    reset: i32,
    #[cfg(all(not(target_env = "gnu"), unix))]
    skip: off_t,
    #[cfg(target_env = "gnu")]
    skip: off64_t,
    #[cfg(windows)]
    skip: i64,
    err: i32,
    msg: *mut c_char,
    strm: z_stream_s,
}

#[cfg(all(unix, feature = "no-vsnprintf"))]
use slate_support::sprintf;
#[cfg(all(unix, not(feature = "no-vsnprintf")))]
use slate_support::snprintf;
#[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
use slate_support::fcntl;

#[cfg(all(target_arch = "aarch64", target_os = "freebsd"))]
core::arch::global_asm!(".symver __qsort_r_compat, qsort_r@FBSD_1.0");

#[cfg(all(target_arch = "x86_64", target_os = "freebsd"))]
core::arch::global_asm!(
    ".symver __qsort_r_compat, qsort_r@FBSD_1.0",
    options(att_syntax),
);

#[cfg(all(not(target_env = "gnu"), unix))]
use slate_support::lseek;
#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::strlen;
#[cfg(all(any(unix, not(target_arch = "arm")), feature = "no-vsnprintf"))]
use slate_support::strcpy;
#[cfg(all(any(unix, not(target_arch = "arm")), feature = "no-vsnprintf"))]
use slate_support::strcat;
#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::malloc;
#[cfg(not(any(unix, target_arch = "arm")))]
use slate_support::wcstombs;

#[cfg(all(windows, feature = "no-vsnprintf"))]
unsafe extern "C-unwind" fn sprintf(
    _Buffer: *mut c_char,
    mut _Format: *const c_char,
    mut __va_args: ...,
) -> i32 {
    #[cfg(target_pointer_width = "64")]
    let mut _ArgList: *mut c_char = unsafe { core::mem::zeroed() };
    #[cfg(target_pointer_width = "64")]
    {
        unsafe {
            *core::ptr::addr_of_mut!(_ArgList) = core::mem::transmute::<core::ffi::VaList<'_>, *mut i8>(
                __va_args.clone(),
            );
        }
    }
    #[cfg(target_arch = "arm")]
    let mut _ArgList: *mut c_char = unsafe {
        (core::ptr::addr_of!(_Format) as *mut c_char)
            .add(
                ((core::mem::size_of::<*const c_char>() as size_t)
                    .wrapping_add(4)
                    .wrapping_sub(1) & (!(4i32 - 1i32) as size_t)) as usize,
            )
    };
    #[cfg(target_arch = "x86")]
    let mut _ArgList: *mut c_char = unsafe {
        (core::ptr::addr_of!(_Format) as *mut c_char)
            .add(
                ((core::mem::size_of::<*const c_char>() as size_t)
                    .wrapping_add(core::mem::size_of::<i32>() as size_t)
                    .wrapping_sub(1)
                    & !(core::mem::size_of::<i32>() as size_t).wrapping_sub(1)) as usize,
            )
    };
    let _Result: i32 = _vsprintf_l(
        _Buffer,
        _Format,
        core::ptr::null_mut::<__crt_locale_pointers>(),
        _ArgList,
    );
    _ArgList = core::ptr::null_mut::<c_char>();
    _Result
}

#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::free;
#[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
use slate_support::open;

/// Reset gzip file state
fn gz_reset(state: *mut __SlateRecord_gzguts_h_170) {
    unsafe {
        (*state).x.have = 0;
    } // no output data available
    if (unsafe { (*state).mode }) == 7247 {
        // for reading ...
        unsafe {
            (*state).eof = 0;
        } // not at end of file
        unsafe {
            (*state).past = 0;
        } // have not read past end yet
        unsafe {
            (*state).how = 0;
        } // look for gzip header
        unsafe {
            (*state).junk = -1;
        } // mark first member
    } else {
        unsafe {
            (*state).reset = 0;
        }
    } // for writing ...
    // no deflateReset pending
    unsafe {
        (*state).again = 0;
    } // no stalled i/o yet
    unsafe {
        (*state).skip = 0;
    } // no seek request pending
    gz_error(state, 0i32, core::ptr::null::<c_char>()); // clear error
    unsafe {
        (*state).x.pos = 0;
    } // no uncompressed data yet
    unsafe {
        (*state).strm.avail_in = 0;
    } // no input data yet
}

/// Open a gzip file either by name or file descriptor.
fn gz_open(path: *const (), fd: i32, mut mode: *const c_char) -> *mut gzFile_s {
    let mut state: *mut __SlateRecord_gzguts_h_170 = unsafe { core::mem::zeroed() };
    #[cfg(windows)]
    let mut len: size_t = 0;
    let mut oflag: i32 = 0;
    let mut exclusive: bool = false;
    // check input
    if path.is_null() || mode.is_null() {
        return core::ptr::null_mut::<gzFile_s>();
    }
    // allocate gzFile structure to return
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        state = unsafe {
            (malloc(
                (core::mem::size_of::<__SlateRecord_gzguts_h_170>() as size_t) as usize,
            ) as *mut ()) as *mut __SlateRecord_gzguts_h_170
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        state = unsafe {
            malloc(core::mem::size_of::<__SlateRecord_gzguts_h_170>() as size_t)
                as *mut __SlateRecord_gzguts_h_170
        };
    }
    if state.is_null() {
        return core::ptr::null_mut::<gzFile_s>();
    }
    unsafe {
        (*state).size = 0;
    } // no buffers allocated yet
    unsafe {
        (*state).want = 8192;
    } // requested buffer size
    unsafe {
        (*state).err = 0;
    } // no error yet
    unsafe {
        (*state).msg = core::ptr::null_mut::<c_char>();
    } // no error message yet
    // interpret mode
    unsafe {
        (*state).mode = 0;
        (*state).level = -1;
        (*state).strategy = 0;
        (*state).direct = 0;
    }
    while (unsafe { *mode }) != 0 {
        if (unsafe { *mode as i32 }) >= (b'0' as i32)
            && (unsafe { *mode as i32 }) <= (b'9' as i32) {
            unsafe {
                (*state).level = (*mode as i32) - (b'0' as i32);
            }
        } else {
            '__slate_break_0: {
                #[cfg(all(windows, not(feature = "no-gzcompress")))]
                {
                    match unsafe { *mode as i32 } {
                        114 => {
                            unsafe {
                                (*state).mode = 7247;
                            }
                        }
                        119 => {
                            unsafe {
                                (*state).mode = 31153;
                            }
                        }
                        97 => {
                            unsafe {
                                (*state).mode = 1;
                            }
                        }
                        43 => {
                            #[cfg(not(target_arch = "arm"))]
                            {
                                unsafe {
                                    free((state as *mut ()) as *mut core::ffi::c_void)
                                };
                            }
                            #[cfg(target_arch = "arm")]
                            {
                                unsafe { free(state as *mut ()) };
                            } // can't read and write at the same time
                            return core::ptr::null_mut::<gzFile_s>();
                        }
                        98 => {
                            break '__slate_break_0; // ignore -- will request binary anyway
                        }
                        120 => {
                            exclusive = true;
                        }
                        102 => {
                            unsafe {
                                (*state).strategy = 1;
                            }
                        }
                        104 => {
                            unsafe {
                                (*state).strategy = 2;
                            }
                        }
                        82 => {
                            unsafe {
                                (*state).strategy = 3;
                            }
                        }
                        70 => {
                            unsafe {
                                (*state).strategy = 4;
                            }
                        }
                        71 => {
                            unsafe {
                                (*state).direct = -1;
                            }
                        }
                        84 => {
                            unsafe {
                                (*state).direct = 1;
                            }
                        }
                        _ => {
                            // could consider as an error, but just ignore
                        }
                    }
                }
                #[cfg(all(windows, feature = "no-gzcompress"))]
                {
                    match unsafe { *mode as i32 } {
                        114 => {
                            unsafe {
                                (*state).mode = 7247;
                            }
                        }
                        43 => {
                            #[cfg(not(target_arch = "arm"))]
                            {
                                unsafe {
                                    free((state as *mut ()) as *mut core::ffi::c_void)
                                };
                            }
                            #[cfg(target_arch = "arm")]
                            {
                                unsafe { free(state as *mut ()) };
                            } // can't read and write at the same time
                            return core::ptr::null_mut::<gzFile_s>();
                        }
                        98 => {
                            break '__slate_break_0; // ignore -- will request binary anyway
                        }
                        120 => {
                            exclusive = true;
                        }
                        102 => {
                            unsafe {
                                (*state).strategy = 1;
                            }
                        }
                        104 => {
                            unsafe {
                                (*state).strategy = 2;
                            }
                        }
                        82 => {
                            unsafe {
                                (*state).strategy = 3;
                            }
                        }
                        70 => {
                            unsafe {
                                (*state).strategy = 4;
                            }
                        }
                        71 => {
                            unsafe {
                                (*state).direct = -1;
                            }
                        }
                        84 => {
                            unsafe {
                                (*state).direct = 1;
                            }
                        }
                        _ => {
                            // could consider as an error, but just ignore
                        }
                    }
                }
                #[cfg(all(unix, not(feature = "no-gzcompress")))]
                {
                    match unsafe { *mode as i32 } {
                        114 => {
                            unsafe {
                                (*state).mode = 7247;
                            }
                        }
                        119 => {
                            unsafe {
                                (*state).mode = 31153;
                            }
                        }
                        97 => {
                            unsafe {
                                (*state).mode = 1;
                            }
                        }
                        43 => {
                            unsafe {
                                free((state as *mut ()) as *mut core::ffi::c_void)
                            }; // can't read and write at the same time
                            return core::ptr::null_mut::<gzFile_s>();
                        }
                        98 => {
                            break '__slate_break_0; // ignore -- will request binary anyway
                        }
                        101 => {
                            #[cfg(not(target_env = "gnu"))]
                            {
                                oflag |= slate_support::O_CLOEXEC as i32;
                            }
                            #[cfg(target_env = "gnu")]
                            {
                                oflag |= 0o2000000;
                            }
                        }
                        120 => {
                            exclusive = true;
                        }
                        102 => {
                            unsafe {
                                (*state).strategy = 1;
                            }
                        }
                        104 => {
                            unsafe {
                                (*state).strategy = 2;
                            }
                        }
                        82 => {
                            unsafe {
                                (*state).strategy = 3;
                            }
                        }
                        70 => {
                            unsafe {
                                (*state).strategy = 4;
                            }
                        }
                        71 => {
                            unsafe {
                                (*state).direct = -1;
                            }
                        }
                        78 => {
                            oflag |= slate_support::O_NONBLOCK as i32;
                        }
                        84 => {
                            unsafe {
                                (*state).direct = 1;
                            }
                        }
                        _ => {
                            // could consider as an error, but just ignore
                        }
                    }
                }
                #[cfg(all(unix, feature = "no-gzcompress"))]
                {
                    match unsafe { *mode as i32 } {
                        114 => {
                            unsafe {
                                (*state).mode = 7247;
                            }
                        }
                        43 => {
                            unsafe {
                                free((state as *mut ()) as *mut core::ffi::c_void)
                            }; // can't read and write at the same time
                            return core::ptr::null_mut::<gzFile_s>();
                        }
                        98 => {
                            break '__slate_break_0; // ignore -- will request binary anyway
                        }
                        101 => {
                            #[cfg(not(target_env = "gnu"))]
                            {
                                oflag |= slate_support::O_CLOEXEC as i32;
                            }
                            #[cfg(target_env = "gnu")]
                            {
                                oflag |= 0o2000000;
                            }
                        }
                        120 => {
                            exclusive = true;
                        }
                        102 => {
                            unsafe {
                                (*state).strategy = 1;
                            }
                        }
                        104 => {
                            unsafe {
                                (*state).strategy = 2;
                            }
                        }
                        82 => {
                            unsafe {
                                (*state).strategy = 3;
                            }
                        }
                        70 => {
                            unsafe {
                                (*state).strategy = 4;
                            }
                        }
                        71 => {
                            unsafe {
                                (*state).direct = -1;
                            }
                        }
                        78 => {
                            oflag |= slate_support::O_NONBLOCK as i32;
                        }
                        84 => {
                            unsafe {
                                (*state).direct = 1;
                            }
                        }
                        _ => {
                            // could consider as an error, but just ignore
                        }
                    }
                }
            }
        }
        mode = unsafe { mode.add(1) };
    }
    // must provide an "r", "w", or "a"
    if (unsafe { (*state).mode }) == 0 {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe { free((state as *mut ()) as *mut core::ffi::c_void) };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe { free(state as *mut ()) };
        }
        return core::ptr::null_mut::<gzFile_s>();
    }
    // direct is 0, 1 if "T", or -1 if "G" (last "G" or "T" wins)
    if (unsafe { (*state).mode }) == 7247 {
        if (unsafe { (*state).direct }) == 1 {
            // can't force a transparent read
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe { free((state as *mut ()) as *mut core::ffi::c_void) };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe { free(state as *mut ()) };
            }
            return core::ptr::null_mut::<gzFile_s>();
        }
        if (unsafe { (*state).direct }) == 0 {
            unsafe {
                (*state).direct = 1;
            }
        }
        // default when reading is auto-detect of gzip vs. transparent --
        // start with a transparent assumption in case of an empty file
    } else {
        if (unsafe { (*state).direct }) == -1 {
            // "G" has no meaning when writing -- disallow it
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe { free((state as *mut ()) as *mut core::ffi::c_void) };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe { free(state as *mut ()) };
            }
            return core::ptr::null_mut::<gzFile_s>();
        }
    }
    // if reading, direct == 1 for auto-detect, -1 for gzip only; if writing or
    // appending, direct == 0 for gzip, 1 for transparent (copy in to out)
    // save the path name for error messages
    #[cfg(windows)]
    {
        if fd == -2 {
            #[cfg(target_pointer_width = "64")]
            {
                len = unsafe {
                    wcstombs(
                        core::ptr::null_mut::<c_char>() as *mut core::ffi::c_char,
                        (path as *const wchar_t) as *const u16,
                        (0 as size_t) as usize,
                    ) as u64
                };
            }
            #[cfg(target_arch = "arm")]
            {
                len = unsafe {
                    wcstombs(
                        core::ptr::null_mut::<c_char>(),
                        path as *const wchar_t,
                        0 as size_t,
                    )
                };
            }
            #[cfg(target_arch = "x86")]
            {
                len = unsafe {
                    wcstombs(
                        core::ptr::null_mut::<c_char>() as *mut core::ffi::c_char,
                        (path as *const wchar_t) as *const u16,
                        (0 as size_t) as usize,
                    ) as u32
                };
            }
        } else {
            #[cfg(target_pointer_width = "64")]
            {
                len = unsafe {
                    strlen((path as *const c_char) as *const core::ffi::c_char) as u64
                };
            }
            #[cfg(target_arch = "arm")]
            {
                len = unsafe { strlen(path as *const c_char) };
            }
            #[cfg(target_arch = "x86")]
            {
                len = unsafe {
                    strlen((path as *const c_char) as *const core::ffi::c_char) as u32
                };
            }
        }
    }
    #[cfg(all(target_pointer_width = "64", unix))]
    let len: size_t = unsafe {
        strlen((path as *const c_char) as *const core::ffi::c_char) as c_ulong
    };
    #[cfg(all(target_pointer_width = "32", unix))]
    let len: size_t = unsafe {
        strlen((path as *const c_char) as *const core::ffi::c_char) as u32
    };
    unsafe {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            (*state).path = (malloc(len.wrapping_add(1) as usize) as *mut ())
                as *mut c_char;
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            (*state).path = malloc(len.wrapping_add(1)) as *mut c_char;
        }
    }
    if unsafe { (*state).path.is_null() } {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe { free((state as *mut ()) as *mut core::ffi::c_void) };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe { free(state as *mut ()) };
        }
        return core::ptr::null_mut::<gzFile_s>();
    }
    #[cfg(windows)]
    {
        if fd == -2 {
            if len != 0 {
                #[cfg(target_pointer_width = "64")]
                {
                    unsafe {
                        wcstombs(
                            (*state).path as *mut core::ffi::c_char,
                            (path as *const wchar_t) as *const u16,
                            len.wrapping_add(1) as usize,
                        ) as u64
                    };
                }
                #[cfg(target_arch = "arm")]
                {
                    unsafe {
                        wcstombs(
                            (*state).path,
                            path as *const wchar_t,
                            len.wrapping_add(1),
                        )
                    };
                }
                #[cfg(target_arch = "x86")]
                {
                    unsafe {
                        wcstombs(
                            (*state).path as *mut core::ffi::c_char,
                            (path as *const wchar_t) as *const u16,
                            len.wrapping_add(1) as usize,
                        ) as u32
                    };
                }
            } else {
                unsafe {
                    *(*state).path = 0;
                }
            }
        } else {
            #[cfg(not(feature = "no-vsnprintf"))]
            {
                unsafe {
                    snprintf(
                        (*state).path,
                        len.wrapping_add(1),
                        c"%s".as_ptr(),
                        path as *const c_char,
                    )
                };
            }
            #[cfg(all(not(target_arch = "arm"), feature = "no-vsnprintf"))]
            {
                unsafe {
                    strcpy(
                        (*state).path as *mut core::ffi::c_char,
                        (path as *const c_char) as *const core::ffi::c_char,
                    ) as *mut c_char
                };
            }
            #[cfg(all(target_arch = "arm", feature = "no-vsnprintf"))]
            {
                unsafe { strcpy((*state).path, path as *const c_char) };
            }
        }
    }
    #[cfg(all(unix, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                (*state).path as *mut core::ffi::c_char,
                len.wrapping_add(1) as usize,
                c"%s".as_ptr() as *const core::ffi::c_char,
                path as *const c_char,
            ) as i32
        };
    }
    #[cfg(all(unix, feature = "no-vsnprintf"))]
    {
        unsafe {
            strcpy(
                (*state).path as *mut core::ffi::c_char,
                (path as *const c_char) as *const core::ffi::c_char,
            ) as *mut c_char
        };
    }
    // compute the flags for open()
    #[cfg(windows)]
    {
        oflag |= 0x8000
            | if (unsafe { (*state).mode }) == 7247 {
                0x0000
            } else {
                0x0001 | 0x0100 | if exclusive { 0x0400 } else { 0 }
                    | if (unsafe { (*state).mode }) == 31153 { 0x0200 } else { 0x0008 }
            };
    }
    #[cfg(any(target_os = "android", target_env = "musl"))]
    {
        oflag |= (slate_support::O_LARGEFILE as i32)
            | if (unsafe { (*state).mode }) == 7247 {
                slate_support::O_RDONLY as i32
            } else {
                (slate_support::O_WRONLY as i32) | (slate_support::O_CREAT as i32)
                    | if exclusive { slate_support::O_EXCL as i32 } else { 0 }
                    | if (unsafe { (*state).mode }) == 31153 {
                        slate_support::O_TRUNC as i32
                    } else {
                        slate_support::O_APPEND as i32
                    }
            };
    }
    #[cfg(any(target_os = "macos", target_os = "freebsd"))]
    {
        oflag |= if (unsafe { (*state).mode }) == 7247 {
            slate_support::O_RDONLY as i32
        } else {
            (slate_support::O_WRONLY as i32) | (slate_support::O_CREAT as i32)
                | if exclusive { slate_support::O_EXCL as i32 } else { 0 }
                | if (unsafe { (*state).mode }) == 31153 {
                    slate_support::O_TRUNC as i32
                } else {
                    slate_support::O_APPEND as i32
                }
        };
    }
    #[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
    {
        oflag |= 0
            | if (unsafe { (*state).mode }) == 7247 {
                slate_support::O_RDONLY as i32
            } else {
                (slate_support::O_WRONLY as i32) | (slate_support::O_CREAT as i32)
                    | if exclusive { slate_support::O_EXCL as i32 } else { 0 }
                    | if (unsafe { (*state).mode }) == 31153 {
                        slate_support::O_TRUNC as i32
                    } else {
                        slate_support::O_APPEND as i32
                    }
            };
    }
    #[cfg(all(target_arch = "arm", unix))]
    {
        oflag |= 0o400000
            | if (unsafe { (*state).mode }) == 7247 {
                slate_support::O_RDONLY as i32
            } else {
                (slate_support::O_WRONLY as i32) | (slate_support::O_CREAT as i32)
                    | if exclusive { slate_support::O_EXCL as i32 } else { 0 }
                    | if (unsafe { (*state).mode }) == 31153 {
                        slate_support::O_TRUNC as i32
                    } else {
                        slate_support::O_APPEND as i32
                    }
            };
    }
    #[cfg(all(target_arch = "x86", unix))]
    {
        oflag |= 0o100000
            | if (unsafe { (*state).mode }) == 7247 {
                slate_support::O_RDONLY as i32
            } else {
                (slate_support::O_WRONLY as i32) | (slate_support::O_CREAT as i32)
                    | if exclusive { slate_support::O_EXCL as i32 } else { 0 }
                    | if (unsafe { (*state).mode }) == 31153 {
                        slate_support::O_TRUNC as i32
                    } else {
                        slate_support::O_APPEND as i32
                    }
            };
    }
    // open the file with the appropriate flags (or just use fd)
    if fd == -1 {
        unsafe {
            #[cfg(any(target_os = "macos", target_pointer_width = "32", windows))]
            {
                (*state).fd = open(path as *const c_char, oflag, 0o666i32);
            }
            #[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
            {
                (*state).fd = open(
                    (path as *const c_char) as *const core::ffi::c_char,
                    oflag as i32,
                    0o666i32,
                ) as i32;
            }
        }
    } else {
        #[cfg(windows)]
        {
            if fd == -2 {
                unsafe {
                    (*state).fd = _wopen(
                        path as *const wchar_t,
                        oflag,
                        0x0100i32 | 0x0080i32,
                    );
                }
            } else {
                unsafe {
                    (*state).fd = fd;
                }
            }
        }
        #[cfg(unix)]
        {
            if oflag & (slate_support::O_NONBLOCK as i32) != 0 {
                #[cfg(all(not(target_os = "macos"), target_pointer_width = "64"))]
                {
                    unsafe {
                        fcntl(
                            fd as i32,
                            (slate_support::F_SETFL as i32) as i32,
                            (fcntl(fd as i32, (slate_support::F_GETFL as i32) as i32)
                                as i32) | (slate_support::O_NONBLOCK as i32),
                        ) as i32
                    };
                }
                #[cfg(any(target_os = "macos", target_pointer_width = "32"))]
                {
                    unsafe {
                        fcntl(
                            fd,
                            slate_support::F_SETFL as i32,
                            fcntl(fd, slate_support::F_GETFL as i32)
                                | (slate_support::O_NONBLOCK as i32),
                        )
                    };
                }
            }
        }
        #[cfg(all(not(target_env = "gnu"), unix))]
        {
            if oflag & (slate_support::O_CLOEXEC as i32) != 0 {
                #[cfg(not(target_os = "macos"))]
                {
                    unsafe {
                        fcntl(
                            fd as i32,
                            (slate_support::F_SETFD as i32) as i32,
                            (fcntl(fd as i32, (slate_support::F_GETFD as i32) as i32)
                                as i32) | (slate_support::O_CLOEXEC as i32),
                        ) as i32
                    };
                }
                #[cfg(target_os = "macos")]
                {
                    unsafe {
                        fcntl(
                            fd,
                            slate_support::F_SETFD as i32,
                            fcntl(fd, slate_support::F_GETFD as i32)
                                | (slate_support::O_CLOEXEC as i32),
                        )
                    };
                }
            }
        }
        #[cfg(target_env = "gnu")]
        {
            if oflag & 0o2000000 != 0 {
                #[cfg(target_pointer_width = "64")]
                {
                    unsafe {
                        fcntl(
                            fd as i32,
                            (slate_support::F_SETFD as i32) as i32,
                            (fcntl(fd as i32, (slate_support::F_GETFD as i32) as i32)
                                as i32) | 0o2000000,
                        ) as i32
                    };
                }
                #[cfg(target_pointer_width = "32")]
                {
                    unsafe {
                        fcntl(
                            fd,
                            slate_support::F_SETFD as i32,
                            fcntl(fd, slate_support::F_GETFD as i32) | 0o2000000,
                        )
                    };
                }
            }
        }
        #[cfg(unix)]
        {
            unsafe {
                (*state).fd = fd;
            }
        }
    }
    if (unsafe { (*state).fd }) == -1 {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe { free(((*state).path as *mut ()) as *mut core::ffi::c_void) };
            unsafe { free((state as *mut ()) as *mut core::ffi::c_void) };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe { free((*state).path as *mut ()) };
            unsafe { free(state as *mut ()) };
        }
        return core::ptr::null_mut::<gzFile_s>();
    }
    if (unsafe { (*state).mode }) == 1 {
        #[cfg(not(any(unix, target_arch = "arm")))]
        {
            unsafe { _lseeki64((*state).fd, 0i64, slate_support::SEEK_END as i32) };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe { _lseeki64((*state).fd, 0i64, 2i32) };
        }
        #[cfg(any(target_os = "android", target_env = "musl"))]
        {
            unsafe {
                lseek(
                    (*state).fd as i32,
                    (0 as off_t) as i64,
                    (slate_support::SEEK_END as i32) as i32,
                ) as c_long
            };
        }
        #[cfg(target_os = "macos")]
        {
            unsafe {
                lseek(
                    (*state).fd as i32,
                    (0 as off_t) as i64,
                    (slate_support::SEEK_END as i32) as i32,
                ) as i64
            };
        }
        #[cfg(target_os = "freebsd")]
        {
            unsafe {
                lseek(
                    (*state).fd as i32,
                    0i64 as i64,
                    (slate_support::SEEK_END as i32) as i32,
                ) as c_long
            };
        }
        #[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
        {
            unsafe { lseek64((*state).fd, 0 as c_long, slate_support::SEEK_END as i32) };
        }
        #[cfg(all(target_pointer_width = "32", unix))]
        {
            unsafe { lseek64((*state).fd, 0i64, slate_support::SEEK_END as i32) };
        } // so gzoffset() is correct
        unsafe {
            (*state).mode = 31153;
        } // simplify later checks
    }
    // save the current position for rewinding (only if reading)
    if (unsafe { (*state).mode }) == 7247 {
        unsafe {
            #[cfg(not(any(unix, target_arch = "arm")))]
            {
                (*state).start = _lseeki64(
                    (*state).fd,
                    0i64,
                    slate_support::SEEK_CUR as i32,
                );
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                (*state).start = _lseeki64((*state).fd, 0i64, 1i32);
            }
            #[cfg(any(target_os = "android", target_env = "musl"))]
            {
                (*state).start = lseek(
                    (*state).fd as i32,
                    (0 as off_t) as i64,
                    (slate_support::SEEK_CUR as i32) as i32,
                ) as c_long;
            }
            #[cfg(target_os = "macos")]
            {
                (*state).start = lseek(
                    (*state).fd as i32,
                    (0 as off_t) as i64,
                    (slate_support::SEEK_CUR as i32) as i32,
                ) as i64;
            }
            #[cfg(target_os = "freebsd")]
            {
                (*state).start = (lseek(
                    (*state).fd as i32,
                    0i64 as i64,
                    (slate_support::SEEK_CUR as i32) as i32,
                ) as c_long) as off_t;
            }
            #[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
            {
                (*state).start = lseek64(
                    (*state).fd,
                    0 as c_long,
                    slate_support::SEEK_CUR as i32,
                ) as off64_t;
            }
            #[cfg(all(target_pointer_width = "32", unix))]
            {
                (*state).start = lseek64(
                    (*state).fd,
                    0i64,
                    slate_support::SEEK_CUR as i32,
                ) as off64_t;
            }
        }
        if (unsafe { (*state).start }) == -1 {
            unsafe {
                (*state).start = 0;
            }
        }
    }
    // initialize stream
    gz_reset(state);
    // return stream
    state as *mut gzFile_s
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzopen(path: *const c_char, mode: *const c_char) -> *mut gzFile_s {
    gz_open(path as *const (), -1i32, mode)
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzopen64(
    path: *const c_char,
    mode: *const c_char,
) -> *mut gzFile_s {
    gz_open(path as *const (), -1i32, mode)
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzdopen(fd: i32, mode: *const c_char) -> *mut gzFile_s {
    let mut path: *mut c_char = unsafe {
        core::mem::zeroed()
    }; // identifier for error messages
    let __v0: bool = if fd == -1 {
        true
    } else {
        #[cfg(any(unix, not(target_arch = "arm")))]
        let __v1: *mut c_char = unsafe {
            (malloc(
                (7 as size_t)
                    .wrapping_add(
                        (3 as size_t).wrapping_mul(core::mem::size_of::<i32>() as size_t),
                    ) as usize,
            ) as *mut ()) as *mut c_char
        };
        #[cfg(all(target_arch = "arm", windows))]
        let __v1: *mut c_char = unsafe {
            malloc(
                (7 as size_t)
                    .wrapping_add(
                        (3 as size_t).wrapping_mul(core::mem::size_of::<i32>() as size_t),
                    ),
            ) as *mut c_char
        };
        path = __v1;
        __v1.is_null()
    };
    if __v0 {
        return core::ptr::null_mut::<gzFile_s>();
    }
    #[cfg(all(unix, feature = "no-vsnprintf"))]
    {
        unsafe {
            sprintf(
                path as *mut core::ffi::c_char,
                c"<fd:%d>".as_ptr() as *const core::ffi::c_char,
                fd,
            ) as i32
        };
    }
    #[cfg(all(windows, feature = "no-vsnprintf"))]
    {
        unsafe { sprintf(path, c"<fd:%d>".as_ptr(), fd) };
    }
    #[cfg(all(unix, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                path as *mut core::ffi::c_char,
                (7 as size_t)
                    .wrapping_add(
                        (3 as size_t).wrapping_mul(core::mem::size_of::<i32>() as size_t),
                    ) as usize,
                c"<fd:%d>".as_ptr() as *const core::ffi::c_char,
                fd,
            ) as i32
        };
    }
    #[cfg(all(windows, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                path,
                (7 as size_t)
                    .wrapping_add(
                        (3 as size_t).wrapping_mul(core::mem::size_of::<i32>() as size_t),
                    ),
                c"<fd:%d>".as_ptr(),
                fd,
            )
        };
    }
    let gz: *mut gzFile_s = gz_open(path as *const (), fd, mode);
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe { free((path as *mut ()) as *mut core::ffi::c_void) };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe { free(path as *mut ()) };
    }
    gz
}

#[cfg(windows)]
/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzopen_w(
    path: *const wchar_t,
    mode: *const c_char,
) -> *mut gzFile_s {
    gz_open(path as *const (), -2i32, mode)
}

#[cfg(unix)]
/// -- see zlib.h --
/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzbuffer(file: *mut gzFile_s, mut size: u32) -> i32 {
    // get internal structure and check integrity
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return -1;
    }
    // make sure we haven't already allocated memory
    if (unsafe { (*state).size }) != 0 {
        return -1;
    }
    // check and set requested size
    if size << 1i32 < size {
        return -1;
    } // need to be able to double it
    if size < 8 {
        size = 8;
    } // needed to behave well with flushing
    unsafe {
        (*state).want = size;
    }
    0
}

#[cfg(windows)]
/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzbuffer(file: *mut gzFile_s, mut size: u32) -> i32 {
    // get internal structure and check integrity
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return -1;
    }
    // make sure we haven't already allocated memory
    if (unsafe { (*state).size }) != 0 {
        return -1;
    }
    // check and set requested size
    if size << 1i32 < size {
        return -1;
    } // need to be able to double it
    if size < 8 {
        size = 8;
    } // needed to behave well with flushing
    unsafe {
        (*state).want = size;
    }
    0
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzrewind(file: *mut gzFile_s) -> i32 {
    // get internal structure
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    // check that we're reading and that there's no error
    if (unsafe { (*state).mode }) != 7247
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).err }) != -5 {
        return -1;
    }
    // back up and start over
    #[cfg(any(target_os = "android", target_env = "musl"))]
    {
        if (unsafe {
            lseek(
                (*state).fd as i32,
                (*state).start as i64,
                (slate_support::SEEK_SET as i32) as i32,
            ) as c_long
        }) == -1 {
            return -1;
        }
    }
    #[cfg(target_os = "macos")]
    {
        if (unsafe {
            lseek(
                (*state).fd as i32,
                (*state).start as i64,
                (slate_support::SEEK_SET as i32) as i32,
            ) as i64
        }) == -1 {
            return -1;
        }
    }
    #[cfg(target_os = "freebsd")]
    {
        if (unsafe {
            lseek(
                (*state).fd as i32,
                ((*state).start as i64) as i64,
                (slate_support::SEEK_SET as i32) as i32,
            ) as c_long
        }) == -1 {
            return -1;
        }
    }
    #[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
    {
        if (unsafe {
            lseek64(
                (*state).fd,
                (*state).start as c_long,
                slate_support::SEEK_SET as i32,
            )
        }) == -1 {
            return -1;
        }
    }
    #[cfg(all(target_pointer_width = "32", unix))]
    {
        if (unsafe {
            lseek64((*state).fd, (*state).start as i64, slate_support::SEEK_SET as i32)
        }) == -1 {
            return -1;
        }
    }
    #[cfg(not(any(unix, target_arch = "arm")))]
    {
        if (unsafe {
            _lseeki64((*state).fd, (*state).start, slate_support::SEEK_SET as i32)
        }) == -1 {
            return -1;
        }
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        if (unsafe { _lseeki64((*state).fd, (*state).start, 0i32) }) == -1 {
            return -1;
        }
    }
    gz_reset(state);
    0
}

#[cfg(all(not(target_env = "gnu"), unix))]
type __SlateRet_gzseek64 = off_t;

#[cfg(target_env = "gnu")]
type __SlateRet_gzseek64 = off64_t;

#[cfg(windows)]
type __SlateRet_gzseek64 = i64;

#[cfg(all(not(target_env = "gnu"), unix))]
type __SlateParam_gzseek64_1 = off_t;

#[cfg(target_env = "gnu")]
type __SlateParam_gzseek64_1 = off64_t;

#[cfg(windows)]
type __SlateParam_gzseek64_1 = i64;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzseek64(
    file: *mut gzFile_s,
    mut offset: __SlateParam_gzseek64_1,
    whence: i32,
) -> __SlateRet_gzseek64 {
    // get internal structure and check integrity
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return -1;
    }
    // check that there's no error
    if (unsafe { (*state).err }) != 0 && (unsafe { (*state).err }) != -5 {
        return -1;
    }
    // can only seek from start or relative to current position
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        if whence != (slate_support::SEEK_SET as i32)
            && whence != (slate_support::SEEK_CUR as i32) {
            return -1;
        }
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        if whence != 0 && whence != 1 {
            return -1;
        }
    }
    // normalize offset to a SEEK_CUR specification
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        if whence == (slate_support::SEEK_SET as i32) {
            offset -= unsafe { (*state).x.pos };
        } else {
            offset += if (unsafe { (*state).past }) != 0 {
                0
            } else {
                unsafe { (*state).skip }
            };
            unsafe {
                (*state).skip = 0;
            }
        }
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        if whence == 0 {
            offset -= unsafe { (*state).x.pos };
        } else {
            offset += if (unsafe { (*state).past }) != 0 {
                0
            } else {
                unsafe { (*state).skip }
            };
            unsafe {
                (*state).skip = 0;
            }
        }
    }
    // if within raw area while reading, just go there
    if (unsafe { (*state).mode }) == 7247 && (unsafe { (*state).how }) == 1
        && (unsafe { (*state).x.pos }) + offset >= 0 {
        #[cfg(any(target_os = "android", target_env = "musl"))]
        let ret: off_t = unsafe {
            lseek(
                (*state).fd as i32,
                (offset - ((*state).x.have as off_t)) as i64,
                (slate_support::SEEK_CUR as i32) as i32,
            ) as c_long
        };
        #[cfg(target_os = "macos")]
        let ret: off_t = unsafe {
            lseek(
                (*state).fd as i32,
                (offset - ((*state).x.have as off_t)) as i64,
                (slate_support::SEEK_CUR as i32) as i32,
            ) as i64
        };
        #[cfg(target_os = "freebsd")]
        let ret: off_t = unsafe {
            (lseek(
                (*state).fd as i32,
                ((offset - ((*state).x.have as off_t)) as i64) as i64,
                (slate_support::SEEK_CUR as i32) as i32,
            ) as c_long) as off_t
        };
        #[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
        let ret: off64_t = unsafe {
            lseek64(
                (*state).fd,
                (offset - ((*state).x.have as off64_t)) as c_long,
                slate_support::SEEK_CUR as i32,
            ) as off64_t
        };
        #[cfg(all(target_pointer_width = "32", unix))]
        let ret: off64_t = unsafe {
            lseek64(
                (*state).fd,
                (offset - ((*state).x.have as off64_t)) as i64,
                slate_support::SEEK_CUR as i32,
            ) as off64_t
        };
        #[cfg(not(any(unix, target_arch = "arm")))]
        let ret: i64 = unsafe {
            _lseeki64(
                (*state).fd,
                offset - ((*state).x.have as i64),
                slate_support::SEEK_CUR as i32,
            )
        };
        #[cfg(all(target_arch = "arm", windows))]
        let ret: i64 = unsafe {
            _lseeki64((*state).fd, offset - ((*state).x.have as i64), 1i32)
        };
        if ret == -1 {
            return -1;
        }
        unsafe {
            (*state).x.have = 0;
            (*state).eof = 0;
            (*state).past = 0;
            (*state).skip = 0;
        }
        gz_error(state, 0i32, core::ptr::null::<c_char>());
        unsafe {
            (*state).strm.avail_in = 0;
            (*state).x.pos += offset;
        }
        return unsafe { (*state).x.pos };
    }
    // calculate skip amount, rewinding if needed for back seek when reading
    if offset < 0 {
        if (unsafe { (*state).mode }) != 7247 {
            return -1;
        } // writing -- can't go backwards
        offset += unsafe { (*state).x.pos };
        if offset < 0 {
            return -1;
        } // before start of file!
        if gzrewind(file) == -1 {
            return -1;
        } // rewind, then skip to offset
    }
    // if reading, skip what's in output buffer (one less gzgetc() check)
    if (unsafe { (*state).mode }) == 7247 {
        #[cfg(all(not(target_env = "gnu"), unix))]
        let __v0: bool = (core::mem::size_of::<i32>() as size_t)
            == (core::mem::size_of::<off_t>() as size_t)
            && (unsafe { (*state).x.have }) > gz_intmax();
        #[cfg(all(not(target_env = "gnu"), unix))]
        let n: u32 = if __v0 || (unsafe { (*state).x.have as off_t }) > offset {
            offset as u32
        } else {
            unsafe { (*state).x.have }
        };
        #[cfg(target_env = "gnu")]
        let __v1: bool = (core::mem::size_of::<i32>() as size_t)
            == (core::mem::size_of::<off64_t>() as size_t)
            && (unsafe { (*state).x.have }) > gz_intmax();
        #[cfg(target_env = "gnu")]
        let n: u32 = if __v1 || (unsafe { (*state).x.have as off64_t }) > offset {
            offset as u32
        } else {
            unsafe { (*state).x.have }
        };
        #[cfg(windows)]
        let __v2: bool = (core::mem::size_of::<i32>() as size_t)
            == (core::mem::size_of::<i64>() as size_t)
            && (unsafe { (*state).x.have }) > gz_intmax();
        #[cfg(windows)]
        let n: u32 = if __v2 || (unsafe { (*state).x.have as i64 }) > offset {
            offset as u32
        } else {
            unsafe { (*state).x.have }
        };
        unsafe {
            (*state).x.have = (*state).x.have.wrapping_sub(n);
            (*state).x.next = (*state).x.next.add(n as usize);
            #[cfg(all(not(target_env = "gnu"), unix))]
            {
                (*state).x.pos += n as off_t;
            }
            #[cfg(target_env = "gnu")]
            {
                (*state).x.pos += n as off64_t;
            }
            #[cfg(windows)]
            {
                (*state).x.pos += n as i64;
            }
        }
        #[cfg(all(not(target_env = "gnu"), unix))]
        {
            offset -= n as off_t;
        }
        #[cfg(target_env = "gnu")]
        {
            offset -= n as off64_t;
        }
        #[cfg(windows)]
        {
            offset -= n as i64;
        }
    }
    // request skip (if not zero)
    unsafe {
        (*state).skip = offset;
    }
    return (unsafe { (*state).x.pos }) + offset;
}

#[cfg(unix)]
type __SlateRet_gzseek = off_t;

#[cfg(windows)]
type __SlateRet_gzseek = i64;

#[cfg(unix)]
type __SlateParam_gzseek_1 = off_t;

#[cfg(windows)]
type __SlateParam_gzseek_1 = i64;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzseek(
    file: *mut gzFile_s,
    offset: __SlateParam_gzseek_1,
    whence: i32,
) -> __SlateRet_gzseek {
    #[cfg(all(not(target_env = "gnu"), unix))]
    let ret: off_t = gzseek64(file, offset, whence);
    #[cfg(windows)]
    let ret: i64 = gzseek64(file, offset, whence);
    #[cfg(not(target_env = "gnu"))]
    {
        return if ret == ret { ret } else { -1 };
    }
    #[cfg(target_env = "gnu")]
    let ret: off64_t = gzseek64(file, offset as off64_t, whence);
    #[cfg(target_env = "gnu")]
    {
        return if ret == ((ret as off_t) as off64_t) { ret as off_t } else { -1 };
    }
}

#[cfg(all(not(target_env = "gnu"), unix))]
type __SlateHoist_gztell64 = off_t;

#[cfg(target_env = "gnu")]
type __SlateHoist_gztell64 = off64_t;

#[cfg(windows)]
type __SlateHoist_gztell64 = i64;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gztell64(file: *mut gzFile_s) -> __SlateHoist_gztell64 {
    // get internal structure and check integrity
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return -1;
    }
    // return position
    return (unsafe { (*state).x.pos })
        + if (unsafe { (*state).past }) != 0 { 0 } else { unsafe { (*state).skip } };
}

#[cfg(unix)]
type __SlateRet_gztell = off_t;

#[cfg(windows)]
type __SlateRet_gztell = i64;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gztell(file: *mut gzFile_s) -> __SlateRet_gztell {
    #[cfg(all(not(target_env = "gnu"), unix))]
    let ret: off_t = gztell64(file);
    #[cfg(windows)]
    let ret: i64 = gztell64(file);
    #[cfg(not(target_env = "gnu"))]
    {
        return if ret == ret { ret } else { -1 };
    }
    #[cfg(target_env = "gnu")]
    let ret: off64_t = gztell64(file);
    #[cfg(target_env = "gnu")]
    {
        return if ret == ((ret as off_t) as off64_t) { ret as off_t } else { -1 };
    }
}

#[cfg(all(not(target_env = "gnu"), unix))]
type __SlateRet_gzoffset64 = off_t;

#[cfg(target_env = "gnu")]
type __SlateRet_gzoffset64 = off64_t;

#[cfg(windows)]
type __SlateRet_gzoffset64 = i64;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzoffset64(file: *mut gzFile_s) -> __SlateRet_gzoffset64 {
    #[cfg(all(not(target_env = "gnu"), unix))]
    let mut offset: off_t = 0;
    #[cfg(target_env = "gnu")]
    let mut offset: off64_t = 0;
    #[cfg(windows)]
    let mut offset: i64 = 0;
    // get internal structure and check integrity
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return -1;
    }
    // compute and return effective offset in file
    #[cfg(any(target_os = "android", target_env = "musl"))]
    {
        offset = unsafe {
            lseek(
                (*state).fd as i32,
                (0 as off_t) as i64,
                (slate_support::SEEK_CUR as i32) as i32,
            ) as c_long
        };
    }
    #[cfg(target_os = "macos")]
    {
        offset = unsafe {
            lseek(
                (*state).fd as i32,
                (0 as off_t) as i64,
                (slate_support::SEEK_CUR as i32) as i32,
            ) as i64
        };
    }
    #[cfg(target_os = "freebsd")]
    {
        offset = unsafe {
            (lseek(
                (*state).fd as i32,
                0i64 as i64,
                (slate_support::SEEK_CUR as i32) as i32,
            ) as c_long) as off_t
        };
    }
    #[cfg(all(target_env = "gnu", target_pointer_width = "64"))]
    {
        offset = unsafe {
            lseek64((*state).fd, 0 as c_long, slate_support::SEEK_CUR as i32) as off64_t
        };
    }
    #[cfg(all(target_pointer_width = "32", unix))]
    {
        offset = unsafe {
            lseek64((*state).fd, 0i64, slate_support::SEEK_CUR as i32) as off64_t
        };
    }
    #[cfg(not(any(unix, target_arch = "arm")))]
    {
        offset = unsafe { _lseeki64((*state).fd, 0i64, slate_support::SEEK_CUR as i32) };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        offset = unsafe { _lseeki64((*state).fd, 0i64, 1i32) };
    }
    if offset == -1 {
        return -1;
    }
    if (unsafe { (*state).mode }) == 7247 {
        #[cfg(all(not(target_env = "gnu"), unix))]
        {
            offset -= unsafe { (*state).strm.avail_in as off_t };
        }
        #[cfg(target_env = "gnu")]
        {
            offset -= unsafe { (*state).strm.avail_in as off64_t };
        }
        #[cfg(windows)]
        {
            offset -= unsafe { (*state).strm.avail_in as i64 };
        }
    } // reading
    // don't count buffered input
    return offset;
}

#[cfg(unix)]
type __SlateRet_gzoffset = off_t;

#[cfg(windows)]
type __SlateRet_gzoffset = i64;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzoffset(file: *mut gzFile_s) -> __SlateRet_gzoffset {
    #[cfg(all(not(target_env = "gnu"), unix))]
    let ret: off_t = gzoffset64(file);
    #[cfg(windows)]
    let ret: i64 = gzoffset64(file);
    #[cfg(not(target_env = "gnu"))]
    {
        return if ret == ret { ret } else { -1 };
    }
    #[cfg(target_env = "gnu")]
    let ret: off64_t = gzoffset64(file);
    #[cfg(target_env = "gnu")]
    {
        return if ret == ((ret as off_t) as off64_t) { ret as off_t } else { -1 };
    }
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzeof(file: *mut gzFile_s) -> i32 {
    // get internal structure and check integrity
    if file.is_null() {
        return 0;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return 0;
    }
    // return end-of-file state
    if (unsafe { (*state).mode }) == 7247 { unsafe { (*state).past } } else { 0 }
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzerror(file: *mut gzFile_s, errnum: *mut i32) -> *const c_char {
    // get internal structure and check integrity
    if file.is_null() {
        return core::ptr::null::<c_char>();
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return core::ptr::null::<c_char>();
    }
    // return error information
    if !errnum.is_null() {
        unsafe {
            *errnum = (*state).err;
        }
    }
    (if (unsafe { (*state).err }) == -4 {
        c"out of memory".as_ptr() as *mut c_char
    } else {
        unsafe {
            if (*state).msg.is_null() {
                c"".as_ptr() as *mut c_char
            } else {
                (*state).msg
            }
        }
    }) as *const c_char
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzclearerr(file: *mut gzFile_s) {
    // get internal structure and check integrity
    if file.is_null() {
        return;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    if (unsafe { (*state).mode }) != 7247 && (unsafe { (*state).mode }) != 31153 {
        return;
    }
    // clear error and end-of-file
    if (unsafe { (*state).mode }) == 7247 {
        unsafe {
            (*state).eof = 0;
            (*state).past = 0;
        }
    }
    gz_error(state, 0i32, core::ptr::null::<c_char>());
}

/// Create an error message in allocated memory and set state->err and
/// state->msg accordingly.  Free any previous error message already there.  Do
/// not try to free or allocate space if the error is Z_MEM_ERROR (out of
/// memory).  Simply save the error message as a static string.  If there is an
/// allocation failure constructing the error message, then convert the error to
/// out of memory.
#[unsafe(no_mangle)]
extern "C-unwind" fn gz_error(
    state: *mut __SlateRecord_gzguts_h_170,
    err: i32,
    msg: *const c_char,
) {
    // free previously allocated message and clear
    if !unsafe { (*state).msg.is_null() } {
        if (unsafe { (*state).err }) != -4 {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe { free(((*state).msg as *mut ()) as *mut core::ffi::c_void) };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe { free((*state).msg as *mut ()) };
            }
        }
        unsafe {
            (*state).msg = core::ptr::null_mut::<c_char>();
        }
    }
    // if fatal, set state->x.have to 0 so that the gzgetc() macro fails
    if err != 0 && err != -5 && (unsafe { (*state).again }) == 0 {
        unsafe {
            (*state).x.have = 0;
        }
    }
    // set error code, and if no message, then done
    unsafe {
        (*state).err = err;
    }
    if msg.is_null() {
        return;
    }
    // for an out of memory error, return literal string when requested
    if err == -4 {
        return;
    }
    // construct error message with path
    #[cfg(all(target_pointer_width = "64", unix))]
    let __v0: *mut c_char = unsafe {
        (malloc(
            (strlen(((*state).path as *const c_char) as *const core::ffi::c_char)
                    as c_ulong)
                .wrapping_add(strlen(msg as *const core::ffi::c_char) as c_ulong)
                .wrapping_add(3) as usize,
        ) as *mut ()) as *mut c_char
    };
    #[cfg(any(all(target_arch = "arm", unix), target_arch = "x86"))]
    let __v0: *mut c_char = unsafe {
        (malloc(
            (strlen(((*state).path as *const c_char) as *const core::ffi::c_char) as u32)
                .wrapping_add(strlen(msg as *const core::ffi::c_char) as u32)
                .wrapping_add(3) as usize,
        ) as *mut ()) as *mut c_char
    };
    #[cfg(all(target_pointer_width = "64", windows))]
    let __v0: *mut c_char = unsafe {
        (malloc(
            (strlen(((*state).path as *const c_char) as *const core::ffi::c_char) as u64)
                .wrapping_add(strlen(msg as *const core::ffi::c_char) as u64)
                .wrapping_add(3) as usize,
        ) as *mut ()) as *mut c_char
    };
    #[cfg(all(target_arch = "arm", windows))]
    let __v0: *mut c_char = unsafe {
        malloc(
            strlen((*state).path as *const c_char)
                .wrapping_add(strlen(msg))
                .wrapping_add(3),
        ) as *mut c_char
    };
    unsafe {
        (*state).msg = __v0;
    }
    if __v0.is_null() {
        unsafe {
            (*state).err = -4;
        }
        return;
    }
    #[cfg(all(any(unix, not(target_arch = "arm")), feature = "no-vsnprintf"))]
    {
        unsafe {
            strcpy(
                (*state).msg as *mut core::ffi::c_char,
                ((*state).path as *const c_char) as *const core::ffi::c_char,
            ) as *mut c_char
        };
        unsafe {
            strcat(
                (*state).msg as *mut core::ffi::c_char,
                c": ".as_ptr() as *const core::ffi::c_char,
            ) as *mut c_char
        };
        unsafe {
            strcat(
                (*state).msg as *mut core::ffi::c_char,
                msg as *const core::ffi::c_char,
            ) as *mut c_char
        };
    }
    #[cfg(all(target_arch = "arm", windows, feature = "no-vsnprintf"))]
    {
        unsafe { strcpy((*state).msg, (*state).path as *const c_char) };
        unsafe { strcat((*state).msg, c": ".as_ptr()) };
        unsafe { strcat((*state).msg, msg) };
    }
    #[cfg(all(target_pointer_width = "64", unix, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                (*state).msg as *mut core::ffi::c_char,
                (strlen(((*state).path as *const c_char) as *const core::ffi::c_char)
                        as c_ulong)
                    .wrapping_add(strlen(msg as *const core::ffi::c_char) as c_ulong)
                    .wrapping_add(3) as usize,
                c"%s%s%s".as_ptr() as *const core::ffi::c_char,
                (*state).path,
                c": ".as_ptr() as *mut c_char,
                msg,
            ) as i32
        };
    }
    #[cfg(all(target_pointer_width = "32", unix, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                (*state).msg as *mut core::ffi::c_char,
                (strlen(((*state).path as *const c_char) as *const core::ffi::c_char)
                        as u32)
                    .wrapping_add(strlen(msg as *const core::ffi::c_char) as u32)
                    .wrapping_add(3) as usize,
                c"%s%s%s".as_ptr() as *const core::ffi::c_char,
                (*state).path,
                c": ".as_ptr() as *mut c_char,
                msg,
            ) as i32
        };
    }
    #[cfg(all(target_pointer_width = "64", windows, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                (*state).msg,
                (strlen(((*state).path as *const c_char) as *const core::ffi::c_char)
                        as u64)
                    .wrapping_add(strlen(msg as *const core::ffi::c_char) as u64)
                    .wrapping_add(3),
                c"%s%s%s".as_ptr(),
                (*state).path,
                c": ".as_ptr() as *mut c_char,
                msg,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                (*state).msg,
                strlen((*state).path as *const c_char)
                    .wrapping_add(strlen(msg))
                    .wrapping_add(3),
                c"%s%s%s".as_ptr(),
                (*state).path,
                c": ".as_ptr() as *mut c_char,
                msg,
            )
        };
    }
    #[cfg(all(target_arch = "x86", windows, not(feature = "no-vsnprintf")))]
    {
        unsafe {
            snprintf(
                (*state).msg,
                (strlen(((*state).path as *const c_char) as *const core::ffi::c_char)
                        as u32)
                    .wrapping_add(strlen(msg as *const core::ffi::c_char) as u32)
                    .wrapping_add(3),
                c"%s%s%s".as_ptr(),
                (*state).path,
                c": ".as_ptr() as *mut c_char,
                msg,
            )
        };
    }
}

#[cfg(not(target_os = "macos"))]
/// portably return maximum value for an int (when limits.h presumed not
/// available) -- we need to do this to cover cases where 2's complement not
/// used, since C standard permits 1's complement and sign-bit representations,
/// otherwise we could just use ((unsigned)-1) >> 1
#[unsafe(no_mangle)]
extern "C-unwind" fn gz_intmax() -> u32 {
    2147483647
}

#[cfg(target_os = "macos")]
/// portably return maximum value for an int (when limits.h presumed not
/// available) -- we need to do this to cover cases where 2's complement not
/// used, since C standard permits 1's complement and sign-bit representations,
/// otherwise we could just use ((unsigned)-1) >> 1
#[unsafe(no_mangle)]
extern "C-unwind" fn gz_intmax() -> u32 {
    (slate_support::INT_MAX as i32) as u32
}
