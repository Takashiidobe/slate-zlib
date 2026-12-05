
//! inflate.c -- zlib decompression
//! Copyright (C) 1995-2026 Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
#[cfg(not(feature = "no-gzip"))]
macro_rules! CRC2 {
    ($check:expr, $word:expr, $hbuf:expr) => {
        $hbuf[0] = ($word) as u8;
        $hbuf[1] = (($word) >> 8i32) as u8;
        $check = unsafe { crc32($check, $hbuf.as_mut_ptr() as *const u8, 2u32) };
    };
}

#[cfg(not(feature = "no-gzip"))]
macro_rules! CRC4 {
    ($check:expr, $word:expr, $hbuf:expr) => {
        $hbuf[0] = ($word) as u8;
        $hbuf[1] = (($word) >> 8i32) as u8;
        $hbuf[2] = (($word) >> 16i32) as u8;
        $hbuf[3] = (($word) >> 24i32) as u8;
        $check = unsafe { crc32($check, $hbuf.as_mut_ptr() as *const u8, 4u32) };
    };
}

/// Load registers with state in inflate() for speed
macro_rules! LOAD {
    ($put:expr, $strm:expr, $left:expr, $next:expr, $have:expr, $hold:expr, $state:expr, $bits:expr) => {
        $put = unsafe { (*$strm).next_out };
        $left = unsafe { (*$strm).avail_out };
        $next = unsafe { (*$strm).next_in };
        $have = unsafe { (*$strm).avail_in };
        $hold = unsafe { (*$state).hold };
        $bits = unsafe { (*$state).bits };
    };
}

/// Restore state from registers in inflate()
macro_rules! RESTORE {
    ($strm:expr, $put:expr, $left:expr, $next:expr, $have:expr, $state:expr, $hold:expr, $bits:expr) => {
        unsafe {
            (*$strm).next_out = $put;
            (*$strm).avail_out = $left;
            (*$strm).next_in = $next;
            (*$strm).avail_in = $have;
            (*$state).hold = $hold;
            (*$state).bits = $bits;
        }
    };
}

#[cfg(all(feature = "inflate-allow-invalid", feature = "zlib-debug"))]
macro_rules! Trace {
    ($x__0:expr, $x__1:expr $(, $x:expr)*) => {
        if (unsafe { z_verbose }) >= 0 {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            unsafe { slate_support::fprintf($x__0, ($x__1) as *const c_char, $($x,)*) };
            slate_support::__slate_flush_stdout();
        }
    };
}

#[cfg(feature = "no-gzip")]
macro_rules! UPDATE_CHECK__2 {
    ($check:expr, $buf:expr, $len:expr) => {
        unsafe { adler32($check, ($buf) as *const u8, $len) }
    };
}

#[cfg(all(target_pointer_width = "64", unix, not(feature = "no-gzip")))]
macro_rules! UPDATE_CHECK {
    ($check:expr, $buf:expr, $len:expr, $state:expr) => {
        {
            let __v: u64 = if (unsafe { (*$state).flags }) != 0 {
                unsafe { crc32($check, ($buf) as *const u8, $len) }
            } else {
                unsafe { adler32($check, ($buf) as *const u8, $len) }
            };
            __v
        }
    };
}

#[cfg(all(any(target_pointer_width = "32", windows), not(feature = "no-gzip")))]
macro_rules! UPDATE_CHECK {
    ($check:expr, $buf:expr, $len:expr, $state:expr) => {
        {
            let __v: u32 = if (unsafe { (*$state).flags }) != 0 {
                unsafe { crc32($check, ($buf) as *const u8, $len) }
            } else {
                unsafe { adler32($check, ($buf) as *const u8, $len) }
            };
            __v
        }
    };
}

/// Reverse the bytes in a 32-bit value
macro_rules! ZSWAP32 {
    ($q:expr) => {
        (($q) >> 24i32 & 0xff)
            .wrapping_add(($q) >> 8i32 & 0xff00)
            .wrapping_add((($q) & 0xff00) << 8i32)
            .wrapping_add((($q) & 0xff) << 24i32)
    };
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

#[cfg(all(target_os = "freebsd", feature = "zlib-debug"))]
unsafe extern "C" {
    static mut __stderrp: *mut slate_support::FILE;
}

#[cfg(feature = "zlib-debug")]
unsafe extern "C" {
    static mut z_verbose: i32;
}

unsafe extern "C" {
    fn adler32(arg0: c_ulong, arg1: *const u8, arg2: u32) -> c_ulong;
    fn zcalloc(arg0: *mut (), arg1: u32, arg2: u32) -> *mut ();
    fn zcfree(arg0: *mut (), arg1: *mut ());
    fn inflate_table(
        arg0: u32,
        arg1: *mut u16,
        arg2: u32,
        arg3: *mut *mut __SlateRecord_inftrees_h_24,
        arg4: *mut u32,
        arg5: *mut u16,
    ) -> i32;
    fn inflate_fixed(arg0: *mut inflate_state);
    fn inflate_fast(arg0: *mut z_stream_s, arg1: u32);
}

#[cfg(not(feature = "no-gzip"))]
unsafe extern "C" {
    fn crc32(arg0: c_ulong, arg1: *const u8, arg2: u32) -> c_ulong;
}

#[cfg(all(target_arch = "arm", windows, not(feature = "zlib-debug")))]
unsafe extern "C" {
    fn memcpy(arg0: *mut (), arg1: *const (), arg2: size_t) -> *mut ();
    fn memset(arg0: *mut (), arg1: i32, arg2: size_t) -> *mut ();
}

use core::ffi::c_char;
use core::ffi::c_long;
use core::ffi::c_ulong;
use slate_support::ptrdiff_t;
use slate_support::size_t;

#[repr(C)]
#[derive(Clone, Copy)]
struct internal_state {}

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
struct gz_header_s {
    text: i32,
    time: c_ulong,
    xflags: i32,
    os: i32,
    extra: *mut u8,
    extra_len: u32,
    extra_max: u32,
    name: *mut u8,
    name_max: u32,
    comment: *mut u8,
    comm_max: u32,
    hcrc: i32,
    done: i32,
}

// for initializing zalloc, zfree, opaque
#[repr(C)]
#[derive(Clone, Copy)]
struct __SlateRecord_inftrees_h_24 {
    op: u8,
    bits: u8,
    val: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct inflate_state {
    strm: *mut z_stream_s,
    mode: u32,
    last: i32,
    wrap: i32,
    havedict: i32,
    flags: i32,
    dmax: u32,
    check: c_ulong,
    total: c_ulong,
    head: *mut gz_header_s,
    wbits: u32,
    wsize: u32,
    whave: u32,
    wnext: u32,
    window: *mut u8,
    hold: c_ulong,
    bits: u32,
    length: u32,
    offset: u32,
    extra: u32,
    lencode: *const __SlateRecord_inftrees_h_24,
    distcode: *const __SlateRecord_inftrees_h_24,
    lenbits: u32,
    distbits: u32,
    ncode: u32,
    nlen: u32,
    ndist: u32,
    have: u32,
    next: *mut __SlateRecord_inftrees_h_24,
    lens: [u16; 320],
    work: [u16; 288],
    #[cfg(not(feature = "pkzip-bug"))]
    codes: [__SlateRecord_inftrees_h_24; 1444],
    #[cfg(feature = "pkzip-bug")]
    codes: [__SlateRecord_inftrees_h_24; 1448],
    sane: i32,
    back: i32,
    was: u32,
}

const CODES: u32 = 0;

const LENS: u32 = 1;

const DISTS: u32 = 2;

const HEAD: u32 = 16180;

#[cfg(not(feature = "no-gzip"))]
const FLAGS: u32 = 16181;

#[cfg(not(feature = "no-gzip"))]
const TIME: u32 = 16182;

#[cfg(not(feature = "no-gzip"))]
const OS: u32 = 16183;

#[cfg(not(feature = "no-gzip"))]
const EXLEN: u32 = 16184;

#[cfg(not(feature = "no-gzip"))]
const EXTRA: u32 = 16185;

#[cfg(not(feature = "no-gzip"))]
const NAME: u32 = 16186;

#[cfg(not(feature = "no-gzip"))]
const COMMENT: u32 = 16187;

#[cfg(not(feature = "no-gzip"))]
const HCRC: u32 = 16188;

const DICTID: u32 = 16189;

const DICT: u32 = 16190;

const TYPE: u32 = 16191;

const TYPEDO: u32 = 16192;

const STORED: u32 = 16193;

const COPY_: u32 = 16194;

const COPY: u32 = 16195;

const TABLE: u32 = 16196;

const LENLENS: u32 = 16197;

const CODELENS: u32 = 16198;

const LEN_: u32 = 16199;

const LEN: u32 = 16200;

const LENEXT: u32 = 16201;

const DIST: u32 = 16202;

const DISTEXT: u32 = 16203;

const MATCH: u32 = 16204;

const LIT: u32 = 16205;

const CHECK: u32 = 16206;

#[cfg(not(feature = "no-gzip"))]
const LENGTH: u32 = 16207;

const DONE: u32 = 16208;

const BAD: u32 = 16209;

const MEM: u32 = 16210;

const SYNC: u32 = 16211;

#[cfg(not(target_arch = "x86_64"))]
#[repr(C)]
struct __SlateAlignLargeArray<T>(T);

#[cfg(target_arch = "x86_64")]
#[repr(C, align(16))]
struct __SlateAlignLargeArray<T>(T);

unsafe impl<T> Sync for __SlateAlignLargeArray<T> {}

// Change history:
//
// 1.2.beta0    24 Nov 2002
// - First version -- complete rewrite of inflate to simplify code, avoid
//   creation of window when not needed, minimize use of window when it is
//   needed, make inffast.c even faster, implement gzip decoding, and to
//   improve code readability and style over the previous zlib inflate code
//
// 1.2.beta1    25 Nov 2002
// - Use pointers for available input and output checking in inffast.c
// - Remove input and output counters in inffast.c
// - Change inffast.c entry and loop from avail_in >= 7 to >= 6
// - Remove unnecessary second byte pull from length extra in inffast.c
// - Unroll direct copy to three copies per loop in inffast.c
//
// 1.2.beta2    4 Dec 2002
// - Change external routine names to reduce potential conflicts
// - Correct filename to inffixed.h for fixed tables in inflate.c
// - Make hbuf[] unsigned char to match parameter type in inflate.c
// - Change strm->next_out[-state->offset] to *(strm->next_out - state->offset)
//   to avoid negation problem on Alphas (64 bit) in inflate.c
//
// 1.2.beta3    22 Dec 2002
// - Add comments on state->bits assertion in inffast.c
// - Add comments on op field in inftrees.h
// - Fix bug in reuse of allocated window after inflateReset()
// - Remove bit fields--back to byte structure for speed
// - Remove distance extra == 0 check in inflate_fast()--only helps for lengths
// - Change post-increments to pre-increments in inflate_fast(), PPC biased?
// - Add compile time option, POSTINC, to use post-increments instead (Intel?)
// - Make MATCH copy in inflate() much faster for when inflate_fast() not used
// - Use local copies of stream next and avail values, as well as local bit
//   buffer and bit count in inflate()--for speed when inflate_fast() not used
//
// 1.2.beta4    1 Jan 2003
// - Split ptr - 257 statements in inflate_table() to avoid compiler warnings
// - Move a comment on output buffer sizes from inffast.c to inflate.c
// - Add comments in inffast.c to introduce the inflate_fast() routine
// - Rearrange window copies in inflate_fast() for speed and simplification
// - Unroll last copy for window match in inflate_fast()
// - Use local copies of window variables in inflate_fast() for speed
// - Pull out common wnext == 0 case for speed in inflate_fast()
// - Make op and len in inflate_fast() unsigned for consistency
// - Add FAR to lcode and dcode declarations in inflate_fast()
// - Simplified bad distance check in inflate_fast()
// - Added inflateBackInit(), inflateBack(), and inflateBackEnd() in new
//   source file infback.c to provide a call-back interface to inflate for
//   programs like gzip and unzip -- uses window as output buffer to avoid
//   window copying
//
// 1.2.beta5    1 Jan 2003
// - Improved inflateBack() interface to allow the caller to provide initial
//   input in strm.
// - Fixed stored blocks bug in inflateBack()
//
// 1.2.beta6    4 Jan 2003
// - Added comments in inffast.c on effectiveness of POSTINC
// - Typecasting all around to reduce compiler warnings
// - Changed loops from while (1) or do {} while (1) to for (;;), again to
//   make compilers happy
// - Changed type of window in inflateBackInit() to unsigned char *
//
// 1.2.beta7    27 Jan 2003
// - Changed many types to unsigned or unsigned short to avoid warnings
// - Added inflateCopy() function
//
// 1.2.0        9 Mar 2003
// - Changed inflateBack() interface to provide separate opaque descriptors
//   for the in() and out() functions
// - Changed inflateBack() argument and in_func typedef to swap the length
//   and buffer address return values for the input function
// - Check next_in and next_out for Z_NULL on entry to inflate()
//
// The history for versions after 1.2.0 are in ChangeLog in zlib distribution.
fn inflateStateCheck(strm: *mut z_stream_s) -> i32 {
    if strm.is_null() || (unsafe { (*strm).zalloc }) == None
        || (unsafe { (*strm).zfree }) == None {
        return 1;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if state.is_null() || (unsafe { (*state).strm }) != strm
        || (unsafe { (*state).mode }) < HEAD || (unsafe { (*state).mode }) > SYNC {
        return 1;
    }
    0
}

#[cfg(any(target_os = "freebsd", all(not(any(target_os = "freebsd", all(target_arch = "arm", windows))), not(feature = "zlib-debug"))))]
use slate_support::memcpy;
#[cfg(any(target_os = "freebsd", all(not(any(target_os = "freebsd", all(target_arch = "arm", windows))), not(feature = "zlib-debug"))))]
use slate_support::memset;

#[cfg(all(target_arch = "aarch64", target_os = "freebsd"))]
core::arch::global_asm!(".symver __qsort_r_compat, qsort_r@FBSD_1.0");

#[cfg(all(target_arch = "x86_64", target_os = "freebsd"))]
core::arch::global_asm!(
    ".symver __qsort_r_compat, qsort_r@FBSD_1.0",
    options(att_syntax),
);

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateResetKeep(strm: *mut z_stream_s) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    unsafe {
        (*state).total = 0;
        (*strm).total_out = 0;
        (*strm).total_in = 0;
        (*strm).msg = core::ptr::null_mut::<c_char>();
        (*strm).data_type = 0;
    }
    if (unsafe { (*state).wrap }) != 0 {
        unsafe {
            (*strm).adler = ((*state).wrap & 1) as c_ulong;
        }
    } // to support ill-conceived Java test suite
    unsafe {
        (*state).mode = HEAD;
        (*state).last = 0;
        (*state).havedict = 0;
        (*state).flags = -1;
        (*state).dmax = 32768;
        (*state).head = core::ptr::null_mut::<gz_header_s>();
        (*state).hold = 0;
        (*state).bits = 0;
    }
    let __v0: *mut __SlateRecord_inftrees_h_24 = unsafe { (*state).codes.as_mut_ptr() };
    unsafe {
        (*state).next = __v0;
    }
    let __v1: *const __SlateRecord_inftrees_h_24 = __v0
        as *const __SlateRecord_inftrees_h_24;
    unsafe {
        (*state).distcode = __v1;
        (*state).lencode = __v1;
        (*state).sane = 1;
        (*state).back = -1;
    }
    Tracev!(slate_support::stderr(), c"inflate: reset\n".as_ptr() as *mut c_char);
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateReset(strm: *mut z_stream_s) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    unsafe {
        (*state).wsize = 0;
        (*state).whave = 0;
        (*state).wnext = 0;
    }
    inflateResetKeep(strm)
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateReset2(strm: *mut z_stream_s, mut windowBits: i32) -> i32 {
    let mut wrap: i32 = 0;
    // get the state
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    // extract wrap request from windowBits parameter
    if windowBits < 0 {
        if windowBits < -15 {
            return -2;
        }
        wrap = 0;
        windowBits = -windowBits;
    } else {
        wrap = (windowBits >> 4i32) + 5;
        #[cfg(not(feature = "no-gzip"))]
        {
            if windowBits < 48 {
                windowBits &= 15;
            }
        }
    }
    // set number of window bits, free window if different
    if windowBits != 0 && (windowBits < 8 || windowBits > 15) {
        return -2;
    }
    if !unsafe { (*state).window.is_null() }
        && (unsafe { (*state).wbits }) != (windowBits as u32) {
        unsafe {
            ZFREE!(strm, (*state).window);
            (*state).window = core::ptr::null_mut::<u8>();
        }
    }
    // update state and reset the rest of it
    unsafe {
        (*state).wrap = wrap;
        (*state).wbits = windowBits as u32;
    }
    inflateReset(strm)
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateInit2_(
    strm: *mut z_stream_s,
    windowBits: i32,
    version: *const c_char,
    stream_size: i32,
) -> i32 {
    if version.is_null()
        || unsafe {
            (*version.add(0) as i32)
                != (*(c"1.3.2.1-motley".as_ptr() as *mut c_char).add(0) as i32)
        } || stream_size != (core::mem::size_of::<z_stream_s>() as i32) {
        return -6;
    }
    if strm.is_null() {
        return -2;
    }
    unsafe {
        (*strm).msg = core::ptr::null_mut::<c_char>();
    } // in case we return an error
    if (unsafe { (*strm).zalloc }) == None {
        unsafe {
            (*strm).zalloc = core::mem::transmute::<*const (), Option<unsafe extern "C-unwind" fn(*mut (), u32, u32) -> *mut ()>>(
                zcalloc as *const (),
            );
            (*strm).opaque = core::ptr::null_mut::<()>();
        }
    }
    if (unsafe { (*strm).zfree }) == None {
        unsafe {
            (*strm).zfree = core::mem::transmute::<*const (), Option<unsafe extern "C-unwind" fn(*mut (), *mut ())>>(
                zcfree as *const (),
            );
        }
    }
    let state: *mut inflate_state = ZALLOC__2!(
        strm,
        1i32,
        core::mem::size_of::<inflate_state>() as size_t
    ) as *mut inflate_state;
    if state.is_null() {
        return -4;
    }
    zmemzero!(state, core::mem::size_of::<inflate_state>() as size_t);
    Tracev!(slate_support::stderr(), c"inflate: allocated\n".as_ptr() as *mut c_char);
    unsafe {
        (*strm).state = state as *mut internal_state;
        (*state).strm = strm;
        (*state).window = core::ptr::null_mut::<u8>();
        (*state).mode = HEAD;
    } // to pass state test in inflateReset2()
    let ret: i32 = inflateReset2(strm, windowBits);
    if ret != 0 {
        ZFREE!(strm, state);
        unsafe {
            (*strm).state = core::ptr::null_mut::<internal_state>();
        }
    }
    ret
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateInit_(
    strm: *mut z_stream_s,
    version: *const c_char,
    stream_size: i32,
) -> i32 {
    inflateInit2_(strm, 15i32, version, stream_size)
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflatePrime(
    strm: *mut z_stream_s,
    bits: i32,
    mut value: i32,
) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    if bits == 0 {
        return 0;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if bits < 0 {
        unsafe {
            (*state).hold = 0;
            (*state).bits = 0;
        }
        return 0;
    }
    if bits > 16 || (unsafe { (*state).bits.wrapping_add(bits as u32) }) > 32 {
        return -2;
    }
    #[cfg(all(target_pointer_width = "64", unix))]
    {
        value = ((value as c_long) & ((1 as c_long) << bits) - 1) as i32;
    }
    #[cfg(any(target_pointer_width = "32", windows))]
    {
        value = (value as c_long) & ((1 as c_long) << bits) - 1;
    }
    unsafe {
        (*state).hold = (*state).hold.wrapping_add((value as c_ulong) << (*state).bits);
        (*state).bits = (*state).bits.wrapping_add(bits as u32);
    }
    0
}

/// Update the window with the last wsize (normally 32K) bytes written before
/// returning.  If window does not exist yet, create it.  This is only called
/// when a window is already in use, or when output has been written during this
/// inflate call, but the end of the deflate stream has not been reached yet.
/// It is also called to create a window for dictionary data when a dictionary
/// is loaded.
///
/// Providing output buffers larger than 32K to inflate() should provide a speed
/// advantage, since only the last 32K of output is copied to the sliding window
/// upon return from inflate(), and since all distances after the first 32K of
/// output will fall in the output data, making match copies simpler and faster.
/// The advantage may be dependent on the size of the processor's data caches.
fn updatewindow(strm: *mut z_stream_s, end: *const u8, mut copy: u32) -> i32 {
    let mut dist: u32 = 0;
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    // if it hasn't been done already, allocate space for the window
    if unsafe { (*state).window.is_null() } {
        unsafe {
            (*state).window = ZALLOC!(
                strm,
                1u32 << (*state).wbits,
                core::mem::size_of::<u8>() as size_t
            ) as *mut u8;
        }
        if unsafe { (*state).window.is_null() } {
            return 1;
        }
    }
    // if window not in use yet, initialize
    if (unsafe { (*state).wsize }) == 0 {
        unsafe {
            (*state).wsize = 1u32 << (*state).wbits;
            (*state).wnext = 0;
            (*state).whave = 0;
        }
    }
    // copy state->wsize or less output bytes into the circular window
    if copy >= unsafe { (*state).wsize } {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((end.sub((*state).wsize as usize) as *const ())
                        as *const core::ffi::c_void) as *const u8,
                    (((*state).window as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                    (((*state).wsize as size_t) as usize) as usize,
                )
            };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (end.sub((*state).wsize as usize) as *const ()) as *const u8,
                    ((*state).window as *mut ()) as *mut u8,
                    ((*state).wsize as size_t) as usize,
                )
            };
        }
        unsafe {
            (*state).wnext = 0;
            (*state).whave = (*state).wsize;
        }
    } else {
        dist = unsafe { (*state).wsize.wrapping_sub((*state).wnext) };
        if dist > copy {
            dist = copy;
        }
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((end.sub(copy as usize) as *const ()) as *const core::ffi::c_void)
                        as *const u8,
                    (((*state).window.add((*state).wnext as usize) as *mut ())
                        as *mut core::ffi::c_void) as *mut u8,
                    ((dist as size_t) as usize) as usize,
                )
            };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (end.sub(copy as usize) as *const ()) as *const u8,
                    ((*state).window.add((*state).wnext as usize) as *mut ()) as *mut u8,
                    (dist as size_t) as usize,
                )
            };
        }
        copy = copy.wrapping_sub(dist);
        if copy != 0 {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        ((end.sub(copy as usize) as *const ())
                            as *const core::ffi::c_void) as *const u8,
                        (((*state).window as *mut ()) as *mut core::ffi::c_void)
                            as *mut u8,
                        ((copy as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (end.sub(copy as usize) as *const ()) as *const u8,
                        ((*state).window as *mut ()) as *mut u8,
                        (copy as size_t) as usize,
                    )
                };
            }
            unsafe {
                (*state).wnext = copy;
                (*state).whave = (*state).wsize;
            }
        } else {
            unsafe {
                (*state).wnext = (*state).wnext.wrapping_add(dist);
            }
            if unsafe { (*state).wnext == (*state).wsize } {
                unsafe {
                    (*state).wnext = 0;
                }
            }
            if unsafe { (*state).whave < (*state).wsize } {
                unsafe {
                    (*state).whave = (*state).whave.wrapping_add(dist);
                }
            }
        }
    }
    0
}

// Macros for inflate():
// check function to use adler32() for zlib or crc32() for gzip
// check macros for header crc
// Get a byte of input into the bit accumulator, or return from inflate()
// if there is no input available.
// Assure that there are at least n bits in the bit accumulator.  If there is
// not enough available input to do that, then return from inflate().
// inflate() uses a state machine to process as much input data and generate as
// much output data as possible before returning.  The state machine is
// structured roughly as follows:
//
//  for (;;) switch (state) {
//  ...
//  case STATEn:
//      if (not enough input data or output space to make progress)
//          return;
//      ... make progress ...
//      state = STATEm;
//      break;
//  ...
//  }
//
// so when inflate() is called again, the same case is attempted again, and
// if the appropriate resources are provided, the machine proceeds to the
// next state.  The NEEDBITS() macro is usually the way the state evaluates
// whether it can proceed or should return.  NEEDBITS() does the return if
// the requested bits are not available.  The typical use of the BITS macros
// is:
//
//      NEEDBITS(n);
//      ... do something with BITS(n) ...
//      DROPBITS(n);
//
// where NEEDBITS(n) either returns from inflate() if there isn't enough
// input left to load n bits into the accumulator, or it continues.  BITS(n)
// gives the low n bits in the accumulator.  When done, DROPBITS(n) drops
// the low n bits off the accumulator.  INITBITS() clears the accumulator
// and sets the number of available bits to zero.  BYTEBITS() discards just
// enough bits to put the accumulator on a byte boundary.  After BYTEBITS()
// and a NEEDBITS(8), then BITS(8) would return the next byte in the stream.
//
// NEEDBITS(n) uses PULLBYTE() to get an available byte of input, or to return
// if there is no input available.  The decoding of variable length codes uses
// PULLBYTE() directly in order to pull just enough bytes to decode the next
// code, and no more.
//
// Some states loop until they get enough input, making sure that enough
// state information is maintained to continue the loop where it left off
// if NEEDBITS() returns in the loop.  For example, want, need, and keep
// would all have to actually be part of the saved state in case NEEDBITS()
// returns:
//
//  case STATEw:
//      while (want < need) {
//          NEEDBITS(n);
//          keep[want++] = BITS(n);
//          DROPBITS(n);
//      }
//      state = STATEx;
//  case STATEx:
//
// As shown above, if the next state is also the next case, then the break
// is omitted.
//
// A state may also return if there is not enough output space available to
// complete that state.  Those states are copying stored data, writing a
// literal byte, and copying a matching string.
//
// When returning, a "goto inf_leave" is used to update the total counters,
// update the check value, and determine whether any progress has been made
// during that inflate() call in order to return the proper return code.
// Progress is defined as a change in either strm->avail_in or strm->avail_out.
// When there is a window, goto inf_leave will update the window with the last
// output written.  If a goto inf_leave occurs in the middle of decompression
// and there is no window currently, goto inf_leave will create one and copy
// output to the window for the next call of inflate().
//
// In this implementation, the flush parameter of inflate() only affects the
// return code (per zlib.h).  inflate() always writes as much as possible to
// strm->next_out, given the space available and the provided input--the effect
// documented in zlib.h of Z_SYNC_FLUSH.  Furthermore, inflate() always defers
// the allocation of and copying into a sliding window until necessary, which
// provides the effect documented in zlib.h for Z_FINISH when the entire input
// stream available.  So the only thing the flush parameter actually does is:
// when flush is set to Z_FINISH, inflate() cannot return Z_OK.  Instead it
// will return Z_BUF_ERROR if it has not reached the end of the stream.
#[unsafe(no_mangle)]
extern "C-unwind" fn inflate(mut strm: *mut z_stream_s, flush: i32) -> i32 {
    let mut state: *mut inflate_state = unsafe { core::mem::zeroed() };
    let mut next: *mut u8 = unsafe { core::mem::zeroed() }; // next input
    let mut put: *mut u8 = unsafe { core::mem::zeroed() }; // next output
    let mut have: u32 = 0;
    let mut left: u32 = 0; // available input and output
    let mut hold: c_ulong = 0; // bit buffer
    let mut bits: u32 = 0; // bits in bit buffer
    let mut r#in: u32 = 0;
    let mut out: u32 = 0; // save starting available input and output
    let mut copy: u32 = 0; // number of stored or match bytes to copy
    let mut from: *mut u8 = unsafe {
        core::mem::zeroed()
    }; // where to copy match bytes from
    let mut here: __SlateRecord_inftrees_h_24 = unsafe {
        core::mem::zeroed()
    }; // current decoding table entry
    let mut last: __SlateRecord_inftrees_h_24 = unsafe {
        core::mem::zeroed()
    }; // parent table entry
    let mut len: u32 = 0; // length to copy for repeats, bits to drop
    let mut ret: i32 = 0; // return code
    #[cfg(not(feature = "no-gzip"))]
    let mut hbuf: [u8; 4] = [0u8; 4]; // permutation of code lengths
    if inflateStateCheck(strm) != 0 || unsafe { (*strm).next_out.is_null() }
        || (unsafe { (*strm).next_in.is_null() }) && (unsafe { (*strm).avail_in }) != 0 {
        return -2;
    }
    state = unsafe { (*strm).state as *mut inflate_state };
    if (unsafe { (*state).mode }) == TYPE {
        unsafe {
            (*state).mode = TYPEDO;
        }
    } // skip check
    LOAD!(put, strm, left, next, have, hold, state, bits);
    r#in = have;
    out = left;
    ret = 0;
    '__slate_break_0: {
        loop {
            #[cfg(not(feature = "no-gzip"))]
            let mut __t0: i64 = unsafe {
                match (*state).mode {
                    HEAD => 0,
                    FLAGS => 1,
                    TIME => 2,
                    OS => 3,
                    EXLEN => 4,
                    EXTRA => 5,
                    NAME => 6,
                    COMMENT => 7,
                    HCRC => 8,
                    DICTID => 9,
                    DICT => 10,
                    TYPE => 11,
                    TYPEDO => 12,
                    STORED => 13,
                    COPY_ => 14,
                    COPY => 15,
                    TABLE => 16,
                    LENLENS => 17,
                    CODELENS => 18,
                    LEN_ => 19,
                    LEN => 20,
                    LENEXT => 21,
                    DIST => 22,
                    DISTEXT => 23,
                    MATCH => 24,
                    LIT => 25,
                    CHECK => 26,
                    LENGTH => 27,
                    DONE => 28,
                    BAD => 29,
                    MEM => 30,
                    _ => 31,
                }
            };
            #[cfg(feature = "no-gzip")]
            let mut __t1: i64 = unsafe {
                match (*state).mode {
                    HEAD => 0,
                    DICTID => 1,
                    DICT => 2,
                    TYPE => 3,
                    TYPEDO => 4,
                    STORED => 5,
                    COPY_ => 6,
                    COPY => 7,
                    TABLE => 8,
                    LENLENS => 9,
                    CODELENS => 10,
                    LEN_ => 11,
                    LEN => 12,
                    LENEXT => 13,
                    DIST => 14,
                    DISTEXT => 15,
                    MATCH => 16,
                    LIT => 17,
                    CHECK => 18,
                    DONE => 19,
                    BAD => 20,
                    MEM => 21,
                    _ => 22,
                }
            };
            loop {
                #[cfg(not(feature = "no-gzip"))]
                {
                    match __t0 {
                        0 => {
                            if (unsafe { (*state).wrap }) == 0 {
                                unsafe {
                                    (*state).mode = TYPEDO;
                                }
                            } else {
                                while bits < (16i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v1: *mut u8 = next;
                                    next = unsafe { __v1.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v1 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                if (unsafe { (*state).wrap }) & 2 != 0 && hold == 0x8b1f {
                                    // gzip header
                                    if (unsafe { (*state).wbits }) == 0 {
                                        unsafe {
                                            (*state).wbits = 15;
                                        }
                                    }
                                    unsafe {
                                        (*state).check = crc32(
                                            0 as c_ulong,
                                            core::ptr::null::<u8>(),
                                            0u32,
                                        );
                                        CRC2!((*state).check, hold, hbuf);
                                    }
                                    INITBITS!(hold, bits);
                                    unsafe {
                                        (*state).mode = FLAGS;
                                    }
                                    break;
                                }
                                if !unsafe { (*state).head.is_null() } {
                                    unsafe {
                                        (*(*state).head).done = -1;
                                    }
                                }
                                if (unsafe { (*state).wrap }) & 1 == 0
                                    || ((BITS!(8i32, hold) << 8i32) as c_ulong)
                                        .wrapping_add(hold >> 8i32) % 31 != 0 {
                                    unsafe {
                                        (*strm).msg = c"incorrect header check".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                } // check if zlib header allowed
                                if BITS!(4i32, hold) != 8 {
                                    unsafe {
                                        (*strm).msg = c"unknown compression method".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                DROPBITS!(4i32, hold, bits);
                                len = BITS!(4i32, hold).wrapping_add(8);
                                if (unsafe { (*state).wbits }) == 0 {
                                    unsafe {
                                        (*state).wbits = len;
                                    }
                                }
                                if len > 15 || len > unsafe { (*state).wbits } {
                                    unsafe {
                                        (*strm).msg = c"invalid window size".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                unsafe {
                                    (*state).dmax = 1u32 << len;
                                    (*state).flags = 0;
                                } // indicate zlib header
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:   zlib header ok\n".as_ptr() as *mut c_char
                                    );
                                }
                                let __v4: c_ulong = unsafe {
                                    adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32)
                                };
                                unsafe {
                                    (*state).check = __v4;
                                    (*strm).adler = __v4;
                                    (*state).mode = (if hold & 0x200 != 0 {
                                        DICTID as i32
                                    } else {
                                        TYPE as i32
                                    }) as u32;
                                }
                                INITBITS!(hold, bits);
                            }
                            break;
                        }
                        1 => {
                            while bits < (16i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v5: *mut u8 = next;
                                next = unsafe { __v5.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v5 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            unsafe {
                                (*state).flags = hold as i32;
                            }
                            if (unsafe { (*state).flags }) & 0xff != 8 {
                                unsafe {
                                    (*strm).msg = c"unknown compression method".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            if (unsafe { (*state).flags }) & 0xe000 != 0 {
                                unsafe {
                                    (*strm).msg = c"unknown header flags set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            if !unsafe { (*state).head.is_null() } {
                                unsafe {
                                    (*(*state).head).text = (hold >> 8i32 & 1) as i32;
                                }
                            }
                            if (unsafe { (*state).flags }) & 0x0200 != 0
                                && (unsafe { (*state).wrap }) & 4 != 0 {
                                unsafe {
                                    CRC2!((*state).check, hold, hbuf);
                                }
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = TIME;
                            }
                            // fallthrough
                            __t0 = 2;
                            continue;
                        }
                        2 => {
                            while bits < (32i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v7: *mut u8 = next;
                                next = unsafe { __v7.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v7 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if !unsafe { (*state).head.is_null() } {
                                unsafe {
                                    (*(*state).head).time = hold;
                                }
                            }
                            if (unsafe { (*state).flags }) & 0x0200 != 0
                                && (unsafe { (*state).wrap }) & 4 != 0 {
                                unsafe {
                                    CRC4!((*state).check, hold, hbuf);
                                }
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = OS;
                            }
                            // fallthrough
                            __t0 = 3;
                            continue;
                        }
                        3 => {
                            while bits < (16i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v9: *mut u8 = next;
                                next = unsafe { __v9.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v9 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if !unsafe { (*state).head.is_null() } {
                                unsafe {
                                    (*(*state).head).xflags = (hold & 0xff) as i32;
                                    (*(*state).head).os = (hold >> 8i32) as i32;
                                }
                            }
                            if (unsafe { (*state).flags }) & 0x0200 != 0
                                && (unsafe { (*state).wrap }) & 4 != 0 {
                                unsafe {
                                    CRC2!((*state).check, hold, hbuf);
                                }
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = EXLEN;
                            }
                            // fallthrough
                            __t0 = 4;
                            continue;
                        }
                        4 => {
                            if (unsafe { (*state).flags }) & 0x0400 != 0 {
                                while bits < (16i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v11: *mut u8 = next;
                                    next = unsafe { __v11.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v11 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                unsafe {
                                    (*state).length = hold as u32;
                                }
                                if !unsafe { (*state).head.is_null() } {
                                    unsafe {
                                        (*(*state).head).extra_len = hold as u32;
                                    }
                                }
                                if (unsafe { (*state).flags }) & 0x0200 != 0
                                    && (unsafe { (*state).wrap }) & 4 != 0 {
                                    unsafe {
                                        CRC2!((*state).check, hold, hbuf);
                                    }
                                }
                                INITBITS!(hold, bits);
                            } else {
                                if !unsafe { (*state).head.is_null() } {
                                    unsafe {
                                        (*(*state).head).extra = core::ptr::null_mut::<u8>();
                                    }
                                }
                            }
                            unsafe {
                                (*state).mode = EXTRA;
                            }
                            // fallthrough
                            __t0 = 5;
                            continue;
                        }
                        5 => {
                            if (unsafe { (*state).flags }) & 0x0400 != 0 {
                                copy = unsafe { (*state).length };
                                if copy > have {
                                    copy = have;
                                }
                                if copy != 0 {
                                    let __v13: bool = if !unsafe { (*state).head.is_null() }
                                        && !unsafe { (*(*state).head).extra.is_null() } {
                                        let __v14: u32 = unsafe {
                                            (*(*state).head).extra_len.wrapping_sub((*state).length)
                                        };
                                        len = __v14;
                                        __v14 < unsafe { (*(*state).head).extra_max }
                                    } else {
                                        false
                                    };
                                    if __v13 {
                                        #[cfg(any(unix, not(target_arch = "arm")))]
                                        {
                                            unsafe {
                                                core::ptr::copy_nonoverlapping(
                                                    ((next as *const ()) as *const core::ffi::c_void)
                                                        as *const u8,
                                                    (((*(*state).head).extra.add(len as usize) as *mut ())
                                                        as *mut core::ffi::c_void) as *mut u8,
                                                    (((if len.wrapping_add(copy) > (*(*state).head).extra_max {
                                                        (*(*state).head).extra_max.wrapping_sub(len)
                                                    } else {
                                                        copy
                                                    }) as size_t) as usize) as usize,
                                                )
                                            };
                                        }
                                        #[cfg(all(target_arch = "arm", windows))]
                                        {
                                            unsafe {
                                                core::ptr::copy_nonoverlapping(
                                                    (next as *const ()) as *const u8,
                                                    ((*(*state).head).extra.add(len as usize) as *mut ())
                                                        as *mut u8,
                                                    ((if len.wrapping_add(copy) > (*(*state).head).extra_max {
                                                        (*(*state).head).extra_max.wrapping_sub(len)
                                                    } else {
                                                        copy
                                                    }) as size_t) as usize,
                                                )
                                            };
                                        }
                                    }
                                    if (unsafe { (*state).flags }) & 0x0200 != 0
                                        && (unsafe { (*state).wrap }) & 4 != 0 {
                                        unsafe {
                                            (*state).check = crc32(
                                                (*state).check,
                                                next as *const u8,
                                                copy,
                                            );
                                        }
                                    }
                                    have = have.wrapping_sub(copy);
                                    next = unsafe { next.add(copy as usize) };
                                    unsafe {
                                        (*state).length = (*state).length.wrapping_sub(copy);
                                    }
                                }
                                if (unsafe { (*state).length }) != 0 {
                                    break '__slate_break_0;
                                }
                            }
                            unsafe {
                                (*state).length = 0;
                                (*state).mode = NAME;
                            }
                            // fallthrough
                            __t0 = 6;
                            continue;
                        }
                        6 => {
                            if (unsafe { (*state).flags }) & 0x0800 != 0 {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                copy = 0;
                                loop {
                                    let __v15: u32 = copy;
                                    copy = __v15.wrapping_add(1);
                                    len = unsafe { *next.add(__v15 as usize) as u32 };
                                    if !unsafe { (*state).head.is_null() }
                                        && !unsafe { (*(*state).head).name.is_null() }
                                        && unsafe { (*state).length < (*(*state).head).name_max } {
                                        let __v16: *mut u8 = unsafe { (*(*state).head).name };
                                        let __v17: *mut inflate_state = state;
                                        let __v18: u32 = unsafe { (*__v17).length };
                                        unsafe {
                                            (*__v17).length = __v18.wrapping_add(1);
                                            *__v16.add(__v18 as usize) = len as u8;
                                        }
                                    }
                                    if !(len != 0 && copy < have) {
                                        break;
                                    }
                                }
                                if (unsafe { (*state).flags }) & 0x0200 != 0
                                    && (unsafe { (*state).wrap }) & 4 != 0 {
                                    unsafe {
                                        (*state).check = crc32(
                                            (*state).check,
                                            next as *const u8,
                                            copy,
                                        );
                                    }
                                }
                                have = have.wrapping_sub(copy);
                                next = unsafe { next.add(copy as usize) };
                                if len != 0 {
                                    break '__slate_break_0;
                                }
                            } else {
                                if !unsafe { (*state).head.is_null() } {
                                    unsafe {
                                        (*(*state).head).name = core::ptr::null_mut::<u8>();
                                    }
                                }
                            }
                            unsafe {
                                (*state).length = 0;
                                (*state).mode = COMMENT;
                            }
                            // fallthrough
                            __t0 = 7;
                            continue;
                        }
                        7 => {
                            if (unsafe { (*state).flags }) & 0x1000 != 0 {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                copy = 0;
                                loop {
                                    let __v20: u32 = copy;
                                    copy = __v20.wrapping_add(1);
                                    len = unsafe { *next.add(__v20 as usize) as u32 };
                                    if !unsafe { (*state).head.is_null() }
                                        && !unsafe { (*(*state).head).comment.is_null() }
                                        && unsafe { (*state).length < (*(*state).head).comm_max } {
                                        let __v21: *mut u8 = unsafe { (*(*state).head).comment };
                                        let __v22: *mut inflate_state = state;
                                        let __v23: u32 = unsafe { (*__v22).length };
                                        unsafe {
                                            (*__v22).length = __v23.wrapping_add(1);
                                            *__v21.add(__v23 as usize) = len as u8;
                                        }
                                    }
                                    if !(len != 0 && copy < have) {
                                        break;
                                    }
                                }
                                if (unsafe { (*state).flags }) & 0x0200 != 0
                                    && (unsafe { (*state).wrap }) & 4 != 0 {
                                    unsafe {
                                        (*state).check = crc32(
                                            (*state).check,
                                            next as *const u8,
                                            copy,
                                        );
                                    }
                                }
                                have = have.wrapping_sub(copy);
                                next = unsafe { next.add(copy as usize) };
                                if len != 0 {
                                    break '__slate_break_0;
                                }
                            } else {
                                if !unsafe { (*state).head.is_null() } {
                                    unsafe {
                                        (*(*state).head).comment = core::ptr::null_mut::<u8>();
                                    }
                                }
                            }
                            unsafe {
                                (*state).mode = HCRC;
                            }
                            // fallthrough
                            __t0 = 8;
                            continue;
                        }
                        8 => {
                            if (unsafe { (*state).flags }) & 0x0200 != 0 {
                                while bits < (16i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v25: *mut u8 = next;
                                    next = unsafe { __v25.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v25 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                if (unsafe { (*state).wrap }) & 4 != 0
                                    && hold != (unsafe { (*state).check }) & 0xffff {
                                    unsafe {
                                        (*strm).msg = c"header crc mismatch".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                INITBITS!(hold, bits);
                            }
                            if !unsafe { (*state).head.is_null() } {
                                unsafe {
                                    (*(*state).head).hcrc = (*state).flags >> 9i32 & 1;
                                    (*(*state).head).done = 1;
                                }
                            }
                            let __v27: c_ulong = unsafe {
                                crc32(0 as c_ulong, core::ptr::null::<u8>(), 0u32)
                            };
                            unsafe {
                                (*state).check = __v27;
                                (*strm).adler = __v27;
                                (*state).mode = TYPE;
                            }
                            break;
                        }
                        9 => {
                            while bits < (32i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v28: *mut u8 = next;
                                next = unsafe { __v28.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v28 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            let __v30: c_ulong = ZSWAP32!(hold);
                            unsafe {
                                (*state).check = __v30;
                                (*strm).adler = __v30;
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = DICT;
                            }
                            // fallthrough
                            __t0 = 10;
                            continue;
                        }
                        10 => {
                            if (unsafe { (*state).havedict }) == 0 {
                                RESTORE!(strm, put, left, next, have, state, hold, bits);
                                return 2;
                            }
                            let __v31: c_ulong = unsafe {
                                adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32)
                            };
                            unsafe {
                                (*state).check = __v31;
                                (*strm).adler = __v31;
                                (*state).mode = TYPE;
                            }
                            // fallthrough
                            __t0 = 11;
                            continue;
                        }
                        11 => {
                            if flush == 5 || flush == 6 {
                                break '__slate_break_0;
                            }
                            // fallthrough
                            __t0 = 12;
                            continue;
                        }
                        12 => {
                            if (unsafe { (*state).last }) != 0 {
                                BYTEBITS!(hold, bits);
                                unsafe {
                                    (*state).mode = CHECK;
                                }
                                break;
                            }
                            while bits < (3i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v32: *mut u8 = next;
                                next = unsafe { __v32.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v32 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            unsafe {
                                (*state).last = BITS!(1i32, hold) as i32;
                            }
                            DROPBITS!(1i32, hold, bits);
                            match BITS!(2i32, hold) {
                                0 => {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     stored block%s\n".as_ptr() as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    } // stored block
                                    unsafe {
                                        (*state).mode = STORED;
                                    }
                                }
                                1 => {
                                    unsafe { inflate_fixed(state) }; // fixed block
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     fixed codes block%s\n".as_ptr()
                                                as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    }
                                    unsafe {
                                        (*state).mode = LEN_;
                                    } // decode codes
                                    if flush == 6 {
                                        DROPBITS!(2i32, hold, bits);
                                        break '__slate_break_0;
                                    }
                                }
                                2 => {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     dynamic codes block%s\n".as_ptr()
                                                as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    } // dynamic block
                                    unsafe {
                                        (*state).mode = TABLE;
                                    }
                                }
                                _ => {
                                    unsafe {
                                        (*strm).msg = c"invalid block type".as_ptr() as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                }
                            }
                            DROPBITS!(2i32, hold, bits);
                            break;
                        }
                        13 => {
                            BYTEBITS!(hold, bits); // go to byte boundary
                            while bits < (32i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v35: *mut u8 = next;
                                next = unsafe { __v35.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v35 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if hold & 0xffff != hold >> 16i32 ^ 0xffff {
                                unsafe {
                                    (*strm).msg = c"invalid stored block lengths".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).length = (hold as u32) & 0xffff;
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       stored length %u\n".as_ptr()
                                            as *mut c_char,
                                        (*state).length
                                    );
                                }
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = COPY_;
                            }
                            if flush == 6 {
                                break '__slate_break_0;
                            }
                            // fallthrough
                            __t0 = 14;
                            continue;
                        }
                        14 => {
                            unsafe {
                                (*state).mode = COPY;
                            }
                            // fallthrough
                            __t0 = 15;
                            continue;
                        }
                        15 => {
                            copy = unsafe { (*state).length };
                            if copy != 0 {
                                if copy > have {
                                    copy = have;
                                }
                                if copy > left {
                                    copy = left;
                                }
                                if copy == 0 {
                                    break '__slate_break_0;
                                }
                                #[cfg(any(unix, not(target_arch = "arm")))]
                                {
                                    unsafe {
                                        core::ptr::copy_nonoverlapping(
                                            ((next as *const ()) as *const core::ffi::c_void)
                                                as *const u8,
                                            ((put as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                                            ((copy as size_t) as usize) as usize,
                                        )
                                    };
                                }
                                #[cfg(all(target_arch = "arm", windows))]
                                {
                                    unsafe {
                                        core::ptr::copy_nonoverlapping(
                                            (next as *const ()) as *const u8,
                                            (put as *mut ()) as *mut u8,
                                            (copy as size_t) as usize,
                                        )
                                    };
                                }
                                have = have.wrapping_sub(copy);
                                next = unsafe { next.add(copy as usize) };
                                left = left.wrapping_sub(copy);
                                put = unsafe { put.add(copy as usize) };
                                unsafe {
                                    (*state).length = (*state).length.wrapping_sub(copy);
                                }
                            } else {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       stored end\n".as_ptr() as *mut c_char
                                    );
                                }
                                unsafe {
                                    (*state).mode = TYPE;
                                }
                            }
                            break;
                        }
                        16 => {
                            while bits < (14i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v37: *mut u8 = next;
                                next = unsafe { __v37.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v37 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            unsafe {
                                (*state).nlen = BITS!(5i32, hold).wrapping_add(257);
                            }
                            DROPBITS!(5i32, hold, bits);
                            unsafe {
                                (*state).ndist = BITS!(5i32, hold).wrapping_add(1);
                            }
                            DROPBITS!(5i32, hold, bits);
                            unsafe {
                                (*state).ncode = BITS!(4i32, hold).wrapping_add(4);
                            }
                            DROPBITS!(4i32, hold, bits);
                            #[cfg(not(feature = "pkzip-bug"))]
                            {
                                if (unsafe { (*state).nlen }) > 286
                                    || (unsafe { (*state).ndist }) > 30 {
                                    unsafe {
                                        (*strm).msg = c"too many length or distance symbols"
                                            .as_ptr() as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       table sizes ok\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).have = 0;
                                (*state).mode = LENLENS;
                            }
                            // fallthrough
                            __t0 = 17;
                            continue;
                        }
                        17 => {
                            while unsafe { (*state).have < (*state).ncode } {
                                while bits < (3i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v39: *mut u8 = next;
                                    next = unsafe { __v39.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v39 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                let __v41: *mut inflate_state = state;
                                let __v42: u32 = unsafe { (*__v41).have };
                                unsafe {
                                    (*__v41).have = __v42.wrapping_add(1);
                                    *(*state).lens
                                        .as_mut_ptr()
                                        .offset((order.0[__v42 as usize] as i32) as isize) = BITS!(
                                        3i32,
                                        hold
                                    ) as u16;
                                }
                                DROPBITS!(3i32, hold, bits);
                            }
                            while (unsafe { (*state).have }) < 19 {
                                let __v44: *mut inflate_state = state;
                                let __v45: u32 = unsafe { (*__v44).have };
                                unsafe {
                                    (*__v44).have = __v45.wrapping_add(1);
                                    *(*state).lens
                                        .as_mut_ptr()
                                        .offset((order.0[__v45 as usize] as i32) as isize) = 0;
                                }
                            }
                            unsafe {
                                (*state).next = (*state).codes.as_mut_ptr();
                            }
                            let __v47: *const __SlateRecord_inftrees_h_24 = unsafe {
                                (*state).next as *const __SlateRecord_inftrees_h_24
                            };
                            unsafe {
                                (*state).distcode = __v47;
                                (*state).lencode = __v47;
                                (*state).lenbits = 7;
                            }
                            ret = unsafe {
                                inflate_table(
                                    CODES,
                                    (*state).lens.as_mut_ptr(),
                                    19u32,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).lenbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid code lengths set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       code lengths ok\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).have = 0;
                                (*state).mode = CODELENS;
                            }
                            // fallthrough
                            __t0 = 18;
                            continue;
                        }
                        18 => {
                            while unsafe {
                                (*state).have < (*state).nlen.wrapping_add((*state).ndist)
                            } {
                                loop {
                                    here = unsafe {
                                        *(*state).lencode
                                            .add(BITS!((*state).lenbits, hold) as usize)
                                    };
                                    if (here.bits as u32) <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v49: *mut u8 = next;
                                    next = unsafe { __v49.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v49 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                if (here.val as i32) < 16 {
                                    DROPBITS__2!(here.bits, hold, bits);
                                    let __v50: *mut inflate_state = state;
                                    let __v51: u32 = unsafe { (*__v50).have };
                                    unsafe {
                                        (*__v50).have = __v51.wrapping_add(1);
                                        *(*state).lens.as_mut_ptr().add(__v51 as usize) = here.val;
                                    }
                                } else {
                                    if (here.val as i32) == 16 {
                                        while bits < (((here.bits as i32) + 2) as u32) {
                                            if have == 0 {
                                                break '__slate_break_0;
                                            }
                                            have = have.wrapping_sub(1);
                                            let __v52: *mut u8 = next;
                                            next = unsafe { __v52.add(1) };
                                            hold = hold
                                                .wrapping_add((unsafe { *__v52 as c_ulong }) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                        DROPBITS__2!(here.bits, hold, bits);
                                        if (unsafe { (*state).have }) == 0 {
                                            unsafe {
                                                (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                    as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                            break;
                                        }
                                        len = unsafe {
                                            *(*state).lens
                                                .as_mut_ptr()
                                                .add((*state).have.wrapping_sub(1) as usize) as u32
                                        };
                                        copy = 3u32.wrapping_add(BITS!(2i32, hold));
                                        DROPBITS!(2i32, hold, bits);
                                    } else {
                                        if (here.val as i32) == 17 {
                                            while bits < (((here.bits as i32) + 3) as u32) {
                                                if have == 0 {
                                                    break '__slate_break_0;
                                                }
                                                have = have.wrapping_sub(1);
                                                let __v55: *mut u8 = next;
                                                next = unsafe { __v55.add(1) };
                                                hold = hold
                                                    .wrapping_add((unsafe { *__v55 as c_ulong }) << bits);
                                                bits = bits.wrapping_add(8);
                                            }
                                            DROPBITS__2!(here.bits, hold, bits);
                                            len = 0;
                                            copy = 3u32.wrapping_add(BITS!(3i32, hold));
                                            DROPBITS!(3i32, hold, bits);
                                        } else {
                                            while bits < (((here.bits as i32) + 7) as u32) {
                                                if have == 0 {
                                                    break '__slate_break_0;
                                                }
                                                have = have.wrapping_sub(1);
                                                let __v57: *mut u8 = next;
                                                next = unsafe { __v57.add(1) };
                                                hold = hold
                                                    .wrapping_add((unsafe { *__v57 as c_ulong }) << bits);
                                                bits = bits.wrapping_add(8);
                                            }
                                            DROPBITS__2!(here.bits, hold, bits);
                                            len = 0;
                                            copy = 11u32.wrapping_add(BITS!(7i32, hold));
                                            DROPBITS!(7i32, hold, bits);
                                        }
                                    }
                                    if unsafe {
                                        (*state).have.wrapping_add(copy)
                                            > (*state).nlen.wrapping_add((*state).ndist)
                                    } {
                                        unsafe {
                                            (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                        break;
                                    }
                                    loop {
                                        let __v61: u32 = copy;
                                        copy = __v61.wrapping_sub(1);
                                        if __v61 == 0 {
                                            break;
                                        }
                                        let __v59: *mut inflate_state = state;
                                        let __v60: u32 = unsafe { (*__v59).have };
                                        unsafe {
                                            (*__v59).have = __v60.wrapping_add(1);
                                            *(*state).lens.as_mut_ptr().add(__v60 as usize) = len
                                                as u16;
                                        }
                                    }
                                }
                            }
                            // handle error breaks in while
                            if (unsafe { (*state).mode }) == BAD {
                                break;
                            }
                            // check for end-of-block code (better have one)
                            if (unsafe { *(*state).lens.as_mut_ptr().add(256) as i32 })
                                == 0 {
                                unsafe {
                                    (*strm).msg = c"invalid code -- missing end-of-block"
                                        .as_ptr() as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            // build code tables -- note: do not change the lenbits or distbits
                            // values here (9 and 6) without reading the comments in inftrees.h
                            // concerning the ENOUGH constants, which depend on those values
                            unsafe {
                                (*state).next = (*state).codes.as_mut_ptr();
                                (*state).lencode = (*state).next
                                    as *const __SlateRecord_inftrees_h_24;
                                (*state).lenbits = 9;
                            }
                            ret = unsafe {
                                inflate_table(
                                    LENS,
                                    (*state).lens.as_mut_ptr(),
                                    (*state).nlen,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).lenbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid literal/lengths set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).distcode = (*state).next
                                    as *const __SlateRecord_inftrees_h_24;
                                (*state).distbits = 6;
                            }
                            ret = unsafe {
                                inflate_table(
                                    DISTS,
                                    (*state).lens.as_mut_ptr().add((*state).nlen as usize),
                                    (*state).ndist,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).distbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid distances set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       codes ok\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).mode = LEN_;
                            }
                            if flush == 6 {
                                break '__slate_break_0;
                            }
                            // fallthrough
                            __t0 = 19;
                            continue;
                        }
                        19 => {
                            unsafe {
                                (*state).mode = LEN;
                            }
                            // fallthrough
                            __t0 = 20;
                            continue;
                        }
                        20 => {
                            if have >= 6 && left >= 258 {
                                RESTORE!(strm, put, left, next, have, state, hold, bits);
                                unsafe { inflate_fast(strm, out) };
                                LOAD!(put, strm, left, next, have, hold, state, bits);
                                if (unsafe { (*state).mode }) == TYPE {
                                    unsafe {
                                        (*state).back = -1;
                                    }
                                }
                                break;
                            }
                            unsafe {
                                (*state).back = 0;
                            }
                            loop {
                                here = unsafe {
                                    *(*state).lencode
                                        .add(BITS!((*state).lenbits, hold) as usize)
                                };
                                if (here.bits as u32) <= bits {
                                    break;
                                }
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v64: *mut u8 = next;
                                next = unsafe { __v64.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v64 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if here.op != 0 && (here.op as i32) & 0xf0 == 0 {
                                last = here;
                                loop {
                                    here = unsafe {
                                        *(*state).lencode
                                            .add(
                                                ((last.val as i32) as u32)
                                                    .wrapping_add(
                                                        BITS!((last.bits as i32) + (last.op as i32), hold)
                                                            >> (last.bits as i32),
                                                    ) as usize,
                                            )
                                    };
                                    if (((last.bits as i32) + (here.bits as i32)) as u32)
                                        <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v66: *mut u8 = next;
                                    next = unsafe { __v66.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v66 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                DROPBITS__2!(last.bits, hold, bits);
                                unsafe {
                                    (*state).back += last.bits as i32;
                                }
                            }
                            DROPBITS__2!(here.bits, hold, bits);
                            unsafe {
                                (*state).back += here.bits as i32;
                                (*state).length = here.val as u32;
                            }
                            if (here.op as i32) == 0 {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        if (here.val as i32) >= 0x20 && (here.val as i32) < 0x7f {
                                            c"inflate:         literal '%c'\n".as_ptr() as *mut c_char
                                        } else {
                                            c"inflate:         literal 0x%02x\n".as_ptr() as *mut c_char
                                        },
                                        here.val as i32
                                    );
                                }
                                unsafe {
                                    (*state).mode = LIT;
                                }
                                break;
                            }
                            if (here.op as i32) & 32 != 0 {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         end of block\n".as_ptr() as *mut c_char
                                    );
                                }
                                unsafe {
                                    (*state).back = -1;
                                    (*state).mode = TYPE;
                                }
                                break;
                            }
                            if (here.op as i32) & 64 != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid literal/length code".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).extra = (here.op as u32) & 15;
                                (*state).mode = LENEXT;
                            }
                            // fallthrough
                            __t0 = 21;
                            continue;
                        }
                        21 => {
                            if (unsafe { (*state).extra }) != 0 {
                                while bits < unsafe { (*state).extra } {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v67: *mut u8 = next;
                                    next = unsafe { __v67.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v67 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                unsafe {
                                    (*state).length = (*state).length
                                        .wrapping_add(BITS!((*state).extra, hold));
                                    DROPBITS!((*state).extra, hold, bits);
                                    (*state).back = ((*state).back as u32)
                                        .wrapping_add((*state).extra) as i32;
                                }
                            }
                            unsafe {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         length %u\n".as_ptr() as *mut c_char,
                                        (*state).length
                                    );
                                }
                                (*state).was = (*state).length;
                                (*state).mode = DIST;
                            }
                            // fallthrough
                            __t0 = 22;
                            continue;
                        }
                        22 => {
                            loop {
                                here = unsafe {
                                    *(*state).distcode
                                        .add(BITS!((*state).distbits, hold) as usize)
                                };
                                if (here.bits as u32) <= bits {
                                    break;
                                }
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v70: *mut u8 = next;
                                next = unsafe { __v70.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v70 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if (here.op as i32) & 0xf0 == 0 {
                                last = here;
                                loop {
                                    here = unsafe {
                                        *(*state).distcode
                                            .add(
                                                ((last.val as i32) as u32)
                                                    .wrapping_add(
                                                        BITS!((last.bits as i32) + (last.op as i32), hold)
                                                            >> (last.bits as i32),
                                                    ) as usize,
                                            )
                                    };
                                    if (((last.bits as i32) + (here.bits as i32)) as u32)
                                        <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v72: *mut u8 = next;
                                    next = unsafe { __v72.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v72 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                DROPBITS__2!(last.bits, hold, bits);
                                unsafe {
                                    (*state).back += last.bits as i32;
                                }
                            }
                            DROPBITS__2!(here.bits, hold, bits);
                            unsafe {
                                (*state).back += here.bits as i32;
                            }
                            if (here.op as i32) & 64 != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid distance code".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).offset = here.val as u32;
                                (*state).extra = (here.op as u32) & 15;
                                (*state).mode = DISTEXT;
                            }
                            // fallthrough
                            __t0 = 23;
                            continue;
                        }
                        23 => {
                            if (unsafe { (*state).extra }) != 0 {
                                while bits < unsafe { (*state).extra } {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v73: *mut u8 = next;
                                    next = unsafe { __v73.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v73 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                unsafe {
                                    (*state).offset = (*state).offset
                                        .wrapping_add(BITS!((*state).extra, hold));
                                    DROPBITS!((*state).extra, hold, bits);
                                    (*state).back = ((*state).back as u32)
                                        .wrapping_add((*state).extra) as i32;
                                }
                            }
                            #[cfg(feature = "inflate-strict")]
                            {
                                if unsafe { (*state).offset > (*state).dmax } {
                                    unsafe {
                                        (*strm).msg = c"invalid distance too far back".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                            }
                            unsafe {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         distance %u\n".as_ptr() as *mut c_char,
                                        (*state).offset
                                    );
                                }
                                (*state).mode = MATCH;
                            }
                            // fallthrough
                            __t0 = 24;
                            continue;
                        }
                        24 => {
                            if left == 0 {
                                break '__slate_break_0;
                            }
                            copy = out.wrapping_sub(left);
                            if (unsafe { (*state).offset }) > copy {
                                // copy from window
                                copy = unsafe { (*state).offset.wrapping_sub(copy) };
                                if copy > unsafe { (*state).whave } {
                                    if (unsafe { (*state).sane }) != 0 {
                                        unsafe {
                                            (*strm).msg = c"invalid distance too far back".as_ptr()
                                                as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                        #[cfg(not(feature = "inflate-allow-invalid"))]
                                        {
                                            break;
                                        }
                                    } else {
                                        #[cfg(all(feature = "inflate-allow-invalid", feature = "zlib-debug"))]
                                        {
                                            Trace!(
                                                slate_support::stderr(),
                                                c"inflate.c too far\n".as_ptr() as *mut c_char
                                            );
                                        }
                                        #[cfg(feature = "inflate-allow-invalid")]
                                        {
                                            copy = copy.wrapping_sub(unsafe { (*state).whave });
                                            if copy > unsafe { (*state).length } {
                                                copy = unsafe { (*state).length };
                                            }
                                            if copy > left {
                                                copy = left;
                                            }
                                            left = left.wrapping_sub(copy);
                                            unsafe {
                                                (*state).length = (*state).length.wrapping_sub(copy);
                                            }
                                            loop {
                                                let __v75: *mut u8 = put;
                                                put = unsafe { __v75.add(1) };
                                                unsafe {
                                                    *__v75 = 0;
                                                }
                                                let __v77: u32 = copy.wrapping_sub(1);
                                                copy = __v77;
                                                if __v77 == 0 {
                                                    break;
                                                }
                                            }
                                            if (unsafe { (*state).length }) == 0 {
                                                unsafe {
                                                    (*state).mode = LEN;
                                                }
                                            }
                                        }
                                    }
                                    #[cfg(feature = "inflate-allow-invalid")]
                                    {
                                        break;
                                    }
                                }
                                if copy > unsafe { (*state).wnext } {
                                    copy = copy.wrapping_sub(unsafe { (*state).wnext });
                                    from = unsafe {
                                        (*state).window
                                            .add((*state).wsize.wrapping_sub(copy) as usize)
                                    };
                                } else {
                                    from = unsafe {
                                        (*state).window
                                            .add((*state).wnext.wrapping_sub(copy) as usize)
                                    };
                                }
                                if copy > unsafe { (*state).length } {
                                    copy = unsafe { (*state).length };
                                }
                            } else {
                                // copy from output
                                from = unsafe { put.sub((*state).offset as usize) };
                                copy = unsafe { (*state).length };
                            }
                            if copy > left {
                                copy = left;
                            }
                            left = left.wrapping_sub(copy);
                            unsafe {
                                (*state).length = (*state).length.wrapping_sub(copy);
                            }
                            loop {
                                let __v78: *mut u8 = from;
                                from = unsafe { __v78.add(1) };
                                let __v79: *mut u8 = put;
                                put = unsafe { __v79.add(1) };
                                unsafe {
                                    *__v79 = *__v78;
                                }
                                let __v81: u32 = copy.wrapping_sub(1);
                                copy = __v81;
                                if __v81 == 0 {
                                    break;
                                }
                            }
                            if (unsafe { (*state).length }) == 0 {
                                unsafe {
                                    (*state).mode = LEN;
                                }
                            }
                            break;
                        }
                        25 => {
                            if left == 0 {
                                break '__slate_break_0;
                            }
                            let __v82: *mut u8 = put;
                            put = unsafe { __v82.add(1) };
                            unsafe {
                                *__v82 = (*state).length as u8;
                            }
                            left = left.wrapping_sub(1);
                            unsafe {
                                (*state).mode = LEN;
                            }
                            break;
                        }
                        26 => {
                            if (unsafe { (*state).wrap }) != 0 {
                                while bits < (32i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v83: *mut u8 = next;
                                    next = unsafe { __v83.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v83 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                out = out.wrapping_sub(left);
                                unsafe {
                                    (*strm).total_out = (*strm).total_out
                                        .wrapping_add(out as c_ulong);
                                    (*state).total = (*state).total
                                        .wrapping_add(out as c_ulong);
                                }
                                if (unsafe { (*state).wrap }) & 4 != 0 && out != 0 {
                                    let __v85: c_ulong = unsafe {
                                        UPDATE_CHECK!(
                                            (*state).check,
                                            put.sub(out as usize),
                                            out,
                                            state
                                        ) as c_ulong
                                    };
                                    unsafe {
                                        (*state).check = __v85;
                                        (*strm).adler = __v85;
                                    }
                                }
                                out = left;
                                if (unsafe { (*state).wrap }) & 4 != 0
                                    && (if (unsafe { (*state).flags }) != 0 {
                                        hold
                                    } else {
                                        ZSWAP32!(hold)
                                    }) != unsafe { (*state).check } {
                                    unsafe {
                                        (*strm).msg = c"incorrect data check".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                INITBITS!(hold, bits);
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:   check matches trailer\n".as_ptr()
                                            as *mut c_char
                                    );
                                }
                            }
                            unsafe {
                                (*state).mode = LENGTH;
                            }
                            // fallthrough
                            __t0 = 27;
                            continue;
                        }
                        27 => {
                            if (unsafe { (*state).wrap }) != 0
                                && (unsafe { (*state).flags }) != 0 {
                                while bits < (32i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v87: *mut u8 = next;
                                    next = unsafe { __v87.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v87 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                if (unsafe { (*state).wrap }) & 4 != 0
                                    && hold != (unsafe { (*state).total }) & 0xffffffff {
                                    unsafe {
                                        (*strm).msg = c"incorrect length check".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                INITBITS!(hold, bits);
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:   length matches trailer\n".as_ptr()
                                            as *mut c_char
                                    );
                                }
                            }
                            unsafe {
                                (*state).mode = DONE;
                            }
                            // fallthrough
                            __t0 = 28;
                            continue;
                        }
                        28 => {
                            ret = 1;
                            break '__slate_break_0;
                        }
                        29 => {
                            ret = -3;
                            break '__slate_break_0;
                        }
                        30 => {
                            return -4;
                        }
                        31 => {
                            return -2; // fallthrough
                        }
                        _ => {
                            break;
                        }
                    }
                }
                #[cfg(feature = "no-gzip")]
                {
                    match __t1 {
                        0 => {
                            if (unsafe { (*state).wrap }) == 0 {
                                unsafe {
                                    (*state).mode = TYPEDO;
                                }
                            } else {
                                while bits < (16i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v2: *mut u8 = next;
                                    next = unsafe { __v2.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v2 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                if ((BITS!(8i32, hold) << 8i32) as c_ulong)
                                    .wrapping_add(hold >> 8i32) % 31 != 0 {
                                    unsafe {
                                        (*strm).msg = c"incorrect header check".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                if BITS!(4i32, hold) != 8 {
                                    unsafe {
                                        (*strm).msg = c"unknown compression method".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                DROPBITS!(4i32, hold, bits);
                                len = BITS!(4i32, hold).wrapping_add(8);
                                if (unsafe { (*state).wbits }) == 0 {
                                    unsafe {
                                        (*state).wbits = len;
                                    }
                                }
                                if len > 15 || len > unsafe { (*state).wbits } {
                                    unsafe {
                                        (*strm).msg = c"invalid window size".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                unsafe {
                                    (*state).dmax = 1u32 << len;
                                    (*state).flags = 0;
                                } // indicate zlib header
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:   zlib header ok\n".as_ptr() as *mut c_char
                                    );
                                }
                                let __v3: c_ulong = unsafe {
                                    adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32)
                                };
                                unsafe {
                                    (*state).check = __v3;
                                    (*strm).adler = __v3;
                                    (*state).mode = (if hold & 0x200 != 0 {
                                        DICTID as i32
                                    } else {
                                        TYPE as i32
                                    }) as u32;
                                }
                                INITBITS!(hold, bits);
                            }
                            break;
                        }
                        1 => {
                            while bits < (32i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v6: *mut u8 = next;
                                next = unsafe { __v6.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v6 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            let __v8: c_ulong = ZSWAP32!(hold);
                            unsafe {
                                (*state).check = __v8;
                                (*strm).adler = __v8;
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = DICT;
                            }
                            // fallthrough
                            __t1 = 2;
                            continue;
                        }
                        2 => {
                            if (unsafe { (*state).havedict }) == 0 {
                                RESTORE!(strm, put, left, next, have, state, hold, bits);
                                return 2;
                            }
                            let __v10: c_ulong = unsafe {
                                adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32)
                            };
                            unsafe {
                                (*state).check = __v10;
                                (*strm).adler = __v10;
                                (*state).mode = TYPE;
                            }
                            // fallthrough
                            __t1 = 3;
                            continue;
                        }
                        3 => {
                            if flush == 5 || flush == 6 {
                                break '__slate_break_0;
                            }
                            // fallthrough
                            __t1 = 4;
                            continue;
                        }
                        4 => {
                            if (unsafe { (*state).last }) != 0 {
                                BYTEBITS!(hold, bits);
                                unsafe {
                                    (*state).mode = CHECK;
                                }
                                break;
                            }
                            while bits < (3i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v12: *mut u8 = next;
                                next = unsafe { __v12.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v12 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            unsafe {
                                (*state).last = BITS!(1i32, hold) as i32;
                            }
                            DROPBITS!(1i32, hold, bits);
                            match BITS!(2i32, hold) {
                                0 => {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     stored block%s\n".as_ptr() as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    } // stored block
                                    unsafe {
                                        (*state).mode = STORED;
                                    }
                                }
                                1 => {
                                    unsafe { inflate_fixed(state) }; // fixed block
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     fixed codes block%s\n".as_ptr()
                                                as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    }
                                    unsafe {
                                        (*state).mode = LEN_;
                                    } // decode codes
                                    if flush == 6 {
                                        DROPBITS!(2i32, hold, bits);
                                        break '__slate_break_0;
                                    }
                                }
                                2 => {
                                    #[cfg(feature = "zlib-debug")]
                                    {
                                        Tracev!(
                                            slate_support::stderr(),
                                            c"inflate:     dynamic codes block%s\n".as_ptr()
                                                as *mut c_char,
                                            if (unsafe { (*state).last }) != 0 {
                                                c" (last)".as_ptr() as *mut c_char
                                            } else {
                                                c"".as_ptr() as *mut c_char
                                            }
                                        );
                                    } // dynamic block
                                    unsafe {
                                        (*state).mode = TABLE;
                                    }
                                }
                                _ => {
                                    unsafe {
                                        (*strm).msg = c"invalid block type".as_ptr() as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                }
                            }
                            DROPBITS!(2i32, hold, bits);
                            break;
                        }
                        5 => {
                            BYTEBITS!(hold, bits); // go to byte boundary
                            while bits < (32i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v19: *mut u8 = next;
                                next = unsafe { __v19.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v19 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if hold & 0xffff != hold >> 16i32 ^ 0xffff {
                                unsafe {
                                    (*strm).msg = c"invalid stored block lengths".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).length = (hold as u32) & 0xffff;
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       stored length %u\n".as_ptr()
                                            as *mut c_char,
                                        (*state).length
                                    );
                                }
                            }
                            INITBITS!(hold, bits);
                            unsafe {
                                (*state).mode = COPY_;
                            }
                            if flush == 6 {
                                break '__slate_break_0;
                            }
                            // fallthrough
                            __t1 = 6;
                            continue;
                        }
                        6 => {
                            unsafe {
                                (*state).mode = COPY;
                            }
                            // fallthrough
                            __t1 = 7;
                            continue;
                        }
                        7 => {
                            copy = unsafe { (*state).length };
                            if copy != 0 {
                                if copy > have {
                                    copy = have;
                                }
                                if copy > left {
                                    copy = left;
                                }
                                if copy == 0 {
                                    break '__slate_break_0;
                                }
                                #[cfg(any(unix, not(target_arch = "arm")))]
                                {
                                    unsafe {
                                        core::ptr::copy_nonoverlapping(
                                            ((next as *const ()) as *const core::ffi::c_void)
                                                as *const u8,
                                            ((put as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                                            ((copy as size_t) as usize) as usize,
                                        )
                                    };
                                }
                                #[cfg(all(target_arch = "arm", windows))]
                                {
                                    unsafe {
                                        core::ptr::copy_nonoverlapping(
                                            (next as *const ()) as *const u8,
                                            (put as *mut ()) as *mut u8,
                                            (copy as size_t) as usize,
                                        )
                                    };
                                }
                                have = have.wrapping_sub(copy);
                                next = unsafe { next.add(copy as usize) };
                                left = left.wrapping_sub(copy);
                                put = unsafe { put.add(copy as usize) };
                                unsafe {
                                    (*state).length = (*state).length.wrapping_sub(copy);
                                }
                            } else {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:       stored end\n".as_ptr() as *mut c_char
                                    );
                                }
                                unsafe {
                                    (*state).mode = TYPE;
                                }
                            }
                            break;
                        }
                        8 => {
                            while bits < (14i32 as u32) {
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v24: *mut u8 = next;
                                next = unsafe { __v24.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v24 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            unsafe {
                                (*state).nlen = BITS!(5i32, hold).wrapping_add(257);
                            }
                            DROPBITS!(5i32, hold, bits);
                            unsafe {
                                (*state).ndist = BITS!(5i32, hold).wrapping_add(1);
                            }
                            DROPBITS!(5i32, hold, bits);
                            unsafe {
                                (*state).ncode = BITS!(4i32, hold).wrapping_add(4);
                            }
                            DROPBITS!(4i32, hold, bits);
                            #[cfg(not(feature = "pkzip-bug"))]
                            {
                                if (unsafe { (*state).nlen }) > 286
                                    || (unsafe { (*state).ndist }) > 30 {
                                    unsafe {
                                        (*strm).msg = c"too many length or distance symbols"
                                            .as_ptr() as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       table sizes ok\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).have = 0;
                                (*state).mode = LENLENS;
                            }
                            // fallthrough
                            __t1 = 9;
                            continue;
                        }
                        9 => {
                            while unsafe { (*state).have < (*state).ncode } {
                                while bits < (3i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v26: *mut u8 = next;
                                    next = unsafe { __v26.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v26 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                let __v29: *mut inflate_state = state;
                                let __v33: u32 = unsafe { (*__v29).have };
                                unsafe {
                                    (*__v29).have = __v33.wrapping_add(1);
                                    *(*state).lens
                                        .as_mut_ptr()
                                        .offset((order.0[__v33 as usize] as i32) as isize) = BITS!(
                                        3i32,
                                        hold
                                    ) as u16;
                                }
                                DROPBITS!(3i32, hold, bits);
                            }
                            while (unsafe { (*state).have }) < 19 {
                                let __v34: *mut inflate_state = state;
                                let __v36: u32 = unsafe { (*__v34).have };
                                unsafe {
                                    (*__v34).have = __v36.wrapping_add(1);
                                    *(*state).lens
                                        .as_mut_ptr()
                                        .offset((order.0[__v36 as usize] as i32) as isize) = 0;
                                }
                            }
                            unsafe {
                                (*state).next = (*state).codes.as_mut_ptr();
                            }
                            let __v38: *const __SlateRecord_inftrees_h_24 = unsafe {
                                (*state).next as *const __SlateRecord_inftrees_h_24
                            };
                            unsafe {
                                (*state).distcode = __v38;
                                (*state).lencode = __v38;
                                (*state).lenbits = 7;
                            }
                            ret = unsafe {
                                inflate_table(
                                    CODES,
                                    (*state).lens.as_mut_ptr(),
                                    19u32,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).lenbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid code lengths set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       code lengths ok\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).have = 0;
                                (*state).mode = CODELENS;
                            }
                            // fallthrough
                            __t1 = 10;
                            continue;
                        }
                        10 => {
                            while unsafe {
                                (*state).have < (*state).nlen.wrapping_add((*state).ndist)
                            } {
                                loop {
                                    here = unsafe {
                                        *(*state).lencode
                                            .add(BITS!((*state).lenbits, hold) as usize)
                                    };
                                    if (here.bits as u32) <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v40: *mut u8 = next;
                                    next = unsafe { __v40.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v40 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                if (here.val as i32) < 16 {
                                    DROPBITS__2!(here.bits, hold, bits);
                                    let __v43: *mut inflate_state = state;
                                    let __v46: u32 = unsafe { (*__v43).have };
                                    unsafe {
                                        (*__v43).have = __v46.wrapping_add(1);
                                        *(*state).lens.as_mut_ptr().add(__v46 as usize) = here.val;
                                    }
                                } else {
                                    if (here.val as i32) == 16 {
                                        while bits < (((here.bits as i32) + 2) as u32) {
                                            if have == 0 {
                                                break '__slate_break_0;
                                            }
                                            have = have.wrapping_sub(1);
                                            let __v48: *mut u8 = next;
                                            next = unsafe { __v48.add(1) };
                                            hold = hold
                                                .wrapping_add((unsafe { *__v48 as c_ulong }) << bits);
                                            bits = bits.wrapping_add(8);
                                        }
                                        DROPBITS__2!(here.bits, hold, bits);
                                        if (unsafe { (*state).have }) == 0 {
                                            unsafe {
                                                (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                    as *mut c_char;
                                                (*state).mode = BAD;
                                            }
                                            break;
                                        }
                                        len = unsafe {
                                            *(*state).lens
                                                .as_mut_ptr()
                                                .add((*state).have.wrapping_sub(1) as usize) as u32
                                        };
                                        copy = 3u32.wrapping_add(BITS!(2i32, hold));
                                        DROPBITS!(2i32, hold, bits);
                                    } else {
                                        if (here.val as i32) == 17 {
                                            while bits < (((here.bits as i32) + 3) as u32) {
                                                if have == 0 {
                                                    break '__slate_break_0;
                                                }
                                                have = have.wrapping_sub(1);
                                                let __v53: *mut u8 = next;
                                                next = unsafe { __v53.add(1) };
                                                hold = hold
                                                    .wrapping_add((unsafe { *__v53 as c_ulong }) << bits);
                                                bits = bits.wrapping_add(8);
                                            }
                                            DROPBITS__2!(here.bits, hold, bits);
                                            len = 0;
                                            copy = 3u32.wrapping_add(BITS!(3i32, hold));
                                            DROPBITS!(3i32, hold, bits);
                                        } else {
                                            while bits < (((here.bits as i32) + 7) as u32) {
                                                if have == 0 {
                                                    break '__slate_break_0;
                                                }
                                                have = have.wrapping_sub(1);
                                                let __v54: *mut u8 = next;
                                                next = unsafe { __v54.add(1) };
                                                hold = hold
                                                    .wrapping_add((unsafe { *__v54 as c_ulong }) << bits);
                                                bits = bits.wrapping_add(8);
                                            }
                                            DROPBITS__2!(here.bits, hold, bits);
                                            len = 0;
                                            copy = 11u32.wrapping_add(BITS!(7i32, hold));
                                            DROPBITS!(7i32, hold, bits);
                                        }
                                    }
                                    if unsafe {
                                        (*state).have.wrapping_add(copy)
                                            > (*state).nlen.wrapping_add((*state).ndist)
                                    } {
                                        unsafe {
                                            (*strm).msg = c"invalid bit length repeat".as_ptr()
                                                as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                        break;
                                    }
                                    loop {
                                        let __v56: u32 = copy;
                                        copy = __v56.wrapping_sub(1);
                                        if __v56 == 0 {
                                            break;
                                        }
                                        let __v58: *mut inflate_state = state;
                                        let __v62: u32 = unsafe { (*__v58).have };
                                        unsafe {
                                            (*__v58).have = __v62.wrapping_add(1);
                                            *(*state).lens.as_mut_ptr().add(__v62 as usize) = len
                                                as u16;
                                        }
                                    }
                                }
                            }
                            // handle error breaks in while
                            if (unsafe { (*state).mode }) == BAD {
                                break;
                            }
                            // check for end-of-block code (better have one)
                            if (unsafe { *(*state).lens.as_mut_ptr().add(256) as i32 })
                                == 0 {
                                unsafe {
                                    (*strm).msg = c"invalid code -- missing end-of-block"
                                        .as_ptr() as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            // build code tables -- note: do not change the lenbits or distbits
                            // values here (9 and 6) without reading the comments in inftrees.h
                            // concerning the ENOUGH constants, which depend on those values
                            unsafe {
                                (*state).next = (*state).codes.as_mut_ptr();
                                (*state).lencode = (*state).next
                                    as *const __SlateRecord_inftrees_h_24;
                                (*state).lenbits = 9;
                            }
                            ret = unsafe {
                                inflate_table(
                                    LENS,
                                    (*state).lens.as_mut_ptr(),
                                    (*state).nlen,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).lenbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid literal/lengths set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).distcode = (*state).next
                                    as *const __SlateRecord_inftrees_h_24;
                                (*state).distbits = 6;
                            }
                            ret = unsafe {
                                inflate_table(
                                    DISTS,
                                    (*state).lens.as_mut_ptr().add((*state).nlen as usize),
                                    (*state).ndist,
                                    core::ptr::addr_of_mut!((*state).next),
                                    core::ptr::addr_of_mut!((*state).distbits),
                                    (*state).work.as_mut_ptr(),
                                )
                            };
                            if ret != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid distances set".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            #[cfg(feature = "zlib-debug")]
                            {
                                Tracev!(
                                    slate_support::stderr(),
                                    c"inflate:       codes ok\n".as_ptr() as *mut c_char
                                );
                            }
                            unsafe {
                                (*state).mode = LEN_;
                            }
                            if flush == 6 {
                                break '__slate_break_0;
                            }
                            // fallthrough
                            __t1 = 11;
                            continue;
                        }
                        11 => {
                            unsafe {
                                (*state).mode = LEN;
                            }
                            // fallthrough
                            __t1 = 12;
                            continue;
                        }
                        12 => {
                            if have >= 6 && left >= 258 {
                                RESTORE!(strm, put, left, next, have, state, hold, bits);
                                unsafe { inflate_fast(strm, out) };
                                LOAD!(put, strm, left, next, have, hold, state, bits);
                                if (unsafe { (*state).mode }) == TYPE {
                                    unsafe {
                                        (*state).back = -1;
                                    }
                                }
                                break;
                            }
                            unsafe {
                                (*state).back = 0;
                            }
                            loop {
                                here = unsafe {
                                    *(*state).lencode
                                        .add(BITS!((*state).lenbits, hold) as usize)
                                };
                                if (here.bits as u32) <= bits {
                                    break;
                                }
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v63: *mut u8 = next;
                                next = unsafe { __v63.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v63 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if here.op != 0 && (here.op as i32) & 0xf0 == 0 {
                                last = here;
                                loop {
                                    here = unsafe {
                                        *(*state).lencode
                                            .add(
                                                ((last.val as i32) as u32)
                                                    .wrapping_add(
                                                        BITS!((last.bits as i32) + (last.op as i32), hold)
                                                            >> (last.bits as i32),
                                                    ) as usize,
                                            )
                                    };
                                    if (((last.bits as i32) + (here.bits as i32)) as u32)
                                        <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v65: *mut u8 = next;
                                    next = unsafe { __v65.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v65 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                DROPBITS__2!(last.bits, hold, bits);
                                unsafe {
                                    (*state).back += last.bits as i32;
                                }
                            }
                            DROPBITS__2!(here.bits, hold, bits);
                            unsafe {
                                (*state).back += here.bits as i32;
                                (*state).length = here.val as u32;
                            }
                            if (here.op as i32) == 0 {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        if (here.val as i32) >= 0x20 && (here.val as i32) < 0x7f {
                                            c"inflate:         literal '%c'\n".as_ptr() as *mut c_char
                                        } else {
                                            c"inflate:         literal 0x%02x\n".as_ptr() as *mut c_char
                                        },
                                        here.val as i32
                                    );
                                }
                                unsafe {
                                    (*state).mode = LIT;
                                }
                                break;
                            }
                            if (here.op as i32) & 32 != 0 {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         end of block\n".as_ptr() as *mut c_char
                                    );
                                }
                                unsafe {
                                    (*state).back = -1;
                                    (*state).mode = TYPE;
                                }
                                break;
                            }
                            if (here.op as i32) & 64 != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid literal/length code".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).extra = (here.op as u32) & 15;
                                (*state).mode = LENEXT;
                            }
                            // fallthrough
                            __t1 = 13;
                            continue;
                        }
                        13 => {
                            if (unsafe { (*state).extra }) != 0 {
                                while bits < unsafe { (*state).extra } {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v68: *mut u8 = next;
                                    next = unsafe { __v68.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v68 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                unsafe {
                                    (*state).length = (*state).length
                                        .wrapping_add(BITS!((*state).extra, hold));
                                    DROPBITS!((*state).extra, hold, bits);
                                    (*state).back = ((*state).back as u32)
                                        .wrapping_add((*state).extra) as i32;
                                }
                            }
                            unsafe {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         length %u\n".as_ptr() as *mut c_char,
                                        (*state).length
                                    );
                                }
                                (*state).was = (*state).length;
                                (*state).mode = DIST;
                            }
                            // fallthrough
                            __t1 = 14;
                            continue;
                        }
                        14 => {
                            loop {
                                here = unsafe {
                                    *(*state).distcode
                                        .add(BITS!((*state).distbits, hold) as usize)
                                };
                                if (here.bits as u32) <= bits {
                                    break;
                                }
                                if have == 0 {
                                    break '__slate_break_0;
                                }
                                have = have.wrapping_sub(1);
                                let __v69: *mut u8 = next;
                                next = unsafe { __v69.add(1) };
                                hold = hold
                                    .wrapping_add((unsafe { *__v69 as c_ulong }) << bits);
                                bits = bits.wrapping_add(8);
                            }
                            if (here.op as i32) & 0xf0 == 0 {
                                last = here;
                                loop {
                                    here = unsafe {
                                        *(*state).distcode
                                            .add(
                                                ((last.val as i32) as u32)
                                                    .wrapping_add(
                                                        BITS!((last.bits as i32) + (last.op as i32), hold)
                                                            >> (last.bits as i32),
                                                    ) as usize,
                                            )
                                    };
                                    if (((last.bits as i32) + (here.bits as i32)) as u32)
                                        <= bits {
                                        break;
                                    }
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v71: *mut u8 = next;
                                    next = unsafe { __v71.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v71 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                DROPBITS__2!(last.bits, hold, bits);
                                unsafe {
                                    (*state).back += last.bits as i32;
                                }
                            }
                            DROPBITS__2!(here.bits, hold, bits);
                            unsafe {
                                (*state).back += here.bits as i32;
                            }
                            if (here.op as i32) & 64 != 0 {
                                unsafe {
                                    (*strm).msg = c"invalid distance code".as_ptr()
                                        as *mut c_char;
                                    (*state).mode = BAD;
                                }
                                break;
                            }
                            unsafe {
                                (*state).offset = here.val as u32;
                                (*state).extra = (here.op as u32) & 15;
                                (*state).mode = DISTEXT;
                            }
                            // fallthrough
                            __t1 = 15;
                            continue;
                        }
                        15 => {
                            if (unsafe { (*state).extra }) != 0 {
                                while bits < unsafe { (*state).extra } {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v74: *mut u8 = next;
                                    next = unsafe { __v74.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v74 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                unsafe {
                                    (*state).offset = (*state).offset
                                        .wrapping_add(BITS!((*state).extra, hold));
                                    DROPBITS!((*state).extra, hold, bits);
                                    (*state).back = ((*state).back as u32)
                                        .wrapping_add((*state).extra) as i32;
                                }
                            }
                            #[cfg(feature = "inflate-strict")]
                            {
                                if unsafe { (*state).offset > (*state).dmax } {
                                    unsafe {
                                        (*strm).msg = c"invalid distance too far back".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                            }
                            unsafe {
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracevv!(
                                        slate_support::stderr(),
                                        c"inflate:         distance %u\n".as_ptr() as *mut c_char,
                                        (*state).offset
                                    );
                                }
                                (*state).mode = MATCH;
                            }
                            // fallthrough
                            __t1 = 16;
                            continue;
                        }
                        16 => {
                            if left == 0 {
                                break '__slate_break_0;
                            }
                            copy = out.wrapping_sub(left);
                            if (unsafe { (*state).offset }) > copy {
                                // copy from window
                                copy = unsafe { (*state).offset.wrapping_sub(copy) };
                                if copy > unsafe { (*state).whave } {
                                    if (unsafe { (*state).sane }) != 0 {
                                        unsafe {
                                            (*strm).msg = c"invalid distance too far back".as_ptr()
                                                as *mut c_char;
                                            (*state).mode = BAD;
                                        }
                                        #[cfg(not(feature = "inflate-allow-invalid"))]
                                        {
                                            break;
                                        }
                                    } else {
                                        #[cfg(all(feature = "inflate-allow-invalid", feature = "zlib-debug"))]
                                        {
                                            Trace!(
                                                slate_support::stderr(),
                                                c"inflate.c too far\n".as_ptr() as *mut c_char
                                            );
                                        }
                                        #[cfg(feature = "inflate-allow-invalid")]
                                        {
                                            copy = copy.wrapping_sub(unsafe { (*state).whave });
                                            if copy > unsafe { (*state).length } {
                                                copy = unsafe { (*state).length };
                                            }
                                            if copy > left {
                                                copy = left;
                                            }
                                            left = left.wrapping_sub(copy);
                                            unsafe {
                                                (*state).length = (*state).length.wrapping_sub(copy);
                                            }
                                            loop {
                                                let __v76: *mut u8 = put;
                                                put = unsafe { __v76.add(1) };
                                                unsafe {
                                                    *__v76 = 0;
                                                }
                                                let __v80: u32 = copy.wrapping_sub(1);
                                                copy = __v80;
                                                if __v80 == 0 {
                                                    break;
                                                }
                                            }
                                            if (unsafe { (*state).length }) == 0 {
                                                unsafe {
                                                    (*state).mode = LEN;
                                                }
                                            }
                                        }
                                    }
                                    #[cfg(feature = "inflate-allow-invalid")]
                                    {
                                        break;
                                    }
                                }
                                if copy > unsafe { (*state).wnext } {
                                    copy = copy.wrapping_sub(unsafe { (*state).wnext });
                                    from = unsafe {
                                        (*state).window
                                            .add((*state).wsize.wrapping_sub(copy) as usize)
                                    };
                                } else {
                                    from = unsafe {
                                        (*state).window
                                            .add((*state).wnext.wrapping_sub(copy) as usize)
                                    };
                                }
                                if copy > unsafe { (*state).length } {
                                    copy = unsafe { (*state).length };
                                }
                            } else {
                                // copy from output
                                from = unsafe { put.sub((*state).offset as usize) };
                                copy = unsafe { (*state).length };
                            }
                            if copy > left {
                                copy = left;
                            }
                            left = left.wrapping_sub(copy);
                            unsafe {
                                (*state).length = (*state).length.wrapping_sub(copy);
                            }
                            loop {
                                let __v84: *mut u8 = from;
                                from = unsafe { __v84.add(1) };
                                let __v86: *mut u8 = put;
                                put = unsafe { __v86.add(1) };
                                unsafe {
                                    *__v86 = *__v84;
                                }
                                let __v88: u32 = copy.wrapping_sub(1);
                                copy = __v88;
                                if __v88 == 0 {
                                    break;
                                }
                            }
                            if (unsafe { (*state).length }) == 0 {
                                unsafe {
                                    (*state).mode = LEN;
                                }
                            }
                            break;
                        }
                        17 => {
                            if left == 0 {
                                break '__slate_break_0;
                            }
                            let __v89: *mut u8 = put;
                            put = unsafe { __v89.add(1) };
                            unsafe {
                                *__v89 = (*state).length as u8;
                            }
                            left = left.wrapping_sub(1);
                            unsafe {
                                (*state).mode = LEN;
                            }
                            break;
                        }
                        18 => {
                            if (unsafe { (*state).wrap }) != 0 {
                                while bits < (32i32 as u32) {
                                    if have == 0 {
                                        break '__slate_break_0;
                                    }
                                    have = have.wrapping_sub(1);
                                    let __v91: *mut u8 = next;
                                    next = unsafe { __v91.add(1) };
                                    hold = hold
                                        .wrapping_add((unsafe { *__v91 as c_ulong }) << bits);
                                    bits = bits.wrapping_add(8);
                                }
                                out = out.wrapping_sub(left);
                                unsafe {
                                    (*strm).total_out = (*strm).total_out
                                        .wrapping_add(out as c_ulong);
                                    (*state).total = (*state).total
                                        .wrapping_add(out as c_ulong);
                                }
                                if (unsafe { (*state).wrap }) & 4 != 0 && out != 0 {
                                    let __v92: c_ulong = unsafe {
                                        UPDATE_CHECK__2!((*state).check, put.sub(out as usize), out)
                                    };
                                    unsafe {
                                        (*state).check = __v92;
                                        (*strm).adler = __v92;
                                    }
                                }
                                out = left;
                                if (unsafe { (*state).wrap }) & 4 != 0
                                    && ZSWAP32!(hold) != unsafe { (*state).check } {
                                    unsafe {
                                        (*strm).msg = c"incorrect data check".as_ptr()
                                            as *mut c_char;
                                        (*state).mode = BAD;
                                    }
                                    break;
                                }
                                INITBITS!(hold, bits);
                                #[cfg(feature = "zlib-debug")]
                                {
                                    Tracev!(
                                        slate_support::stderr(),
                                        c"inflate:   check matches trailer\n".as_ptr()
                                            as *mut c_char
                                    );
                                }
                            }
                            unsafe {
                                (*state).mode = DONE;
                            }
                            // fallthrough
                            __t1 = 19;
                            continue;
                        }
                        19 => {
                            ret = 1;
                            break '__slate_break_0;
                        }
                        20 => {
                            ret = -3;
                            break '__slate_break_0;
                        }
                        21 => {
                            return -4;
                        }
                        22 => {
                            return -2; // fallthrough
                        }
                        _ => {
                            break;
                        }
                    }
                }
            }
        }
        // Return from inflate(), updating the total counts and the check value.
        // If there was no progress during the inflate() call, return a buffer
        // error.  Call updatewindow() to create and/or update the window state.
        // Note: a memory error from inflate() is non-recoverable.
    }
    RESTORE!(strm, put, left, next, have, state, hold, bits);
    if (unsafe { (*state).wsize }) != 0
        || out != unsafe { (*strm).avail_out } && (unsafe { (*state).mode }) < BAD
            && ((unsafe { (*state).mode }) < CHECK || flush != 4) {
        if updatewindow(
            strm,
            unsafe { (*strm).next_out as *const u8 },
            out.wrapping_sub(unsafe { (*strm).avail_out }),
        ) != 0 {
            unsafe {
                (*state).mode = MEM;
            }
            return -4;
        }
    }
    r#in = r#in.wrapping_sub(unsafe { (*strm).avail_in });
    out = out.wrapping_sub(unsafe { (*strm).avail_out });
    unsafe {
        (*strm).total_in = (*strm).total_in.wrapping_add(r#in as c_ulong);
        (*strm).total_out = (*strm).total_out.wrapping_add(out as c_ulong);
        (*state).total = (*state).total.wrapping_add(out as c_ulong);
    }
    if (unsafe { (*state).wrap }) & 4 != 0 && out != 0 {
        #[cfg(not(feature = "no-gzip"))]
        let __v90: c_ulong = unsafe {
            UPDATE_CHECK!((*state).check, (*strm).next_out.sub(out as usize), out, state)
                as c_ulong
        };
        #[cfg(feature = "no-gzip")]
        let __v90: c_ulong = unsafe {
            UPDATE_CHECK__2!((*state).check, (*strm).next_out.sub(out as usize), out)
        };
        unsafe {
            (*state).check = __v90;
            (*strm).adler = __v90;
        }
    }
    unsafe {
        (*strm).data_type = ((*state).bits as i32)
            + if (*state).last != 0 { 64 } else { 0 }
            + if (*state).mode == TYPE { 128 } else { 0 }
            + if (*state).mode == LEN_ || (*state).mode == COPY_ { 256 } else { 0 };
    }
    if (r#in == 0 && out == 0 || flush == 4) && ret == 0 {
        ret = -5;
    }
    ret
}

static order: __SlateAlignLargeArray<[u16; 19]> = __SlateAlignLargeArray(
    [
        16u16, 17u16, 18u16, 0u16, 8u16, 7u16, 9u16, 6u16, 10u16, 5u16, 11u16, 4u16,
        12u16, 3u16, 13u16, 2u16, 14u16, 1u16, 15u16,
    ],
);

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateEnd(strm: *mut z_stream_s) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if !unsafe { (*state).window.is_null() } {
        unsafe {
            ZFREE!(strm, (*state).window);
        }
    }
    unsafe {
        ZFREE!(strm, (*strm).state);
        (*strm).state = core::ptr::null_mut::<internal_state>();
    }
    Tracev!(slate_support::stderr(), c"inflate: end\n".as_ptr() as *mut c_char);
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateGetDictionary(
    strm: *mut z_stream_s,
    dictionary: *mut u8,
    dictLength: *mut u32,
) -> i32 {
    // check state
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    // copy dictionary
    if (unsafe { (*state).whave }) != 0 && !dictionary.is_null() {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (((*state).window.add((*state).wnext as usize) as *const ())
                        as *const core::ffi::c_void) as *const u8,
                    ((dictionary as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                    (((*state).whave.wrapping_sub((*state).wnext) as size_t) as usize)
                        as usize,
                )
            };
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (((*state).window as *const ()) as *const core::ffi::c_void)
                        as *const u8,
                    ((dictionary
                        .add((*state).whave as usize)
                        .sub((*state).wnext as usize) as *mut ())
                        as *mut core::ffi::c_void) as *mut u8,
                    (((*state).wnext as size_t) as usize) as usize,
                )
            };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((*state).window.add((*state).wnext as usize) as *const ())
                        as *const u8,
                    (dictionary as *mut ()) as *mut u8,
                    ((*state).whave.wrapping_sub((*state).wnext) as size_t) as usize,
                )
            };
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((*state).window as *const ()) as *const u8,
                    (dictionary.add((*state).whave as usize).sub((*state).wnext as usize)
                        as *mut ()) as *mut u8,
                    ((*state).wnext as size_t) as usize,
                )
            };
        }
    }
    if !dictLength.is_null() {
        unsafe {
            *dictLength = (*state).whave;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateSetDictionary(
    strm: *mut z_stream_s,
    dictionary: *const u8,
    dictLength: u32,
) -> i32 {
    let mut dictid: c_ulong = 0;
    // check state
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if (unsafe { (*state).wrap }) != 0 && (unsafe { (*state).mode }) != DICT {
        return -2;
    }
    // check for correct dictionary identifier
    if (unsafe { (*state).mode }) == DICT {
        dictid = unsafe { adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32) };
        dictid = unsafe { adler32(dictid, dictionary, dictLength) };
        if dictid != unsafe { (*state).check } {
            return -3;
        }
    }
    // copy dictionary to window using updatewindow(), which will amend the
    // existing dictionary if appropriate
    let ret: i32 = updatewindow(
        strm,
        unsafe { dictionary.add(dictLength as usize) },
        dictLength,
    );
    if ret != 0 {
        unsafe {
            (*state).mode = MEM;
        }
        return -4;
    }
    unsafe {
        (*state).havedict = 1;
    }
    Tracev!(
        slate_support::stderr(),
        c"inflate:   dictionary set\n".as_ptr() as *mut c_char
    );
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateGetHeader(
    strm: *mut z_stream_s,
    head: *mut gz_header_s,
) -> i32 {
    // check state
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if (unsafe { (*state).wrap }) & 2 == 0 {
        return -2;
    }
    // save header structure
    unsafe {
        (*state).head = head;
        (*head).done = 0;
    }
    0
}

/// Search buf[0..len-1] for the pattern: 0, 0, 0xff, 0xff.  Return when found
/// or when out of input.  When called, *have is the number of pattern bytes
/// found in order so far, in 0..3.  On return *have is updated to the new
/// state.  If on return *have equals four, then the pattern was found and the
/// return value is how many bytes were read including the last byte of the
/// pattern.  If *have is less than four, then the pattern has not been found
/// yet and the return value is len.  In the latter case, syncsearch() can be
/// called again with more data and the *have state.  *have is initialized to
/// zero for the first call.
fn syncsearch(have: *mut u32, buf: *const u8, len: u32) -> u32 {
    let mut got: u32 = unsafe { *have };
    let mut next: u32 = 0;
    while next < len && got < 4 {
        if (unsafe { *buf.add(next as usize) as i32 })
            == if got < 2 { 0 } else { 0xff } {
            got = got.wrapping_add(1);
        } else {
            if (unsafe { *buf.add(next as usize) }) != 0 {
                got = 0;
            } else {
                got = 4u32.wrapping_sub(got);
            }
        }
        next = next.wrapping_add(1);
    }
    unsafe {
        *have = got;
    }
    next
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateSync(strm: *mut z_stream_s) -> i32 {
    let mut len: u32 = 0; // number of bytes to look at or looked at
    // temporary to save header status
    // temporary to save total_in and total_out
    let mut buf: [u8; 4] = [0u8; 4]; // to restore bit buffer to byte string
    // check parameters
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if (unsafe { (*strm).avail_in }) == 0 && (unsafe { (*state).bits }) < 8 {
        return -5;
    }
    // if first time, start search in bit buffer
    if (unsafe { (*state).mode }) != SYNC {
        unsafe {
            (*state).mode = SYNC;
            (*state).hold >>= (*state).bits & 7;
            (*state).bits = (*state).bits.wrapping_sub((*state).bits & 7);
        }
        len = 0;
        while (unsafe { (*state).bits }) >= 8 {
            let __v0: u32 = len;
            len = __v0.wrapping_add(1);
            buf[__v0 as usize] = unsafe { (*state).hold as u8 };
            unsafe {
                (*state).hold >>= 8i32;
                (*state).bits = (*state).bits.wrapping_sub(8);
            }
        }
        unsafe {
            (*state).have = 0;
        }
        syncsearch(
            unsafe { core::ptr::addr_of_mut!((*state).have) },
            buf.as_mut_ptr() as *const u8,
            len,
        );
    }
    // search available input
    len = unsafe {
        syncsearch(
            core::ptr::addr_of_mut!((*state).have),
            (*strm).next_in as *const u8,
            (*strm).avail_in,
        )
    };
    unsafe {
        (*strm).avail_in = (*strm).avail_in.wrapping_sub(len);
        (*strm).next_in = (*strm).next_in.add(len as usize);
        (*strm).total_in = (*strm).total_in.wrapping_add(len as c_ulong);
    }
    // return no joy or set up to restart inflate() on a new block
    if (unsafe { (*state).have }) != 4 {
        return -3;
    }
    if (unsafe { (*state).flags }) == -1 {
        unsafe {
            (*state).wrap = 0;
        }
    } else {
        unsafe {
            (*state).wrap &= !4;
        }
    } // if no header yet, treat as raw
    // no point in computing a check value now
    let flags: i32 = unsafe { (*state).flags };
    let r#in: c_ulong = unsafe { (*strm).total_in };
    let out: c_ulong = unsafe { (*strm).total_out };
    inflateReset(strm);
    unsafe {
        (*strm).total_in = r#in;
        (*strm).total_out = out;
        (*state).flags = flags;
        (*state).mode = TYPE;
    }
    0
}

/// Returns true if inflate is currently at the end of a block generated by
/// Z_SYNC_FLUSH or Z_FULL_FLUSH. This function is used by one PPP
/// implementation to provide an additional safety check. PPP uses
/// Z_SYNC_FLUSH but removes the length bytes of the resulting empty stored
/// block. When decompressing, PPP checks that at the end of input packet,
/// inflate is waiting for these length bytes.
#[unsafe(no_mangle)]
extern "C-unwind" fn inflateSyncPoint(strm: *mut z_stream_s) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    ((unsafe { (*state).mode }) == STORED && (unsafe { (*state).bits }) == 0) as i32
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateCopy(dest: *mut z_stream_s, source: *mut z_stream_s) -> i32 {
    let mut window: *mut u8 = unsafe { core::mem::zeroed() };
    // check input
    if inflateStateCheck(source) != 0 || dest.is_null() {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*source).state as *mut inflate_state };
    // allocate space
    let copy: *mut inflate_state = ZALLOC__2!(
        source,
        1i32,
        core::mem::size_of::<inflate_state>() as size_t
    ) as *mut inflate_state;
    if copy.is_null() {
        return -4;
    }
    zmemzero!(copy, core::mem::size_of::<inflate_state>() as size_t);
    window = core::ptr::null_mut::<u8>();
    if !unsafe { (*state).window.is_null() } {
        window = ZALLOC!(
            source,
            1u32 << unsafe { (*state).wbits },
            core::mem::size_of::<u8>() as size_t
        ) as *mut u8;
        if window.is_null() {
            ZFREE!(source, copy);
            return -4;
        }
    }
    // copy state
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((source as *const ()) as *const core::ffi::c_void) as *const u8,
                ((dest as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((core::mem::size_of::<z_stream_s>() as size_t) as usize) as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((state as *const ()) as *const core::ffi::c_void) as *const u8,
                ((copy as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((core::mem::size_of::<inflate_state>() as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (source as *const ()) as *const u8,
                (dest as *mut ()) as *mut u8,
                (core::mem::size_of::<z_stream_s>() as size_t) as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                (state as *const ()) as *const u8,
                (copy as *mut ()) as *mut u8,
                (core::mem::size_of::<inflate_state>() as size_t) as usize,
            )
        };
    }
    unsafe {
        (*copy).strm = dest;
    }
    #[cfg(not(feature = "pkzip-bug"))]
    {
        if unsafe {
            (*state).lencode
                >= ((*state).codes.as_mut_ptr() as *const __SlateRecord_inftrees_h_24)
                && (*state).lencode
                    <= ((*state).codes
                        .as_mut_ptr()
                        .offset((852i32 + 592i32) as isize)
                        .sub(1) as *const __SlateRecord_inftrees_h_24)
        } {
            unsafe {
                (*copy).lencode = (*copy).codes
                    .as_mut_ptr()
                    .offset(
                        ((*state).lencode
                            .offset_from(
                                (*state).codes.as_mut_ptr()
                                    as *const __SlateRecord_inftrees_h_24,
                            ) as ptrdiff_t) as isize,
                    ) as *const __SlateRecord_inftrees_h_24;
                (*copy).distcode = (*copy).codes
                    .as_mut_ptr()
                    .offset(
                        ((*state).distcode
                            .offset_from(
                                (*state).codes.as_mut_ptr()
                                    as *const __SlateRecord_inftrees_h_24,
                            ) as ptrdiff_t) as isize,
                    ) as *const __SlateRecord_inftrees_h_24;
            }
        }
    }
    #[cfg(feature = "pkzip-bug")]
    {
        if unsafe {
            (*state).lencode
                >= ((*state).codes.as_mut_ptr() as *const __SlateRecord_inftrees_h_24)
                && (*state).lencode
                    <= ((*state).codes
                        .as_mut_ptr()
                        .offset((854i32 + 594i32) as isize)
                        .sub(1) as *const __SlateRecord_inftrees_h_24)
        } {
            unsafe {
                (*copy).lencode = (*copy).codes
                    .as_mut_ptr()
                    .offset(
                        ((*state).lencode
                            .offset_from(
                                (*state).codes.as_mut_ptr()
                                    as *const __SlateRecord_inftrees_h_24,
                            ) as ptrdiff_t) as isize,
                    ) as *const __SlateRecord_inftrees_h_24;
                (*copy).distcode = (*copy).codes
                    .as_mut_ptr()
                    .offset(
                        ((*state).distcode
                            .offset_from(
                                (*state).codes.as_mut_ptr()
                                    as *const __SlateRecord_inftrees_h_24,
                            ) as ptrdiff_t) as isize,
                    ) as *const __SlateRecord_inftrees_h_24;
            }
        }
    }
    unsafe {
        (*copy).next = (*copy).codes
            .as_mut_ptr()
            .offset(
                ((*state).next
                    .offset_from(
                        (*state).codes.as_mut_ptr() as *mut __SlateRecord_inftrees_h_24,
                    ) as ptrdiff_t) as isize,
            );
    }
    if !window.is_null() {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (((*state).window as *const ()) as *const core::ffi::c_void)
                        as *const u8,
                    ((window as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                    (((*state).whave as size_t) as usize) as usize,
                )
            };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((*state).window as *const ()) as *const u8,
                    (window as *mut ()) as *mut u8,
                    ((*state).whave as size_t) as usize,
                )
            };
        }
    }
    unsafe {
        (*copy).window = window;
        (*dest).state = copy as *mut internal_state;
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateUndermine(strm: *mut z_stream_s, subvert: i32) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    #[cfg(not(feature = "inflate-allow-invalid"))]
    {
        subvert;
    }
    unsafe {
        #[cfg(not(feature = "inflate-allow-invalid"))]
        {
            (*state).sane = 1;
        }
        #[cfg(feature = "inflate-allow-invalid")]
        {
            (*state).sane = (subvert == 0) as i32;
        }
    }
    #[cfg(not(feature = "inflate-allow-invalid"))]
    {
        return -3;
    }
    #[cfg(feature = "inflate-allow-invalid")]
    {
        return 0;
    }
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateValidate(strm: *mut z_stream_s, check: i32) -> i32 {
    if inflateStateCheck(strm) != 0 {
        return -2;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    if check != 0 && (unsafe { (*state).wrap }) != 0 {
        unsafe {
            (*state).wrap |= 4;
        }
    } else {
        unsafe {
            (*state).wrap &= !4;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateMark(strm: *mut z_stream_s) -> c_long {
    if inflateStateCheck(strm) != 0 {
        return -((1 as c_long) << 16i32);
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    #[cfg(all(target_pointer_width = "64", unix))]
    {
        return (((unsafe { (*state).back as c_ulong }) << 16i32) as c_long)
            + ((if (unsafe { (*state).mode }) == COPY {
                unsafe { (*state).length }
            } else if (unsafe { (*state).mode }) == MATCH {
                unsafe { (*state).was.wrapping_sub((*state).length) }
            } else {
                0u32
            }) as c_long);
    }
    #[cfg(any(target_pointer_width = "32", windows))]
    {
        return ((((unsafe { ((*state).back as c_long) as c_ulong }) << 16i32) as c_long)
                as c_ulong)
            .wrapping_add(
                (if (unsafe { (*state).mode }) == COPY {
                    unsafe { (*state).length }
                } else if (unsafe { (*state).mode }) == MATCH {
                    unsafe { (*state).was.wrapping_sub((*state).length) }
                } else {
                    0u32
                }) as c_ulong,
            ) as c_long;
    }
}

#[unsafe(no_mangle)]
extern "C-unwind" fn inflateCodesUsed(strm: *mut z_stream_s) -> c_ulong {
    if inflateStateCheck(strm) != 0 {
        return -1i32 as c_ulong;
    }
    let state: *mut inflate_state = unsafe { (*strm).state as *mut inflate_state };
    unsafe {
        ((*state).next
            .offset_from((*state).codes.as_mut_ptr() as *mut __SlateRecord_inftrees_h_24)
            as ptrdiff_t) as c_ulong
    }
}
