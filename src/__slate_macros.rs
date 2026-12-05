#[cfg(feature = "zlib-debug")]
macro_rules! Assert {
    ($cond:expr, $msg:expr) => {
        if !$cond {
            unsafe { z_error($msg) };
        }
    };
}

#[cfg(not(feature = "zlib-debug"))]
macro_rules! Assert {
    ($($tokens:tt)*) => {};
}

/// Return the low n bits of the bit accumulator (n < 16)
macro_rules! BITS {
    ($n:expr, $hold:expr) => {
        (($hold) as u32) & (1u32 << $n).wrapping_sub(1)
    };
}

/// Remove zero to seven bits as needed to go to a byte boundary
macro_rules! BYTEBITS {
    ($hold:expr, $bits:expr) => {
        $hold >>= ($bits) & 7;
        $bits = $bits.wrapping_sub(($bits) & 7);
    };
}

/// Remove n bits from the bit accumulator
macro_rules! DROPBITS {
    ($n:expr, $hold:expr, $bits:expr) => {
        $hold >>= $n;
        $bits = $bits.wrapping_sub(($n) as u32);
    };
}

/// Remove n bits from the bit accumulator
macro_rules! DROPBITS__2 {
    ($n:expr, $hold:expr, $bits:expr) => {
        $hold >>= ($n) as i32;
        $bits = $bits.wrapping_sub(($n) as u32);
    };
}

/// Clear the input bit accumulator
macro_rules! INITBITS {
    ($hold:expr, $bits:expr) => {
        $hold = 0;
        $bits = 0;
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

#[cfg(not(feature = "zlib-debug"))]
macro_rules! Tracev {
    ($($tokens:tt)*) => {};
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

macro_rules! ZALLOC {
    ($strm:expr, $items:expr, $size:expr) => {
        unsafe { (*$strm).zalloc.unwrap()((*$strm).opaque, $items, ($size) as u32) }
    };
}

macro_rules! ZALLOC__2 {
    ($strm:expr, $items:expr, $size:expr) => {
        unsafe {
            (*$strm).zalloc.unwrap()((*$strm).opaque, ($items) as u32, ($size) as u32)
        }
    };
}

macro_rules! ZFREE {
    ($strm:expr, $addr:expr) => {
        unsafe { (*$strm).zfree.unwrap()((*$strm).opaque, ($addr) as *mut ()) };
    };
}

/// Output a byte on the stream.
/// IN assertion: there is enough room in pending_buf.
macro_rules! put_byte__2 {
    ($s:expr, $c:expr) => {
        let __v: *mut u8 = unsafe { (*$s).pending_buf };
        let __v2: *mut internal_state = $s;
        let __v3: c_ulong = unsafe { (*__v2).pending };
        unsafe {
            (*__v2).pending = __v3.wrapping_add(1);
            *__v.add(__v3 as usize) = ($c) as u8;
        }
    };
}

#[cfg(any(unix, not(target_arch = "arm")))]
macro_rules! zmemzero {
    ($dest:expr, $len:expr) => {
        unsafe {
            core::ptr::write_bytes(
                ((($dest) as *mut ()) as *mut core::ffi::c_void) as *mut u8,
                (0i32 as i32) as u8,
                (($len) as usize) as usize,
            )
        };
    };
}

#[cfg(all(target_arch = "arm", windows))]
macro_rules! zmemzero {
    ($dest:expr, $len:expr) => {
        unsafe {
            core::ptr::write_bytes((($dest) as *mut ()) as *mut u8, 0u8, ($len) as usize)
        };
    };
}

#[cfg(not(any(target_os = "macos", all(target_arch = "arm", windows))))]
macro_rules! zstrerror {
    () => {
        unsafe { strerror(*slate_support::errno_location() as i32) as *mut c_char }
    };
}

#[cfg(any(target_os = "macos", all(target_arch = "arm", windows)))]
macro_rules! zstrerror {
    () => {
        unsafe { strerror(*slate_support::errno_location()) }
    };
}
