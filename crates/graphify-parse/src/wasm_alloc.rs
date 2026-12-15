//! Minimal C-ABI allocator shims for `wasm32-unknown-unknown` builds that link
//! C tree-sitter grammars against a WASI/clang sysroot.
//!
//! In pure-Rust WASM mode (`--no-default-features`), no C objects are linked
//! and these shims are compiled out, avoiding symbol collisions with host
//! allocators.

/// Alignment used for C-ABI allocations (8 bytes satisfies wasm32 `max_align_t`).
pub const C_ALLOC_ALIGN: usize = 8;

/// Header prepended to every C-ABI allocation so `free`/`realloc` know the
/// original allocation size.
#[repr(C, align(8))]
struct AllocHeader {
    size: usize,
}

const HEADER_SIZE: usize = core::mem::size_of::<AllocHeader>();

/// Allocate `size` bytes backed by Rust's global allocator with an 8-byte
/// size header.
///
/// # Safety
/// Returned pointer must be released with [`c_free`] or resized with
/// [`c_realloc`].
pub unsafe fn c_malloc(size: usize) -> *mut u8 {
    let total = match size.checked_add(HEADER_SIZE) {
        Some(total) => total.max(HEADER_SIZE),
        None => return core::ptr::null_mut(),
    };
    let Ok(layout) = std::alloc::Layout::from_size_align(total, C_ALLOC_ALIGN) else {
        return core::ptr::null_mut();
    };
    let raw = unsafe { std::alloc::alloc(layout) };
    if raw.is_null() {
        return core::ptr::null_mut();
    }
    unsafe {
        (raw as *mut AllocHeader).write(AllocHeader { size });
        raw.add(HEADER_SIZE)
    }
}

/// Allocate zero-initialized memory for `count * elem_size` bytes.
///
/// # Safety
/// Returned pointer must be released with [`c_free`].
pub unsafe fn c_calloc(count: usize, elem_size: usize) -> *mut u8 {
    let Some(size) = count.checked_mul(elem_size) else {
        return core::ptr::null_mut();
    };
    let ptr = unsafe { c_malloc(size) };
    if !ptr.is_null() && size > 0 {
        unsafe {
            core::ptr::write_bytes(ptr, 0, size);
        }
    }
    ptr
}

/// Resize a pointer previously allocated by [`c_malloc`] / [`c_calloc`].
///
/// # Safety
/// `ptr` must be null or previously returned by [`c_malloc`], [`c_calloc`], or
/// [`c_realloc`].
pub unsafe fn c_realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    if ptr.is_null() {
        return unsafe { c_malloc(new_size) };
    }
    if new_size == 0 {
        unsafe { c_free(ptr) };
        return core::ptr::null_mut();
    }
    let old_raw = unsafe { ptr.sub(HEADER_SIZE) };
    let old_size = unsafe { (*(old_raw as *const AllocHeader)).size };
    let next = unsafe { c_malloc(new_size) };
    if next.is_null() {
        return core::ptr::null_mut();
    }
    let copy_len = old_size.min(new_size);
    if copy_len > 0 {
        unsafe {
            core::ptr::copy_nonoverlapping(ptr, next, copy_len);
        }
    }
    unsafe { c_free(ptr) };
    next
}

/// Free a pointer previously allocated by [`c_malloc`], [`c_calloc`], or
/// [`c_realloc`].
///
/// # Safety
/// `ptr` must be null or previously returned by this module and not yet freed.
pub unsafe fn c_free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    let raw = unsafe { ptr.sub(HEADER_SIZE) };
    let size = unsafe { (*(raw as *const AllocHeader)).size };
    let total = size.saturating_add(HEADER_SIZE).max(HEADER_SIZE);
    if let Ok(layout) = std::alloc::Layout::from_size_align(total, C_ALLOC_ALIGN) {
        unsafe {
            std::alloc::dealloc(raw, layout);
        }
    }
}

#[cfg(all(target_arch = "wasm32", feature = "tree-sitter-grammars"))]
mod c_exports {
    use super::*;

    #[no_mangle]
    pub unsafe extern "C" fn malloc(size: usize) -> *mut u8 {
        unsafe { c_malloc(size) }
    }

    #[no_mangle]
    pub unsafe extern "C" fn calloc(count: usize, elem_size: usize) -> *mut u8 {
        unsafe { c_calloc(count, elem_size) }
    }

    #[no_mangle]
    pub unsafe extern "C" fn realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
        unsafe { c_realloc(ptr, new_size) }
    }

    #[no_mangle]
    pub unsafe extern "C" fn free(ptr: *mut u8) {
        unsafe { c_free(ptr) }
    }
}
