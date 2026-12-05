
//! gzwrite.c -- zlib functions for writing gzip files
//! Copyright (C) 2004-2026 Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
//! 32K LZ77 window
macro_rules! deflateInit2 {
    ($strm:expr, $level:expr, $method:expr, $windowBits:expr, $memLevel:expr, $strategy:expr) => {
        unsafe {
            deflateInit2_(
                $strm,
                $level,
                $method,
                $windowBits,
                $memLevel,
                $strategy,
                c"1.3.2.1-motley".as_ptr(),
                core::mem::size_of::<z_stream_s>() as i32,
            )
        }
    };
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

#[cfg(all(windows, not(feature = "no-vsnprintf")))]
unsafe extern "C" {
    #[link_name = "__slate_odr___local_stdio_printf_options"]
    fn __local_stdio_printf_options() -> *mut u64;
    fn __stdio_common_vsprintf(
        arg0: u64,
        arg1: *mut c_char,
        arg2: size_t,
        arg3: *const c_char,
        arg4: *mut __crt_locale_pointers,
        arg5: *mut c_char,
    ) -> i32;
}

#[cfg(all(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)), not(feature = "no-vsnprintf")))]
unsafe extern "C" {
    fn vsnprintf(
        arg0: *mut c_char,
        arg1: size_t,
        arg2: *const c_char,
        arg3: core::ffi::VaList<'static>,
    ) -> i32;
}

#[cfg(all(any(all(target_arch = "aarch64", target_os = "macos"), all(target_arch = "x86", unix)), not(feature = "no-vsnprintf")))]
unsafe extern "C" {
    fn vsnprintf(
        arg0: *mut c_char,
        arg1: size_t,
        arg2: *const c_char,
        arg3: *mut c_char,
    ) -> i32;
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    #[link_name = "_close"]
    fn close(arg0: i32) -> i32;
    #[link_name = "_write"]
    fn write(arg0: i32, arg1: *const (), arg2: size_t) -> ssize_t;
    #[link_name = "_strerror"]
    fn strerror(arg0: i32) -> *mut c_char;
}

#[cfg(windows)]
unsafe extern "C" {
    fn close(arg0: i32) -> i32;
    fn write(arg0: i32, arg1: *const (), arg2: u32) -> i32;
}

unsafe extern "C" {
    fn deflate(arg0: *mut z_stream_s, arg1: i32) -> i32;
    fn deflateEnd(arg0: *mut z_stream_s) -> i32;
    fn deflateReset(arg0: *mut z_stream_s) -> i32;
    fn deflateParams(arg0: *mut z_stream_s, arg1: i32, arg2: i32) -> i32;
    fn deflateInit2_(
        arg0: *mut z_stream_s,
        arg1: i32,
        arg2: i32,
        arg3: i32,
        arg4: i32,
        arg5: i32,
        arg6: *const c_char,
        arg7: i32,
    ) -> i32;
    fn gz_error(arg0: *mut __SlateRecord_gzguts_h_170, arg1: i32, arg2: *const c_char);
    fn gz_intmax() -> u32;
}

#[cfg(all(target_arch = "arm", windows))]
unsafe extern "C" {
    fn strerror(arg0: i32) -> *mut c_char;
    fn strlen(arg0: *const c_char) -> size_t;
    fn free(arg0: *mut ());
    fn malloc(arg0: size_t) -> *mut ();
}

use core::ffi::c_char;
#[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
use core::ffi::c_long;
use core::ffi::c_ulong;
#[cfg(target_env = "gnu")]
use slate_support::off64_t;
#[cfg(all(not(target_env = "gnu"), unix))]
use slate_support::off_t;
use slate_support::ptrdiff_t;
use slate_support::size_t;

#[cfg(all(windows, not(feature = "no-vsnprintf")))]
#[repr(C)]
#[derive(Clone, Copy)]
struct __crt_locale_pointers {
    locinfo: *mut __crt_locale_data,
    mbcinfo: *mut __crt_multibyte_data,
}

#[cfg(all(windows, not(feature = "no-vsnprintf")))]
#[repr(C)]
#[derive(Clone, Copy)]
struct __crt_locale_data {}

#[cfg(all(windows, not(feature = "no-vsnprintf")))]
#[repr(C)]
#[derive(Clone, Copy)]
struct __crt_multibyte_data {}

#[cfg(target_os = "macos")]
use slate_support::ssize_t;

#[repr(C)]
#[derive(Clone, Copy)]
struct internal_state {}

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

// for initializing zalloc, zfree, opaque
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

#[cfg(all(not(target_os = "macos"), unix))]
use slate_support::close;
#[cfg(all(not(target_os = "macos"), unix))]
use slate_support::write;
#[cfg(target_os = "freebsd")]
use slate_support::memcpy;
#[cfg(all(target_os = "freebsd", not(feature = "no-vsnprintf")))]
use slate_support::memmove;
#[cfg(target_os = "freebsd")]
use slate_support::memset;
#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::strlen;
#[cfg(not(any(target_os = "macos", all(target_arch = "arm", windows))))]
use slate_support::strerror;
#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::malloc;

#[cfg(all(target_arch = "aarch64", target_os = "freebsd"))]
core::arch::global_asm!(".symver __qsort_r_compat, qsort_r@FBSD_1.0");

#[cfg(all(target_arch = "x86_64", target_os = "freebsd"))]
core::arch::global_asm!(
    ".symver __qsort_r_compat, qsort_r@FBSD_1.0",
    options(att_syntax),
);

#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::free;

/// Initialize state for writing a gzip file.  Mark initialization by setting
/// state->size to non-zero.  Return -1 on a memory allocation failure, or 0 on
/// success.
fn gz_init(state: *mut __SlateRecord_gzguts_h_170) -> i32 {
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    // allocate input buffer (double size for gzprintf)
    unsafe {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            (*state).r#in = (malloc((((*state).want << 1i32) as size_t) as usize)
                as *mut ()) as *mut u8;
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            (*state).r#in = malloc(((*state).want << 1i32) as size_t) as *mut u8;
        }
    }
    if unsafe { (*state).r#in.is_null() } {
        unsafe { gz_error(state, -4i32, c"out of memory".as_ptr()) };
        return -1;
    }
    // only need output buffer and deflate state if compressing
    if (unsafe { (*state).direct }) == 0 {
        // allocate output buffer
        unsafe {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                (*state).out = (malloc(((*state).want as size_t) as usize) as *mut ())
                    as *mut u8;
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                (*state).out = malloc((*state).want as size_t) as *mut u8;
            }
        }
        if unsafe { (*state).out.is_null() } {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe { free(((*state).r#in as *mut ()) as *mut core::ffi::c_void) };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe { free((*state).r#in as *mut ()) };
            }
            unsafe { gz_error(state, -4i32, c"out of memory".as_ptr()) };
            return -1;
        }
        // allocate deflate memory, set up for gzip compression
        unsafe {
            (*strm).zalloc = None;
            (*strm).zfree = None;
            (*strm).opaque = core::ptr::null_mut::<()>();
        }
        let ret: i32 = unsafe {
            deflateInit2!(
                strm,
                (*state).level,
                8i32,
                15i32 + 16i32,
                8i32,
                (*state).strategy
            )
        };
        if ret != 0 {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe { free(((*state).out as *mut ()) as *mut core::ffi::c_void) };
                unsafe { free(((*state).r#in as *mut ()) as *mut core::ffi::c_void) };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe { free((*state).out as *mut ()) };
                unsafe { free((*state).r#in as *mut ()) };
            }
            unsafe { gz_error(state, -4i32, c"out of memory".as_ptr()) };
            return -1;
        }
        unsafe {
            (*strm).next_in = core::ptr::null_mut::<u8>();
        }
    }
    // mark state as initialized
    unsafe {
        (*state).size = (*state).want;
    }
    // initialize write buffer if compressing
    if (unsafe { (*state).direct }) == 0 {
        unsafe {
            (*strm).avail_out = (*state).size;
            (*strm).next_out = (*state).out;
            (*state).x.next = (*strm).next_out;
        }
    }
    0
}

/// Compress whatever is at avail_in and next_in and write to the output file.
/// Return -1 if there is an error writing to the output file or if gz_init()
/// fails to allocate memory, otherwise 0.  flush is assumed to be a valid
/// deflate() flush value.  If flush is Z_FINISH, then the deflate() state is
/// reset to start a new gzip stream.  If gz->direct is true, then simply write
/// to the output file without compressing, and ignore flush.
fn gz_comp(state: *mut __SlateRecord_gzguts_h_170, flush: i32) -> i32 {
    let mut ret: i32 = 0;
    let mut writ: i32 = 0;
    let mut have: u32 = 0;
    let mut put: u32 = 0;
    let max: u32 = ((-1i32 as u32) >> 2i32).wrapping_add(1);
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    // allocate memory if this is the first time through
    if (unsafe { (*state).size }) == 0 && gz_init(state) == -1 {
        return -1;
    }
    // write directly if requested
    if (unsafe { (*state).direct }) != 0 {
        while (unsafe { (*strm).avail_in }) != 0 {
            unsafe {
                *slate_support::errno_location() = 0;
                (*state).again = 0;
            }
            put = if (unsafe { (*strm).avail_in }) > max {
                max
            } else {
                unsafe { (*strm).avail_in }
            };
            #[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
            {
                writ = unsafe {
                    (write(
                        (*state).fd as i32,
                        ((*strm).next_in as *const ()) as *const core::ffi::c_void,
                        (put as size_t) as usize,
                    ) as c_long) as i32
                };
            }
            #[cfg(target_os = "macos")]
            {
                writ = unsafe {
                    write((*state).fd, (*strm).next_in as *const (), put as size_t)
                        as i32
                };
            }
            #[cfg(all(target_pointer_width = "32", unix))]
            {
                writ = unsafe {
                    (write(
                        (*state).fd as i32,
                        ((*strm).next_in as *const ()) as *const core::ffi::c_void,
                        (put as size_t) as usize,
                    ) as i32) as i32
                };
            }
            #[cfg(windows)]
            {
                writ = unsafe { write((*state).fd, (*strm).next_in as *const (), put) };
            }
            if writ < 0 {
                #[cfg(any(target_os = "android", target_os = "linux"))]
                {
                    if (unsafe { *slate_support::errno_location() })
                        == (slate_support::EAGAIN as i32)
                        || (unsafe { *slate_support::errno_location() }) == 11 {
                        unsafe {
                            (*state).again = 1;
                        }
                    }
                }
                #[cfg(any(target_os = "macos", target_os = "freebsd"))]
                {
                    if (unsafe { *slate_support::errno_location() })
                        == (slate_support::EAGAIN as i32)
                        || (unsafe { *slate_support::errno_location() }) == 35 {
                        unsafe {
                            (*state).again = 1;
                        }
                    }
                }
                #[cfg(not(any(unix, target_arch = "arm")))]
                {
                    if (unsafe { *slate_support::errno_location() })
                        == (slate_support::EAGAIN as i32)
                        || (unsafe { *slate_support::errno_location() })
                            == (slate_support::EWOULDBLOCK as i32) {
                        unsafe {
                            (*state).again = 1;
                        }
                    }
                }
                #[cfg(all(target_arch = "arm", windows))]
                {
                    if (unsafe { *slate_support::errno_location() }) == 11
                        || (unsafe { *slate_support::errno_location() }) == 140 {
                        unsafe {
                            (*state).again = 1;
                        }
                    }
                }
                unsafe { gz_error(state, -1i32, zstrerror!() as *const c_char) };
                return -1;
            }
            unsafe {
                (*strm).avail_in = (*strm).avail_in.wrapping_sub(writ as u32);
                (*strm).next_in = (*strm).next_in.offset(writ as isize);
            }
        }
        return 0;
    }
    // check for a pending reset
    if (unsafe { (*state).reset }) != 0 {
        // don't start a new gzip member unless there is data to write and
        // we're not flushing
        if (unsafe { (*strm).avail_in }) == 0 && flush == 0 {
            return 0;
        }
        unsafe { deflateReset(strm) };
        unsafe {
            (*state).reset = 0;
        }
    }
    // run deflate() on provided input until it produces no more output
    ret = 0;
    loop {
        // write out current buffer contents if full, or if flushing, but if
        // doing Z_FINISH then don't write until we get to Z_STREAM_END
        if (unsafe { (*strm).avail_out }) == 0
            || flush != 0 && (flush != 4 || ret == 1) {
            while unsafe { (*strm).next_out > (*state).x.next } {
                unsafe {
                    *slate_support::errno_location() = 0;
                    (*state).again = 0;
                }
                put = if (unsafe {
                    (*strm).next_out.offset_from((*state).x.next as *mut u8) as ptrdiff_t
                }) > ((max as i32) as ptrdiff_t) {
                    max
                } else {
                    unsafe {
                        ((*strm).next_out.offset_from((*state).x.next as *mut u8)
                            as ptrdiff_t) as u32
                    }
                };
                #[cfg(all(not(target_os = "macos"), target_pointer_width = "64", unix))]
                {
                    writ = unsafe {
                        (write(
                            (*state).fd as i32,
                            ((*state).x.next as *const ()) as *const core::ffi::c_void,
                            (put as size_t) as usize,
                        ) as c_long) as i32
                    };
                }
                #[cfg(target_os = "macos")]
                {
                    writ = unsafe {
                        write((*state).fd, (*state).x.next as *const (), put as size_t)
                            as i32
                    };
                }
                #[cfg(all(target_pointer_width = "32", unix))]
                {
                    writ = unsafe {
                        (write(
                            (*state).fd as i32,
                            ((*state).x.next as *const ()) as *const core::ffi::c_void,
                            (put as size_t) as usize,
                        ) as i32) as i32
                    };
                }
                #[cfg(windows)]
                {
                    writ = unsafe {
                        write((*state).fd, (*state).x.next as *const (), put)
                    };
                }
                if writ < 0 {
                    #[cfg(any(target_os = "android", target_os = "linux"))]
                    {
                        if (unsafe { *slate_support::errno_location() })
                            == (slate_support::EAGAIN as i32)
                            || (unsafe { *slate_support::errno_location() }) == 11 {
                            unsafe {
                                (*state).again = 1;
                            }
                        }
                    }
                    #[cfg(any(target_os = "macos", target_os = "freebsd"))]
                    {
                        if (unsafe { *slate_support::errno_location() })
                            == (slate_support::EAGAIN as i32)
                            || (unsafe { *slate_support::errno_location() }) == 35 {
                            unsafe {
                                (*state).again = 1;
                            }
                        }
                    }
                    #[cfg(not(any(unix, target_arch = "arm")))]
                    {
                        if (unsafe { *slate_support::errno_location() })
                            == (slate_support::EAGAIN as i32)
                            || (unsafe { *slate_support::errno_location() })
                                == (slate_support::EWOULDBLOCK as i32) {
                            unsafe {
                                (*state).again = 1;
                            }
                        }
                    }
                    #[cfg(all(target_arch = "arm", windows))]
                    {
                        if (unsafe { *slate_support::errno_location() }) == 11
                            || (unsafe { *slate_support::errno_location() }) == 140 {
                            unsafe {
                                (*state).again = 1;
                            }
                        }
                    }
                    unsafe { gz_error(state, -1i32, zstrerror!() as *const c_char) };
                    return -1;
                }
                unsafe {
                    (*state).x.next = (*state).x.next.offset(writ as isize);
                }
            }
            if (unsafe { (*strm).avail_out }) == 0 {
                unsafe {
                    (*strm).avail_out = (*state).size;
                    (*strm).next_out = (*state).out;
                    (*state).x.next = (*state).out;
                }
            }
        }
        // compress
        have = unsafe { (*strm).avail_out };
        ret = unsafe { deflate(strm, flush) };
        if ret == -2 {
            unsafe {
                gz_error(
                    state,
                    -2i32,
                    c"internal error: deflate stream corrupt".as_ptr(),
                )
            };
            return -1;
        }
        have = have.wrapping_sub(unsafe { (*strm).avail_out });
        if have == 0 {
            break;
        }
    }
    // if that completed a deflate stream, allow another to start
    if flush == 4 {
        unsafe {
            (*state).reset = 1;
        }
    }
    // all done, no errors
    0
}

/// Compress state->skip (> 0) zeros to output.  Return -1 on a write error or
/// memory allocation failure by gz_comp(), or 0 on success. state->skip is
/// updated with the number of successfully written zeros, in case there is a
/// stall on a non-blocking write destination.
fn gz_zero(state: *mut __SlateRecord_gzguts_h_170) -> i32 {
    let mut first: i32 = 0;
    let mut n: u32 = 0;
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    // consume whatever's left in the input buffer
    if (unsafe { (*strm).avail_in }) != 0 && gz_comp(state, 0i32) == -1 {
        return -1;
    }
    // compress state->skip zeros
    first = 1;
    loop {
        #[cfg(all(not(target_env = "gnu"), unix))]
        let __v0: bool = (core::mem::size_of::<i32>() as size_t)
            == (core::mem::size_of::<off_t>() as size_t)
            && unsafe { (*state).size > gz_intmax() };
        #[cfg(all(not(target_env = "gnu"), unix))]
        {
            n = unsafe {
                if __v0 || ((*state).size as off_t) > (*state).skip {
                    (*state).skip as u32
                } else {
                    (*state).size
                }
            };
        }
        #[cfg(target_env = "gnu")]
        let __v1: bool = (core::mem::size_of::<i32>() as size_t)
            == (core::mem::size_of::<off64_t>() as size_t)
            && unsafe { (*state).size > gz_intmax() };
        #[cfg(target_env = "gnu")]
        {
            n = unsafe {
                if __v1 || ((*state).size as off64_t) > (*state).skip {
                    (*state).skip as u32
                } else {
                    (*state).size
                }
            };
        }
        #[cfg(windows)]
        let __v2: bool = (core::mem::size_of::<i32>() as size_t)
            == (core::mem::size_of::<i64>() as size_t)
            && unsafe { (*state).size > gz_intmax() };
        #[cfg(windows)]
        {
            n = unsafe {
                if __v2 || ((*state).size as i64) > (*state).skip {
                    (*state).skip as u32
                } else {
                    (*state).size
                }
            };
        }
        if first != 0 {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::write_bytes(
                        (((*state).r#in as *mut ()) as *mut core::ffi::c_void)
                            as *mut u8,
                        (0i32 as i32) as u8,
                        ((n as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::write_bytes(
                        ((*state).r#in as *mut ()) as *mut u8,
                        0u8,
                        (n as size_t) as usize,
                    )
                };
            }
            first = 0;
        }
        unsafe {
            (*strm).avail_in = n;
            (*strm).next_in = (*state).r#in;
        }
        let ret: i32 = gz_comp(state, 0i32);
        n = n.wrapping_sub(unsafe { (*strm).avail_in });
        unsafe {
            #[cfg(all(not(target_env = "gnu"), unix))]
            {
                (*state).x.pos += n as off_t;
                (*state).skip -= n as off_t;
            }
            #[cfg(target_env = "gnu")]
            {
                (*state).x.pos += n as off64_t;
                (*state).skip -= n as off64_t;
            }
            #[cfg(windows)]
            {
                (*state).x.pos += n as i64;
                (*state).skip -= n as i64;
            }
        }
        if ret == -1 {
            return -1;
        }
        if (unsafe { (*state).skip }) == 0 {
            break;
        }
    }
    0
}

/// Write len bytes from buf to file.  Return the number of bytes written.  If
/// the returned value is less than len, then there was an error. If the error
/// was a non-blocking stall, then the number of bytes consumed is returned.
/// For any other error, 0 is returned.
fn gz_write(
    state: *mut __SlateRecord_gzguts_h_170,
    mut buf: *const (),
    mut len: size_t,
) -> size_t {
    let put: size_t = len;
    // if len is zero, avoid unnecessary operations
    if len == 0 {
        return 0;
    }
    // allocate memory if this is the first time through
    if (unsafe { (*state).size }) == 0 && gz_init(state) == -1 {
        return 0;
    }
    // check for seek request
    if (unsafe { (*state).skip }) != 0 && gz_zero(state) == -1 {
        return 0;
    }
    // for small len, copy to input buffer, otherwise compress directly
    if len < unsafe { (*state).size as size_t } {
        // copy to input buffer, compress when full
        loop {
            let mut copy: u32 = 0;
            if (unsafe { (*state).strm.avail_in }) == 0 {
                unsafe {
                    (*state).strm.next_in = (*state).r#in;
                }
            }
            let have: u32 = unsafe {
                ((*state).strm.next_in
                    .add((*state).strm.avail_in as usize)
                    .offset_from((*state).r#in as *mut u8) as ptrdiff_t) as u32
            };
            copy = unsafe { (*state).size.wrapping_sub(have) };
            #[cfg(target_pointer_width = "64")]
            {
                if (copy as size_t) > len {
                    copy = len as u32;
                }
            }
            #[cfg(target_pointer_width = "32")]
            {
                if copy > (len as u32) {
                    copy = len as u32;
                }
            }
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (buf as *const core::ffi::c_void) as *const u8,
                        (((*state).r#in.add(have as usize) as *mut ())
                            as *mut core::ffi::c_void) as *mut u8,
                        ((copy as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        buf as *const u8,
                        ((*state).r#in.add(have as usize) as *mut ()) as *mut u8,
                        (copy as size_t) as usize,
                    )
                };
            }
            unsafe {
                (*state).strm.avail_in = (*state).strm.avail_in.wrapping_add(copy);
                #[cfg(all(not(target_env = "gnu"), unix))]
                {
                    (*state).x.pos += copy as off_t;
                }
                #[cfg(target_env = "gnu")]
                {
                    (*state).x.pos += copy as off64_t;
                }
                #[cfg(windows)]
                {
                    (*state).x.pos += copy as i64;
                }
            }
            buf = unsafe { (buf as *const c_char).add(copy as usize) as *const () };
            len = len.wrapping_sub(copy as size_t);
            if len == 0 {
                break;
            }
            if gz_comp(state, 0i32) == -1 {
                return if (unsafe { (*state).again }) != 0 {
                    put.wrapping_sub(len)
                } else {
                    0
                };
            }
        }
    } else {
        // consume whatever's left in the input buffer
        if (unsafe { (*state).strm.avail_in }) != 0 && gz_comp(state, 0i32) == -1 {
            return 0;
        }
        // directly compress user buffer to file
        unsafe {
            (*state).strm.next_in = buf as *mut u8;
        }
        loop {
            let mut n: u32 = -1i32 as u32;
            #[cfg(target_pointer_width = "64")]
            {
                if (n as size_t) > len {
                    n = len as u32;
                }
            }
            #[cfg(target_pointer_width = "32")]
            {
                if n > (len as u32) {
                    n = len as u32;
                }
            }
            unsafe {
                (*state).strm.avail_in = n;
            }
            let ret: i32 = gz_comp(state, 0i32);
            n = n.wrapping_sub(unsafe { (*state).strm.avail_in });
            unsafe {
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
            len = len.wrapping_sub(n as size_t);
            if ret == -1 {
                return if (unsafe { (*state).again }) != 0 {
                    put.wrapping_sub(len)
                } else {
                    0
                };
            }
            if len == 0 {
                break;
            }
        }
    }
    // input was all buffered or compressed
    put
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzwrite(file: *mut gzFile_s, buf: *const (), len: u32) -> i32 {
    // get internal structure
    if file.is_null() {
        return 0;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    // check that we're writing and that there's no (serious) error
    if (unsafe { (*state).mode }) != 31153
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
        return 0;
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    // since an int is returned, make sure len fits in one, otherwise return
    // with an error (this avoids a flaw in the interface)
    if (len as i32) < 0 {
        unsafe {
            gz_error(state, -3i32, c"requested length does not fit in int".as_ptr())
        };
        return 0;
    }
    // write len bytes from buf (the return value will fit in an int)
    gz_write(state, buf, len as size_t) as i32
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzfwrite(
    buf: *const (),
    size: size_t,
    nitems: size_t,
    file: *mut gzFile_s,
) -> size_t {
    // get internal structure
    if file.is_null() {
        return 0;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    // check that we're writing and that there's no (serious) error
    if (unsafe { (*state).mode }) != 31153
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
        return 0;
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    // compute bytes to read -- error on overflow
    let len: size_t = nitems.wrapping_mul(size);
    if size != 0 && len / size != nitems {
        unsafe { gz_error(state, -2i32, c"request does not fit in a size_t".as_ptr()) };
        return 0;
    }
    // write len bytes to buf, return the number of full items written
    #[cfg(target_pointer_width = "64")]
    let __v0: u64 = if len != 0 {
        gz_write(state, buf, len) / size
    } else {
        0
    };
    #[cfg(target_pointer_width = "32")]
    let __v0: u32 = if len != 0 {
        gz_write(state, buf, len) / size
    } else {
        0
    };
    __v0
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzputc(file: *mut gzFile_s, c: i32) -> i32 {
    let mut buf: [u8; 1] = [0u8; 1];
    // get internal structure
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    // check that we're writing and that there's no (serious) error
    if (unsafe { (*state).mode }) != 31153
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
        return -1;
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    // check for seek request
    if (unsafe { (*state).skip }) != 0 && gz_zero(state) == -1 {
        return -1;
    }
    // try writing to input buffer for speed (state->size == 0 if buffer not
    // initialized)
    if (unsafe { (*state).size }) != 0 {
        if (unsafe { (*strm).avail_in }) == 0 {
            unsafe {
                (*strm).next_in = (*state).r#in;
            }
        }
        let have: u32 = unsafe {
            ((*strm).next_in
                .add((*strm).avail_in as usize)
                .offset_from((*state).r#in as *mut u8) as ptrdiff_t) as u32
        };
        if have < unsafe { (*state).size } {
            unsafe {
                *(*state).r#in.add(have as usize) = c as u8;
                (*strm).avail_in = (*strm).avail_in.wrapping_add(1);
                (*state).x.pos += 1;
            }
            return c & 0xff;
        }
    }
    // no room in buffer or not initialized, use gz_write()
    buf[0] = c as u8;
    if gz_write(state, buf.as_mut_ptr() as *const (), 1 as size_t) != 1 {
        return -1;
    }
    c & 0xff
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzputs(file: *mut gzFile_s, s: *const c_char) -> i32 {
    // get internal structure
    if file.is_null() {
        return -1;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    // check that we're writing and that there's no (serious) error
    if (unsafe { (*state).mode }) != 31153
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
        return -1;
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    // write string
    #[cfg(all(target_pointer_width = "64", unix))]
    let len: size_t = unsafe { strlen(s as *const core::ffi::c_char) as c_ulong };
    #[cfg(all(target_pointer_width = "64", windows))]
    let len: size_t = unsafe { strlen(s as *const core::ffi::c_char) as u64 };
    #[cfg(target_pointer_width = "64")]
    {
        if (len as i32) < 0 || ((len as u32) as size_t) != len {
            unsafe {
                gz_error(state, -2i32, c"string length does not fit in int".as_ptr())
            };
            return -1;
        }
    }
    #[cfg(any(all(target_arch = "arm", unix), target_arch = "x86"))]
    let len: size_t = unsafe { strlen(s as *const core::ffi::c_char) as u32 };
    #[cfg(all(target_arch = "arm", windows))]
    let len: size_t = unsafe { strlen(s) };
    #[cfg(target_pointer_width = "32")]
    {
        if (len as i32) < 0 || (len as u32) != (len as u32) {
            unsafe {
                gz_error(state, -2i32, c"string length does not fit in int".as_ptr())
            };
            return -1;
        }
    }
    let put: size_t = gz_write(state, s as *const (), len);
    if len != 0 && put == 0 { -1 } else { put as i32 }
}

#[cfg(not(feature = "no-vsnprintf"))]
/// If the second half of the input buffer is occupied, write out the contents.
/// If there is any input remaining due to a non-blocking stall on write, move
/// it to the start of the buffer. Return true if this did not open up the
/// second half of the buffer.  state->err should be checked after this to
/// handle a gz_comp() error.
fn gz_vacate(state: *mut __SlateRecord_gzguts_h_170) -> i32 {
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    if unsafe {
        (*strm).next_in.is_null()
            || (*strm).next_in.add((*strm).avail_in as usize)
                <= (*state).r#in.add((*state).size as usize)
    } {
        return 0;
    }
    gz_comp(state, 0i32);
    if (unsafe { (*strm).avail_in }) == 0 {
        unsafe {
            (*strm).next_in = (*state).r#in;
        }
        return 0;
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy(
                (((*strm).next_in as *const ()) as *const core::ffi::c_void)
                    as *const u8,
                (((*state).r#in as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*strm).avail_in as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy(
                ((*strm).next_in as *const ()) as *const u8,
                ((*state).r#in as *mut ()) as *mut u8,
                ((*strm).avail_in as size_t) as usize,
            )
        };
    }
    unsafe {
        (*strm).next_in = (*state).r#in;
    }
    unsafe { ((*strm).avail_in > (*state).size) as i32 }
}

#[cfg(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)))]
type __SlateParam_gzvprintf_2 = core::ffi::VaList<'static>;

#[cfg(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows))]
type __SlateParam_gzvprintf_2 = *mut c_char;

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzvprintf(
    file: *mut gzFile_s,
    format: *const c_char,
    va: __SlateParam_gzvprintf_2,
) -> i32 {
    #[cfg(not(feature = "no-vsnprintf"))]
    let mut ret: i32 = 0;
    #[cfg(not(feature = "no-vsnprintf"))]
    {
        if file.is_null() {
            return -2;
        }
    }
    #[cfg(not(feature = "no-vsnprintf"))]
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    #[cfg(not(feature = "no-vsnprintf"))]
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    #[cfg(not(feature = "no-vsnprintf"))]
    {
        if (unsafe { (*state).mode }) != 31153
            || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
            return -2;
        }
        unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
        if (unsafe { (*state).size }) == 0 && gz_init(state) == -1 {
            return unsafe { (*state).err };
        }
        if (unsafe { (*state).skip }) != 0 && gz_zero(state) == -1 {
            return unsafe { (*state).err };
        }
        ret = gz_vacate(state);
        if (unsafe { (*state).err }) != 0 {
            if ret != 0 && (unsafe { (*state).again }) != 0 {
                // There was a non-blocking stall on write, resulting in the part
                // of the second half of the output buffer being occupied.  Return
                // a Z_BUF_ERROR to let the application know that this gzprintf()
                // needs to be retried.
                unsafe { gz_error(state, -5i32, c"stalled write on gzprintf".as_ptr()) };
            }
            if (unsafe { (*state).again }) == 0 {
                return unsafe { (*state).err };
            }
        }
        if (unsafe { (*strm).avail_in }) == 0 {
            unsafe {
                (*strm).next_in = (*state).r#in;
            }
        }
    }
    #[cfg(not(feature = "no-vsnprintf"))]
    let next: *mut c_char = unsafe {
        (*state).r#in
            .offset(
                ((*strm).next_in.offset_from((*state).r#in as *mut u8) as ptrdiff_t)
                    as isize,
            )
            .add((*strm).avail_in as usize) as *mut c_char
    };
    #[cfg(not(feature = "no-vsnprintf"))]
    {
        unsafe {
            *next.add((*state).size.wrapping_sub(1) as usize) = 0;
        }
    }
    #[cfg(all(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)), not(feature = "no-vsnprintf")))]
    let len: i32 = unsafe {
        vsnprintf(next, (*state).size as size_t, format, va.clone())
    };
    #[cfg(all(any(all(target_arch = "aarch64", target_os = "macos"), all(target_arch = "x86", unix)), not(feature = "no-vsnprintf")))]
    let len: i32 = unsafe { vsnprintf(next, (*state).size as size_t, format, va) };
    #[cfg(all(windows, not(feature = "no-vsnprintf")))]
    let len: i32 = vsnprintf(next, unsafe { (*state).size as size_t }, format, va);
    #[cfg(not(feature = "no-vsnprintf"))]
    {
        if len == 0 || (len as u32) >= unsafe { (*state).size }
            || (unsafe { *next.add((*state).size.wrapping_sub(1) as usize) as i32 })
                != 0 {
            return 0;
        }
        unsafe {
            (*strm).avail_in = (*strm).avail_in.wrapping_add(len as u32);
            #[cfg(all(not(target_env = "gnu"), unix))]
            {
                (*state).x.pos += len as off_t;
            }
            #[cfg(target_env = "gnu")]
            {
                (*state).x.pos += len as off64_t;
            }
            #[cfg(windows)]
            {
                (*state).x.pos += len as i64;
            }
        }
        ret = gz_vacate(state);
        if (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
            return unsafe { (*state).err };
        }
        return len;
    }
    #[cfg(feature = "no-vsnprintf")]
    {
        file;
        format;
    }
    #[cfg(all(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)), feature = "no-vsnprintf"))]
    {
        va.clone();
    }
    #[cfg(all(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows), feature = "no-vsnprintf"))]
    {
        va;
    }
    #[cfg(feature = "no-vsnprintf")]
    {
        return -2;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C-unwind" fn gzprintf(
    file: *mut gzFile_s,
    mut format: *const c_char,
    mut __va_args: ...,
) -> i32 {
    #[cfg(any(all(target_arch = "aarch64", target_os = "macos"), all(target_arch = "x86", unix), all(target_pointer_width = "64", windows)))]
    let mut va: *mut c_char = unsafe { core::mem::zeroed() };
    #[cfg(all(target_pointer_width = "64", windows))]
    {
        unsafe {
            *core::ptr::addr_of_mut!(va) = core::mem::transmute::<core::ffi::VaList<'_>, *mut i8>(
                __va_args.clone(),
            );
        }
    }
    #[cfg(any(all(target_arch = "aarch64", target_os = "macos"), all(target_arch = "x86", unix)))]
    {
        va = unsafe {
            core::mem::transmute::<core::ffi::VaList<'_>, *mut i8>(__va_args.clone())
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    let mut va: *mut c_char = unsafe {
        (core::ptr::addr_of_mut!(format) as *mut c_char)
            .add(
                ((core::mem::size_of::<*const c_char>() as size_t)
                    .wrapping_add(4)
                    .wrapping_sub(1) & (!(4i32 - 1i32) as size_t)) as usize,
            )
    };
    #[cfg(all(target_arch = "x86", windows))]
    let mut va: *mut c_char = unsafe {
        (core::ptr::addr_of_mut!(format) as *mut c_char)
            .add(
                ((core::mem::size_of::<*const c_char>() as size_t)
                    .wrapping_add(core::mem::size_of::<i32>() as size_t)
                    .wrapping_sub(1)
                    & !(core::mem::size_of::<i32>() as size_t).wrapping_sub(1)) as usize,
            )
    };
    #[cfg(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows))]
    let ret: i32 = gzvprintf(file, format, va);
    #[cfg(windows)]
    {
        va = core::ptr::null_mut::<c_char>();
    }
    #[cfg(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)))]
    let mut va: core::ffi::VaList<'static> = unsafe { core::mem::zeroed() };
    #[cfg(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)))]
    {
        va = unsafe {
            core::mem::transmute::<core::ffi::VaList<'_>, core::ffi::VaList<'static>>(
                __va_args.clone(),
            )
        };
    }
    #[cfg(not(any(all(target_arch = "aarch64", target_os = "macos"), target_arch = "x86", windows)))]
    let ret: i32 = gzvprintf(file, format, va.clone());
    ret
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzflush(file: *mut gzFile_s, flush: i32) -> i32 {
    // get internal structure
    if file.is_null() {
        return -2;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    // check that we're writing and that there's no (serious) error
    if (unsafe { (*state).mode }) != 31153
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0 {
        return -2;
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    // check flush parameter
    if flush < 0 || flush > 4 {
        return -2;
    }
    // check for seek request
    if (unsafe { (*state).skip }) != 0 && gz_zero(state) == -1 {
        return unsafe { (*state).err };
    }
    // compress remaining data with requested flush
    gz_comp(state, flush);
    unsafe { (*state).err }
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzsetparams(file: *mut gzFile_s, level: i32, strategy: i32) -> i32 {
    // get internal structure
    if file.is_null() {
        return -2;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    let strm: *mut z_stream_s = unsafe { core::ptr::addr_of_mut!((*state).strm) };
    // check that we're compressing and that there's no (serious) error
    if (unsafe { (*state).mode }) != 31153
        || (unsafe { (*state).err }) != 0 && (unsafe { (*state).again }) == 0
        || (unsafe { (*state).direct }) != 0 {
        return -2;
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    // if no change is requested, then do nothing
    if level == unsafe { (*state).level } && strategy == unsafe { (*state).strategy } {
        return 0;
    }
    // check for seek request
    if (unsafe { (*state).skip }) != 0 && gz_zero(state) == -1 {
        return unsafe { (*state).err };
    }
    // change compression parameters for subsequent input
    if (unsafe { (*state).size }) != 0 {
        // flush previous input with previous parameters before changing
        if (unsafe { (*strm).avail_in }) != 0 && gz_comp(state, 5i32) == -1 {
            return unsafe { (*state).err };
        }
        unsafe { deflateParams(strm, level, strategy) };
    }
    unsafe {
        (*state).level = level;
        (*state).strategy = strategy;
    }
    0
}

/// -- see zlib.h --
#[unsafe(no_mangle)]
extern "C-unwind" fn gzclose_w(file: *mut gzFile_s) -> i32 {
    let mut ret: i32 = 0;
    // get internal structure
    if file.is_null() {
        return -2;
    }
    let state: *mut __SlateRecord_gzguts_h_170 = file as *mut __SlateRecord_gzguts_h_170;
    // check that we're writing
    if (unsafe { (*state).mode }) != 31153 {
        return -2;
    }
    // check for seek request
    if (unsafe { (*state).skip }) != 0 && gz_zero(state) == -1 {
        ret = unsafe { (*state).err };
    }
    // flush, free memory, and close file
    if gz_comp(state, 4i32) == -1 {
        ret = unsafe { (*state).err };
    }
    if (unsafe { (*state).size }) != 0 {
        if (unsafe { (*state).direct }) == 0 {
            unsafe { deflateEnd(core::ptr::addr_of_mut!((*state).strm)) };
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe { free(((*state).out as *mut ()) as *mut core::ffi::c_void) };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe { free((*state).out as *mut ()) };
            }
        }
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe { free(((*state).r#in as *mut ()) as *mut core::ffi::c_void) };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe { free((*state).r#in as *mut ()) };
        }
    }
    unsafe { gz_error(state, 0i32, core::ptr::null::<c_char>()) };
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe { free(((*state).path as *mut ()) as *mut core::ffi::c_void) };
    }
    #[cfg(all(not(target_os = "macos"), unix))]
    {
        if (unsafe { close((*state).fd as i32) as i32 }) == -1 {
            ret = -1;
        }
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe { free((*state).path as *mut ()) };
    }
    #[cfg(any(target_os = "macos", windows))]
    {
        if (unsafe { close((*state).fd) }) == -1 {
            ret = -1;
        }
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe { free((state as *mut ()) as *mut core::ffi::c_void) };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe { free(state as *mut ()) };
    }
    ret
}
