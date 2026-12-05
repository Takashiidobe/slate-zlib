
//! zutil.c -- target dependent utility functions for the compression library
//! Copyright (C) 1995-2026 Jean-loup Gailly
//! For conditions of distribution and use, see copyright notice in zlib.h
macro_rules! ERR_MSG {
    ($err:expr) => {
        z_errmsg.0[(if ($err) < -6 || ($err) > 2 { 9i32 } else { 2 - $err }) as usize]
    };
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

#[cfg(all(target_arch = "arm", windows))]
unsafe extern "C" {
    fn calloc(arg0: size_t, arg1: size_t) -> *mut ();
    fn free(arg0: *mut ());
    fn malloc(arg0: size_t) -> *mut ();
}

#[cfg(all(target_os = "freebsd", feature = "zlib-debug"))]
unsafe extern "C" {
    static mut __stderrp: *mut slate_support::FILE;
}

use core::ffi::c_char;
#[cfg(any(feature = "fastest", feature = "no-gzcompress", feature = "no-gzip", feature = "no-vsnprintf", feature = "pkzip-bug"))]
use core::ffi::c_long;
use core::ffi::c_ulong;
#[cfg(unix)]
use slate_support::off_t;
use slate_support::size_t;

#[cfg(not(target_arch = "x86_64"))]
#[repr(C)]
struct __SlateAlignLargeArray<T>(T);

#[cfg(target_arch = "x86_64")]
#[repr(C, align(16))]
struct __SlateAlignLargeArray<T>(T);

unsafe impl<T> Sync for __SlateAlignLargeArray<T> {}

#[unsafe(no_mangle)]
static z_errmsg: __SlateAlignLargeArray<[*mut c_char; 10]> = __SlateAlignLargeArray(
    [
        c"need dictionary".as_ptr() as *mut c_char,
        c"stream end".as_ptr() as *mut c_char,
        c"".as_ptr() as *mut c_char,
        c"file error".as_ptr() as *mut c_char,
        c"stream error".as_ptr() as *mut c_char,
        c"data error".as_ptr() as *mut c_char,
        c"insufficient memory".as_ptr() as *mut c_char,
        c"buffer error".as_ptr() as *mut c_char,
        c"incompatible version".as_ptr() as *mut c_char,
        c"".as_ptr() as *mut c_char,
    ],
);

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
use slate_support::calloc;
#[cfg(all(target_os = "freebsd", feature = "zlib-debug"))]
use slate_support::exit;
#[cfg(any(unix, not(target_arch = "arm")))]
use slate_support::free;

// @(#) $Id$
// Z_NEED_DICT       2
// Z_STREAM_END      1
// Z_OK              0
// Z_ERRNO         (-1)
// Z_STREAM_ERROR  (-2)
// Z_DATA_ERROR    (-3)
// Z_MEM_ERROR     (-4)
// Z_BUF_ERROR     (-5)
// Z_VERSION_ERROR (-6)
#[unsafe(no_mangle)]
extern "C-unwind" fn zlibVersion() -> *const c_char {
    c"1.3.2.1-motley".as_ptr()
}

#[unsafe(no_mangle)]
extern "C-unwind" fn zlibCompileFlags() -> c_ulong {
    let mut flags: c_ulong = 0;
    match (const { core::mem::size_of::<u32>() }) as i32 {
        2 => {}
        4 => {
            flags = flags.wrapping_add(1);
        }
        8 => {
            flags = flags.wrapping_add(2);
        }
        _ => {
            flags = flags.wrapping_add(3);
        }
    }
    match (const { core::mem::size_of::<c_ulong>() }) as i32 {
        2 => {}
        4 => {
            flags = flags.wrapping_add((1i32 << 2i32) as c_ulong);
        }
        8 => {
            flags = flags.wrapping_add((2i32 << 2i32) as c_ulong);
        }
        _ => {
            flags = flags.wrapping_add((3i32 << 2i32) as c_ulong);
        }
    }
    match (const { core::mem::size_of::<*mut ()>() }) as i32 {
        2 => {}
        4 => {
            flags = flags.wrapping_add((1i32 << 4i32) as c_ulong);
        }
        8 => {
            flags = flags.wrapping_add((2i32 << 4i32) as c_ulong);
        }
        _ => {
            flags = flags.wrapping_add((3i32 << 4i32) as c_ulong);
        }
    }
    #[cfg(unix)]
    {
        match (const { core::mem::size_of::<off_t>() }) as i32 {
            2 => {}
            4 => {
                flags = flags.wrapping_add((1i32 << 6i32) as c_ulong);
            }
            8 => {
                flags = flags.wrapping_add((2i32 << 6i32) as c_ulong);
            }
            _ => {
                flags = flags.wrapping_add((3i32 << 6i32) as c_ulong);
            }
        }
    }
    #[cfg(windows)]
    {
        match (const { core::mem::size_of::<i64>() }) as i32 {
            2 => {}
            4 => {
                flags = flags.wrapping_add((1i32 << 6i32) as c_ulong);
            }
            8 => {
                flags = flags.wrapping_add((2i32 << 6i32) as c_ulong);
            }
            _ => {
                flags = flags.wrapping_add((3i32 << 6i32) as c_ulong);
            }
        }
    }
    #[cfg(feature = "zlib-debug")]
    {
        flags = flags.wrapping_add((1i32 << 8i32) as c_ulong);
    }
    // #if defined(ASMV) || defined(ASMINF)
    //     flags += 1 << 9;
    // #endif
    #[cfg(feature = "no-gzcompress")]
    {
        flags = flags.wrapping_add(((1 as c_long) << 16i32) as c_ulong);
    }
    #[cfg(feature = "no-gzip")]
    {
        flags = flags.wrapping_add(((1 as c_long) << 17i32) as c_ulong);
    }
    #[cfg(feature = "pkzip-bug")]
    {
        flags = flags.wrapping_add(((1 as c_long) << 20i32) as c_ulong);
    }
    #[cfg(feature = "fastest")]
    {
        flags = flags.wrapping_add(((1 as c_long) << 21i32) as c_ulong);
    }
    #[cfg(feature = "no-vsnprintf")]
    {
        flags = flags.wrapping_add(((1 as c_long) << 27i32) as c_ulong);
    }
    flags
}

#[cfg(feature = "zlib-debug")]
#[unsafe(no_mangle)]
static mut z_verbose: i32 = 0;

#[cfg(feature = "zlib-debug")]
#[unsafe(no_mangle)]
extern "C-unwind" fn z_error(m: *mut c_char) {
    let _ = std::io::Write::flush(&mut std::io::stdout());
    unsafe { slate_support::fprintf(slate_support::stderr(), c"%s\n".as_ptr(), m) };
    slate_support::__slate_flush_stdout();
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        std::process::exit(1i32 as i32);
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        std::process::exit(1i32);
    }
}

/// exported to allow conversion of error code to string for compress() and
/// uncompress()
#[unsafe(no_mangle)]
extern "C-unwind" fn zError(err: i32) -> *const c_char {
    ERR_MSG!(err) as *const c_char
}

#[unsafe(no_mangle)]
#[cfg_attr(all(not(target_os = "macos"), unix), unsafe(link_section = ".text.slate_distinct.zutil.zcalloc"))]
extern "C-unwind" fn zcalloc(opaque: *mut (), items: u32, size: u32) -> *mut () {
    opaque;
    #[cfg(any(unix, not(target_arch = "arm")))]
    let __v0: *mut () = if (core::mem::size_of::<u32>() as size_t) > 2 {
        unsafe { malloc((items.wrapping_mul(size) as size_t) as usize) as *mut () }
    } else {
        unsafe {
            calloc((items as size_t) as usize, (size as size_t) as usize) as *mut ()
        }
    };
    #[cfg(all(target_arch = "arm", windows))]
    let __v0: *mut () = if (core::mem::size_of::<u32>() as size_t) > 2 {
        unsafe { malloc(items.wrapping_mul(size) as size_t) }
    } else {
        unsafe { calloc(items as size_t, size as size_t) }
    };
    __v0
}

#[unsafe(no_mangle)]
#[cfg_attr(all(not(target_os = "macos"), unix), unsafe(link_section = ".text.slate_distinct.zutil.zcfree"))]
extern "C-unwind" fn zcfree(opaque: *mut (), ptr: *mut ()) {
    opaque;
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe { free(ptr as *mut core::ffi::c_void) };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe { free(ptr) };
    }
}
