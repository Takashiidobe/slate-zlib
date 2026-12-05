
//! deflate.c -- compress data using the deflation algorithm
//! Copyright (C) 1995-2026 Jean-loup Gailly and Mark Adler
//! For conditions of distribution and use, see copyright notice in zlib.h
//! 32K LZ77 window
//! zlib header -> BUSY_STATE
// preset dictionary flag in zlib header
#[cfg(target_pointer_width = "64")]
/// Initialize the hash table (avoiding 64K overflow for 16 bit systems).
/// prev[] will be initialized on the fly.
macro_rules! CLEAR_HASH {
    ($s:expr) => {
        unsafe {
            *(*$s).head.add((*$s).hash_size.wrapping_sub(1) as usize) = 0;
            zmemzero!(
                (*$s).head,
                (((*$s).hash_size.wrapping_sub(1) as u32) as size_t)
                    .wrapping_mul(core::mem::size_of::<u16>() as size_t)
            );
            (*$s).slid = 0;
        }
    };
}

#[cfg(target_pointer_width = "32")]
/// Initialize the hash table (avoiding 64K overflow for 16 bit systems).
/// prev[] will be initialized on the fly.
macro_rules! CLEAR_HASH {
    ($s:expr) => {
        unsafe {
            *(*$s).head.add((*$s).hash_size.wrapping_sub(1) as usize) = 0;
            zmemzero__2!(
                (*$s).head,
                ((*$s).hash_size.wrapping_sub(1) as u32)
                    .wrapping_mul(core::mem::size_of::<u16>() as u32)
            );
            (*$s).slid = 0;
        }
    };
}

macro_rules! ERR_MSG {
    ($err:expr) => {
        unsafe {
            z_errmsg[(if ($err) < -6 || ($err) > 2 { 9i32 } else { 2 - $err }) as usize]
        }
    };
}

macro_rules! ERR_RETURN {
    ($strm:expr, $err:expr) => {
        {
            unsafe {
                (*$strm).msg = ERR_MSG!($err);
            }
            return $err;
        }
    };
}

#[cfg(not(feature = "zlib-debug"))]
/// Flush the current block, with given end-of-file flag.
/// IN assertion: strstart is set to the end of the current match.
macro_rules! FLUSH_BLOCK_ONLY {
    ($s:expr, $last:expr) => {
        unsafe {
            _tr_flush_block(
                $s,
                if (*$s).block_start >= 0 {
                    (*$s).window.add(((*$s).block_start as u32) as usize) as *mut c_char
                } else {
                    core::ptr::null_mut::<c_char>()
                },
                (((*$s).strstart as c_long) - (*$s).block_start) as c_ulong,
                $last,
            )
        };
        unsafe {
            (*$s).block_start = (*$s).strstart as c_long;
        }
        flush_pending(unsafe { (*$s).strm });
    };
}

#[cfg(feature = "zlib-debug")]
/// Flush the current block, with given end-of-file flag.
/// IN assertion: strstart is set to the end of the current match.
macro_rules! FLUSH_BLOCK_ONLY {
    ($s:expr, $last:expr) => {
        unsafe {
            _tr_flush_block(
                $s,
                if (*$s).block_start >= 0 {
                    (*$s).window.add(((*$s).block_start as u32) as usize) as *mut c_char
                } else {
                    core::ptr::null_mut::<c_char>()
                },
                (((*$s).strstart as c_long) - (*$s).block_start) as c_ulong,
                $last,
            )
        };
        unsafe {
            (*$s).block_start = (*$s).strstart as c_long;
        }
        flush_pending(unsafe { (*$s).strm });
        Tracev!(slate_support::stderr(), c"[FLUSH]".as_ptr() as *mut c_char);
    };
}

/// Same but force premature exit if necessary.
macro_rules! FLUSH_BLOCK {
    ($s:expr, $last:expr) => {
        {
            FLUSH_BLOCK_ONLY!($s, $last);
            if (unsafe { (*(*$s).strm).avail_out }) == 0 {
                return (if ($last) != 0 {
                    finish_started as i32
                } else {
                    need_more as i32
                }) as u32;
            }
        }
    };
}

#[cfg(not(feature = "no-gzip"))]
/// Update the header CRC with the bytes s->pending_buf[beg..s->pending - 1].
macro_rules! HCRC_UPDATE {
    ($beg:expr, $s:expr, $strm:expr) => {
        if (unsafe { (*(*$s).gzhead).hcrc }) != 0 && (unsafe { (*$s).pending }) > $beg {
            unsafe {
                (*$strm).adler = crc32_z(
                    (*$strm).adler,
                    (*$s).pending_buf.add(($beg) as usize) as *const u8,
                    (*$s).pending.wrapping_sub($beg) as size_t,
                );
            }
        }
    };
}

#[cfg(not(feature = "fastest"))]
macro_rules! INSERT_STRING {
    ($s:expr, $str:expr, $match_head:expr) => {
        unsafe {
            (*$s).ins_h = ((*$s).ins_h << (*$s).hash_shift
                ^ ((*(*$s).window.add($str.wrapping_add((3i32 - 1i32) as u32) as usize)
                    as i32) as u32)) & (*$s).hash_mask;
        }
        let __v: u16 = unsafe { *(*$s).head.add((*$s).ins_h as usize) };
        unsafe {
            *(*$s).prev.add((($str) & (*$s).w_mask) as usize) = __v;
        }
        $match_head = __v as u32;
        unsafe {
            *(*$s).head.add((*$s).ins_h as usize) = ($str) as u16;
        }
    };
}

#[cfg(feature = "fastest")]
macro_rules! INSERT_STRING {
    ($s:expr, $str:expr, $match_head:expr) => {
        unsafe {
            (*$s).ins_h = ((*$s).ins_h << (*$s).hash_shift
                ^ ((*(*$s).window.add($str.wrapping_add((3i32 - 1i32) as u32) as usize)
                    as i32) as u32)) & (*$s).hash_mask;
        }
        $match_head = unsafe { *(*$s).head.add((*$s).ins_h as usize) as u32 };
        unsafe {
            *(*$s).head.add((*$s).ins_h as usize) = ($str) as u16;
        }
    };
}

macro_rules! MAX_DIST {
    ($s:expr) => {
        unsafe { (*$s).w_size.wrapping_sub((258i32 + 3i32 + 1i32) as u32) }
    };
}

/// Minimum of a and b.
macro_rules! MIN {
    ($a:expr, $b:expr) => {
        if ($a) > $b { $b } else { $a }
    };
}

/// Minimum of a and b.
macro_rules! MIN__2 {
    ($a:expr, $b:expr) => {
        if ($a) > (($b) as c_ulong) { ($b) as c_ulong } else { $a }
    };
}

/// rank Z_BLOCK between Z_NO_FLUSH and Z_PARTIAL_FLUSH
macro_rules! RANK {
    ($f:expr) => {
        ($f) * 2 - if ($f) > 4 { 9 } else { 0 }
    };
}

macro_rules! TRY_FREE {
    ($s:expr, $p:expr) => {
        if !$p.is_null() {
            ZFREE!($s, $p);
        }
    };
}

#[cfg(feature = "zlib-debug")]
macro_rules! Tracev {
    ($x__0:expr, $x__1:expr $(, $x:expr)*) => {
        if (unsafe { z_verbose }) > 0 {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            unsafe { slate_support::fprintf($x__0, ($x__1) as *const c_char, $($x,)*) };
            slate_support::__slate_flush_stdout();
        }
    };
}

#[cfg(feature = "zlib-debug")]
macro_rules! Tracevv {
    ($x__0:expr, $x__1:expr $(, $x:expr)*) => {
        if (unsafe { z_verbose }) > 1 {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            unsafe { slate_support::fprintf($x__0, ($x__1) as *const c_char, $($x,)*) };
            slate_support::__slate_flush_stdout();
        }
    };
}

#[cfg(not(feature = "zlib-debug"))]
macro_rules! Tracevv {
    ($($tokens:tt)*) => {};
}

/// Update a hash value with the given input byte
/// IN  assertion: all calls to UPDATE_HASH are made with consecutive input
///    characters, so that a running hash key can be computed from the previous
///    key instead of complete recalculation each time.
macro_rules! UPDATE_HASH {
    ($s:expr, $h:expr, $c:expr) => {
        $h = (($h) << unsafe { (*$s).hash_shift } ^ ((($c) as i32) as u32))
            & unsafe { (*$s).hash_mask };
    };
}

#[cfg(all(not(feature = "lit-mem"), not(feature = "zlib-debug")))]
macro_rules! _tr_tally_dist {
    ($s:expr, $distance:expr, $length:expr, $flush:expr) => {
        let len: u8 = ($length) as u8;
        let mut dist: u16 = ($distance) as u16;
        let __v: *mut u8 = unsafe { (*$s).sym_buf };
        let __v2: *mut internal_state = $s;
        let __v3: u32 = unsafe { (*__v2).sym_next };
        unsafe {
            (*__v2).sym_next = __v3.wrapping_add(1);
            *__v.add(__v3 as usize) = dist as u8;
        }
        let __v4: *mut u8 = unsafe { (*$s).sym_buf };
        let __v5: *mut internal_state = $s;
        let __v6: u32 = unsafe { (*__v5).sym_next };
        unsafe {
            (*__v5).sym_next = __v6.wrapping_add(1);
            *__v4.add(__v6 as usize) = ((dist as i32) >> 8i32) as u8;
        }
        let __v7: *mut u8 = unsafe { (*$s).sym_buf };
        let __v8: *mut internal_state = $s;
        let __v9: u32 = unsafe { (*__v8).sym_next };
        unsafe {
            (*__v8).sym_next = __v9.wrapping_add(1);
            *__v7.add(__v9 as usize) = len;
        }
        dist = ((dist as i32) - 1) as u16;
        unsafe {
            (*(*$s).dyn_ltree
                .as_mut_ptr()
                .offset(
                    ((*(core::ptr::addr_of!(_length_code) as *const u8)
                        .offset((len as i32) as isize) as i32) + 256 + 1) as isize,
                )).fc.freq = (((*(*$s).dyn_ltree
                .as_mut_ptr()
                .offset(
                    ((*(core::ptr::addr_of!(_length_code) as *const u8)
                        .offset((len as i32) as isize) as i32) + 256 + 1) as isize,
                )).fc.freq as i32) + 1) as u16;
            (*(*$s).dyn_dtree.as_mut_ptr().offset(d_code!(dist) as isize)).fc.freq = (((*(*$s).dyn_dtree
                .as_mut_ptr()
                .offset(d_code!(dist) as isize)).fc.freq as i32) + 1) as u16;
        }
        $flush = unsafe { ((*$s).sym_next == (*$s).sym_end) as i32 };
    };
}

#[cfg(all(feature = "lit-mem", not(feature = "zlib-debug")))]
macro_rules! _tr_tally_dist {
    ($s:expr, $distance:expr, $length:expr, $flush:expr) => {
        let len: u8 = ($length) as u8;
        let mut dist: u16 = ($distance) as u16;
        unsafe {
            *(*$s).d_buf.add((*$s).sym_next as usize) = dist;
        }
        let __v: *mut u8 = unsafe { (*$s).l_buf };
        let __v2: *mut internal_state = $s;
        let __v3: u32 = unsafe { (*__v2).sym_next };
        unsafe {
            (*__v2).sym_next = __v3.wrapping_add(1);
            *__v.add(__v3 as usize) = len;
        }
        dist = ((dist as i32) - 1) as u16;
        unsafe {
            (*(*$s).dyn_ltree
                .as_mut_ptr()
                .offset(
                    ((*(core::ptr::addr_of!(_length_code) as *const u8)
                        .offset((len as i32) as isize) as i32) + 256 + 1) as isize,
                )).fc.freq = (((*(*$s).dyn_ltree
                .as_mut_ptr()
                .offset(
                    ((*(core::ptr::addr_of!(_length_code) as *const u8)
                        .offset((len as i32) as isize) as i32) + 256 + 1) as isize,
                )).fc.freq as i32) + 1) as u16;
            (*(*$s).dyn_dtree.as_mut_ptr().offset(d_code!(dist) as isize)).fc.freq = (((*(*$s).dyn_dtree
                .as_mut_ptr()
                .offset(d_code!(dist) as isize)).fc.freq as i32) + 1) as u16;
        }
        $flush = unsafe { ((*$s).sym_next == (*$s).sym_end) as i32 };
    };
}

#[cfg(feature = "zlib-debug")]
macro_rules! _tr_tally_dist {
    ($s:expr, $distance:expr, $length:expr, $flush:expr) => {
        $flush = unsafe { _tr_tally($s, ($distance) as u32, $length) };
    };
}

#[cfg(feature = "zlib-debug")]
macro_rules! _tr_tally_dist__2 {
    ($s:expr, $distance:expr, $length:expr, $flush:expr) => {
        $flush = unsafe { _tr_tally($s, $distance, $length) };
    };
}

#[cfg(not(feature = "zlib-debug"))]
macro_rules! _tr_tally_dist__2 {
    ($($tokens:tt)*) => {};
}

#[cfg(all(not(feature = "lit-mem"), not(feature = "zlib-debug")))]
macro_rules! _tr_tally_lit {
    ($s:expr, $c:expr, $flush:expr) => {
        let cc: u8 = $c;
        let __v: *mut u8 = unsafe { (*$s).sym_buf };
        let __v2: *mut internal_state = $s;
        let __v3: u32 = unsafe { (*__v2).sym_next };
        unsafe {
            (*__v2).sym_next = __v3.wrapping_add(1);
            *__v.add(__v3 as usize) = 0;
        }
        let __v4: *mut u8 = unsafe { (*$s).sym_buf };
        let __v5: *mut internal_state = $s;
        let __v6: u32 = unsafe { (*__v5).sym_next };
        unsafe {
            (*__v5).sym_next = __v6.wrapping_add(1);
            *__v4.add(__v6 as usize) = 0;
        }
        let __v7: *mut u8 = unsafe { (*$s).sym_buf };
        let __v8: *mut internal_state = $s;
        let __v9: u32 = unsafe { (*__v8).sym_next };
        unsafe {
            (*__v8).sym_next = __v9.wrapping_add(1);
            *__v7.add(__v9 as usize) = cc;
            (*(*$s).dyn_ltree.as_mut_ptr().offset((cc as i32) as isize)).fc.freq = (((*(*$s).dyn_ltree
                .as_mut_ptr()
                .offset((cc as i32) as isize)).fc.freq as i32) + 1) as u16;
        }
        $flush = unsafe { ((*$s).sym_next == (*$s).sym_end) as i32 };
    };
}

#[cfg(all(feature = "lit-mem", not(feature = "zlib-debug")))]
macro_rules! _tr_tally_lit {
    ($s:expr, $c:expr, $flush:expr) => {
        let cc: u8 = $c;
        unsafe {
            *(*$s).d_buf.add((*$s).sym_next as usize) = 0;
        }
        let __v: *mut u8 = unsafe { (*$s).l_buf };
        let __v2: *mut internal_state = $s;
        let __v3: u32 = unsafe { (*__v2).sym_next };
        unsafe {
            (*__v2).sym_next = __v3.wrapping_add(1);
            *__v.add(__v3 as usize) = cc;
            (*(*$s).dyn_ltree.as_mut_ptr().offset((cc as i32) as isize)).fc.freq = (((*(*$s).dyn_ltree
                .as_mut_ptr()
                .offset((cc as i32) as isize)).fc.freq as i32) + 1) as u16;
        }
        $flush = unsafe { ((*$s).sym_next == (*$s).sym_end) as i32 };
    };
}

#[cfg(feature = "zlib-debug")]
macro_rules! _tr_tally_lit {
    ($s:expr, $c:expr, $flush:expr) => {
        $flush = unsafe { _tr_tally($s, 0u32, ($c) as u32) };
    };
}

#[cfg(not(feature = "zlib-debug"))]
macro_rules! d_code {
    ($dist:expr) => {
        unsafe {
            if (($dist) as i32) < 256 {
                *(core::ptr::addr_of!(_dist_code) as *const u8)
                    .offset((($dist) as i32) as isize) as i32
            } else {
                *(core::ptr::addr_of!(_dist_code) as *const u8)
                    .offset((256 + ((($dist) as i32) >> 7i32)) as isize) as i32
            }
        }
    };
}

#[cfg(not(feature = "no-gzip"))]
/// Output a byte on the stream.
/// IN assertion: there is enough room in pending_buf.
macro_rules! put_byte {
    ($s:expr, $c:expr) => {
        let __v: u8 = ($c) as u8;
        let __v2: *mut u8 = unsafe { (*$s).pending_buf };
        let __v3: *mut internal_state = $s;
        let __v4: c_ulong = unsafe { (*__v3).pending };
        unsafe {
            (*__v3).pending = __v4.wrapping_add(1);
            *__v2.add(__v4 as usize) = __v;
        }
    };
}

#[cfg(any(unix, not(target_arch = "arm")))]
macro_rules! zmemzero__2 {
    ($dest:expr, $len:expr) => {
        unsafe {
            core::ptr::write_bytes(
                ((($dest) as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (0i32 as i32) as u8,
                ((($len) as size_t) as usize) as usize,
            )
        };
    };
}

#[cfg(all(target_arch = "arm", windows))]
macro_rules! zmemzero__2 {
    ($dest:expr, $len:expr) => {
        unsafe {
            core::ptr::write_bytes(
                (($dest) as *mut ()) as *mut u8,
                0u8,
                (($len) as size_t) as usize,
            )
        };
    };
}

#[cfg(windows)]
mod __slate_oldnames {
    #[link(name = "oldnames")]
    unsafe extern "C" {}
}

unsafe extern "C" {
    static mut z_errmsg: [*mut c_char; 10];
    fn adler32(arg0: c_ulong, arg1: *const u8, arg2: u32) -> c_ulong;
    fn zcalloc(arg0: *mut (), arg1: u32, arg2: u32) -> *mut ();
    fn zcfree(arg0: *mut (), arg1: *mut ());
    fn _tr_init(arg0: *mut internal_state);
    fn _tr_flush_block(
        arg0: *mut internal_state,
        arg1: *mut c_char,
        arg2: c_ulong,
        arg3: i32,
    );
    fn _tr_flush_bits(arg0: *mut internal_state);
    fn _tr_align(arg0: *mut internal_state);
    fn _tr_stored_block(
        arg0: *mut internal_state,
        arg1: *mut c_char,
        arg2: c_ulong,
        arg3: i32,
    );
}

#[cfg(all(target_os = "freebsd", feature = "zlib-debug"))]
unsafe extern "C" {
    static mut __stderrp: *mut slate_support::FILE;
    static mut __isthreaded: i32;
    fn __swbuf(arg0: i32, arg1: *mut slate_support::FILE) -> i32;
}

#[cfg(feature = "zlib-debug")]
unsafe extern "C" {
    static mut z_verbose: i32;
    fn z_error(arg0: *mut c_char);
    fn _tr_tally(arg0: *mut internal_state, arg1: u32, arg2: u32) -> i32;
}

#[cfg(not(feature = "zlib-debug"))]
unsafe extern "C" {
    static mut _length_code: [u8; 0];
    static mut _dist_code: [u8; 0];
}

#[cfg(not(feature = "no-gzip"))]
unsafe extern "C" {
    fn crc32(arg0: c_ulong, arg1: *const u8, arg2: u32) -> c_ulong;
    fn crc32_z(arg0: c_ulong, arg1: *const u8, arg2: size_t) -> c_ulong;
}

#[cfg(all(target_arch = "arm", windows, feature = "zlib-debug"))]
unsafe extern "C" {
    fn memcmp(arg0: *const (), arg1: *const (), arg2: size_t) -> i32;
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
// gzip extra block -> NAME_STATE
// gzip file name -> COMMENT_STATE
// gzip comment -> HCRC_STATE
// gzip header CRC -> BUSY_STATE
// deflate -> FINISH_STATE
// stream complete
#[repr(C)]
#[derive(Clone, Copy)]
struct ct_data_s {
    fc: __SlateRecord_deflate_h_73,
    dl: __SlateRecord_deflate_h_77,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct tree_desc_s {
    dyn_tree: *mut ct_data_s,
    max_code: i32,
    stat_desc: *const static_tree_desc_s,
}

#[repr(C)]
#[derive(Clone, Copy)]
union __SlateRecord_deflate_h_73 {
    freq: u16,
    code: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
union __SlateRecord_deflate_h_77 {
    dad: u16,
    len: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct static_tree_desc_s {}

#[repr(C)]
#[derive(Clone, Copy)]
struct internal_state {
    strm: *mut z_stream_s,
    status: i32,
    pending_buf: *mut u8,
    pending_buf_size: c_ulong,
    pending_out: *mut u8,
    pending: c_ulong,
    wrap: i32,
    gzhead: *mut gz_header_s,
    gzindex: c_ulong,
    method: u8,
    last_flush: i32,
    w_size: u32,
    w_bits: u32,
    w_mask: u32,
    window: *mut u8,
    window_size: c_ulong,
    prev: *mut u16,
    head: *mut u16,
    ins_h: u32,
    hash_size: u32,
    hash_bits: u32,
    hash_mask: u32,
    hash_shift: u32,
    block_start: c_long,
    match_length: u32,
    prev_match: u32,
    match_available: i32,
    strstart: u32,
    match_start: u32,
    lookahead: u32,
    prev_length: u32,
    max_chain_length: u32,
    max_lazy_match: u32,
    level: i32,
    strategy: i32,
    good_match: u32,
    nice_match: i32,
    dyn_ltree: [ct_data_s; 573],
    dyn_dtree: [ct_data_s; 61],
    bl_tree: [ct_data_s; 39],
    l_desc: tree_desc_s,
    d_desc: tree_desc_s,
    bl_desc: tree_desc_s,
    bl_count: [u16; 16],
    heap: [i32; 573],
    heap_len: i32,
    heap_max: i32,
    depth: [u8; 573],
    #[cfg(feature = "lit-mem")]
    d_buf: *mut u16,
    #[cfg(feature = "lit-mem")]
    l_buf: *mut u8,
    #[cfg(not(feature = "lit-mem"))]
    sym_buf: *mut u8,
    lit_bufsize: u32,
    sym_next: u32,
    sym_end: u32,
    opt_len: c_ulong,
    static_len: c_ulong,
    matches: u32,
    insert: u32,
    #[cfg(feature = "zlib-debug")]
    compressed_len: c_ulong,
    #[cfg(feature = "zlib-debug")]
    bits_sent: c_ulong,
    bi_buf: u16,
    bi_valid: i32,
    bi_used: i32,
    high_water: c_ulong,
    slid: i32,
}

// ALGORITHM
//
//     The "deflation" process depends on being able to identify portions
//     of the input text which are identical to earlier input (within a
//     sliding window trailing behind the input currently being processed).
//
//     The most straightforward technique turns out to be the fastest for
//     most input files: try all possible matches and select the longest.
//     The key feature of this algorithm is that insertions into the string
//     dictionary are very simple and thus fast, and deletions are avoided
//     completely. Insertions are performed at each input character, whereas
//     string matches are performed only when the previous match ends. So it
//     is preferable to spend more time in matches to allow very fast string
//     insertions and avoid deletions. The matching algorithm for small
//     strings is inspired from that of Rabin & Karp. A brute force approach
//     is used to find longer strings when a small match has been found.
//     A similar algorithm is used in comic (by Jan-Mark Wams) and freeze
//     (by Leonid Broukhis).
//        A previous version of this file used a more sophisticated algorithm
//     (by Fiala and Greene) which is guaranteed to run in linear amortized
//     time, but has a larger average cost, uses more memory and is patented.
//     However the F&G algorithm may be faster for some highly redundant
//     files if the parameter max_chain_length (described below) is too large.
//
// ACKNOWLEDGEMENTS
//
//     The idea of lazy evaluation of matches is due to Jan-Mark Wams, and
//     I found it in 'freeze' written by Leonid Broukhis.
//     Thanks to many people for bug reports and testing.
//
// REFERENCES
//
//     Deutsch, L.P.,"DEFLATE Compressed Data Format Specification".
//     Available at https://datatracker.ietf.org/doc/html/rfc1951
//
//     A description of the Rabin and Karp algorithm is given in the book
//        "Algorithms" by R. Sedgewick, Addison-Wesley, p252.
//
//     Fiala,E.R., and Greene,D.H.
//        Data Compression with Finite Windows, Comm.ACM, 32,4 (1989) 490-595
// @(#) $Id$
#[unsafe(no_mangle)]
static deflate_copyright: __SlateAlignLargeArray<[c_char; 70]> = __SlateAlignLargeArray(
    slate_support::__slate_chars(
        b" deflate 1.3.2.1 Copyright 1995-2026 Jean-loup Gailly and Mark Adler \0",
    ),
);

const need_more: u32 = 0;

const block_done: u32 = 1;

const finish_started: u32 = 2;

const finish_done: u32 = 3;

#[cfg(not(target_arch = "x86_64"))]
#[repr(C)]
struct __SlateAlignLargeArray<T>(T);

#[cfg(target_arch = "x86_64")]
#[repr(C, align(16))]
struct __SlateAlignLargeArray<T>(T);

unsafe impl<T> Sync for __SlateAlignLargeArray<T> {}

// If you use the zlib library in a product, an acknowledgment is welcome
// in the documentation of your product. If for some reason you cannot
// include such an acknowledgment, I would appreciate that you keep this
// copyright string in the executable of your product.
// Compression function. Returns the block state after the call.
// Local data
// Tail of hash chains
// Matches of length 3 are discarded if their distance exceeds TOO_FAR
/// Values for max_lazy_match, good_match and max_chain_length, depending on
/// the desired pack level (0..9). The values given below have been tuned to
/// exclude worst case performance for pathological files. Better values may be
/// found for specific files.
#[repr(C)]
#[derive(Clone, Copy)]
struct config_s {
    /// reduce lazy search above this match length
    good_length: u16,
    /// do not perform lazy search above this match length
    max_lazy: u16,
    /// quit search above this match length
    nice_length: u16,
    max_chain: u16,
    func: Option<unsafe extern "C-unwind" fn(*mut internal_state, i32) -> u32>,
}

#[cfg(not(feature = "fastest"))]
///      good lazy nice chain
///
/// 0
/// store only
/// 1
/// max speed, no lazy matches
/// 2
/// 3
/// 4
/// lazy matches
/// 5
/// 6
/// 7
/// 8
/// 9
/// max compression
static configuration_table: __SlateAlignLargeArray<[config_s; 10]> = __SlateAlignLargeArray(
    [
        config_s {
            good_length: 0u16,
            max_lazy: 0u16,
            nice_length: 0u16,
            max_chain: 0u16,
            func: Some(deflate_stored),
        },
        config_s {
            good_length: 4u16,
            max_lazy: 4u16,
            nice_length: 8u16,
            max_chain: 4u16,
            func: Some(deflate_fast),
        },
        config_s {
            good_length: 4u16,
            max_lazy: 5u16,
            nice_length: 16u16,
            max_chain: 8u16,
            func: Some(deflate_fast),
        },
        config_s {
            good_length: 4u16,
            max_lazy: 6u16,
            nice_length: 32u16,
            max_chain: 32u16,
            func: Some(deflate_fast),
        },
        config_s {
            good_length: 4u16,
            max_lazy: 4u16,
            nice_length: 16u16,
            max_chain: 16u16,
            func: Some(deflate_slow),
        },
        config_s {
            good_length: 8u16,
            max_lazy: 16u16,
            nice_length: 32u16,
            max_chain: 32u16,
            func: Some(deflate_slow),
        },
        config_s {
            good_length: 8u16,
            max_lazy: 16u16,
            nice_length: 128u16,
            max_chain: 128u16,
            func: Some(deflate_slow),
        },
        config_s {
            good_length: 8u16,
            max_lazy: 32u16,
            nice_length: 128u16,
            max_chain: 256u16,
            func: Some(deflate_slow),
        },
        config_s {
            good_length: 32u16,
            max_lazy: 128u16,
            nice_length: 258u16,
            max_chain: 1024u16,
            func: Some(deflate_slow),
        },
        config_s {
            good_length: 32u16,
            max_lazy: 258u16,
            nice_length: 258u16,
            max_chain: 4096u16,
            func: Some(deflate_slow),
        },
    ],
);

#[cfg(feature = "fastest")]
///      good lazy nice chain
///
/// 0
/// store only
/// 1
/// max speed, no lazy matches
static configuration_table: __SlateAlignLargeArray<[config_s; 2]> = __SlateAlignLargeArray(
    [
        config_s {
            good_length: 0u16,
            max_lazy: 0u16,
            nice_length: 0u16,
            max_chain: 0u16,
            func: Some(deflate_stored),
        },
        config_s {
            good_length: 4u16,
            max_lazy: 4u16,
            nice_length: 8u16,
            max_chain: 4u16,
            func: Some(deflate_fast),
        },
    ],
);

// Note: the deflate() code requires max_lazy >= MIN_MATCH and max_chain >= 4
// For deflate_fast() (levels <= 3) good is ignored and lazy has a different
// meaning.
// Insert string str in the dictionary and set match_head to the previous head
// of the hash chain (the most recent string with same hash key). Return
// the previous length of the hash chain.
// If this file is compiled with -DFASTEST, the compression level is forced
// to 1, and no hash chains are maintained.
// IN  assertion: all calls to INSERT_STRING are made with consecutive input
//    characters and the first MIN_MATCH bytes of str are valid (except for
//    the last MIN_MATCH-1 bytes of the input file).
/// Slide the hash table when sliding the window down (could be avoided with 32
/// bit values at the expense of memory usage). We slide even when level == 0 to
/// keep the hash table consistent if we switch back to level > 0 later.
fn slide_hash(s: *mut internal_state) {
    #[cfg(not(feature = "fastest"))]
    let mut m: u32 = 0;
    let wsize: u32 = unsafe { (*s).w_size };
    let mut n: u32 = unsafe { (*s).hash_size };
    let mut p: *mut u16 = unsafe { (*s).head.add(n as usize) };
    loop {
        let __v0: *mut u16 = unsafe { p.sub(1) };
        p = __v0;
        #[cfg(not(feature = "fastest"))]
        {
            m = unsafe { *__v0 as u32 };
        }
        #[cfg(feature = "fastest")]
        let m: u32 = unsafe { *__v0 as u32 };
        unsafe {
            *p = (if m >= wsize { m.wrapping_sub(wsize) } else { 0u32 }) as u16;
        }
        let __v2: u32 = n.wrapping_sub(1);
        n = __v2;
        if __v2 == 0 {
            break;
        }
    }
    #[cfg(not(feature = "fastest"))]
    {
        n = wsize;
        p = unsafe { (*s).prev.add(n as usize) };
        loop {
            let __v3: *mut u16 = unsafe { p.sub(1) };
            p = __v3;
            m = unsafe { *__v3 as u32 };
            unsafe {
                *p = (if m >= wsize { m.wrapping_sub(wsize) } else { 0u32 }) as u16;
            }
            // If n is not on any hash chain, prev[n] is garbage but
            // its value will never be used.
            let __v5: u32 = n.wrapping_sub(1);
            n = __v5;
            if __v5 == 0 {
                break;
            }
        }
    }
    unsafe {
        (*s).slid = 1;
    }
}

#[cfg(all(any(unix, not(target_arch = "arm")), feature = "zlib-debug"))]
use slate_support::memcmp;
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

/// Read a new buffer from the current input stream, update the adler32
/// and total number of bytes read.  All deflate() input goes through
/// this function so some applications may wish to modify it to avoid
/// allocating a large strm->next_in buffer and copying from it.
/// (See also flush_pending()).
fn read_buf(strm: *mut z_stream_s, buf: *mut u8, size: u32) -> u32 {
    let mut len: u32 = unsafe { (*strm).avail_in };
    if len > size {
        len = size;
    }
    if len == 0 {
        return 0;
    }
    unsafe {
        (*strm).avail_in = (*strm).avail_in.wrapping_sub(len);
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*strm).next_in as *const ()) as *const core::ffi::c_void)
                    as *const u8,
                ((buf as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((len as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*strm).next_in as *const ()) as *const u8,
                (buf as *mut ()) as *mut u8,
                (len as size_t) as usize,
            )
        };
    }
    if (unsafe { (*(*strm).state).wrap }) == 1 {
        unsafe {
            (*strm).adler = adler32((*strm).adler, buf as *const u8, len);
        }
    } else {
        #[cfg(not(feature = "no-gzip"))]
        {
            if (unsafe { (*(*strm).state).wrap }) == 2 {
                unsafe {
                    (*strm).adler = crc32((*strm).adler, buf as *const u8, len);
                }
            }
        }
    }
    unsafe {
        (*strm).next_in = (*strm).next_in.add(len as usize);
        (*strm).total_in = (*strm).total_in.wrapping_add(len as c_ulong);
    }
    len
}

/// Fill the window when the lookahead becomes insufficient.
/// Updates strstart and lookahead.
///
/// IN assertion: lookahead < MIN_LOOKAHEAD
/// OUT assertions: strstart <= window_size-MIN_LOOKAHEAD
///    At least one byte has been read, or avail_in == 0; reads are
///    performed for at least two bytes (required for the zip translate_eol
///    option -- not supported here).
fn fill_window(s: *mut internal_state) {
    let mut more: u32 = 0; // Amount of free space at the end of the window.
    let wsize: u32 = unsafe { (*s).w_size };
    Assert!(
        (unsafe { (*s).lookahead }) < ((258i32 + 3i32 + 1i32) as u32),
        c"already enough lookahead".as_ptr() as *mut c_char
    );
    loop {
        more = unsafe {
            (*s).window_size
                .wrapping_sub((*s).lookahead as c_ulong)
                .wrapping_sub((*s).strstart as c_ulong) as u32
        };
        // Deal with !@#$% 64K limit:
        if ((const { core::mem::size_of::<i32>() }) as size_t) <= 2 {
            if more == 0 && (unsafe { (*s).strstart }) == 0
                && (unsafe { (*s).lookahead }) == 0 {
                more = wsize;
            } else {
                if more == (-1i32 as u32) {
                    // Very unlikely, but possible on 16 bit machine if
                    // strstart == 0 && lookahead == 1 (input done a byte at time)
                    more = more.wrapping_sub(1);
                }
            }
        }
        // If the window is almost full and there is insufficient lookahead,
        // move the upper half to the lower one to make room in the upper half.
        if (unsafe { (*s).strstart }) >= wsize.wrapping_add(MAX_DIST!(s)) {
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (((*s).window.add(wsize as usize) as *const ())
                            as *const core::ffi::c_void) as *const u8,
                        (((*s).window as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                        (((wsize as u32).wrapping_sub(more) as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        ((*s).window.add(wsize as usize) as *const ()) as *const u8,
                        ((*s).window as *mut ()) as *mut u8,
                        ((wsize as u32).wrapping_sub(more) as size_t) as usize,
                    )
                };
            }
            unsafe {
                (*s).match_start = (*s).match_start.wrapping_sub(wsize);
                (*s).strstart = (*s).strstart.wrapping_sub(wsize);
            } // we now have strstart >= MAX_DIST
            unsafe {
                (*s).block_start -= wsize as c_long;
            }
            if unsafe { (*s).insert > (*s).strstart } {
                unsafe {
                    (*s).insert = (*s).strstart;
                }
            }
            slide_hash(s);
            more = more.wrapping_add(wsize);
        }
        if (unsafe { (*(*s).strm).avail_in }) == 0 {
            break;
        }
        // If there was no sliding:
        //    strstart <= WSIZE+MAX_DIST-1 && lookahead <= MIN_LOOKAHEAD - 1 &&
        //    more == window_size - lookahead - strstart
        // => more >= window_size - (MIN_LOOKAHEAD-1 + WSIZE + MAX_DIST-1)
        // => more >= window_size - 2*WSIZE + 2
        // In the BIG_MEM or MMAP case (not yet supported),
        //   window_size == input_size + MIN_LOOKAHEAD  &&
        //   strstart + s->lookahead <= input_size => more >= MIN_LOOKAHEAD.
        // Otherwise, window_size == 2*WSIZE so more >= 2.
        // If there was sliding, more >= WSIZE. So in all cases, more >= 2.
        Assert!(more >= 2, c"more < 2".as_ptr() as *mut c_char);
        let n: u32 = unsafe {
            read_buf(
                (*s).strm,
                (*s).window.add((*s).strstart as usize).add((*s).lookahead as usize),
                more,
            )
        };
        unsafe {
            (*s).lookahead = (*s).lookahead.wrapping_add(n);
        }
        // Initialize the hash value now that we have some input:
        if (unsafe { (*s).lookahead.wrapping_add((*s).insert) }) >= 3 {
            let mut str: u32 = unsafe { (*s).strstart.wrapping_sub((*s).insert) };
            unsafe {
                (*s).ins_h = *(*s).window.add(str as usize) as u32;
                UPDATE_HASH!(
                    s,
                    (*s).ins_h,
                    *(*s).window.add(str.wrapping_add(1) as usize)
                );
            }
            while (unsafe { (*s).insert }) != 0 {
                unsafe {
                    UPDATE_HASH!(
                        s,
                        (*s).ins_h,
                        *(*s).window.add(str.wrapping_add(3).wrapping_sub(1) as usize)
                    );
                    #[cfg(not(feature = "fastest"))]
                    {
                        *(*s).prev.add((str & (*s).w_mask) as usize) = *(*s).head
                            .add((*s).ins_h as usize);
                    }
                    *(*s).head.add((*s).ins_h as usize) = str as u16;
                }
                str = str.wrapping_add(1);
                unsafe {
                    (*s).insert = (*s).insert.wrapping_sub(1);
                }
                if (unsafe { (*s).lookahead.wrapping_add((*s).insert) }) < 3 {
                    break;
                }
            }
        }
        // If the whole input has less than MIN_MATCH bytes, ins_h is garbage,
        // but this is not important since only literal bytes will be emitted.
        if !((unsafe { (*s).lookahead }) < ((258i32 + 3i32 + 1i32) as u32)
            && (unsafe { (*(*s).strm).avail_in }) != 0) {
            break;
        }
    }
    // If the WIN_INIT bytes after the end of the current data have never been
    // written, then zero those bytes in order to avoid memory check reports of
    // the use of uninitialized (or uninitialised as Julian writes) bytes by
    // the longest match routines.  Update the high water mark for the next
    // time through here.  WIN_INIT is set to MAX_MATCH since the longest match
    // routines allow scanning to strstart + MAX_MATCH, ignoring lookahead.
    if unsafe { (*s).high_water < (*s).window_size } {
        let curr: c_ulong = unsafe {
            ((*s).strstart as c_ulong).wrapping_add((*s).lookahead as c_ulong)
        };
        let mut init: c_ulong = 0;
        if (unsafe { (*s).high_water }) < curr {
            // Previous high water mark below current data -- zero WIN_INIT
            // bytes or up to end of window, whichever is less.
            init = unsafe { (*s).window_size.wrapping_sub(curr) };
            if init > 258 {
                init = 258;
            }
            unsafe {
                zmemzero__2!((*s).window.add(curr as usize), init as u32);
                (*s).high_water = curr.wrapping_add(init);
            }
        } else {
            if (unsafe { (*s).high_water }) < curr.wrapping_add(258) {
                // High water mark at or above current data, but below current data
                // plus WIN_INIT -- zero out to current data plus WIN_INIT, or up
                // to end of window, whichever is less.
                init = curr.wrapping_add(258).wrapping_sub(unsafe { (*s).high_water });
                if init > unsafe { (*s).window_size.wrapping_sub((*s).high_water) } {
                    init = unsafe { (*s).window_size.wrapping_sub((*s).high_water) };
                }
                unsafe {
                    zmemzero__2!((*s).window.add((*s).high_water as usize), init as u32);
                    (*s).high_water = (*s).high_water.wrapping_add(init);
                }
            }
        }
    }
    #[cfg(feature = "zlib-debug")]
    {
        unsafe {
            Assert!(
                ((*s).strstart as c_ulong)
                    <= (*s).window_size.wrapping_sub((258i32 + 3i32 + 1i32) as c_ulong),
                c"not enough room for search".as_ptr() as *mut c_char
            );
        }
    }
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateInit_(
    strm: *mut z_stream_s,
    level: i32,
    version: *const c_char,
    stream_size: i32,
) -> i32 {
    return deflateInit2_(strm, level, 8i32, 15i32, 8i32, 0i32, version, stream_size);
    // To do: ignore strm->next_in if we use it as window
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateInit2_(
    strm: *mut z_stream_s,
    mut level: i32,
    method: i32,
    mut windowBits: i32,
    memLevel: i32,
    strategy: i32,
    version: *const c_char,
    stream_size: i32,
) -> i32 {
    let mut wrap: i32 = 1;
    if version.is_null() || (unsafe { *version.add(0) as i32 }) != (my_version[0] as i32)
        || (stream_size as size_t) != (core::mem::size_of::<z_stream_s>() as size_t) {
        return -6;
    }
    if strm.is_null() {
        return -2;
    }
    unsafe {
        (*strm).msg = core::ptr::null_mut::<c_char>();
    }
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
    #[cfg(not(feature = "fastest"))]
    {
        if level == -1 {
            level = 6;
        }
    }
    #[cfg(feature = "fastest")]
    {
        if level != 0 {
            level = 1;
        }
    }
    if windowBits < 0 {
        // suppress zlib wrapper
        wrap = 0;
        if windowBits < -15 {
            return -2;
        }
        windowBits = -windowBits;
    } else {
        #[cfg(not(feature = "no-gzip"))]
        {
            if windowBits > 15 {
                wrap = 2; // write gzip wrapper instead
                windowBits -= 16;
            }
        }
    }
    if memLevel < 1 || memLevel > 9 || method != 8 || windowBits < 8 || windowBits > 15
        || level < 0 || level > 9 || strategy < 0 || strategy > 4
        || windowBits == 8 && wrap != 1 {
        return -2;
    }
    if windowBits == 8 {
        windowBits = 9;
    } // until 256-byte window bug fixed
    let s: *mut internal_state = ZALLOC__2!(
        strm,
        1i32,
        core::mem::size_of::<internal_state>() as size_t
    ) as *mut internal_state;
    if s.is_null() {
        return -4;
    }
    zmemzero!(s, core::mem::size_of::<internal_state>() as size_t);
    unsafe {
        (*strm).state = s;
        (*s).strm = strm;
        (*s).status = 42;
    } // to pass state test in deflateReset()
    unsafe {
        (*s).wrap = wrap;
        (*s).gzhead = core::ptr::null_mut::<gz_header_s>();
        (*s).w_bits = windowBits as u32;
        (*s).w_size = (1i32 << (*s).w_bits) as u32;
        (*s).w_mask = (*s).w_size.wrapping_sub(1);
        (*s).hash_bits = (memLevel as u32).wrapping_add(7);
        (*s).hash_size = (1i32 << (*s).hash_bits) as u32;
        (*s).hash_mask = (*s).hash_size.wrapping_sub(1);
        (*s).hash_shift = (*s).hash_bits.wrapping_add(3).wrapping_sub(1) / 3;
        (*s).window = ZALLOC!(
            strm,
            (*s).w_size,
            (2 as size_t).wrapping_mul(core::mem::size_of::<u8>() as size_t)
        ) as *mut u8;
        (*s).prev = ZALLOC!(strm, (*s).w_size, core::mem::size_of::<u16>() as size_t)
            as *mut u16;
        (*s).head = ZALLOC!(strm, (*s).hash_size, core::mem::size_of::<u16>() as size_t)
            as *mut u16;
        (*s).high_water = 0;
    } // nothing written to s->window yet
    unsafe {
        (*s).lit_bufsize = (1i32 << memLevel + 6) as u32;
    } // 16K elements by default
    // We overlay pending_buf and sym_buf. This works since the average size
    // for length/distance pairs over any compressed block is assured to be 31
    // bits or less.
    //
    // Analysis: The longest fixed codes are a length code of 8 bits plus 5
    // extra bits, for lengths 131 to 257. The longest fixed distance codes are
    // 5 bits plus 13 extra bits, for distances 16385 to 32768. The longest
    // possible fixed-codes length/distance pair is then 31 bits total.
    //
    // sym_buf starts one-fourth of the way into pending_buf. So there are
    // three bytes in sym_buf for every four bytes in pending_buf. Each symbol
    // in sym_buf is three bytes -- two for the distance and one for the
    // literal/length. As each symbol is consumed, the pointer to the next
    // sym_buf value to read moves forward three bytes. From that symbol, up to
    // 31 bits are written to pending_buf. The closest the written pending_buf
    // bits gets to the next sym_buf symbol to read is just before the last
    // code is written. At that time, 31*(n - 2) bits have been written, just
    // after 24*(n - 2) bits have been consumed from sym_buf. sym_buf starts at
    // 8*n bits into pending_buf. (Note that the symbol buffer fills when n - 1
    // symbols are written.) The closest the writing gets to what is unread is
    // then n + 14 bits. Here n is lit_bufsize, which is 16384 by default, and
    // can range from 128 to 32768.
    //
    // Therefore, at a minimum, there are 142 bits of space between what is
    // written and what is read in the overlain buffers, so the symbols cannot
    // be overwritten by the compressed data. That space is actually 139 bits,
    // due to the three-bit fixed-code block header.
    //
    // That covers the case where either Z_FIXED is specified, forcing fixed
    // codes, or when the use of fixed codes is chosen, because that choice
    // results in a smaller compressed block than dynamic codes. That latter
    // condition then assures that the above analysis also covers all dynamic
    // blocks. A dynamic-code block will only be chosen to be emitted if it has
    // fewer bits than a fixed-code block would for the same set of symbols.
    // Therefore its average symbol length is assured to be less than 31. So
    // the compressed data for a dynamic block also cannot overwrite the
    // symbols from which it is being constructed.
    unsafe {
        #[cfg(feature = "lit-mem")]
        {
            (*s).pending_buf = ZALLOC!(strm, (*s).lit_bufsize, 5i32) as *mut u8;
        }
        #[cfg(not(feature = "lit-mem"))]
        {
            (*s).pending_buf = ZALLOC!(strm, (*s).lit_bufsize, 4i32) as *mut u8;
        }
        (*s).pending_buf_size = ((*s).lit_bufsize as c_ulong).wrapping_mul(4);
    }
    if unsafe {
        (*s).window.is_null() || (*s).prev.is_null() || (*s).head.is_null()
            || (*s).pending_buf.is_null()
    } {
        unsafe {
            (*s).status = 666;
            (*strm).msg = ERR_MSG!(-4i32);
        }
        deflateEnd(strm);
        return -4;
    }
    unsafe {
        #[cfg(feature = "lit-mem")]
        {
            (*s).d_buf = (*s).pending_buf.add(((*s).lit_bufsize << 1i32) as usize)
                as *mut u16;
            (*s).l_buf = (*s).pending_buf.add(((*s).lit_bufsize << 2i32) as usize);
            (*s).sym_end = (*s).lit_bufsize.wrapping_sub(1);
        }
        #[cfg(not(feature = "lit-mem"))]
        {
            (*s).sym_buf = (*s).pending_buf.add((*s).lit_bufsize as usize);
            (*s).sym_end = (*s).lit_bufsize.wrapping_sub(1).wrapping_mul(3);
        }
    }
    // We avoid equality with lit_bufsize*3 because of wraparound at 64K
    // on 16 bit machines and because stored blocks are restricted to
    // 64K-1 bytes.
    unsafe {
        (*s).level = level;
        (*s).strategy = strategy;
        (*s).method = method as u8;
    }
    deflateReset(strm)
}

static my_version: [c_char; 15] = slate_support::__slate_chars(b"1.3.2.1-motley\0");

/// Check for a valid deflate stream state. Return 0 if ok, 1 if not.
fn deflateStateCheck(strm: *mut z_stream_s) -> i32 {
    if strm.is_null() || (unsafe { (*strm).zalloc }) == None
        || (unsafe { (*strm).zfree }) == None {
        return 1;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    #[cfg(not(feature = "no-gzip"))]
    {
        if s.is_null() || (unsafe { (*s).strm }) != strm
            || (unsafe { (*s).status }) != 42 && (unsafe { (*s).status }) != 57
                && (unsafe { (*s).status }) != 69 && (unsafe { (*s).status }) != 73
                && (unsafe { (*s).status }) != 91 && (unsafe { (*s).status }) != 103
                && (unsafe { (*s).status }) != 113 && (unsafe { (*s).status }) != 666 {
            return 1;
        }
    }
    #[cfg(feature = "no-gzip")]
    {
        if s.is_null() || (unsafe { (*s).strm }) != strm
            || (unsafe { (*s).status }) != 42 && (unsafe { (*s).status }) != 69
                && (unsafe { (*s).status }) != 73 && (unsafe { (*s).status }) != 91
                && (unsafe { (*s).status }) != 103 && (unsafe { (*s).status }) != 113
                && (unsafe { (*s).status }) != 666 {
            return 1;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateSetDictionary(
    strm: *mut z_stream_s,
    mut dictionary: *const u8,
    mut dictLength: u32,
) -> i32 {
    let mut str: u32 = 0;
    let mut n: u32 = 0;
    if deflateStateCheck(strm) != 0 || dictionary.is_null() {
        return -2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    let wrap: i32 = unsafe { (*s).wrap };
    if wrap == 2 || wrap == 1 && (unsafe { (*s).status }) != 42
        || (unsafe { (*s).lookahead }) != 0 {
        return -2;
    }
    // when using zlib wrappers, compute Adler-32 for provided dictionary
    if wrap == 1 {
        unsafe {
            (*strm).adler = adler32((*strm).adler, dictionary, dictLength);
        }
    }
    unsafe {
        (*s).wrap = 0;
    } // avoid computing Adler-32 in read_buf
    // if dictionary would fill window, just replace the history
    if dictLength >= unsafe { (*s).w_size } {
        if wrap == 0 {
            // already empty otherwise
            CLEAR_HASH!(s);
            unsafe {
                (*s).strstart = 0;
                (*s).block_start = 0;
                (*s).insert = 0;
            }
        }
        dictionary = unsafe {
            dictionary.add(dictLength.wrapping_sub((*s).w_size) as usize)
        }; // use the tail
        dictLength = unsafe { (*s).w_size };
    }
    // insert dictionary into window and hash
    let avail: u32 = unsafe { (*strm).avail_in };
    let next: *mut u8 = unsafe { (*strm).next_in };
    unsafe {
        (*strm).avail_in = dictLength;
        (*strm).next_in = dictionary as *mut u8;
    }
    fill_window(s);
    while (unsafe { (*s).lookahead }) >= 3 {
        str = unsafe { (*s).strstart };
        n = unsafe { (*s).lookahead.wrapping_sub((3i32 - 1i32) as u32) };
        loop {
            unsafe {
                UPDATE_HASH!(
                    s,
                    (*s).ins_h,
                    *(*s).window.add(str.wrapping_add(3).wrapping_sub(1) as usize)
                );
                #[cfg(not(feature = "fastest"))]
                {
                    *(*s).prev.add((str & (*s).w_mask) as usize) = *(*s).head
                        .add((*s).ins_h as usize);
                }
                *(*s).head.add((*s).ins_h as usize) = str as u16;
            }
            str = str.wrapping_add(1);
            let __v1: u32 = n.wrapping_sub(1);
            n = __v1;
            if __v1 == 0 {
                break;
            }
        }
        unsafe {
            (*s).strstart = str;
            (*s).lookahead = (3i32 - 1i32) as u32;
        }
        fill_window(s);
    }
    unsafe {
        (*s).strstart = (*s).strstart.wrapping_add((*s).lookahead);
        (*s).block_start = (*s).strstart as c_long;
        (*s).insert = (*s).lookahead;
        (*s).lookahead = 0;
    }
    let __v3: u32 = (3i32 - 1i32) as u32;
    unsafe {
        (*s).prev_length = __v3;
        (*s).match_length = __v3;
        (*s).match_available = 0;
        (*strm).next_in = next;
        (*strm).avail_in = avail;
        (*s).wrap = wrap;
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateGetDictionary(
    strm: *mut z_stream_s,
    dictionary: *mut u8,
    dictLength: *mut u32,
) -> i32 {
    let mut len: u32 = 0;
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    len = unsafe { (*s).strstart.wrapping_add((*s).lookahead) };
    if len > unsafe { (*s).w_size } {
        len = unsafe { (*s).w_size };
    }
    if !dictionary.is_null() && len != 0 {
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (((*s).window
                        .add((*s).strstart as usize)
                        .add((*s).lookahead as usize)
                        .sub(len as usize) as *const ()) as *const core::ffi::c_void)
                        as *const u8,
                    ((dictionary as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                    ((len as size_t) as usize) as usize,
                )
            };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((*s).window
                        .add((*s).strstart as usize)
                        .add((*s).lookahead as usize)
                        .sub(len as usize) as *const ()) as *const u8,
                    (dictionary as *mut ()) as *mut u8,
                    (len as size_t) as usize,
                )
            };
        }
    }
    if !dictLength.is_null() {
        unsafe {
            *dictLength = len;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateResetKeep(strm: *mut z_stream_s) -> i32 {
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    unsafe {
        (*strm).total_out = 0;
        (*strm).total_in = 0;
        (*strm).msg = core::ptr::null_mut::<c_char>();
    } // use zfree if we ever allocate msg dynamically
    unsafe {
        (*strm).data_type = 2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    unsafe {
        (*s).pending = 0;
        (*s).pending_out = (*s).pending_buf;
    }
    if (unsafe { (*s).wrap }) < 0 {
        unsafe {
            (*s).wrap = -(*s).wrap;
        } // was made negative by deflate(..., Z_FINISH);
    }
    #[cfg(not(feature = "no-gzip"))]
    {
        unsafe {
            (*s).status = if (*s).wrap == 2 { 57 } else { 42 };
        }
    }
    #[cfg(all(target_pointer_width = "64", unix, not(feature = "no-gzip")))]
    let __v0: u64 = if (unsafe { (*s).wrap }) == 2 {
        unsafe { crc32(0 as c_ulong, core::ptr::null::<u8>(), 0u32) }
    } else {
        unsafe { adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32) }
    };
    #[cfg(all(any(target_pointer_width = "32", windows), not(feature = "no-gzip")))]
    let __v0: u32 = if (unsafe { (*s).wrap }) == 2 {
        unsafe { crc32(0 as c_ulong, core::ptr::null::<u8>(), 0u32) }
    } else {
        unsafe { adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32) }
    };
    unsafe {
        #[cfg(not(feature = "no-gzip"))]
        {
            (*strm).adler = __v0;
        }
        #[cfg(feature = "no-gzip")]
        {
            (*s).status = 42;
            (*strm).adler = adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32);
        }
        (*s).last_flush = -2;
    }
    unsafe { _tr_init(s) };
    0
}

/// Initialize the "longest match" routines for a new zlib stream
fn lm_init(s: *mut internal_state) {
    unsafe {
        (*s).window_size = ((2 as c_long) as c_ulong)
            .wrapping_mul((*s).w_size as c_ulong);
    }
    CLEAR_HASH!(s);
    // Set the default configuration parameters:
    unsafe {
        (*s).max_lazy_match = configuration_table.0[(*s).level as usize].max_lazy as u32;
        (*s).good_match = configuration_table.0[(*s).level as usize].good_length as u32;
        (*s).nice_match = configuration_table.0[(*s).level as usize].nice_length as i32;
        (*s).max_chain_length = configuration_table.0[(*s).level as usize].max_chain
            as u32;
        (*s).strstart = 0;
        (*s).block_start = 0;
        (*s).lookahead = 0;
        (*s).insert = 0;
    }
    let __v0: u32 = (3i32 - 1i32) as u32;
    unsafe {
        (*s).prev_length = __v0;
        (*s).match_length = __v0;
        (*s).match_available = 0;
        (*s).ins_h = 0;
    }
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateReset(strm: *mut z_stream_s) -> i32 {
    let ret: i32 = deflateResetKeep(strm);
    if ret == 0 {
        lm_init(unsafe { (*strm).state });
    }
    ret
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateSetHeader(
    strm: *mut z_stream_s,
    head: *mut gz_header_s,
) -> i32 {
    if deflateStateCheck(strm) != 0 || (unsafe { (*(*strm).state).wrap }) != 2 {
        return -2;
    }
    unsafe {
        (*(*strm).state).gzhead = head;
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflatePending(
    strm: *mut z_stream_s,
    pending: *mut u32,
    bits: *mut i32,
) -> i32 {
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    if !bits.is_null() {
        unsafe {
            *bits = (*(*strm).state).bi_valid;
        }
    }
    if !pending.is_null() {
        unsafe {
            *pending = (*(*strm).state).pending as u32;
        }
        if unsafe { (*pending as c_ulong) != (*(*strm).state).pending } {
            unsafe {
                *pending = -1i32 as u32;
            }
            return -5;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateUsed(strm: *mut z_stream_s, bits: *mut i32) -> i32 {
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    if !bits.is_null() {
        unsafe {
            *bits = (*(*strm).state).bi_used;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflatePrime(
    strm: *mut z_stream_s,
    mut bits: i32,
    mut value: i32,
) -> i32 {
    let mut put: i32 = 0;
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    #[cfg(not(feature = "lit-mem"))]
    {
        if bits < 0 || bits > 16
            || unsafe {
                (*s).sym_buf < (*s).pending_out.offset((16i32 + 7i32 >> 3i32) as isize)
            } {
            return -5;
        }
    }
    #[cfg(feature = "lit-mem")]
    {
        if bits < 0 || bits > 16
            || unsafe {
                ((*s).d_buf as *mut u8)
                    < (*s).pending_out.offset((16i32 + 7i32 >> 3i32) as isize)
            } {
            return -5;
        }
    }
    loop {
        put = 16 - unsafe { (*s).bi_valid };
        if put > bits {
            put = bits;
        }
        unsafe {
            (*s).bi_buf = (((*s).bi_buf as i32)
                | ((((value & (1i32 << put) - 1) << (*s).bi_valid) as u16) as i32))
                as u16;
            (*s).bi_valid += put;
        }
        unsafe { _tr_flush_bits(s) };
        value >>= put;
        bits -= put;
        if bits == 0 {
            break;
        }
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateParams(
    strm: *mut z_stream_s,
    mut level: i32,
    strategy: i32,
) -> i32 {
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    #[cfg(not(feature = "fastest"))]
    {
        if level == -1 {
            level = 6;
        }
    }
    #[cfg(feature = "fastest")]
    {
        if level != 0 {
            level = 1;
        }
    }
    if level < 0 || level > 9 || strategy < 0 || strategy > 4 {
        return -2;
    }
    let func: Option<unsafe extern "C-unwind" fn(*mut internal_state, i32) -> u32> = configuration_table.0[unsafe {
        (*s).level as usize
    }].func;
    if (strategy != unsafe { (*s).strategy }
        || func != configuration_table.0[level as usize].func)
        && (unsafe { (*s).last_flush }) != -2 {
        // Flush the last buffer:
        let err: i32 = deflate(strm, 5i32);
        if err == -2 {
            return err;
        }
        #[cfg(all(target_pointer_width = "64", unix))]
        {
            if (unsafe { (*strm).avail_in }) != 0
                || (unsafe {
                    ((*s).strstart as c_long) - (*s).block_start
                        + ((*s).lookahead as c_long)
                }) != 0 {
                return -5;
            }
        }
        #[cfg(any(target_pointer_width = "32", windows))]
        {
            if (unsafe { (*strm).avail_in }) != 0
                || (unsafe {
                    ((*s).strstart as c_ulong)
                        .wrapping_sub((*s).block_start as c_ulong)
                        .wrapping_add((*s).lookahead as c_ulong)
                }) != 0 {
                return -5;
            }
        }
    }
    if (unsafe { (*s).level }) != level {
        if (unsafe { (*s).level }) == 0 && (unsafe { (*s).matches }) != 0 {
            if (unsafe { (*s).matches }) == 1 {
                slide_hash(s);
            } else {
                CLEAR_HASH!(s);
            }
            unsafe {
                (*s).matches = 0;
            }
        }
        unsafe {
            (*s).level = level;
            (*s).max_lazy_match = configuration_table.0[level as usize].max_lazy as u32;
            (*s).good_match = configuration_table.0[level as usize].good_length as u32;
            (*s).nice_match = configuration_table.0[level as usize].nice_length as i32;
            (*s).max_chain_length = configuration_table.0[level as usize].max_chain
                as u32;
        }
    }
    unsafe {
        (*s).strategy = strategy;
    }
    0
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateTune(
    strm: *mut z_stream_s,
    good_length: i32,
    max_lazy: i32,
    nice_length: i32,
    max_chain: i32,
) -> i32 {
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    unsafe {
        (*s).good_match = good_length as u32;
        (*s).max_lazy_match = max_lazy as u32;
        (*s).nice_match = nice_length;
        (*s).max_chain_length = max_chain as u32;
    }
    0
}

/// For the default windowBits of 15 and memLevel of 8, this function returns a
/// close to exact, as well as small, upper bound on the compressed size. This
/// is an expansion of ~0.03%, plus a small constant.
///
/// For any setting other than those defaults for windowBits and memLevel, one
/// of two worst case bounds is returned. This is at most an expansion of ~4% or
/// ~13%, plus a small constant.
///
/// Both the 0.03% and 4% derive from the overhead of stored blocks. The first
/// one is for stored blocks of 16383 bytes (memLevel == 8), whereas the second
/// is for stored blocks of 127 bytes (the worst case memLevel == 1). The
/// expansion results from five bytes of header for each stored block.
///
/// The larger expansion of 13% results from a window size less than or equal to
/// the symbols buffer size (windowBits <= memLevel + 7). In that case some of
/// the data being compressed may have slid out of the sliding window, impeding
/// a stored block from being emitted. Then the only choice is a fixed or
/// dynamic block, where a fixed block limits the maximum expansion to 9 bits
/// per 8-bit byte, plus 10 bits for every block. The smallest block size for
/// which this can occur is 255 (memLevel == 2).
///
/// Shifts are used to approximate divisions, for speed.
#[unsafe(no_mangle)]
extern "C-unwind" fn deflateBound_z(strm: *mut z_stream_s, sourceLen: size_t) -> size_t {
    let mut s: *mut internal_state = unsafe { core::mem::zeroed() };
    let mut fixedlen: size_t = 0;
    let mut storelen: size_t = 0;
    let mut wraplen: size_t = 0;
    let mut bound: size_t = 0;
    // upper bound for fixed blocks with 9-bit literals and length 255
    // (memLevel == 2, which is the lowest that may not use stored blocks) --
    // ~13% overhead plus a small constant
    fixedlen = sourceLen
        .wrapping_add(sourceLen >> 3i32)
        .wrapping_add(sourceLen >> 8i32)
        .wrapping_add(sourceLen >> 9i32)
        .wrapping_add(4);
    if fixedlen < sourceLen {
        fixedlen = -1i32 as size_t;
    }
    // upper bound for stored blocks with length 127 (memLevel == 1) --
    // ~4% overhead plus a small constant
    storelen = sourceLen
        .wrapping_add(sourceLen >> 5i32)
        .wrapping_add(sourceLen >> 7i32)
        .wrapping_add(sourceLen >> 11i32)
        .wrapping_add(7);
    if storelen < sourceLen {
        storelen = -1i32 as size_t;
    }
    // if can't get parameters, return larger bound plus a wrapper
    if deflateStateCheck(strm) != 0 {
        bound = if fixedlen > storelen { fixedlen } else { storelen };
        return if bound.wrapping_add(18) < bound {
            -1i32 as size_t
        } else {
            bound.wrapping_add(18)
        };
    }
    // compute wrapper length
    s = unsafe { (*strm).state };
    #[cfg(not(feature = "no-gzip"))]
    {
        match if (unsafe { (*s).wrap }) < 0 {
            -unsafe { (*s).wrap }
        } else {
            unsafe { (*s).wrap }
        } {
            0 => {
                wraplen = 0; // raw deflate
            }
            1 => {
                wraplen = (6i32
                    + if (unsafe { (*s).strstart }) != 0 { 4i32 } else { 0i32 })
                    as size_t; // zlib wrapper
            }
            2 => {
                wraplen = 18; // gzip wrapper
                if !unsafe { (*s).gzhead.is_null() } {
                    // user-supplied gzip header
                    let mut str: *mut u8 = unsafe { core::mem::zeroed() };
                    if !unsafe { (*(*s).gzhead).extra.is_null() } {
                        wraplen = wraplen
                            .wrapping_add(
                                2u32.wrapping_add(unsafe { (*(*s).gzhead).extra_len })
                                    as size_t,
                            );
                    }
                    str = unsafe { (*(*s).gzhead).name };
                    if !str.is_null() {
                        loop {
                            wraplen = wraplen.wrapping_add(1);
                            let __v2: *mut u8 = str;
                            str = unsafe { __v2.add(1) };
                            if (unsafe { *__v2 }) == 0 {
                                break;
                            }
                        }
                    }
                    str = unsafe { (*(*s).gzhead).comment };
                    if !str.is_null() {
                        loop {
                            wraplen = wraplen.wrapping_add(1);
                            let __v4: *mut u8 = str;
                            str = unsafe { __v4.add(1) };
                            if (unsafe { *__v4 }) == 0 {
                                break;
                            }
                        }
                    }
                    if (unsafe { (*(*s).gzhead).hcrc }) != 0 {
                        wraplen = wraplen.wrapping_add(2);
                    }
                }
            }
            _ => {
                wraplen = 18; // for compiler happiness
            }
        }
    }
    #[cfg(feature = "no-gzip")]
    {
        match if (unsafe { (*s).wrap }) < 0 {
            -unsafe { (*s).wrap }
        } else {
            unsafe { (*s).wrap }
        } {
            0 => {
                wraplen = 0; // raw deflate
            }
            1 => {
                wraplen = (6i32
                    + if (unsafe { (*s).strstart }) != 0 { 4i32 } else { 0i32 })
                    as size_t; // zlib wrapper
            }
            _ => {
                wraplen = 18; // for compiler happiness
            }
        }
    }
    // if not default parameters, return one of the conservative bounds
    if (unsafe { (*s).w_bits }) != 15
        || (unsafe { (*s).hash_bits }) != ((8i32 + 7i32) as u32) {
        bound = if (unsafe { (*s).w_bits <= (*s).hash_bits })
            && (unsafe { (*s).level }) != 0 {
            fixedlen
        } else {
            storelen
        };
        return if bound.wrapping_add(wraplen) < bound {
            -1i32 as size_t
        } else {
            bound.wrapping_add(wraplen)
        };
    }
    // default settings: return tight bound for that case -- ~0.03% overhead
    // plus a small constant
    bound = sourceLen
        .wrapping_add(sourceLen >> 12i32)
        .wrapping_add(sourceLen >> 14i32)
        .wrapping_add(sourceLen >> 25i32)
        .wrapping_add(13)
        .wrapping_sub(6)
        .wrapping_add(wraplen);
    if bound < sourceLen { -1i32 as size_t } else { bound }
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateBound(strm: *mut z_stream_s, sourceLen: c_ulong) -> c_ulong {
    let bound: size_t = deflateBound_z(strm, sourceLen as size_t);
    #[cfg(any(unix, target_pointer_width = "32"))]
    {
        return if (bound as c_ulong) != (bound as c_ulong) {
            -1i32 as c_ulong
        } else {
            bound as c_ulong
        };
    }
    #[cfg(all(target_pointer_width = "64", windows))]
    {
        return if ((bound as c_ulong) as size_t) != bound {
            -1i32 as c_ulong
        } else {
            bound as c_ulong
        };
    }
}

/// Put a short in the pending buffer. The 16-bit value is put in MSB order.
/// IN assertion: the stream state is correct and there is enough room in
/// pending_buf.
fn putShortMSB(s: *mut internal_state, b: u32) {
    put_byte__2!(s, (b >> 8i32) as u8);
    put_byte__2!(s, (b & 0xff) as u8);
}

/// Flush as much pending output as possible. All deflate() output, except for
/// some deflate_stored() output, goes through this function so some
/// applications may wish to modify it to avoid allocating a large
/// strm->next_out buffer and copying into it. (See also read_buf()).
fn flush_pending(strm: *mut z_stream_s) {
    let s: *mut internal_state = unsafe { (*strm).state };
    unsafe { _tr_flush_bits(s) };
    let len: u32 = unsafe {
        if (*s).pending > ((*strm).avail_out as c_ulong) {
            (*strm).avail_out
        } else {
            (*s).pending as u32
        }
    };
    if len == 0 {
        return;
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*s).pending_out as *const ()) as *const core::ffi::c_void)
                    as *const u8,
                (((*strm).next_out as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((len as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*s).pending_out as *const ()) as *const u8,
                ((*strm).next_out as *mut ()) as *mut u8,
                (len as size_t) as usize,
            )
        };
    }
    unsafe {
        (*strm).next_out = (*strm).next_out.add(len as usize);
        (*s).pending_out = (*s).pending_out.add(len as usize);
        (*strm).total_out = (*strm).total_out.wrapping_add(len as c_ulong);
        (*strm).avail_out = (*strm).avail_out.wrapping_sub(len);
        (*s).pending = (*s).pending.wrapping_sub(len as c_ulong);
    }
    if (unsafe { (*s).pending }) == 0 {
        unsafe {
            (*s).pending_out = (*s).pending_buf;
        }
    }
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflate(mut strm: *mut z_stream_s, flush: i32) -> i32 {
    // value of flush param for previous deflate call
    if deflateStateCheck(strm) != 0 || flush > 5 || flush < 0 {
        return -2;
    }
    let s: *mut internal_state = unsafe { (*strm).state };
    if (unsafe { (*strm).next_out.is_null() })
        || (unsafe { (*strm).avail_in }) != 0 && unsafe { (*strm).next_in.is_null() }
        || (unsafe { (*s).status }) == 666 && flush != 4 {
        ERR_RETURN!(strm, -2i32);
    }
    if (unsafe { (*strm).avail_out }) == 0 {
        ERR_RETURN!(strm, -5i32);
    }
    let old_flush: i32 = unsafe { (*s).last_flush };
    unsafe {
        (*s).last_flush = flush;
    }
    // Flush as much pending output as possible
    if (unsafe { (*s).pending }) != 0 {
        flush_pending(strm);
        if (unsafe { (*strm).avail_out }) == 0 {
            // Since avail_out is 0, deflate will be called again with
            // more output space, but possibly with both pending and
            // avail_in equal to zero. There won't be anything to do,
            // but this is not an error situation so make sure we
            // return OK instead of BUF_ERROR at next call of deflate:
            unsafe {
                (*s).last_flush = -1;
            }
            return 0;
        }
        // Make sure there is something to do and avoid duplicate consecutive
        // flushes. For repeated and useless calls with Z_FINISH, we keep
        // returning Z_STREAM_END instead of Z_BUF_ERROR.
    } else {
        if (unsafe { (*strm).avail_in }) == 0 && RANK!(flush) <= RANK!(old_flush)
            && flush != 4 {
            ERR_RETURN!(strm, -5i32);
        }
    }
    // User must not provide more input after the first FINISH:
    if (unsafe { (*s).status }) == 666 && (unsafe { (*strm).avail_in }) != 0 {
        ERR_RETURN!(strm, -5i32);
    }
    // Write the header
    if (unsafe { (*s).status }) == 42 && (unsafe { (*s).wrap }) == 0 {
        unsafe {
            (*s).status = 113;
        }
    }
    if (unsafe { (*s).status }) == 42 {
        // zlib header
        let mut header: u32 = 8u32
            .wrapping_add((unsafe { (*s).w_bits.wrapping_sub(8) }) << 4i32) << 8i32;
        let mut level_flags: u32 = 0;
        if (unsafe { (*s).strategy }) >= 2 || (unsafe { (*s).level }) < 2 {
            level_flags = 0;
        } else {
            if (unsafe { (*s).level }) < 6 {
                level_flags = 1;
            } else {
                if (unsafe { (*s).level }) == 6 {
                    level_flags = 2;
                } else {
                    level_flags = 3;
                }
            }
        }
        header |= level_flags << 6i32;
        if (unsafe { (*s).strstart }) != 0 {
            header |= 0x20;
        }
        header = header.wrapping_add(31u32.wrapping_sub(header % 31));
        putShortMSB(s, header);
        // Save the adler32 of the preset dictionary:
        if (unsafe { (*s).strstart }) != 0 {
            putShortMSB(s, ((unsafe { (*strm).adler }) >> 16i32) as u32);
            putShortMSB(s, ((unsafe { (*strm).adler }) & 0xffff) as u32);
        }
        unsafe {
            (*strm).adler = adler32(0 as c_ulong, core::ptr::null::<u8>(), 0u32);
            (*s).status = 113;
        }
        // Compression must start with an empty pending buffer
        flush_pending(strm);
        if (unsafe { (*s).pending }) != 0 {
            unsafe {
                (*s).last_flush = -1;
            }
            return 0;
        }
    }
    #[cfg(not(feature = "no-gzip"))]
    {
        if (unsafe { (*s).status }) == 57 {
            // gzip header
            unsafe {
                (*strm).adler = crc32(0 as c_ulong, core::ptr::null::<u8>(), 0u32);
            }
            put_byte__2!(s, 31i32);
            put_byte__2!(s, 139i32);
            put_byte__2!(s, 8i32);
            if unsafe { (*s).gzhead.is_null() } {
                put_byte__2!(s, 0i32);
                put_byte__2!(s, 0i32);
                put_byte__2!(s, 0i32);
                put_byte__2!(s, 0i32);
                put_byte__2!(s, 0i32);
                put_byte!(
                    s,
                    if (unsafe { (*s).level }) == 9 {
                        2i32
                    } else if (unsafe { (*s).strategy }) >= 2
                        || (unsafe { (*s).level }) < 2 {
                        4i32
                    } else {
                        0i32
                    }
                );
                #[cfg(all(not(target_os = "macos"), unix))]
                {
                    put_byte__2!(s, 3i32);
                }
                #[cfg(target_os = "macos")]
                {
                    put_byte__2!(s, 19i32);
                }
                #[cfg(windows)]
                {
                    put_byte__2!(s, 10i32);
                }
                unsafe {
                    (*s).status = 113;
                }
                // Compression must start with an empty pending buffer
                flush_pending(strm);
                if (unsafe { (*s).pending }) != 0 {
                    unsafe {
                        (*s).last_flush = -1;
                    }
                    return 0;
                }
            } else {
                put_byte!(
                    s,
                    (if (unsafe { (*(*s).gzhead).text }) != 0 { 1i32 } else { 0i32 })
                        + if (unsafe { (*(*s).gzhead).hcrc }) != 0 { 2i32 } else { 0i32 }
                        + if unsafe { (*(*s).gzhead).extra.is_null() } {
                            0i32
                        } else {
                            4i32
                        }
                        + if unsafe { (*(*s).gzhead).name.is_null() } {
                            0i32
                        } else {
                            8i32
                        }
                        + if unsafe { (*(*s).gzhead).comment.is_null() } {
                            0i32
                        } else {
                            16i32
                        }
                );
                put_byte!(s, ((unsafe { (*(*s).gzhead).time }) & 0xff) as u8);
                put_byte!(s, ((unsafe { (*(*s).gzhead).time }) >> 8i32 & 0xff) as u8);
                put_byte!(s, ((unsafe { (*(*s).gzhead).time }) >> 16i32 & 0xff) as u8);
                put_byte!(s, ((unsafe { (*(*s).gzhead).time }) >> 24i32 & 0xff) as u8);
                put_byte!(
                    s,
                    if (unsafe { (*s).level }) == 9 {
                        2i32
                    } else if (unsafe { (*s).strategy }) >= 2
                        || (unsafe { (*s).level }) < 2 {
                        4i32
                    } else {
                        0i32
                    }
                );
                put_byte!(s, (unsafe { (*(*s).gzhead).os }) & 0xff);
                if !unsafe { (*(*s).gzhead).extra.is_null() } {
                    put_byte!(s, (unsafe { (*(*s).gzhead).extra_len }) & 0xff);
                    put_byte!(s, (unsafe { (*(*s).gzhead).extra_len }) >> 8i32 & 0xff);
                }
                if (unsafe { (*(*s).gzhead).hcrc }) != 0 {
                    unsafe {
                        (*strm).adler = crc32_z(
                            (*strm).adler,
                            (*s).pending_buf as *const u8,
                            (*s).pending as size_t,
                        );
                    }
                }
                unsafe {
                    (*s).gzindex = 0;
                    (*s).status = 69;
                }
            }
        }
        if (unsafe { (*s).status }) == 69 {
            if !unsafe { (*(*s).gzhead).extra.is_null() } {
                let mut beg: c_ulong = unsafe {
                    (*s).pending
                }; // start of bytes to update crc
                let mut left: c_ulong = (((unsafe { (*(*s).gzhead).extra_len }) & 0xffff)
                        as c_ulong)
                    .wrapping_sub(unsafe { (*s).gzindex });
                while unsafe {
                    (*s).pending.wrapping_add(left) > (*s).pending_buf_size
                } {
                    let copy: c_ulong = unsafe {
                        (*s).pending_buf_size.wrapping_sub((*s).pending)
                    };
                    #[cfg(any(unix, not(target_arch = "arm")))]
                    {
                        unsafe {
                            core::ptr::copy_nonoverlapping(
                                (((*(*s).gzhead).extra.add((*s).gzindex as usize)
                                    as *const ()) as *const core::ffi::c_void) as *const u8,
                                (((*s).pending_buf.add((*s).pending as usize) as *mut ())
                                    as *mut core::ffi::c_void) as *mut u8,
                                ((copy as size_t) as usize) as usize,
                            )
                        };
                    }
                    #[cfg(all(target_arch = "arm", windows))]
                    {
                        unsafe {
                            core::ptr::copy_nonoverlapping(
                                ((*(*s).gzhead).extra.add((*s).gzindex as usize)
                                    as *const ()) as *const u8,
                                ((*s).pending_buf.add((*s).pending as usize) as *mut ())
                                    as *mut u8,
                                (copy as size_t) as usize,
                            )
                        };
                    }
                    unsafe {
                        (*s).pending = (*s).pending_buf_size;
                    }
                    HCRC_UPDATE!(beg, s, strm);
                    unsafe {
                        (*s).gzindex = (*s).gzindex.wrapping_add(copy);
                    }
                    flush_pending(strm);
                    if (unsafe { (*s).pending }) != 0 {
                        unsafe {
                            (*s).last_flush = -1;
                        }
                        return 0;
                    }
                    beg = 0;
                    left = left.wrapping_sub(copy);
                }
                #[cfg(any(unix, not(target_arch = "arm")))]
                {
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            (((*(*s).gzhead).extra.add((*s).gzindex as usize)
                                as *const ()) as *const core::ffi::c_void) as *const u8,
                            (((*s).pending_buf.add((*s).pending as usize) as *mut ())
                                as *mut core::ffi::c_void) as *mut u8,
                            ((left as size_t) as usize) as usize,
                        )
                    };
                }
                #[cfg(all(target_arch = "arm", windows))]
                {
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            ((*(*s).gzhead).extra.add((*s).gzindex as usize)
                                as *const ()) as *const u8,
                            ((*s).pending_buf.add((*s).pending as usize) as *mut ())
                                as *mut u8,
                            (left as size_t) as usize,
                        )
                    };
                }
                unsafe {
                    (*s).pending = (*s).pending.wrapping_add(left);
                }
                HCRC_UPDATE!(beg, s, strm);
                unsafe {
                    (*s).gzindex = 0;
                }
            }
            unsafe {
                (*s).status = 73;
            }
        }
        if (unsafe { (*s).status }) == 73 {
            if !unsafe { (*(*s).gzhead).name.is_null() } {
                let mut beg: c_ulong = unsafe {
                    (*s).pending
                }; // start of bytes to update crc
                let mut val: i32 = 0;
                loop {
                    if unsafe { (*s).pending == (*s).pending_buf_size } {
                        HCRC_UPDATE!(beg, s, strm);
                        flush_pending(strm);
                        if (unsafe { (*s).pending }) != 0 {
                            unsafe {
                                (*s).last_flush = -1;
                            }
                            return 0;
                        }
                        beg = 0;
                    }
                    let __v68: *mut u8 = unsafe { (*(*s).gzhead).name };
                    let __v69: *mut internal_state = s;
                    let __v70: c_ulong = unsafe { (*__v69).gzindex };
                    unsafe {
                        (*__v69).gzindex = __v70.wrapping_add(1);
                    }
                    val = unsafe { *__v68.add(__v70 as usize) as i32 };
                    put_byte__2!(s, val);
                    if val == 0 {
                        break;
                    }
                }
                HCRC_UPDATE!(beg, s, strm);
                unsafe {
                    (*s).gzindex = 0;
                }
            }
            unsafe {
                (*s).status = 91;
            }
        }
        if (unsafe { (*s).status }) == 91 {
            if !unsafe { (*(*s).gzhead).comment.is_null() } {
                let mut beg: c_ulong = unsafe {
                    (*s).pending
                }; // start of bytes to update crc
                let mut val: i32 = 0;
                loop {
                    if unsafe { (*s).pending == (*s).pending_buf_size } {
                        HCRC_UPDATE!(beg, s, strm);
                        flush_pending(strm);
                        if (unsafe { (*s).pending }) != 0 {
                            unsafe {
                                (*s).last_flush = -1;
                            }
                            return 0;
                        }
                        beg = 0;
                    }
                    let __v75: *mut u8 = unsafe { (*(*s).gzhead).comment };
                    let __v76: *mut internal_state = s;
                    let __v77: c_ulong = unsafe { (*__v76).gzindex };
                    unsafe {
                        (*__v76).gzindex = __v77.wrapping_add(1);
                    }
                    val = unsafe { *__v75.add(__v77 as usize) as i32 };
                    put_byte__2!(s, val);
                    if val == 0 {
                        break;
                    }
                }
                HCRC_UPDATE!(beg, s, strm);
            }
            unsafe {
                (*s).status = 103;
            }
        }
        if (unsafe { (*s).status }) == 103 {
            if (unsafe { (*(*s).gzhead).hcrc }) != 0 {
                if unsafe { (*s).pending.wrapping_add(2) > (*s).pending_buf_size } {
                    flush_pending(strm);
                    if (unsafe { (*s).pending }) != 0 {
                        unsafe {
                            (*s).last_flush = -1;
                        }
                        return 0;
                    }
                }
                put_byte!(s, ((unsafe { (*strm).adler }) & 0xff) as u8);
                put_byte!(s, ((unsafe { (*strm).adler }) >> 8i32 & 0xff) as u8);
                unsafe {
                    (*strm).adler = crc32(0 as c_ulong, core::ptr::null::<u8>(), 0u32);
                }
            }
            unsafe {
                (*s).status = 113;
            }
            // Compression must start with an empty pending buffer
            flush_pending(strm);
            if (unsafe { (*s).pending }) != 0 {
                unsafe {
                    (*s).last_flush = -1;
                }
                return 0;
            }
        }
    }
    // Start a new block or continue the current one.
    if (unsafe { (*strm).avail_in }) != 0 || (unsafe { (*s).lookahead }) != 0
        || flush != 0 && (unsafe { (*s).status }) != 666 {
        let __v90: u32 = if (unsafe { (*s).level }) == 0 {
            deflate_stored(s, flush)
        } else {
            let __v91: u32 = if (unsafe { (*s).strategy }) == 2 {
                deflate_huff(s, flush)
            } else {
                let __v92: u32 = if (unsafe { (*s).strategy }) == 3 {
                    deflate_rle(s, flush)
                } else {
                    unsafe {
                        configuration_table.0[(*s).level as usize].func
                            .unwrap()(s, flush)
                    }
                };
                __v92
            };
            __v91
        };
        let bstate: u32 = __v90;
        if bstate == finish_started || bstate == finish_done {
            unsafe {
                (*s).status = 666;
            }
        }
        if bstate == need_more || bstate == finish_started {
            if (unsafe { (*strm).avail_out }) == 0 {
                unsafe {
                    (*s).last_flush = -1;
                } // avoid BUF_ERROR next call, see above
            }
            return 0;
            // If flush != Z_NO_FLUSH && avail_out == 0, the next call
            // of deflate should use the same flush parameter to make sure
            // that the flush is complete. So we don't have to output an
            // empty block here, this will be done at next call. This also
            // ensures that for a very small output buffer, we emit at most
            // one empty block.
        }
        if bstate == block_done {
            if flush == 1 {
                unsafe { _tr_align(s) };
            } else {
                if flush != 5 {
                    // FULL_FLUSH or SYNC_FLUSH
                    unsafe {
                        _tr_stored_block(
                            s,
                            core::ptr::null_mut::<c_char>(),
                            0 as c_ulong,
                            0i32,
                        )
                    };
                    // For a full flush, this empty block will be recognized
                    // as a special marker by inflate_sync().
                    if flush == 3 {
                        CLEAR_HASH!(s); // forget history
                        if (unsafe { (*s).lookahead }) == 0 {
                            unsafe {
                                (*s).strstart = 0;
                                (*s).block_start = 0;
                                (*s).insert = 0;
                            }
                        }
                    }
                }
            }
            flush_pending(strm);
            if (unsafe { (*strm).avail_out }) == 0 {
                unsafe {
                    (*s).last_flush = -1;
                } // avoid BUF_ERROR at next call, see above
                return 0;
            }
        }
    }
    if flush != 4 {
        return 0;
    }
    if (unsafe { (*s).wrap }) <= 0 {
        return 1;
    }
    // Write the trailer
    #[cfg(not(feature = "no-gzip"))]
    {
        if (unsafe { (*s).wrap }) == 2 {
            put_byte!(s, ((unsafe { (*strm).adler }) & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).adler }) >> 8i32 & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).adler }) >> 16i32 & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).adler }) >> 24i32 & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).total_in }) & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).total_in }) >> 8i32 & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).total_in }) >> 16i32 & 0xff) as u8);
            put_byte!(s, ((unsafe { (*strm).total_in }) >> 24i32 & 0xff) as u8);
        } else {
            putShortMSB(s, ((unsafe { (*strm).adler }) >> 16i32) as u32);
            putShortMSB(s, ((unsafe { (*strm).adler }) & 0xffff) as u32);
        }
    }
    #[cfg(feature = "no-gzip")]
    {
        putShortMSB(s, ((unsafe { (*strm).adler }) >> 16i32) as u32);
        putShortMSB(s, ((unsafe { (*strm).adler }) & 0xffff) as u32);
    }
    flush_pending(strm);
    // If avail_out is zero, the application will call deflate again
    // to flush the rest.
    if (unsafe { (*s).wrap }) > 0 {
        unsafe {
            (*s).wrap = -(*s).wrap;
        }
    } // write the trailer only once!
    ((unsafe { (*s).pending }) == 0) as i32
}

#[unsafe(no_mangle)]
extern "C-unwind" fn deflateEnd(strm: *mut z_stream_s) -> i32 {
    if deflateStateCheck(strm) != 0 {
        return -2;
    }
    let status: i32 = unsafe { (*(*strm).state).status };
    // Deallocate in reverse order of allocations:
    unsafe {
        TRY_FREE!(strm, (*(*strm).state).pending_buf);
        TRY_FREE!(strm, (*(*strm).state).head);
        TRY_FREE!(strm, (*(*strm).state).prev);
        TRY_FREE!(strm, (*(*strm).state).window);
        ZFREE!(strm, (*strm).state);
        (*strm).state = core::ptr::null_mut::<internal_state>();
    }
    if status == 113 { -3 } else { 0 }
}

/// Copy the source state to the destination state.
/// To simplify the source, this is not supported for 16-bit MSDOS (which
/// doesn't have enough memory anyway to duplicate compression states).
#[unsafe(no_mangle)]
extern "C-unwind" fn deflateCopy(dest: *mut z_stream_s, source: *mut z_stream_s) -> i32 {
    if deflateStateCheck(source) != 0 || dest.is_null() {
        return -2;
    }
    let ss: *mut internal_state = unsafe { (*source).state };
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((source as *const ()) as *const core::ffi::c_void) as *const u8,
                ((dest as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((core::mem::size_of::<z_stream_s>() as size_t) as usize) as usize,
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
    }
    let ds: *mut internal_state = ZALLOC__2!(
        dest,
        1i32,
        core::mem::size_of::<internal_state>() as size_t
    ) as *mut internal_state;
    if ds.is_null() {
        return -4;
    }
    zmemzero!(ds, core::mem::size_of::<internal_state>() as size_t);
    unsafe {
        (*dest).state = ds;
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((ss as *const ()) as *const core::ffi::c_void) as *const u8,
                ((ds as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((core::mem::size_of::<internal_state>() as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (ss as *const ()) as *const u8,
                (ds as *mut ()) as *mut u8,
                (core::mem::size_of::<internal_state>() as size_t) as usize,
            )
        };
    }
    unsafe {
        (*ds).strm = dest;
        (*ds).window = ZALLOC!(
            dest,
            (*ds).w_size,
            (2 as size_t).wrapping_mul(core::mem::size_of::<u8>() as size_t)
        ) as *mut u8;
        (*ds).prev = ZALLOC!(dest, (*ds).w_size, core::mem::size_of::<u16>() as size_t)
            as *mut u16;
        (*ds).head = ZALLOC!(
            dest,
            (*ds).hash_size,
            core::mem::size_of::<u16>() as size_t
        ) as *mut u16;
        #[cfg(feature = "lit-mem")]
        {
            (*ds).pending_buf = ZALLOC!(dest, (*ds).lit_bufsize, 5i32) as *mut u8;
        }
        #[cfg(not(feature = "lit-mem"))]
        {
            (*ds).pending_buf = ZALLOC!(dest, (*ds).lit_bufsize, 4i32) as *mut u8;
        }
    }
    if unsafe {
        (*ds).window.is_null() || (*ds).prev.is_null() || (*ds).head.is_null()
            || (*ds).pending_buf.is_null()
    } {
        deflateEnd(dest);
        return -4;
    }
    // following zmemcpy's do not work for 16-bit MSDOS
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).window as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).window as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ss).high_water as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(target_pointer_width = "64")]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).prev as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).prev as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((if (*ss).slid != 0
                        || (*ss).strstart.wrapping_sub((*ss).insert) > (*ds).w_size {
                        (*ds).w_size
                    } else {
                        (*ss).strstart.wrapping_sub((*ss).insert)
                    }) as size_t)
                    .wrapping_mul(core::mem::size_of::<u16>() as size_t) as usize)
                    as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).head as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).head as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ds).hash_size as size_t)
                    .wrapping_mul(core::mem::size_of::<u16>() as size_t) as usize)
                    as usize,
            )
        };
    }
    #[cfg(any(all(target_arch = "arm", unix), target_arch = "x86"))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).prev as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).prev as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                ((if (*ss).slid != 0
                        || (*ss).strstart.wrapping_sub((*ss).insert) > (*ds).w_size {
                        (*ds).w_size
                    } else {
                        (*ss).strstart.wrapping_sub((*ss).insert)
                    }
                    .wrapping_mul(core::mem::size_of::<u16>() as u32) as size_t)
                    as usize) as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).head as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).head as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ds).hash_size.wrapping_mul(core::mem::size_of::<u16>() as u32)
                    as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).window as *const ()) as *const u8,
                ((*ds).window as *mut ()) as *mut u8,
                ((*ss).high_water as size_t) as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).prev as *const ()) as *const u8,
                ((*ds).prev as *mut ()) as *mut u8,
                (if (*ss).slid != 0
                        || (*ss).strstart.wrapping_sub((*ss).insert) > (*ds).w_size {
                        (*ds).w_size
                    } else {
                        (*ss).strstart.wrapping_sub((*ss).insert)
                    }
                    .wrapping_mul(core::mem::size_of::<u16>() as u32) as size_t) as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).head as *const ()) as *const u8,
                ((*ds).head as *mut ()) as *mut u8,
                ((*ds).hash_size.wrapping_mul(core::mem::size_of::<u16>() as u32)
                    as size_t) as usize,
            )
        };
    }
    unsafe {
        (*ds).pending_out = (*ds).pending_buf
            .offset(
                ((*ss).pending_out.offset_from((*ss).pending_buf as *mut u8)
                    as ptrdiff_t) as isize,
            );
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).pending_out as *const ()) as *const core::ffi::c_void)
                    as *const u8,
                (((*ds).pending_out as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ss).pending as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).pending_out as *const ()) as *const u8,
                ((*ds).pending_out as *mut ()) as *mut u8,
                ((*ss).pending as size_t) as usize,
            )
        };
    }
    unsafe {
        #[cfg(feature = "lit-mem")]
        {
            (*ds).d_buf = (*ds).pending_buf.add(((*ds).lit_bufsize << 1i32) as usize)
                as *mut u16;
            (*ds).l_buf = (*ds).pending_buf.add(((*ds).lit_bufsize << 2i32) as usize);
        }
        #[cfg(not(feature = "lit-mem"))]
        {
            (*ds).sym_buf = (*ds).pending_buf.add((*ds).lit_bufsize as usize);
        }
    }
    #[cfg(all(target_pointer_width = "64", feature = "lit-mem"))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).d_buf as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).d_buf as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ss).sym_next as size_t)
                    .wrapping_mul(core::mem::size_of::<u16>() as size_t) as usize)
                    as usize,
            )
        };
    }
    #[cfg(all(any(all(target_arch = "arm", unix), target_arch = "x86"), feature = "lit-mem"))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).d_buf as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).d_buf as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ss).sym_next.wrapping_mul(core::mem::size_of::<u16>() as u32)
                    as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(any(unix, not(target_arch = "arm")), feature = "lit-mem"))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).l_buf as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).l_buf as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ss).sym_next as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows, feature = "lit-mem"))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).d_buf as *const ()) as *const u8,
                ((*ds).d_buf as *mut ()) as *mut u8,
                ((*ss).sym_next.wrapping_mul(core::mem::size_of::<u16>() as u32)
                    as size_t) as usize,
            )
        };
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).l_buf as *const ()) as *const u8,
                ((*ds).l_buf as *mut ()) as *mut u8,
                ((*ss).sym_next as size_t) as usize,
            )
        };
    }
    #[cfg(all(any(unix, not(target_arch = "arm")), not(feature = "lit-mem")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                (((*ss).sym_buf as *const ()) as *const core::ffi::c_void) as *const u8,
                (((*ds).sym_buf as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (((*ss).sym_next as size_t) as usize) as usize,
            )
        };
    }
    #[cfg(all(target_arch = "arm", windows, not(feature = "lit-mem")))]
    {
        unsafe {
            core::ptr::copy_nonoverlapping(
                ((*ss).sym_buf as *const ()) as *const u8,
                ((*ds).sym_buf as *mut ()) as *mut u8,
                ((*ss).sym_next as size_t) as usize,
            )
        };
    }
    unsafe {
        (*ds).l_desc.dyn_tree = (*ds).dyn_ltree.as_mut_ptr();
        (*ds).d_desc.dyn_tree = (*ds).dyn_dtree.as_mut_ptr();
        (*ds).bl_desc.dyn_tree = (*ds).bl_tree.as_mut_ptr();
    }
    0
}

#[cfg(all(not(feature = "fastest"), not(feature = "zlib-debug")))]
/// Set match_start to the longest match starting at the given string and
/// return its length. Matches shorter or equal to prev_length are discarded,
/// in which case the result is equal to prev_length and match_start is
/// garbage.
/// IN assertions: cur_match is the head of the hash chain for the current
///   string (strstart) and its distance is <= MAX_DIST, and prev_length >= 1
/// OUT assertion: the match length is not greater than s->lookahead.
fn longest_match(s: *mut internal_state, mut cur_match: u32) -> u32 {
    let mut chain_length: u32 = unsafe {
        (*s).max_chain_length
    }; // max hash chain length
    let mut scan: *mut u8 = unsafe {
        (*s).window.add((*s).strstart as usize)
    }; // current string
    let mut r#match: *mut u8 = unsafe { core::mem::zeroed() }; // matched string
    // length of current match
    let mut best_len: i32 = unsafe {
        (*s).prev_length as i32
    }; // best match length so far
    let mut nice_match: i32 = unsafe { (*s).nice_match }; // stop if match long enough
    let limit: u32 = if (unsafe { (*s).strstart }) > (MAX_DIST!(s) as u32) {
        unsafe { (*s).strstart.wrapping_sub(MAX_DIST!(s) as u32) }
    } else {
        0
    };
    // Stop when cur_match becomes <= limit. To simplify the code,
    // we prevent matches with the string of window index 0.
    let prev: *mut u16 = unsafe { (*s).prev };
    let wmask: u32 = unsafe { (*s).w_mask };
    let strend: *mut u8 = unsafe { (*s).window.add((*s).strstart as usize).add(258) };
    let mut scan_end1: u8 = unsafe { *scan.offset((best_len - 1) as isize) };
    let mut scan_end: u8 = unsafe { *scan.offset(best_len as isize) };
    // The code is optimized for HASH_BITS >= 8 and MAX_MATCH-2 multiple of 16.
    // It is easy to get rid of this optimization if necessary.
    // Do not waste too much time if we already have a good match:
    if unsafe { (*s).prev_length >= (*s).good_match } {
        chain_length >>= 2i32;
    }
    // Do not look for matches beyond the end of the input. This is necessary
    // to make deflate deterministic.
    if (nice_match as u32) > unsafe { (*s).lookahead } {
        nice_match = unsafe { (*s).lookahead as i32 };
    }
    loop {
        r#match = unsafe { (*s).window.add(cur_match as usize) };
        // Skip to next match if the match length cannot increase
        // or if the match length is less than 2.  Note that the checks below
        // for insufficient lookahead only occur occasionally for performance
        // reasons.  Therefore uninitialized memory will be accessed, and
        // conditional jumps will be made that depend on those values.
        // However the length of the match is limited to the lookahead, so
        // the output of deflate is not affected by the uninitialized values.
        let __v0: bool = if (unsafe { *r#match.offset(best_len as isize) as i32 })
            != (scan_end as i32)
            || (unsafe { *r#match.offset((best_len - 1) as isize) as i32 })
                != (scan_end1 as i32) || unsafe { (*r#match as i32) != (*scan as i32) } {
            true
        } else {
            let __v1: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v1;
            unsafe { (*__v1 as i32) != (*scan.add(1) as i32) }
        };
        if !__v0 {
            // The check at best_len - 1 can be removed because it will be made
            // again later. (This heuristic is not always a win.)
            // It is not necessary to compare scan[2] and match[2] since they
            // are always equal when the other bytes match, given that
            // the hash keys are equal and that HASH_BITS >= 8.
            scan = unsafe { scan.add(2) };
            r#match = unsafe { r#match.add(1) };
            // We check for insufficient lookahead only every 8th comparison;
            // the 256th check will be made at strstart + 258.
            loop {
                let __v4: *mut u8 = unsafe { scan.add(1) };
                scan = __v4;
                let __v5: *mut u8 = unsafe { r#match.add(1) };
                r#match = __v5;
                let __v6: bool = if unsafe { (*__v4 as i32) == (*__v5 as i32) } {
                    let __v7: *mut u8 = unsafe { scan.add(1) };
                    scan = __v7;
                    let __v8: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v8;
                    unsafe { (*__v7 as i32) == (*__v8 as i32) }
                } else {
                    false
                };
                let __v9: bool = if __v6 {
                    let __v10: *mut u8 = unsafe { scan.add(1) };
                    scan = __v10;
                    let __v11: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v11;
                    unsafe { (*__v10 as i32) == (*__v11 as i32) }
                } else {
                    false
                };
                let __v12: bool = if __v9 {
                    let __v13: *mut u8 = unsafe { scan.add(1) };
                    scan = __v13;
                    let __v14: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v14;
                    unsafe { (*__v13 as i32) == (*__v14 as i32) }
                } else {
                    false
                };
                let __v15: bool = if __v12 {
                    let __v16: *mut u8 = unsafe { scan.add(1) };
                    scan = __v16;
                    let __v17: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v17;
                    unsafe { (*__v16 as i32) == (*__v17 as i32) }
                } else {
                    false
                };
                let __v18: bool = if __v15 {
                    let __v19: *mut u8 = unsafe { scan.add(1) };
                    scan = __v19;
                    let __v20: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v20;
                    unsafe { (*__v19 as i32) == (*__v20 as i32) }
                } else {
                    false
                };
                let __v21: bool = if __v18 {
                    let __v22: *mut u8 = unsafe { scan.add(1) };
                    scan = __v22;
                    let __v23: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v23;
                    unsafe { (*__v22 as i32) == (*__v23 as i32) }
                } else {
                    false
                };
                let __v24: bool = if __v21 {
                    let __v25: *mut u8 = unsafe { scan.add(1) };
                    scan = __v25;
                    let __v26: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v26;
                    unsafe { (*__v25 as i32) == (*__v26 as i32) }
                } else {
                    false
                };
                if !(__v24 && scan < strend) {
                    break;
                }
            }
            let len: i32 = 258
                - unsafe { (strend.offset_from(scan as *mut u8) as ptrdiff_t) as i32 };
            scan = unsafe { strend.sub(258) };
            if len > best_len {
                unsafe {
                    (*s).match_start = cur_match;
                }
                best_len = len;
                if len >= nice_match {
                    break;
                }
                scan_end1 = unsafe { *scan.offset((best_len - 1) as isize) };
                scan_end = unsafe { *scan.offset(best_len as isize) };
            }
        }
        let __v27: u32 = unsafe { *prev.add((cur_match & wmask) as usize) as u32 };
        cur_match = __v27;
        let __v28: bool = if __v27 > limit {
            let __v29: u32 = chain_length.wrapping_sub(1);
            chain_length = __v29;
            __v29 != 0
        } else {
            false
        };
        if !__v28 {
            break;
        }
    }
    if (best_len as u32) <= unsafe { (*s).lookahead } {
        return best_len as u32;
    }
    unsafe { (*s).lookahead }
}

#[cfg(all(feature = "fastest", not(feature = "zlib-debug")))]
/// Optimized version for FASTEST only
fn longest_match(s: *mut internal_state, cur_match: u32) -> u32 {
    let mut scan: *mut u8 = unsafe {
        (*s).window.add((*s).strstart as usize)
    }; // current string
    let mut r#match: *mut u8 = unsafe { core::mem::zeroed() }; // matched string
    // length of current match
    let strend: *mut u8 = unsafe { (*s).window.add((*s).strstart as usize).add(258) };
    // The code is optimized for HASH_BITS >= 8 and MAX_MATCH-2 multiple of 16.
    // It is easy to get rid of this optimization if necessary.
    r#match = unsafe { (*s).window.add(cur_match as usize) };
    // Return failure if the match length is less than 2:
    if unsafe {
        (*r#match.add(0) as i32) != (*scan.add(0) as i32)
            || (*r#match.add(1) as i32) != (*scan.add(1) as i32)
    } {
        return (3i32 - 1i32) as u32;
    }
    // The check at best_len - 1 can be removed because it will be made
    // again later. (This heuristic is not always a win.)
    // It is not necessary to compare scan[2] and match[2] since they
    // are always equal when the other bytes match, given that
    // the hash keys are equal and that HASH_BITS >= 8.
    scan = unsafe { scan.add(2) };
    r#match = unsafe { r#match.add(2) };
    // We check for insufficient lookahead only every 8th comparison;
    // the 256th check will be made at strstart + 258.
    loop {
        let __v1: *mut u8 = unsafe { scan.add(1) };
        scan = __v1;
        let __v2: *mut u8 = unsafe { r#match.add(1) };
        r#match = __v2;
        let __v3: bool = if unsafe { (*__v1 as i32) == (*__v2 as i32) } {
            let __v4: *mut u8 = unsafe { scan.add(1) };
            scan = __v4;
            let __v5: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v5;
            unsafe { (*__v4 as i32) == (*__v5 as i32) }
        } else {
            false
        };
        let __v6: bool = if __v3 {
            let __v7: *mut u8 = unsafe { scan.add(1) };
            scan = __v7;
            let __v8: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v8;
            unsafe { (*__v7 as i32) == (*__v8 as i32) }
        } else {
            false
        };
        let __v9: bool = if __v6 {
            let __v10: *mut u8 = unsafe { scan.add(1) };
            scan = __v10;
            let __v11: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v11;
            unsafe { (*__v10 as i32) == (*__v11 as i32) }
        } else {
            false
        };
        let __v12: bool = if __v9 {
            let __v13: *mut u8 = unsafe { scan.add(1) };
            scan = __v13;
            let __v14: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v14;
            unsafe { (*__v13 as i32) == (*__v14 as i32) }
        } else {
            false
        };
        let __v15: bool = if __v12 {
            let __v16: *mut u8 = unsafe { scan.add(1) };
            scan = __v16;
            let __v17: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v17;
            unsafe { (*__v16 as i32) == (*__v17 as i32) }
        } else {
            false
        };
        let __v18: bool = if __v15 {
            let __v19: *mut u8 = unsafe { scan.add(1) };
            scan = __v19;
            let __v20: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v20;
            unsafe { (*__v19 as i32) == (*__v20 as i32) }
        } else {
            false
        };
        let __v21: bool = if __v18 {
            let __v22: *mut u8 = unsafe { scan.add(1) };
            scan = __v22;
            let __v23: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v23;
            unsafe { (*__v22 as i32) == (*__v23 as i32) }
        } else {
            false
        };
        if !(__v21 && scan < strend) {
            break;
        }
    }
    let len: i32 = 258
        - unsafe { (strend.offset_from(scan as *mut u8) as ptrdiff_t) as i32 };
    if len < 3 {
        return (3i32 - 1i32) as u32;
    }
    unsafe {
        (*s).match_start = cur_match;
    }
    if (len as u32) <= unsafe { (*s).lookahead } {
        len as u32
    } else {
        unsafe { (*s).lookahead }
    }
}

#[cfg(all(not(feature = "fastest"), feature = "zlib-debug"))]
/// Set match_start to the longest match starting at the given string and
/// return its length. Matches shorter or equal to prev_length are discarded,
/// in which case the result is equal to prev_length and match_start is
/// garbage.
/// IN assertions: cur_match is the head of the hash chain for the current
///   string (strstart) and its distance is <= MAX_DIST, and prev_length >= 1
/// OUT assertion: the match length is not greater than s->lookahead.
fn longest_match(s: *mut internal_state, mut cur_match: u32) -> u32 {
    let mut chain_length: u32 = unsafe {
        (*s).max_chain_length
    }; // max hash chain length
    let mut scan: *mut u8 = unsafe {
        (*s).window.add((*s).strstart as usize)
    }; // current string
    let mut r#match: *mut u8 = unsafe { core::mem::zeroed() }; // matched string
    // length of current match
    let mut best_len: i32 = unsafe {
        (*s).prev_length as i32
    }; // best match length so far
    let mut nice_match: i32 = unsafe { (*s).nice_match }; // stop if match long enough
    let limit: u32 = if (unsafe { (*s).strstart }) > (MAX_DIST!(s) as u32) {
        unsafe { (*s).strstart.wrapping_sub(MAX_DIST!(s) as u32) }
    } else {
        0
    };
    // Stop when cur_match becomes <= limit. To simplify the code,
    // we prevent matches with the string of window index 0.
    let prev: *mut u16 = unsafe { (*s).prev };
    let wmask: u32 = unsafe { (*s).w_mask };
    let strend: *mut u8 = unsafe { (*s).window.add((*s).strstart as usize).add(258) };
    let mut scan_end1: u8 = unsafe { *scan.offset((best_len - 1) as isize) };
    let mut scan_end: u8 = unsafe { *scan.offset(best_len as isize) };
    // The code is optimized for HASH_BITS >= 8 and MAX_MATCH-2 multiple of 16.
    // It is easy to get rid of this optimization if necessary.
    Assert!(
        (unsafe { (*s).hash_bits }) >= 8 && 258i32 == 258i32,
        c"Code too clever".as_ptr() as *mut c_char
    );
    // Do not waste too much time if we already have a good match:
    if unsafe { (*s).prev_length >= (*s).good_match } {
        chain_length >>= 2i32;
    }
    // Do not look for matches beyond the end of the input. This is necessary
    // to make deflate deterministic.
    if (nice_match as u32) > unsafe { (*s).lookahead } {
        nice_match = unsafe { (*s).lookahead as i32 };
    }
    unsafe {
        Assert!(
            ((*s).strstart as c_ulong)
                <= (*s).window_size.wrapping_sub((258i32 + 3i32 + 1i32) as c_ulong),
            c"need lookahead".as_ptr() as *mut c_char
        );
    }
    loop {
        Assert!(
            cur_match < unsafe { (*s).strstart },
            c"no future".as_ptr() as *mut c_char
        );
        r#match = unsafe { (*s).window.add(cur_match as usize) };
        // Skip to next match if the match length cannot increase
        // or if the match length is less than 2.  Note that the checks below
        // for insufficient lookahead only occur occasionally for performance
        // reasons.  Therefore uninitialized memory will be accessed, and
        // conditional jumps will be made that depend on those values.
        // However the length of the match is limited to the lookahead, so
        // the output of deflate is not affected by the uninitialized values.
        let __v0: bool = if (unsafe { *r#match.offset(best_len as isize) as i32 })
            != (scan_end as i32)
            || (unsafe { *r#match.offset((best_len - 1) as isize) as i32 })
                != (scan_end1 as i32) || unsafe { (*r#match as i32) != (*scan as i32) } {
            true
        } else {
            let __v1: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v1;
            unsafe { (*__v1 as i32) != (*scan.add(1) as i32) }
        };
        if !__v0 {
            // The check at best_len - 1 can be removed because it will be made
            // again later. (This heuristic is not always a win.)
            // It is not necessary to compare scan[2] and match[2] since they
            // are always equal when the other bytes match, given that
            // the hash keys are equal and that HASH_BITS >= 8.
            scan = unsafe { scan.add(2) };
            r#match = unsafe { r#match.add(1) };
            unsafe {
                Assert!(
                    (*scan as i32) == (*r#match as i32),
                    c"match[2]?".as_ptr() as *mut c_char
                );
            }
            // We check for insufficient lookahead only every 8th comparison;
            // the 256th check will be made at strstart + 258.
            loop {
                let __v4: *mut u8 = unsafe { scan.add(1) };
                scan = __v4;
                let __v5: *mut u8 = unsafe { r#match.add(1) };
                r#match = __v5;
                let __v6: bool = if unsafe { (*__v4 as i32) == (*__v5 as i32) } {
                    let __v7: *mut u8 = unsafe { scan.add(1) };
                    scan = __v7;
                    let __v8: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v8;
                    unsafe { (*__v7 as i32) == (*__v8 as i32) }
                } else {
                    false
                };
                let __v9: bool = if __v6 {
                    let __v10: *mut u8 = unsafe { scan.add(1) };
                    scan = __v10;
                    let __v11: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v11;
                    unsafe { (*__v10 as i32) == (*__v11 as i32) }
                } else {
                    false
                };
                let __v12: bool = if __v9 {
                    let __v13: *mut u8 = unsafe { scan.add(1) };
                    scan = __v13;
                    let __v14: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v14;
                    unsafe { (*__v13 as i32) == (*__v14 as i32) }
                } else {
                    false
                };
                let __v15: bool = if __v12 {
                    let __v16: *mut u8 = unsafe { scan.add(1) };
                    scan = __v16;
                    let __v17: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v17;
                    unsafe { (*__v16 as i32) == (*__v17 as i32) }
                } else {
                    false
                };
                let __v18: bool = if __v15 {
                    let __v19: *mut u8 = unsafe { scan.add(1) };
                    scan = __v19;
                    let __v20: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v20;
                    unsafe { (*__v19 as i32) == (*__v20 as i32) }
                } else {
                    false
                };
                let __v21: bool = if __v18 {
                    let __v22: *mut u8 = unsafe { scan.add(1) };
                    scan = __v22;
                    let __v23: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v23;
                    unsafe { (*__v22 as i32) == (*__v23 as i32) }
                } else {
                    false
                };
                let __v24: bool = if __v21 {
                    let __v25: *mut u8 = unsafe { scan.add(1) };
                    scan = __v25;
                    let __v26: *mut u8 = unsafe { r#match.add(1) };
                    r#match = __v26;
                    unsafe { (*__v25 as i32) == (*__v26 as i32) }
                } else {
                    false
                };
                if !(__v24 && scan < strend) {
                    break;
                }
            }
            Assert!(
                scan
                    <= unsafe {
                        (*s).window
                            .add(((*s).window_size.wrapping_sub(1) as u32) as usize)
                    },
                c"wild scan".as_ptr() as *mut c_char
            );
            let len: i32 = 258
                - unsafe { (strend.offset_from(scan as *mut u8) as ptrdiff_t) as i32 };
            scan = unsafe { strend.sub(258) };
            if len > best_len {
                unsafe {
                    (*s).match_start = cur_match;
                }
                best_len = len;
                if len >= nice_match {
                    break;
                }
                scan_end1 = unsafe { *scan.offset((best_len - 1) as isize) };
                scan_end = unsafe { *scan.offset(best_len as isize) };
            }
        }
        let __v27: u32 = unsafe { *prev.add((cur_match & wmask) as usize) as u32 };
        cur_match = __v27;
        let __v28: bool = if __v27 > limit {
            let __v29: u32 = chain_length.wrapping_sub(1);
            chain_length = __v29;
            __v29 != 0
        } else {
            false
        };
        if !__v28 {
            break;
        }
    }
    if (best_len as u32) <= unsafe { (*s).lookahead } {
        return best_len as u32;
    }
    unsafe { (*s).lookahead }
}

#[cfg(all(feature = "fastest", feature = "zlib-debug"))]
/// Optimized version for FASTEST only
fn longest_match(s: *mut internal_state, cur_match: u32) -> u32 {
    let mut scan: *mut u8 = unsafe {
        (*s).window.add((*s).strstart as usize)
    }; // current string
    let mut r#match: *mut u8 = unsafe { core::mem::zeroed() }; // matched string
    // length of current match
    let strend: *mut u8 = unsafe { (*s).window.add((*s).strstart as usize).add(258) };
    // The code is optimized for HASH_BITS >= 8 and MAX_MATCH-2 multiple of 16.
    // It is easy to get rid of this optimization if necessary.
    Assert!(
        (unsafe { (*s).hash_bits }) >= 8 && 258i32 == 258i32,
        c"Code too clever".as_ptr() as *mut c_char
    );
    unsafe {
        Assert!(
            ((*s).strstart as c_ulong)
                <= (*s).window_size.wrapping_sub((258i32 + 3i32 + 1i32) as c_ulong),
            c"need lookahead".as_ptr() as *mut c_char
        );
    }
    Assert!(cur_match < unsafe { (*s).strstart }, c"no future".as_ptr() as *mut c_char);
    r#match = unsafe { (*s).window.add(cur_match as usize) };
    // Return failure if the match length is less than 2:
    if unsafe {
        (*r#match.add(0) as i32) != (*scan.add(0) as i32)
            || (*r#match.add(1) as i32) != (*scan.add(1) as i32)
    } {
        return (3i32 - 1i32) as u32;
    }
    // The check at best_len - 1 can be removed because it will be made
    // again later. (This heuristic is not always a win.)
    // It is not necessary to compare scan[2] and match[2] since they
    // are always equal when the other bytes match, given that
    // the hash keys are equal and that HASH_BITS >= 8.
    scan = unsafe { scan.add(2) };
    r#match = unsafe { r#match.add(2) };
    unsafe {
        Assert!(
            (*scan as i32) == (*r#match as i32),
            c"match[2]?".as_ptr() as *mut c_char
        );
    }
    // We check for insufficient lookahead only every 8th comparison;
    // the 256th check will be made at strstart + 258.
    loop {
        let __v1: *mut u8 = unsafe { scan.add(1) };
        scan = __v1;
        let __v2: *mut u8 = unsafe { r#match.add(1) };
        r#match = __v2;
        let __v3: bool = if unsafe { (*__v1 as i32) == (*__v2 as i32) } {
            let __v4: *mut u8 = unsafe { scan.add(1) };
            scan = __v4;
            let __v5: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v5;
            unsafe { (*__v4 as i32) == (*__v5 as i32) }
        } else {
            false
        };
        let __v6: bool = if __v3 {
            let __v7: *mut u8 = unsafe { scan.add(1) };
            scan = __v7;
            let __v8: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v8;
            unsafe { (*__v7 as i32) == (*__v8 as i32) }
        } else {
            false
        };
        let __v9: bool = if __v6 {
            let __v10: *mut u8 = unsafe { scan.add(1) };
            scan = __v10;
            let __v11: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v11;
            unsafe { (*__v10 as i32) == (*__v11 as i32) }
        } else {
            false
        };
        let __v12: bool = if __v9 {
            let __v13: *mut u8 = unsafe { scan.add(1) };
            scan = __v13;
            let __v14: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v14;
            unsafe { (*__v13 as i32) == (*__v14 as i32) }
        } else {
            false
        };
        let __v15: bool = if __v12 {
            let __v16: *mut u8 = unsafe { scan.add(1) };
            scan = __v16;
            let __v17: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v17;
            unsafe { (*__v16 as i32) == (*__v17 as i32) }
        } else {
            false
        };
        let __v18: bool = if __v15 {
            let __v19: *mut u8 = unsafe { scan.add(1) };
            scan = __v19;
            let __v20: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v20;
            unsafe { (*__v19 as i32) == (*__v20 as i32) }
        } else {
            false
        };
        let __v21: bool = if __v18 {
            let __v22: *mut u8 = unsafe { scan.add(1) };
            scan = __v22;
            let __v23: *mut u8 = unsafe { r#match.add(1) };
            r#match = __v23;
            unsafe { (*__v22 as i32) == (*__v23 as i32) }
        } else {
            false
        };
        if !(__v21 && scan < strend) {
            break;
        }
    }
    Assert!(
        scan
            <= unsafe {
                (*s).window.add(((*s).window_size.wrapping_sub(1) as u32) as usize)
            },
        c"wild scan".as_ptr() as *mut c_char
    );
    let len: i32 = 258
        - unsafe { (strend.offset_from(scan as *mut u8) as ptrdiff_t) as i32 };
    if len < 3 {
        return (3i32 - 1i32) as u32;
    }
    unsafe {
        (*s).match_start = cur_match;
    }
    if (len as u32) <= unsafe { (*s).lookahead } {
        len as u32
    } else {
        unsafe { (*s).lookahead }
    }
}

#[cfg(feature = "zlib-debug")]
/// Check that the match at match_start is indeed a match.
fn check_match(s: *mut internal_state, mut start: u32, r#match: u32, mut length: i32) {
    // check that the match is indeed a match
    let mut back: *mut u8 = unsafe { (*s).window.offset((r#match as i32) as isize) };
    let mut here: *mut u8 = unsafe { (*s).window.add(start as usize) };
    let mut len: u32 = length as u32;
    if r#match == (-1i32 as u32) {
        // match starts one byte before the current window -- just compare the
        // subsequent length-1 bytes
        back = unsafe { back.add(1) };
        here = unsafe { here.add(1) };
        len = len.wrapping_sub(1);
    }
    #[cfg(any(unix, not(target_arch = "arm")))]
    {
        if (unsafe {
            memcmp(
                (back as *const ()) as *const core::ffi::c_void,
                (here as *const ()) as *const core::ffi::c_void,
                (len as size_t) as usize,
            ) as i32
        }) != 0 {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            unsafe {
                slate_support::fprintf(
                    slate_support::stderr(),
                    c" start %u, match %d, length %d\n".as_ptr(),
                    start,
                    r#match as i32,
                    length,
                )
            };
            slate_support::__slate_flush_stdout();
            loop {
                #[cfg(windows)]
                let __v2: *mut slate_support::FILE = slate_support::stderr();
                let __v0: *mut u8 = back;
                back = unsafe { __v0.add(1) };
                let __v1: *mut u8 = here;
                here = unsafe { __v1.add(1) };
                let _ = std::io::Write::flush(&mut std::io::stdout());
                #[cfg(unix)]
                {
                    unsafe {
                        slate_support::fprintf(
                            slate_support::stderr(),
                            c"(%02x %02x)".as_ptr(),
                            *__v0 as i32,
                            *__v1 as i32,
                        )
                    };
                }
                #[cfg(windows)]
                {
                    unsafe {
                        slate_support::fprintf(
                            __v2,
                            c"(%02x %02x)".as_ptr(),
                            *__v0 as i32,
                            *__v1 as i32,
                        )
                    };
                }
                slate_support::__slate_flush_stdout();
                let __v3: u32 = len.wrapping_sub(1);
                len = __v3;
                if __v3 == 0 {
                    break;
                }
            }
            unsafe { z_error(c"invalid match".as_ptr() as *mut c_char) };
        }
    }
    #[cfg(all(target_arch = "arm", windows))]
    {
        if (unsafe { memcmp(back as *const (), here as *const (), len as size_t) })
            != 0 {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            unsafe {
                slate_support::fprintf(
                    slate_support::stderr(),
                    c" start %u, match %d, length %d\n".as_ptr(),
                    start,
                    r#match as i32,
                    length,
                )
            };
            slate_support::__slate_flush_stdout();
            loop {
                let __v8: *mut slate_support::FILE = slate_support::stderr();
                let __v9: *mut u8 = back;
                back = unsafe { __v9.add(1) };
                let __v10: *mut u8 = here;
                here = unsafe { __v10.add(1) };
                let _ = std::io::Write::flush(&mut std::io::stdout());
                unsafe {
                    slate_support::fprintf(
                        __v8,
                        c"(%02x %02x)".as_ptr(),
                        *__v9 as i32,
                        *__v10 as i32,
                    )
                };
                slate_support::__slate_flush_stdout();
                let __v11: u32 = len.wrapping_sub(1);
                len = __v11;
                if __v11 == 0 {
                    break;
                }
            }
            unsafe { z_error(c"invalid match".as_ptr() as *mut c_char) };
        }
    }
    if (unsafe { z_verbose }) > 1 {
        let _ = std::io::Write::flush(&mut std::io::stdout());
        unsafe {
            slate_support::fprintf(
                slate_support::stderr(),
                c"\\[%d,%d]".as_ptr(),
                start.wrapping_sub(r#match),
                length,
            )
        };
        slate_support::__slate_flush_stdout();
        loop {
            #[cfg(target_os = "freebsd")]
            {
                if (unsafe { __isthreaded }) == 0 {
                    let __v4: u32 = start;
                    start = __v4.wrapping_add(1);
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                    unsafe {
                        slate_support::__sputc(
                            *(*s).window.add(__v4 as usize) as i32,
                            slate_support::stderr(),
                        )
                    };
                    slate_support::__slate_flush_stdout();
                } else {
                    let __v5: u32 = start;
                    start = __v5.wrapping_add(1);
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                    unsafe {
                        slate_support::putc(
                            *(*s).window.add(__v5 as usize) as i32,
                            slate_support::stderr(),
                        )
                    };
                    slate_support::__slate_flush_stdout();
                }
            }
            #[cfg(not(target_os = "freebsd"))]
            let __v6: u32 = start;
            #[cfg(not(target_os = "freebsd"))]
            {
                start = __v6.wrapping_add(1);
            }
            #[cfg(not(target_os = "freebsd"))]
            let _ = std::io::Write::flush(&mut std::io::stdout());
            #[cfg(not(target_os = "freebsd"))]
            {
                unsafe {
                    slate_support::putc(
                        *(*s).window.add(__v6 as usize) as i32,
                        slate_support::stderr(),
                    )
                };
                slate_support::__slate_flush_stdout();
            }
            let __v7: i32 = length - 1;
            length = __v7;
            if __v7 == 0 {
                break;
            }
        }
    }
}

// Maximum stored block length in deflate format (not including header).
/// Copy without compression as much as possible from the input stream, return
/// the current block state.
///
/// In case deflateParams() is used to later switch to a non-zero compression
/// level, s->matches (otherwise unused when storing) keeps track of the number
/// of hash table slides to perform. If s->matches is 1, then one hash table
/// slide will be done when switching. If s->matches is 2, the maximum value
/// allowed here, then the hash table will be cleared, since two or more slides
/// is the same as a clear.
///
/// deflate_stored() is written to minimize the number of times an input byte is
/// copied. It is most efficient with large input and output buffers, which
/// maximizes the opportunities to have a single copy from next_in to next_out.
#[cfg_attr(all(not(target_os = "macos"), unix), unsafe(link_section = ".text.slate_distinct.deflate.deflate_stored"))]
extern "C-unwind" fn deflate_stored(s: *mut internal_state, flush: i32) -> u32 {
    // Smallest worthy block size when not flushing or finishing. By default
    // this is 32K. This can be as small as 507 bytes for memLevel == 1. For
    // large input and output buffers, the stored block size will be larger.
    let mut min_block: u32 = unsafe {
        MIN__2!((*s).pending_buf_size.wrapping_sub(5), (*s).w_size) as u32
    };
    // Copy as many min_block or larger stored blocks directly to next_out as
    // possible. If flushing, copy the remaining available input to next_out as
    // stored blocks, if there is enough space.
    let mut last: bool = false;
    let mut len: u32 = 0;
    let mut left: u32 = 0;
    let mut have: u32 = 0;
    let mut used: u32 = unsafe { (*(*s).strm).avail_in };
    loop {
        // Set len to the maximum size block that we can copy directly with the
        // available input data and output space. Set left to how much of that
        // would be copied from what's left in the window.
        len = 65535; // maximum deflate stored block length
        have = (unsafe { ((*s).bi_valid as u32).wrapping_add(42) })
            >> 3i32; // bytes in header
        if (unsafe { (*(*s).strm).avail_out }) < have {
            break;
        } // need room for header
        // maximum stored block length that will fit in avail_out:
        have = unsafe { (*(*s).strm).avail_out.wrapping_sub(have) };
        #[cfg(all(target_pointer_width = "64", unix))]
        {
            left = unsafe { (((*s).strstart as c_long) - (*s).block_start) as u32 };
        }
        #[cfg(any(target_pointer_width = "32", windows))]
        {
            left = unsafe {
                ((*s).strstart as c_ulong).wrapping_sub((*s).block_start as c_ulong)
                    as u32
            };
        } // window bytes
        if (len as c_ulong)
            > (left as c_ulong)
                .wrapping_add(unsafe { (*(*s).strm).avail_in as c_ulong }) {
            len = left.wrapping_add(unsafe { (*(*s).strm).avail_in });
        } // limit len to the input
        if len > have {
            len = have;
        } // limit len to the output
        // If the stored block would be less than min_block in length, or if
        // unable to copy all of the available input when flushing, then try
        // copying to the window and the pending buffer instead. Also don't
        // write an empty block when flushing -- deflate() does that.
        if len < min_block
            && (len == 0 && flush != 4 || flush == 0
                || len != left.wrapping_add(unsafe { (*(*s).strm).avail_in })) {
            break;
        }
        // Make a dummy stored block in pending to get the header bytes,
        // including any pending bits. This also updates the debugging counts.
        last = flush == 4 && len == left.wrapping_add(unsafe { (*(*s).strm).avail_in });
        unsafe {
            _tr_stored_block(
                s,
                core::ptr::null_mut::<c_char>(),
                0 as c_ulong,
                last as i32,
            )
        };
        // Replace the lengths in the dummy stored block with len.
        unsafe {
            *(*s).pending_buf.add((*s).pending.wrapping_sub(4) as usize) = len as u8;
            *(*s).pending_buf.add((*s).pending.wrapping_sub(3) as usize) = (len >> 8i32)
                as u8;
            *(*s).pending_buf.add((*s).pending.wrapping_sub(2) as usize) = !len as u8;
            *(*s).pending_buf.add((*s).pending.wrapping_sub(1) as usize) = (!len >> 8i32)
                as u8;
        }
        // Write the stored block header bytes.
        flush_pending(unsafe { (*s).strm });
        #[cfg(feature = "zlib-debug")]
        {
            unsafe {
                (*s).compressed_len = (*s).compressed_len
                    .wrapping_add((len << 3i32) as c_ulong);
                (*s).bits_sent = (*s).bits_sent.wrapping_add((len << 3i32) as c_ulong);
            }
        }
        // Copy uncompressed bytes from the window to next_out.
        if left != 0 {
            if left > len {
                left = len;
            }
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (((*s).window.offset((*s).block_start as isize) as *const ())
                            as *const core::ffi::c_void) as *const u8,
                        (((*(*s).strm).next_out as *mut ()) as *mut core::ffi::c_void)
                            as *mut u8,
                        ((left as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        ((*s).window.offset((*s).block_start as isize) as *const ())
                            as *const u8,
                        ((*(*s).strm).next_out as *mut ()) as *mut u8,
                        (left as size_t) as usize,
                    )
                };
            }
            unsafe {
                (*(*s).strm).next_out = (*(*s).strm).next_out.add(left as usize);
                (*(*s).strm).avail_out = (*(*s).strm).avail_out.wrapping_sub(left);
                (*(*s).strm).total_out = (*(*s).strm).total_out
                    .wrapping_add(left as c_ulong);
                #[cfg(all(target_pointer_width = "64", unix))]
                {
                    (*s).block_start += left as c_long;
                }
                #[cfg(any(target_pointer_width = "32", windows))]
                {
                    (*s).block_start = ((*s).block_start as c_ulong)
                        .wrapping_add(left as c_ulong) as c_long;
                }
            }
            len = len.wrapping_sub(left);
        }
        // Copy uncompressed bytes directly from next_in to next_out, updating
        // the check value.
        if len != 0 {
            unsafe { read_buf((*s).strm, (*(*s).strm).next_out, len) };
            unsafe {
                (*(*s).strm).next_out = (*(*s).strm).next_out.add(len as usize);
                (*(*s).strm).avail_out = (*(*s).strm).avail_out.wrapping_sub(len);
                (*(*s).strm).total_out = (*(*s).strm).total_out
                    .wrapping_add(len as c_ulong);
            }
        }
        if last {
            break;
        }
    }
    // Update the sliding window with the last s->w_size bytes of the copied
    // data, or append all of the copied data to the existing window if less
    // than s->w_size bytes were copied. Also update the number of bytes to
    // insert in the hash tables, in the event that deflateParams() switches to
    // a non-zero compression level.
    used = used
        .wrapping_sub(
            unsafe { (*(*s).strm).avail_in },
        ); // number of input bytes directly copied
    if used != 0 {
        // If any input was used, then no unused input remains in the window,
        // therefore s->block_start == s->strstart.
        if used >= unsafe { (*s).w_size } {
            // supplant the previous history
            unsafe {
                (*s).matches = 2;
            } // clear hash
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (((*(*s).strm).next_in.sub((*s).w_size as usize) as *const ())
                            as *const core::ffi::c_void) as *const u8,
                        (((*s).window as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                        (((*s).w_size as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        ((*(*s).strm).next_in.sub((*s).w_size as usize) as *const ())
                            as *const u8,
                        ((*s).window as *mut ()) as *mut u8,
                        ((*s).w_size as size_t) as usize,
                    )
                };
            }
            unsafe {
                (*s).strstart = (*s).w_size;
                (*s).insert = (*s).strstart;
            }
        } else {
            if (unsafe { (*s).window_size.wrapping_sub((*s).strstart as c_ulong) })
                <= (used as c_ulong) {
                // Slide the window down.
                unsafe {
                    (*s).strstart = (*s).strstart.wrapping_sub((*s).w_size);
                }
                #[cfg(any(unix, not(target_arch = "arm")))]
                {
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            (((*s).window.add((*s).w_size as usize) as *const ())
                                as *const core::ffi::c_void) as *const u8,
                            (((*s).window as *mut ()) as *mut core::ffi::c_void)
                                as *mut u8,
                            (((*s).strstart as size_t) as usize) as usize,
                        )
                    };
                }
                #[cfg(all(target_arch = "arm", windows))]
                {
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            ((*s).window.add((*s).w_size as usize) as *const ())
                                as *const u8,
                            ((*s).window as *mut ()) as *mut u8,
                            ((*s).strstart as size_t) as usize,
                        )
                    };
                }
                if (unsafe { (*s).matches }) < 2 {
                    unsafe {
                        (*s).matches = (*s).matches.wrapping_add(1);
                    }
                } // add a pending slide_hash()
                if unsafe { (*s).insert > (*s).strstart } {
                    unsafe {
                        (*s).insert = (*s).strstart;
                    }
                }
            }
            #[cfg(any(unix, not(target_arch = "arm")))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (((*(*s).strm).next_in.sub(used as usize) as *const ())
                            as *const core::ffi::c_void) as *const u8,
                        (((*s).window.add((*s).strstart as usize) as *mut ())
                            as *mut core::ffi::c_void) as *mut u8,
                        ((used as size_t) as usize) as usize,
                    )
                };
            }
            #[cfg(all(target_arch = "arm", windows))]
            {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        ((*(*s).strm).next_in.sub(used as usize) as *const ())
                            as *const u8,
                        ((*s).window.add((*s).strstart as usize) as *mut ()) as *mut u8,
                        (used as size_t) as usize,
                    )
                };
            }
            unsafe {
                (*s).strstart = (*s).strstart.wrapping_add(used);
                (*s).insert = (*s).insert
                    .wrapping_add(MIN!(used, (*s).w_size.wrapping_sub((*s).insert)));
            }
        }
        unsafe {
            (*s).block_start = (*s).strstart as c_long;
        }
    }
    if unsafe { (*s).high_water < ((*s).strstart as c_ulong) } {
        unsafe {
            (*s).high_water = (*s).strstart as c_ulong;
        }
    }
    // If the last block was written to next_out, then done.
    if last {
        unsafe {
            (*s).bi_used = 8;
        }
        return finish_done;
    }
    // If flushing and all input has been consumed, then done.
    if flush != 0 && flush != 4 && (unsafe { (*(*s).strm).avail_in }) == 0
        && unsafe { ((*s).strstart as c_long) == (*s).block_start } {
        return block_done;
    }
    // Fill the window with any remaining input.
    have = unsafe { (*s).window_size.wrapping_sub((*s).strstart as c_ulong) as u32 };
    if (unsafe { (*(*s).strm).avail_in }) > have
        && unsafe { (*s).block_start >= ((*s).w_size as c_long) } {
        // Slide the window down.
        unsafe {
            #[cfg(all(target_pointer_width = "64", unix))]
            {
                (*s).block_start -= (*s).w_size as c_long;
            }
            #[cfg(any(target_pointer_width = "32", windows))]
            {
                (*s).block_start = ((*s).block_start as c_ulong)
                    .wrapping_sub((*s).w_size as c_ulong) as c_long;
            }
            (*s).strstart = (*s).strstart.wrapping_sub((*s).w_size);
        }
        #[cfg(any(unix, not(target_arch = "arm")))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    (((*s).window.add((*s).w_size as usize) as *const ())
                        as *const core::ffi::c_void) as *const u8,
                    (((*s).window as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                    (((*s).strstart as size_t) as usize) as usize,
                )
            };
        }
        #[cfg(all(target_arch = "arm", windows))]
        {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    ((*s).window.add((*s).w_size as usize) as *const ()) as *const u8,
                    ((*s).window as *mut ()) as *mut u8,
                    ((*s).strstart as size_t) as usize,
                )
            };
        }
        if (unsafe { (*s).matches }) < 2 {
            unsafe {
                (*s).matches = (*s).matches.wrapping_add(1);
            }
        } // add a pending slide_hash()
        have = have.wrapping_add(unsafe { (*s).w_size }); // more space now
        if unsafe { (*s).insert > (*s).strstart } {
            unsafe {
                (*s).insert = (*s).strstart;
            }
        }
    }
    if have > unsafe { (*(*s).strm).avail_in } {
        have = unsafe { (*(*s).strm).avail_in };
    }
    if have != 0 {
        unsafe { read_buf((*s).strm, (*s).window.add((*s).strstart as usize), have) };
        unsafe {
            (*s).strstart = (*s).strstart.wrapping_add(have);
            (*s).insert = (*s).insert
                .wrapping_add(MIN!(have, (*s).w_size.wrapping_sub((*s).insert)));
        }
    }
    if unsafe { (*s).high_water < ((*s).strstart as c_ulong) } {
        unsafe {
            (*s).high_water = (*s).strstart as c_ulong;
        }
    }
    // There was not enough avail_out to write a complete worthy or flushed
    // stored block to next_out. Write a stored block to pending instead, if we
    // have enough input for a worthy block, or if flushing and there is enough
    // room for the remaining input as a stored block in the pending buffer.
    have = (unsafe { ((*s).bi_valid as u32).wrapping_add(42) })
        >> 3i32; // bytes in header
    // maximum stored block length that will fit in pending:
    have = unsafe {
        MIN__2!((*s).pending_buf_size.wrapping_sub(have as c_ulong), 65535i32) as u32
    };
    min_block = unsafe { MIN!(have, (*s).w_size) };
    #[cfg(all(target_pointer_width = "64", unix))]
    {
        left = unsafe { (((*s).strstart as c_long) - (*s).block_start) as u32 };
    }
    #[cfg(any(target_pointer_width = "32", windows))]
    {
        left = unsafe {
            ((*s).strstart as c_ulong).wrapping_sub((*s).block_start as c_ulong) as u32
        };
    }
    if left >= min_block
        || (left != 0 || flush == 4) && flush != 0
            && (unsafe { (*(*s).strm).avail_in }) == 0 && left <= have {
        len = MIN!(left, have);
        last = flush == 4 && (unsafe { (*(*s).strm).avail_in }) == 0 && len == left;
        unsafe {
            _tr_stored_block(
                s,
                ((*s).window as *mut c_char).offset((*s).block_start as isize),
                len as c_ulong,
                last as i32,
            )
        };
        unsafe {
            #[cfg(all(target_pointer_width = "64", unix))]
            {
                (*s).block_start += len as c_long;
            }
            #[cfg(any(target_pointer_width = "32", windows))]
            {
                (*s).block_start = ((*s).block_start as c_ulong)
                    .wrapping_add(len as c_ulong) as c_long;
            }
        }
        flush_pending(unsafe { (*s).strm });
    }
    // We've done all we can with the available input and output.
    if last {
        unsafe {
            (*s).bi_used = 8;
        }
    }
    (if last { finish_started as i32 } else { need_more as i32 }) as u32
}

/// Compress as much as possible from the input stream, return the current
/// block state.
/// This function does not perform lazy evaluation of matches and inserts
/// new strings in the dictionary only for unmatched strings or for short
/// matches. It is used only for the fast compression options.
#[cfg_attr(all(not(target_os = "macos"), unix), unsafe(link_section = ".text.slate_distinct.deflate.deflate_fast"))]
extern "C-unwind" fn deflate_fast(s: *mut internal_state, flush: i32) -> u32 {
    let mut hash_head: u32 = 0; // head of the hash chain
    let mut bflush: i32 = 0; // set if current block must be flushed
    loop {
        // Make sure that we always have enough lookahead, except
        // at the end of the input file. We need MAX_MATCH bytes
        // for the next match, plus MIN_MATCH bytes to insert the
        // string following the next match.
        if (unsafe { (*s).lookahead }) < ((258i32 + 3i32 + 1i32) as u32) {
            fill_window(s);
            if (unsafe { (*s).lookahead }) < ((258i32 + 3i32 + 1i32) as u32)
                && flush == 0 {
                return need_more;
            }
            if (unsafe { (*s).lookahead }) == 0 {
                break;
            } // flush the current block
        }
        // Insert the string window[strstart .. strstart + 2] in the
        // dictionary, and set hash_head to the head of the hash chain:
        hash_head = 0;
        if (unsafe { (*s).lookahead }) >= 3 {
            unsafe {
                INSERT_STRING!(s, (*s).strstart, hash_head);
            }
        }
        // Find the longest match, discarding those <= prev_length.
        // At this point we have always match_length < MIN_MATCH
        if hash_head != 0
            && (unsafe { (*s).strstart.wrapping_sub(hash_head) }) <= MAX_DIST!(s) {
            // To simplify the code, we prevent matches with the string
            // of window index 0 (in particular we have to avoid a match
            // of the string with itself at the start of the input file).
            unsafe {
                (*s).match_length = longest_match(s, hash_head);
            }
            // longest_match() sets match_start
        }
        if (unsafe { (*s).match_length }) >= 3 {
            #[cfg(feature = "zlib-debug")]
            {
                unsafe {
                    check_match(
                        s,
                        (*s).strstart,
                        (*s).match_start,
                        (*s).match_length as i32,
                    )
                };
            }
            unsafe {
                _tr_tally_dist__2!(
                    s,
                    (*s).strstart.wrapping_sub((*s).match_start),
                    (*s).match_length.wrapping_sub(3),
                    bflush
                );
                #[cfg(not(feature = "zlib-debug"))]
                {
                    _tr_tally_dist!(
                        s,
                        (*s).strstart.wrapping_sub((*s).match_start),
                        (*s).match_length.wrapping_sub(3),
                        bflush
                    );
                }
                (*s).lookahead = (*s).lookahead.wrapping_sub((*s).match_length);
            }
            // Insert new strings in the hash table only if the match length
            // is not too large. This saves time but degrades compression.
            #[cfg(not(feature = "fastest"))]
            {
                if (unsafe { (*s).match_length <= (*s).max_lazy_match })
                    && (unsafe { (*s).lookahead }) >= 3 {
                    unsafe {
                        (*s).match_length = (*s).match_length.wrapping_sub(1);
                    } // string at strstart already in table
                    loop {
                        unsafe {
                            (*s).strstart = (*s).strstart.wrapping_add(1);
                            INSERT_STRING!(s, (*s).strstart, hash_head);
                        }
                        // strstart never exceeds WSIZE-MAX_MATCH, so there are
                        // always MIN_MATCH bytes ahead.
                        let __v4: u32 = unsafe { (*s).match_length.wrapping_sub(1) };
                        unsafe {
                            (*s).match_length = __v4;
                        }
                        if __v4 == 0 {
                            break;
                        }
                    }
                    unsafe {
                        (*s).strstart = (*s).strstart.wrapping_add(1);
                    }
                } else {
                    unsafe {
                        (*s).strstart = (*s).strstart.wrapping_add((*s).match_length);
                        (*s).match_length = 0;
                        (*s).ins_h = *(*s).window.add((*s).strstart as usize) as u32;
                        UPDATE_HASH!(
                            s,
                            (*s).ins_h,
                            *(*s).window.add((*s).strstart.wrapping_add(1) as usize)
                        );
                    }
                    // If lookahead < MIN_MATCH, ins_h is garbage, but it does not
                    // matter since it will be recomputed at next deflate call.
                }
            }
            #[cfg(feature = "fastest")]
            {
                unsafe {
                    (*s).strstart = (*s).strstart.wrapping_add((*s).match_length);
                    (*s).match_length = 0;
                    (*s).ins_h = *(*s).window.add((*s).strstart as usize) as u32;
                    UPDATE_HASH!(
                        s,
                        (*s).ins_h,
                        *(*s).window.add((*s).strstart.wrapping_add(1) as usize)
                    );
                }
            }
        } else {
            // No match, output a literal byte
            unsafe {
                Tracevv!(
                    slate_support::stderr(),
                    c"%c".as_ptr() as *mut c_char,
                    *(*s).window.add((*s).strstart as usize) as i32
                );
                _tr_tally_lit!(s, *(*s).window.add((*s).strstart as usize), bflush);
                (*s).lookahead = (*s).lookahead.wrapping_sub(1);
                (*s).strstart = (*s).strstart.wrapping_add(1);
            }
        }
        if bflush != 0 {
            FLUSH_BLOCK!(s, 0i32);
        }
    }
    unsafe {
        (*s).insert = if (*s).strstart < ((3i32 - 1i32) as u32) {
            (*s).strstart
        } else {
            (3i32 - 1i32) as u32
        };
    }
    if flush == 4 {
        FLUSH_BLOCK!(s, 1i32);
        return finish_done;
    }
    if (unsafe { (*s).sym_next }) != 0 {
        FLUSH_BLOCK!(s, 0i32);
    }
    block_done
}

#[cfg(not(feature = "fastest"))]
/// Same as above, but achieves better compression. We use a lazy
/// evaluation for matches: a match is finally adopted only if there is
/// no better match at the next window position.
#[cfg_attr(all(not(target_os = "macos"), unix), unsafe(link_section = ".text.slate_distinct.deflate.deflate_slow"))]
extern "C-unwind" fn deflate_slow(s: *mut internal_state, flush: i32) -> u32 {
    let mut hash_head: u32 = 0; // head of hash chain
    let mut bflush: i32 = 0; // set if current block must be flushed
    // Process the input block.
    loop {
        // Make sure that we always have enough lookahead, except
        // at the end of the input file. We need MAX_MATCH bytes
        // for the next match, plus MIN_MATCH bytes to insert the
        // string following the next match.
        if (unsafe { (*s).lookahead }) < ((258i32 + 3i32 + 1i32) as u32) {
            fill_window(s);
            if (unsafe { (*s).lookahead }) < ((258i32 + 3i32 + 1i32) as u32)
                && flush == 0 {
                return need_more;
            }
            if (unsafe { (*s).lookahead }) == 0 {
                break;
            } // flush the current block
        }
        // Insert the string window[strstart .. strstart + 2] in the
        // dictionary, and set hash_head to the head of the hash chain:
        hash_head = 0;
        if (unsafe { (*s).lookahead }) >= 3 {
            unsafe {
                INSERT_STRING!(s, (*s).strstart, hash_head);
            }
        }
        // Find the longest match, discarding those <= prev_length.
        unsafe {
            (*s).prev_length = (*s).match_length;
            (*s).prev_match = (*s).match_start;
            (*s).match_length = (3i32 - 1i32) as u32;
        }
        if hash_head != 0 && unsafe { (*s).prev_length < (*s).max_lazy_match }
            && (unsafe { (*s).strstart.wrapping_sub(hash_head) }) <= MAX_DIST!(s) {
            // To simplify the code, we prevent matches with the string
            // of window index 0 (in particular we have to avoid a match
            // of the string with itself at the start of the input file).
            unsafe {
                (*s).match_length = longest_match(s, hash_head);
            }
            // longest_match() sets match_start
            if (unsafe { (*s).match_length }) <= 5
                && ((unsafe { (*s).strategy }) == 1
                    || (unsafe { (*s).match_length }) == 3
                        && (unsafe { (*s).strstart.wrapping_sub((*s).match_start) })
                            > 4096) {
                // If prev_match is also MIN_MATCH, match_start is garbage
                // but we will ignore the current match anyway.
                unsafe {
                    (*s).match_length = (3i32 - 1i32) as u32;
                }
            }
        }
        // If there was a match at the previous step and the current
        // match is not better, output the previous match:
        if (unsafe { (*s).prev_length }) >= 3
            && unsafe { (*s).match_length <= (*s).prev_length } {
            let max_insert: u32 = unsafe {
                (*s).strstart.wrapping_add((*s).lookahead).wrapping_sub(3)
            };
            // Do not insert strings in hash table beyond this.
            #[cfg(feature = "zlib-debug")]
            {
                unsafe {
                    check_match(
                        s,
                        (*s).strstart.wrapping_sub(1),
                        (*s).prev_match,
                        (*s).prev_length as i32,
                    )
                };
            }
            unsafe {
                _tr_tally_dist__2!(
                    s,
                    (*s).strstart.wrapping_sub(1).wrapping_sub((*s).prev_match),
                    (*s).prev_length.wrapping_sub(3),
                    bflush
                );
                #[cfg(not(feature = "zlib-debug"))]
                {
                    _tr_tally_dist!(
                        s,
                        (*s).strstart.wrapping_sub(1).wrapping_sub((*s).prev_match),
                        (*s).prev_length.wrapping_sub(3),
                        bflush
                    );
                }
            }
            // Insert in hash table all strings up to the end of the match.
            // strstart - 1 and strstart are already inserted. If there is not
            // enough lookahead, the last two strings are not inserted in
            // the hash table.
            unsafe {
                (*s).lookahead = (*s).lookahead
                    .wrapping_sub((*s).prev_length.wrapping_sub(1));
                (*s).prev_length = (*s).prev_length.wrapping_sub(2);
            }
            loop {
                let __v2: u32 = unsafe { (*s).strstart.wrapping_add(1) };
                unsafe {
                    (*s).strstart = __v2;
                }
                if __v2 <= max_insert {
                    unsafe {
                        INSERT_STRING!(s, (*s).strstart, hash_head);
                    }
                }
                let __v5: u32 = unsafe { (*s).prev_length.wrapping_sub(1) };
                unsafe {
                    (*s).prev_length = __v5;
                }
                if __v5 == 0 {
                    break;
                }
            }
            unsafe {
                (*s).match_available = 0;
                (*s).match_length = (3i32 - 1i32) as u32;
                (*s).strstart = (*s).strstart.wrapping_add(1);
            }
            if bflush != 0 {
                FLUSH_BLOCK!(s, 0i32);
            }
        } else {
            if (unsafe { (*s).match_available }) != 0 {
                // If there was no match at the previous position, output a
                // single literal. If there was a match but the current match
                // is longer, truncate the previous match to a single literal.
                unsafe {
                    Tracevv!(
                        slate_support::stderr(),
                        c"%c".as_ptr() as *mut c_char,
                        *(*s).window.add((*s).strstart.wrapping_sub(1) as usize) as i32
                    );
                    _tr_tally_lit!(
                        s,
                        *(*s).window.add((*s).strstart.wrapping_sub(1) as usize),
                        bflush
                    );
                }
                if bflush != 0 {
                    FLUSH_BLOCK_ONLY!(s, 0i32);
                }
                unsafe {
                    (*s).strstart = (*s).strstart.wrapping_add(1);
                    (*s).lookahead = (*s).lookahead.wrapping_sub(1);
                }
                if (unsafe { (*(*s).strm).avail_out }) == 0 {
                    return need_more;
                }
            } else {
                // There is no previous match to compare with, wait for
                // the next step to decide.
                unsafe {
                    (*s).match_available = 1;
                    (*s).strstart = (*s).strstart.wrapping_add(1);
                    (*s).lookahead = (*s).lookahead.wrapping_sub(1);
                }
            }
        }
    }
    Assert!(flush != 0, c"no flush?".as_ptr() as *mut c_char);
    if (unsafe { (*s).match_available }) != 0 {
        unsafe {
            Tracevv!(
                slate_support::stderr(),
                c"%c".as_ptr() as *mut c_char,
                *(*s).window.add((*s).strstart.wrapping_sub(1) as usize) as i32
            );
            _tr_tally_lit!(
                s,
                *(*s).window.add((*s).strstart.wrapping_sub(1) as usize),
                bflush
            );
            (*s).match_available = 0;
        }
    }
    unsafe {
        (*s).insert = if (*s).strstart < ((3i32 - 1i32) as u32) {
            (*s).strstart
        } else {
            (3i32 - 1i32) as u32
        };
    }
    if flush == 4 {
        FLUSH_BLOCK!(s, 1i32);
        return finish_done;
    }
    if (unsafe { (*s).sym_next }) != 0 {
        FLUSH_BLOCK!(s, 0i32);
    }
    block_done
}

/// For Z_RLE, simply look for runs of bytes, generate matches only of distance
/// one.  Do not maintain a hash table.  (It will be regenerated if this run of
/// deflate switches away from Z_RLE.)
fn deflate_rle(s: *mut internal_state, flush: i32) -> u32 {
    let mut bflush: i32 = 0; // set if current block must be flushed
    // byte at distance one to match
    let mut scan: *mut u8 = unsafe {
        core::mem::zeroed()
    }; // scan goes up to strend for length of run
    loop {
        // Make sure that we always have enough lookahead, except
        // at the end of the input file. We need MAX_MATCH bytes
        // for the longest run, plus one for the unrolled loop.
        if (unsafe { (*s).lookahead }) <= 258 {
            fill_window(s);
            if (unsafe { (*s).lookahead }) <= 258 && flush == 0 {
                return need_more;
            }
            if (unsafe { (*s).lookahead }) == 0 {
                break;
            } // flush the current block
        }
        // See how many times the previous byte repeats
        unsafe {
            (*s).match_length = 0;
        }
        if (unsafe { (*s).lookahead }) >= 3 && (unsafe { (*s).strstart }) > 0 {
            scan = unsafe { (*s).window.add((*s).strstart as usize).sub(1) };
            let prev: u32 = unsafe { *scan as u32 };
            let __v1: *mut u8 = unsafe { scan.add(1) };
            scan = __v1;
            let __v2: bool = if prev == unsafe { (*__v1 as i32) as u32 } {
                let __v3: *mut u8 = unsafe { scan.add(1) };
                scan = __v3;
                prev == unsafe { (*__v3 as i32) as u32 }
            } else {
                false
            };
            let __v4: bool = if __v2 {
                let __v5: *mut u8 = unsafe { scan.add(1) };
                scan = __v5;
                prev == unsafe { (*__v5 as i32) as u32 }
            } else {
                false
            };
            if __v4 {
                let strend: *mut u8 = unsafe {
                    (*s).window.add((*s).strstart as usize).add(258)
                };
                loop {
                    let __v7: *mut u8 = unsafe { scan.add(1) };
                    scan = __v7;
                    let __v8: bool = if prev == unsafe { (*__v7 as i32) as u32 } {
                        let __v9: *mut u8 = unsafe { scan.add(1) };
                        scan = __v9;
                        prev == unsafe { (*__v9 as i32) as u32 }
                    } else {
                        false
                    };
                    let __v10: bool = if __v8 {
                        let __v11: *mut u8 = unsafe { scan.add(1) };
                        scan = __v11;
                        prev == unsafe { (*__v11 as i32) as u32 }
                    } else {
                        false
                    };
                    let __v12: bool = if __v10 {
                        let __v13: *mut u8 = unsafe { scan.add(1) };
                        scan = __v13;
                        prev == unsafe { (*__v13 as i32) as u32 }
                    } else {
                        false
                    };
                    let __v14: bool = if __v12 {
                        let __v15: *mut u8 = unsafe { scan.add(1) };
                        scan = __v15;
                        prev == unsafe { (*__v15 as i32) as u32 }
                    } else {
                        false
                    };
                    let __v16: bool = if __v14 {
                        let __v17: *mut u8 = unsafe { scan.add(1) };
                        scan = __v17;
                        prev == unsafe { (*__v17 as i32) as u32 }
                    } else {
                        false
                    };
                    let __v18: bool = if __v16 {
                        let __v19: *mut u8 = unsafe { scan.add(1) };
                        scan = __v19;
                        prev == unsafe { (*__v19 as i32) as u32 }
                    } else {
                        false
                    };
                    let __v20: bool = if __v18 {
                        let __v21: *mut u8 = unsafe { scan.add(1) };
                        scan = __v21;
                        prev == unsafe { (*__v21 as i32) as u32 }
                    } else {
                        false
                    };
                    if !(__v20 && scan < strend) {
                        break;
                    }
                }
                unsafe {
                    (*s).match_length = 258u32
                        .wrapping_sub(
                            (strend.offset_from(scan as *mut u8) as ptrdiff_t) as u32,
                        );
                }
                if unsafe { (*s).match_length > (*s).lookahead } {
                    unsafe {
                        (*s).match_length = (*s).lookahead;
                    }
                }
            }
            Assert!(
                scan
                    <= unsafe {
                        (*s).window
                            .add(((*s).window_size.wrapping_sub(1) as u32) as usize)
                    },
                c"wild scan".as_ptr() as *mut c_char
            );
        }
        // Emit match if have run of MIN_MATCH or longer, else emit literal
        if (unsafe { (*s).match_length }) >= 3 {
            #[cfg(feature = "zlib-debug")]
            {
                unsafe {
                    check_match(
                        s,
                        (*s).strstart,
                        (*s).strstart.wrapping_sub(1),
                        (*s).match_length as i32,
                    )
                };
            }
            unsafe {
                _tr_tally_dist!(s, 1i32, (*s).match_length.wrapping_sub(3), bflush);
                (*s).lookahead = (*s).lookahead.wrapping_sub((*s).match_length);
                (*s).strstart = (*s).strstart.wrapping_add((*s).match_length);
                (*s).match_length = 0;
            }
        } else {
            // No match, output a literal byte
            unsafe {
                Tracevv!(
                    slate_support::stderr(),
                    c"%c".as_ptr() as *mut c_char,
                    *(*s).window.add((*s).strstart as usize) as i32
                );
                _tr_tally_lit!(s, *(*s).window.add((*s).strstart as usize), bflush);
                (*s).lookahead = (*s).lookahead.wrapping_sub(1);
                (*s).strstart = (*s).strstart.wrapping_add(1);
            }
        }
        if bflush != 0 {
            FLUSH_BLOCK!(s, 0i32);
        }
    }
    unsafe {
        (*s).insert = 0;
    }
    if flush == 4 {
        FLUSH_BLOCK!(s, 1i32);
        return finish_done;
    }
    if (unsafe { (*s).sym_next }) != 0 {
        FLUSH_BLOCK!(s, 0i32);
    }
    block_done
}

/// For Z_HUFFMAN_ONLY, do not look for matches.  Do not maintain a hash table.
/// (It will be regenerated if this run of deflate switches away from Huffman.)
fn deflate_huff(s: *mut internal_state, flush: i32) -> u32 {
    let mut bflush: i32 = 0; // set if current block must be flushed
    loop {
        // Make sure that we have a literal to write.
        if (unsafe { (*s).lookahead }) == 0 {
            fill_window(s);
            if (unsafe { (*s).lookahead }) == 0 {
                if flush == 0 {
                    return need_more;
                }
                break; // flush the current block
            }
        }
        // Output a literal byte
        unsafe {
            (*s).match_length = 0;
            Tracevv!(
                slate_support::stderr(),
                c"%c".as_ptr() as *mut c_char,
                *(*s).window.add((*s).strstart as usize) as i32
            );
            _tr_tally_lit!(s, *(*s).window.add((*s).strstart as usize), bflush);
            (*s).lookahead = (*s).lookahead.wrapping_sub(1);
            (*s).strstart = (*s).strstart.wrapping_add(1);
        }
        if bflush != 0 {
            FLUSH_BLOCK!(s, 0i32);
        }
    }
    unsafe {
        (*s).insert = 0;
    }
    if flush == 4 {
        FLUSH_BLOCK!(s, 1i32);
        return finish_done;
    }
    if (unsafe { (*s).sym_next }) != 0 {
        FLUSH_BLOCK!(s, 0i32);
    }
    block_done
}
