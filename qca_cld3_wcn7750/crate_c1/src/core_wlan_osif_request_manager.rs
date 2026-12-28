// ===========================================================================
// LAYER 1: Module Core Logic — wlan_osif_request_manager
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut is_initialized: bool = false;
    pub static mut requests: qdf_list_s = unsafe { core::mem::zeroed() };
    pub static mut spinlock: qdf_spinlock = unsafe { core::mem::zeroed() };
    pub static mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}
use __globals::is_initialized;
use __globals::requests;
use __globals::spinlock;
use __globals::cookie;

// source line 43
unsafe extern "C" fn osif_request_unlink(mut request: *mut osif_request) {
    qdf_list_remove_node((((&raw mut (requests))) as *mut qdf_list_s), (((&raw mut (*(request)).node)) as *mut list_head));
}

// source line 48
unsafe extern "C" fn osif_request_destroy(mut request: *mut osif_request) {
    let mut params: *mut osif_request_params = (((&raw mut (*(request)).params)) as *mut osif_request_params);
    if ((*(params)).dealloc).is_some() {
        let mut r#priv: *mut core::ffi::c_void = osif_request_priv(request);
        (((*(params)).dealloc).unwrap_unchecked())(r#priv);
    }
    qdf_event_destroy((((&raw mut (*(request)).completed)) as *mut qdf_evt));
    __qdf_mem_free(((request) as *mut core::ffi::c_void));
}

// source line 63
unsafe extern "C" fn osif_request_find(mut __loc_cookie: *mut core::ffi::c_void) -> *mut osif_request {
    let mut status: u32 = 0 as u32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    status = qdf_list_peek_front((((&raw mut (requests))) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        request = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut osif_request) };
        if (((*(request)).cookie) == (__loc_cookie)) {
            return request;
        }
        status = qdf_list_peek_next((((&raw mut (requests))) as *mut qdf_list_s), node, (((&raw mut (node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_alloc(mut params: *const osif_request_params) -> *mut osif_request {
    let mut length: u64 = 0 as u64;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    if (!(is_initialized)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invoked when not initialized\0".as_ptr()) as *const u8), ((b"osif_request_alloc\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    }
    length = (((88u64)).wrapping_add((((*(params)).priv_size) as u64)));
    request = ((__qdf_mem_malloc(length, ((b"osif_request_alloc\0".as_ptr()) as *const u8), (((91 as i32)) as u32))) as *mut osif_request);
    if (!(!(request).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    }
    (*(request)).reference_count = (((1 as i32)) as u32);
    (*(request)).params = (*(params));
    qdf_event_create((((&raw mut (*(request)).completed)) as *mut qdf_evt));
    qdf_spin_lock_bh((((&raw mut (spinlock))) as *mut qdf_spinlock), ((b"osif_request_alloc\0".as_ptr()) as *const u8));
    (*(request)).cookie = { let __old = cookie; let __nv = (((__old) as *mut u8).wrapping_offset(1) as *mut core::ffi::c_void); cookie = __nv; __old };
    qdf_list_insert_back((((&raw mut (requests))) as *mut qdf_list_s), (((&raw mut (*(request)).node)) as *mut list_head));
    qdf_spin_unlock_bh((((&raw mut (spinlock))) as *mut qdf_spinlock));
    return request;
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_priv(mut request: *mut osif_request) -> *mut core::ffi::c_void {
    return (((request).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void);
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_cookie(mut request: *mut osif_request) -> *mut core::ffi::c_void {
    return (*(request)).cookie;
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_get(mut __loc_cookie: *mut core::ffi::c_void) -> *mut osif_request {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    if (!(is_initialized)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invoked when not initialized\0".as_ptr()) as *const u8), ((b"osif_request_get\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    }
    qdf_spin_lock_bh((((&raw mut (spinlock))) as *mut qdf_spinlock), ((b"osif_request_get\0".as_ptr()) as *const u8));
    request = osif_request_find(__loc_cookie);
    if !(request).is_null() {
        { let __lp = ((&raw mut (*(request)).reference_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (spinlock))) as *mut qdf_spinlock));
    return request;
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_put(mut request: *mut osif_request) {
    let mut unlinked: bool = ((0 as i32)) != 0;
    qdf_spin_lock_bh((((&raw mut (spinlock))) as *mut qdf_spinlock), ((b"osif_request_put\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(request)).reference_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((0 as u32)) == ((*(request)).reference_count)) {
        osif_request_unlink(request);
        unlinked = ((1 as i32)) != 0;
    }
    qdf_spin_unlock_bh((((&raw mut (spinlock))) as *mut qdf_spinlock));
    if unlinked {
        osif_request_destroy(request);
    }
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_wait_for_response(mut request: *mut osif_request) -> i32 {
    let mut status: u32 = qdf_wait_for_event_completion((((&raw mut (*(request)).completed)) as *mut qdf_evt), ((*(request)).params).timeout_ms);
    return qdf_status_to_os_return(status);
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_complete(mut request: *mut osif_request) {
    qdf_event_set((((&raw mut (*(request)).completed)) as *mut qdf_evt));
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_manager_init() {
    if is_initialized {
        return;
    }
    qdf_list_create((((&raw mut (requests))) as *mut qdf_list_s), (((20 as i32)) as u32));
    qdf_spinlock_create((((&raw mut (spinlock))) as *mut qdf_spinlock), ((b"osif_request_manager_init\0".as_ptr()) as *const u8), (170 as i32));
    is_initialized = ((1 as i32)) != 0;
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_request_manager_deinit() {
    is_initialized = ((0 as i32)) != 0;
}

