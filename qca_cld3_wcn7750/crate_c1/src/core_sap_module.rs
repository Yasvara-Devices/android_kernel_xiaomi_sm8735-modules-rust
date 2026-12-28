// ===========================================================================
// LAYER 1: Module Core Logic — sap_module
// Source: qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_module.c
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
    pub static mut gp_sap_ctx: [*mut sap_context; 6] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context); 6];
    pub static mut sap_ctx_ref_count: [atomic_t; 6] = [unsafe { core::mem::zeroed() }; 6];
    pub static mut sap_context_lock: qdf_lock_s = unsafe { core::mem::zeroed() };
}
use __globals::gp_sap_ctx;
use __globals::sap_ctx_ref_count;
use __globals::sap_context_lock;

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_global_init() -> u32 {
    let mut i: u32 = 0 as u32;
    if (((0 as u32)) != (qdf_mutex_create((((&raw mut (sap_context_lock))) as *mut qdf_lock_s), ((b"wlansap_global_init\0".as_ptr()) as *const u8), (80 as i32)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init sap_context_lock\0".as_ptr()) as *const u8), ((b"wlansap_global_init\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
            qdf_atomic_init((((((((&raw mut (sap_ctx_ref_count))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
        }
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap global context initialized\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_global_deinit() -> u32 {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize))).is_null() {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: we could be leaking context:%d\0".as_ptr()) as *const u8), ((b"wlansap_global_deinit\0".as_ptr()) as *const u8), i);
            }
            (*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
            qdf_atomic_init((((((((&raw mut (sap_ctx_ref_count))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
        }
    }
    if (((0 as u32)) != (qdf_mutex_destroy((((&raw mut (sap_context_lock))) as *mut qdf_lock_s)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to destroy sap_context_lock\0".as_ptr()) as *const u8), ((b"wlansap_global_deinit\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap global context deinitialized\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 132
unsafe extern "C" fn wlansap_save_context(mut ctx: *mut sap_context) -> u32 {
    let mut i: u32 = 0 as u32;
    qdf_mutex_acquire((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize))).is_null())) {
                (*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize)) = ctx;
                qdf_atomic_inc((((((((&raw mut (sap_ctx_ref_count))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
                qdf_mutex_release((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sap context saved at index: %d\0".as_ptr()) as *const u8), i);
                return (0 as u32);
            }
        }
    }
    qdf_mutex_release((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to save sap context\0".as_ptr()) as *const u8), ((b"wlansap_save_context\0".as_ptr()) as *const u8));
    return (((16 as i32)) as u32);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_context_get(mut ctx: *mut sap_context) -> u32 {
    let mut i: u32 = 0 as u32;
    qdf_mutex_acquire((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((!(ctx).is_null()) && ((((*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize))) == (ctx)))) {
                qdf_atomic_inc((((((((&raw mut (sap_ctx_ref_count))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
                qdf_mutex_release((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
                return (0 as u32);
            }
        }
    }
    qdf_mutex_release((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap session is not valid\0".as_ptr()) as *const u8));
    return (((16 as i32)) as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_context_put(mut ctx: *mut sap_context) {
    let mut i: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize))) == (ctx)) {
                if (qdf_atomic_dec_and_test((((((((&raw mut (sap_ctx_ref_count))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t))) != 0 {
                    if !((*(ctx)).freq_list).is_null() {
                        __qdf_mem_free((((*(ctx)).freq_list) as *mut core::ffi::c_void));
                        (*(ctx)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                        (*(ctx)).num_of_channel = (0 as u8);
                    }
                    __qdf_mem_free(((ctx) as *mut core::ffi::c_void));
                    (*((((&raw mut (gp_sap_ctx))) as *mut *mut sap_context)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap session freed: %d\0".as_ptr()) as *const u8), i);
                }
                qdf_mutex_release((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
                return;
            }
        }
    }
    qdf_mutex_release((((&raw mut (sap_context_lock))) as *mut qdf_lock_s));
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_create_ctx(mut link_info: *mut core::ffi::c_void) -> *mut sap_context {
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut status: u32 = 0 as u32;
    sap_ctx = ((__qdf_mem_malloc((1904u64), ((b"sap_create_ctx\0".as_ptr()) as *const u8), (((220 as i32)) as u32))) as *mut sap_context);
    if (!(!(sap_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    }
    status = wlansap_save_context(sap_ctx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to save SAP context\0".as_ptr()) as *const u8), ((b"sap_create_ctx\0".as_ptr()) as *const u8));
        __qdf_mem_free(((sap_ctx) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    }
    (*(sap_ctx)).user_context = link_info;
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return sap_ctx;
}

// source line 239
unsafe extern "C" fn wlansap_owe_init(mut sap_ctx: *mut sap_context) -> u32 {
    qdf_list_create((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), (0 as u32));
    return (0 as u32);
}

// source line 246
unsafe extern "C" fn wlansap_ft_init(mut sap_ctx: *mut sap_context) -> u32 {
    qdf_list_create((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), (0 as u32));
    qdf_event_create((((&raw mut (*(sap_ctx)).ft_pending_event)) as *mut qdf_evt));
    return (0 as u32);
}

// source line 254
unsafe extern "C" fn wlansap_owe_cleanup(mut sap_ctx: *mut sap_context) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut owe_assoc_ind: *mut owe_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut owe_assoc_ind);
    let mut assoc_ind: *mut assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context\0".as_ptr()) as *const u8), ((b"wlansap_owe_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_owe_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head)))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Failed to find assoc ind list\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while !(node).is_null() {
        qdf_list_peek_next((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), node, (((&raw mut (next_node))) as *mut *mut list_head));
        owe_assoc_ind = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut owe_assoc_ind) };
        status = qdf_list_remove_node((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), node);
        if ((status) == ((0 as u32))) {
            assoc_ind = (*(owe_assoc_ind)).assoc_ind;
            __qdf_mem_free(((owe_assoc_ind) as *mut core::ffi::c_void));
            (*(assoc_ind)).owe_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            (*(assoc_ind)).owe_ie_len = (0 as u32);
            (*(assoc_ind)).owe_status = (((1 as i32)) as u16);
            status = sme_update_owe_info(mac, assoc_ind);
            if !((*(assoc_ind)).assocReqPtr).is_null() {
                __qdf_mem_free((((*(assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
            }
            __qdf_mem_free(((assoc_ind) as *mut core::ffi::c_void));
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove assoc ind\0".as_ptr()) as *const u8), ((b"wlansap_owe_cleanup\0".as_ptr()) as *const u8));
        }
        node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
}

// source line 306
unsafe extern "C" fn wlansap_ft_cleanup(mut sap_ctx: *mut sap_context) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ft_assoc_ind: *mut ft_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ft_assoc_ind);
    let mut assoc_ind: *mut assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context\0".as_ptr()) as *const u8), ((b"wlansap_ft_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_ft_cleanup\0".as_ptr()) as *const u8));
        return;
    }
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head)))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Failed to find assoc ind list\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while !(node).is_null() {
        qdf_list_peek_next((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), node, (((&raw mut (next_node))) as *mut *mut list_head));
        ft_assoc_ind = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ft_assoc_ind) };
        status = qdf_list_remove_node((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), node);
        if ((status) == ((0 as u32))) {
            assoc_ind = (*(ft_assoc_ind)).assoc_ind;
            __qdf_mem_free(((ft_assoc_ind) as *mut core::ffi::c_void));
            (*(assoc_ind)).ft_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            (*(assoc_ind)).ft_ie_len = (0 as u32);
            (*(assoc_ind)).ft_status = (((1 as i32)) as u16);
            if !((*(assoc_ind)).assocReqPtr).is_null() {
                __qdf_mem_free((((*(assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
            }
            __qdf_mem_free(((assoc_ind) as *mut core::ffi::c_void));
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove assoc ind\0".as_ptr()) as *const u8), ((b"wlansap_ft_cleanup\0".as_ptr()) as *const u8));
        }
        node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
}

// source line 356
unsafe extern "C" fn wlansap_owe_deinit(mut sap_ctx: *mut sap_context) {
    qdf_list_destroy((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s));
}

// source line 361
unsafe extern "C" fn wlansap_ft_deinit(mut sap_ctx: *mut sap_context) {
    qdf_list_destroy((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s));
    qdf_event_destroy((((&raw mut (*(sap_ctx)).ft_pending_event)) as *mut qdf_evt));
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_init_ctx(mut sap_ctx: *mut sap_context, mut mode: u32, mut addr: *mut u8, mut session_id: u32, mut cac_offload: bool, mut reinit: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"wlansap_start invoked successfully\0".as_ptr()) as *const u8));
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"sap_init_ctx\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_ctx)).csa_reason = (0 as u32);
    qdf_mem_copy((((((&raw mut (*(sap_ctx)).self_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_init_ctx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(sap_ctx)).dfs_cac_offload = cac_offload;
    status = sap_set_session_param(MAC_HANDLE(mac), sap_ctx, session_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Calling sap_set_session_param status = %d\0".as_ptr()) as *const u8), ((b"sap_init_ctx\0".as_ptr()) as *const u8), status);
        return (((16 as i32)) as u32);
    }
    if (!(reinit)) {
        (*(sap_ctx)).req_id = wlan_scan_register_requester((*(mac)).psoc, ((b"SAP\0".as_ptr()) as *mut u8), Some(sap_scan_event_callback), ((sap_ctx) as *mut core::ffi::c_void));
    }
    if (!(reinit)) {
        status = wlansap_owe_init(sap_ctx);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OWE init failed\0".as_ptr()) as *const u8), ((b"sap_init_ctx\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        status = wlansap_ft_init(sap_ctx);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT init failed\0".as_ptr()) as *const u8), ((b"sap_init_ctx\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_deinit_ctx(mut sap_ctx: *mut sap_context) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"wlansap_stop invoked successfully \0".as_ptr()) as *const u8));
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"sap_deinit_ctx\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    wlansap_ft_cleanup(sap_ctx);
    wlansap_ft_deinit(sap_ctx);
    wlansap_owe_cleanup(sap_ctx);
    wlansap_owe_deinit(sap_ctx);
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_deinit_ctx\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    wlan_scan_unregister_requester((*(mac)).psoc, (*(sap_ctx)).req_id);
    if !((*(sap_ctx)).freq_list).is_null() {
        __qdf_mem_free((((*(sap_ctx)).freq_list) as *mut core::ffi::c_void));
        (*(sap_ctx)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (*(sap_ctx)).num_of_channel = (0 as u8);
    }
    if ((((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32)) != ((255 as i32))) {
        sap_clear_session_param(MAC_HANDLE(mac), sap_ctx, ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as u32));
    }
    return (0 as u32);
}

// source line 458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_destroy_ctx(mut sap_ctx: *mut sap_context) -> u32 {
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"sap_destroy_ctx\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_ctx)).user_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    wlansap_context_put(sap_ctx);
    return (0 as u32);
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_is_channel_in_nol_list(mut sap_ctx: *mut sap_context, mut chan_freq: u32, mut chanBondState: u32) -> bool {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer from pCtx\0".as_ptr()) as *const u8), ((b"wlansap_is_channel_in_nol_list\0".as_ptr()) as *const u8));
        return ((5 as i32)) != 0;
    }
    return sap_dfs_is_channel_in_nol_list(sap_ctx, chan_freq, chanBondState);
}

// source line 492
unsafe extern "C" fn wlansap_mark_leaking_channel(mut pdev: *mut wlan_objmgr_pdev, mut leakage_adjusted_lst: *mut u16, mut chan_bw: u8) -> u32 {
    return utils_dfs_mark_leaking_chan_for_freq(pdev, ((chan_bw) as u32), (((1 as i32)) as u8), leakage_adjusted_lst);
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_is_channel_leaking_in_nol(mut sap_ctx: *mut sap_context, mut chan_freq: u16, mut chan_bw: u8) -> bool {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut leakage_adjusted_lst: [u16; 1] = core::mem::zeroed::<[u16; 1]>();
    (*((((&raw mut (leakage_adjusted_lst))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = chan_freq;
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_is_channel_leaking_in_nol\0".as_ptr()) as *const u8));
        return ((5 as i32)) != 0;
    }
    if (((0 as u32)) != (wlansap_mark_leaking_channel((*(mac_ctx)).pdev, (((&raw mut (leakage_adjusted_lst))) as *mut u16), chan_bw))) {
        return ((1 as i32)) != 0;
    }
    if (!(((*((((&raw mut (leakage_adjusted_lst))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_check_cc_intf(mut sap_ctx: *mut sap_context) -> u16 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut intf_ch_freq: u16 = 0 as u16;
    let mut phy_mode: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_check_cc_intf\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    phy_mode = (*(sap_ctx)).phyMode;
    vdev_id = sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context));
    intf_ch_freq = sme_check_concurrent_channel_overlap(MAC_HANDLE(mac), (((*(sap_ctx)).chan_freq) as u16), phy_mode, (*(sap_ctx)).cc_switch_mode, vdev_id);
    return intf_ch_freq;
}

// source line 561
unsafe extern "C" fn wlansap_set_scan_acs_channel_params(mut config: *mut sap_config, mut psap_ctx: *mut sap_context) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = (0 as u32);
    let mut auto_channel_select_weight: u32 = 0 as u32;
    let mut is_linear_bss_count: bool = false;
    let mut is_linear_rssi: bool = false;
    let mut is_rand: bool = false;
    let mut is_chan_load: bool = false;
    let mut linear_rssi_threshold: i16 = 0 as i16;
    let mut early_terminate_en: bool = false;
    if (!(!(config).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid config passed \0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!(!(psap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid config passed \0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlansap_set_acs_ch_freq(mac, psap_ctx, (*(config)).chan_freq);
    (*(psap_ctx)).dfs_mode = (*(config)).acs_dfs_mode;
    (*(psap_ctx)).cc_switch_mode = (*(config)).cc_switch_mode;
    status = ucfg_mlme_get_auto_channel_weight((*(mac)).psoc, (((&raw mut (auto_channel_select_weight))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_auto_channel_weight failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    (*(psap_ctx)).auto_channel_select_weight = auto_channel_select_weight;
    (*(psap_ctx)).enableOverLapCh = (*(config)).enOverLapCh;
    (*(psap_ctx)).acs_cfg = (((&raw mut (*(config)).acs_cfg)) as *mut sap_acs_cfg);
    (*(psap_ctx)).ch_width_orig = ((*(config)).acs_cfg).ch_width;
    (*(psap_ctx)).sec_ch_freq = (*(config)).sec_ch_freq;
    qdf_mem_copy((((((&raw mut (*(psap_ctx)).self_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(config)).self_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = ucfg_mlme_get_acs_linear_bss_status((*(mac)).psoc, (((&raw mut (is_linear_bss_count))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_acs_linear_bss_status failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    status = ucfg_mlme_get_acs_linear_rssi_status((*(mac)).psoc, (((&raw mut (is_linear_rssi))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_acs_linear_rssi_status failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    status = ucfg_mlme_get_acs_rssi_threshold_score((*(mac)).psoc, (((&raw mut (linear_rssi_threshold))) as *mut i16));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_acs_rssi_threshold_score failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    status = ucfg_mlme_get_acs_same_chan_weight_rand_status((*(mac)).psoc, (((&raw mut (is_rand))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_acs_same_chan_weight_rand_status failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    status = ucfg_mlme_get_acs_wifi_non_wifi_load_status((*(mac)).psoc, (((&raw mut (is_chan_load))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_acs_wifi_non_wifi_load_status failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    status = ucfg_mlme_get_acs_early_terminate_status((*(mac)).psoc, (((&raw mut (early_terminate_en))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_acs_early_terminate_status failed\0".as_ptr()) as *const u8), ((b"wlansap_set_scan_acs_channel_params\0".as_ptr()) as *const u8));
    }
    (*((*(psap_ctx)).acs_cfg)).is_linear_bss_count = is_linear_bss_count;
    (*((*(psap_ctx)).acs_cfg)).is_linear_rssi = is_linear_rssi;
    (*((*(psap_ctx)).acs_cfg)).linear_rssi_threshold = linear_rssi_threshold;
    (*((*(psap_ctx)).acs_cfg)).is_same_weight_rand_enabled = is_rand;
    (*((*(psap_ctx)).acs_cfg)).is_wifi_non_wifi_load_score_enabled = is_chan_load;
    (*((*(psap_ctx)).acs_cfg)).is_early_terminate_enabled = early_terminate_en;
    return status;
}

// source line 657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_get_phymode(mut sap_ctx: *mut sap_context) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer from ctx\0".as_ptr()) as *const u8), ((b"wlan_sap_get_phymode\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(sap_ctx)).phyMode;
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_get_concurrent_bw(mut pdev: *mut wlan_objmgr_pdev, mut psoc: *mut wlan_objmgr_psoc, mut con_ch_freq: u32, mut channel_width: u32) -> u32 {
    let mut sta_ch_width: u32 = 0 as u32;
    let mut sta_chan_width: u32 = (0 as u32);
    let mut scc_sta_present: bool = false;
    let mut is_con_chan_dfs: bool = ((0 as i32)) != 0;
    let mut is_con_sta_indoor: bool = ((0 as i32)) != 0;
    let mut sta_vdev_id: u8 = 0 as u8;
    let mut sta_sap_scc_on_dfs_chnl: u8 = 0 as u8;
    let mut sta_count: u8 = (0 as u8);
    let mut is_hw_dbs_capable: bool = ((0 as i32)) != 0;
    let mut ll_sap_freq: u32 = (0 as u32);
    if wlan_reg_is_24ghz_ch_freq(con_ch_freq) {
        return channel_width;
    }
    if wlan_reg_is_6ghz_chan_freq(((con_ch_freq) as u16)) {
        return channel_width;
    }
    sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    scc_sta_present = policy_mgr_is_sta_present_on_freq(psoc, (((&raw mut (sta_vdev_id))) as *mut u8), con_ch_freq, (((&raw mut (sta_ch_width))) as *mut u32));
    ll_sap_freq = policy_mgr_get_ll_lt_sap_freq(psoc);
    if scc_sta_present {
        sta_chan_width = policy_mgr_get_ch_width(sta_ch_width);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sta_chan_width:%d, channel_width:%d\0".as_ptr()) as *const u8), sta_chan_width, channel_width);
        if (((((wlan_reg_is_dfs_for_freq(pdev, con_ch_freq)) as i32)) != 0) || (((sta_chan_width) == ((((3 as i32)) as u32))))) {
            is_con_chan_dfs = ((1 as i32)) != 0;
        } else {
            if (((((wlan_reg_is_5ghz_ch_freq(con_ch_freq)) as i32)) != 0) && ((((wlan_reg_is_freq_indoor(pdev, con_ch_freq)) as i32)) != 0)) {
                is_con_sta_indoor = ((1 as i32)) != 0;
            }
        }
    } else {
        if (((((ll_sap_freq) != 0) && ((((wlan_reg_is_5ghz_ch_freq(con_ch_freq)) as i32)) != 0))) && (((channel_width) == ((((3 as i32)) as u32))))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"LL SAP present on freq %d, limit SAP/GO channel to 80 Mhz to avoid DFS MCC\0".as_ptr()) as *const u8), ll_sap_freq);
            return (((2 as i32)) as u32);
        }
    }
    policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl))) as *mut u8));
    is_hw_dbs_capable = policy_mgr_is_hw_dbs_capable(psoc);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sta_sap_scc_on_dfs_chnl:%d, is_hw_dbs_capable:%d, sta_count:%d, scc_sta_present:%d\0".as_ptr()) as *const u8), ((sta_sap_scc_on_dfs_chnl) as i32), ((is_hw_dbs_capable) as i32), ((sta_count) as i32), ((scc_sta_present) as i32));
    if is_con_sta_indoor {
        channel_width = (if ((sta_chan_width) < (channel_width)) { sta_chan_width } else { channel_width });
        __qdf_trace_noop((((57 as i32)) as u32), ((b"STA + SAP on indoor channels\0".as_ptr()) as *const u8));
        return channel_width;
    } else {
        if (!(is_con_chan_dfs)) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"STA + SAP/GO or standalone SAP on active channel\0".as_ptr()) as *const u8));
            if scc_sta_present {
                return (if ((sta_chan_width) > ((((2 as i32)) as u32))) { sta_chan_width } else { (((2 as i32)) as u32) });
            } else {
                if (sta_count) != 0 {
                    return (if ((channel_width) < ((((2 as i32)) as u32))) { channel_width } else { (((2 as i32)) as u32) });
                }
            }
            return channel_width;
        }
    }
    if is_con_chan_dfs {
        match ((((sta_sap_scc_on_dfs_chnl) as i32)) as i128) {
            2 => '__kf_sw_1: {
                if scc_sta_present {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"STA+SAP/GO: limit the SAP channel width\0".as_ptr()) as *const u8));
                    return (if ((sta_chan_width) < (channel_width)) { sta_chan_width } else { channel_width });
                }
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Standalone SAP/GO: set BW coming in start req\0".as_ptr()) as *const u8));
                return channel_width;
            },
            1 => '__kf_sw_1: {
                if scc_sta_present {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"STA present: Limit the SAP channel width\0".as_ptr()) as *const u8));
                    channel_width = (if ((sta_chan_width) < (channel_width)) { sta_chan_width } else { channel_width });
                    return channel_width;
                }
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Limit Standalone SAP/GO to 80Mhz\0".as_ptr()) as *const u8));
                return (if ((channel_width) < ((((2 as i32)) as u32))) { channel_width } else { (((2 as i32)) as u32) });
            },
            _ => '__kf_sw_1: {
                if (sta_count) != 0 {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"STA present, Limit SAP/GO to 80Mhz\0".as_ptr()) as *const u8));
                    return (if ((channel_width) < ((((2 as i32)) as u32))) { channel_width } else { (((2 as i32)) as u32) });
                }
                break '__kf_sw_1;
            },
        }
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Single SAP/GO: set BW coming in SAP/GO start req\0".as_ptr()) as *const u8));
    return channel_width;
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_get_vht_ch_width(mut sap_ctx: *mut sap_context) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlan_sap_get_vht_ch_width\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((*(sap_ctx)).ch_params).ch_width;
}

// source line 796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_get_ch_params(mut sap_ctx: *mut sap_context, mut ch_params: *mut ch_params) -> bool {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlan_sap_get_ch_params\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    (*(ch_params)) = (*(sap_ctx)).ch_params;
    return ((1 as i32)) != 0;
}

// source line 818
unsafe extern "C" fn wlan_sap_validate_channel_switch(mut mac_handle: *mut opaque_mac_handle, mut sap_ch_freq: u32, mut sap_context: *mut sap_context) -> bool {
    return sme_validate_sap_channel_switch(mac_handle, sap_ch_freq, (*(sap_context)).phyMode, (*(sap_context)).cc_switch_mode, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)));
}

// source line 838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_set_sap_ctx_acs_cfg(mut sap_ctx: *mut sap_context, mut sap_config: *mut sap_config) {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlan_sap_set_sap_ctx_acs_cfg\0".as_ptr()) as *const u8));
        return;
    }
    (*(sap_ctx)).acs_cfg = (((&raw mut (*(sap_config)).acs_cfg)) as *mut sap_acs_cfg);
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_start_bss(mut sap_ctx: *mut sap_context, mut sap_event_cb: Option<unsafe extern "C" fn(*mut sap_context, *mut sap_event) -> u32>, mut config: *mut sap_config) -> u32 {
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    let mut qdf_status: u32 = 0 as u32;
    let mut auto_channel_select_weight: u32 = 0 as u32;
    let mut reduced_beacon_interval: i32 = 0 as i32;
    let mut pmac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut sap_chanswitch_beacon_cnt: i32 = 0 as i32;
    let mut sap_chanswitch_mode: bool = false;
    '__lbl_fail: {
        qdf_status = (0 as u32);
        auto_channel_select_weight = (((16448250 as i32)) as u32);
        pmac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
        if (!(!(sap_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Invalid SAP context\0".as_ptr()) as *const u8), ((b"wlansap_start_bss\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
        pmac = sap_get_mac_context();
        if (!(!(pmac).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap MAC context\0".as_ptr()) as *const u8), ((b"wlansap_start_bss\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        (*(sap_ctx)).fsm_state = (0 as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d:  => SAP_INIT\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
        qdf_status = wlan_set_vdev_crypto_params_from_ie((*(sap_ctx)).vdev, (((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8), (*(config)).RSNWPAReqIELength);
        if (((0 as u32)) != (qdf_status)) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"Failed to set crypto params from IE\0".as_ptr()) as *const u8));
        }
        (*(sap_ctx)).chan_freq = (*(config)).chan_freq;
        (*(sap_ctx)).dfs_mode = (*(config)).acs_dfs_mode;
        (*(sap_ctx)).ch_params = (*(config)).ch_params;
        (*(sap_ctx)).ch_width_orig = (((*(config)).ch_width_orig) as u16);
        (*(sap_ctx)).cc_switch_mode = (*(config)).cc_switch_mode;
        qdf_status = ucfg_mlme_get_auto_channel_weight((*(pmac)).psoc, (((&raw mut (auto_channel_select_weight))) as *mut u32));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_auto_channel_weight failed\0".as_ptr()) as *const u8), ((b"wlansap_start_bss\0".as_ptr()) as *const u8));
        }
        (*(sap_ctx)).auto_channel_select_weight = auto_channel_select_weight;
        (*(sap_ctx)).enableOverLapCh = (*(config)).enOverLapCh;
        (*(sap_ctx)).acs_cfg = (((&raw mut (*(config)).acs_cfg)) as *mut sap_acs_cfg);
        (*(sap_ctx)).sec_ch_freq = (*(config)).sec_ch_freq;
        (*(sap_ctx)).isCacStartNotified = ((0 as i32)) != 0;
        (*(sap_ctx)).isCacEndNotified = ((0 as i32)) != 0;
        (*(sap_ctx)).is_chan_change_inprogress = ((0 as i32)) != 0;
        (*(sap_ctx)).disabled_mcs13 = ((0 as i32)) != 0;
        (*(sap_ctx)).phyMode = (*(config)).SapHw_mode;
        (*(sap_ctx)).csa_reason = (0 as u32);
        (*(sap_ctx)).require_h2e = (*(config)).require_h2e;
        qdf_mem_copy((((((&raw mut ((*(sap_ctx)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(config)).self_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(sap_ctx)).self_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(config)).self_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_status = ucfg_mlme_get_sap_chn_switch_bcn_count((*(pmac)).psoc, (((&raw mut (sap_chanswitch_beacon_cnt))) as *mut i32));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_sap_chn_switch_bcn_count fail, set def\0".as_ptr()) as *const u8), ((b"wlansap_start_bss\0".as_ptr()) as *const u8));
        }
        (((*(pmac)).sap).SapDfsInfo).sap_ch_switch_beacon_cnt = ((sap_chanswitch_beacon_cnt) as u8);
        (((*(pmac)).sap).SapDfsInfo).sap_ch_switch_mode = ((sap_chanswitch_beacon_cnt) as u8);
        qdf_status = ucfg_mlme_get_sap_channel_switch_mode((*(pmac)).psoc, (((&raw mut (sap_chanswitch_mode))) as *mut bool));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_sap_channel_switch_mode, set def\0".as_ptr()) as *const u8), ((b"wlansap_start_bss\0".as_ptr()) as *const u8));
        }
        (((*(pmac)).sap).SapDfsInfo).sap_ch_switch_mode = ((sap_chanswitch_mode) as u8);
        ((*((((&raw mut ((*(pmac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as isize))).sap_context = ((sap_ctx) as *mut core::ffi::c_void);
        ((*((((&raw mut ((*(pmac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as isize))).sapPersona = (*(config)).persona;
        qdf_status = ucfg_mlme_get_sap_reduces_beacon_interval((*(pmac)).psoc, (((&raw mut (reduced_beacon_interval))) as *mut i32));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mlme_get_sap_reduces_beacon_interval fail\0".as_ptr()) as *const u8), ((b"wlansap_start_bss\0".as_ptr()) as *const u8));
        }
        (((*(pmac)).sap).SapDfsInfo).reduced_beacon_interval = ((reduced_beacon_interval) as u16);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP: auth ch select weight:%d chswitch bcn cnt:%d chswitch mode:%d reduced bcn intv:%d\0".as_ptr()) as *const u8), (*(sap_ctx)).auto_channel_select_weight, sap_chanswitch_beacon_cnt, (((((*(pmac)).sap).SapDfsInfo).sap_ch_switch_mode) as i32), (((((*(pmac)).sap).SapDfsInfo).reduced_beacon_interval) as i32));
        (*(sap_ctx)).eSapMacAddrAclMode = (*(config)).SapMacaddr_acl;
        qdf_mem_copy((((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).accept_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((192u64)) as u32));
        (*(sap_ctx)).nAcceptMac = (*(config)).num_accept_mac;
        sap_sort_mac_list((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac);
        qdf_mem_copy((((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).deny_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((192u64)) as u32));
        (*(sap_ctx)).nDenyMac = (*(config)).num_deny_mac;
        sap_sort_mac_list((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac);
        (*(sap_ctx)).beacon_tx_rate = (*(config)).beacon_tx_rate;
        (sap_event).event = (((5 as i32)) as u32);
        (sap_event).params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(sap_ctx)).sap_event_cb = sap_event_cb;
        ((*(sap_ctx)).sap_bss_cfg).vdev_id = sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context));
        sap_build_start_bss_config((((&raw mut (*(sap_ctx)).sap_bss_cfg)) as *mut start_bss_config), config);
        qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
    } // label: fail
    if (((0 as u32)) != (qdf_status)) {
        qdf_mem_zero((((((&raw mut (*(sap_ctx)).sap_bss_cfg)) as *mut start_bss_config)) as *mut core::ffi::c_void), (((688u64)) as u32));
    }
    return qdf_status;
    0 as u32
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_mac_acl(mut sap_ctx: *mut sap_context, mut config: *mut sap_config) -> u32 {
    let mut qdf_status: u32 = (0 as u32);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"wlansap_set_mac_acl\0".as_ptr()) as *const u8));
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_mac_acl\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_ctx)).eSapMacAddrAclMode = (*(config)).SapMacaddr_acl;
    if (((((1 as i32)) as u32)) == ((*(sap_ctx)).eSapMacAddrAclMode)) {
        qdf_mem_copy((((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).accept_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((192u64)) as u32));
        (*(sap_ctx)).nAcceptMac = (*(config)).num_accept_mac;
        sap_sort_mac_list((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac);
    } else {
        if (((0 as u32)) == ((*(sap_ctx)).eSapMacAddrAclMode)) {
            qdf_mem_copy((((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).deny_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((192u64)) as u32));
            (*(sap_ctx)).nDenyMac = (*(config)).num_deny_mac;
            sap_sort_mac_list((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac);
        }
    }
    return qdf_status;
}

// source line 1016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_stop_bss(mut sap_ctx: *mut sap_context) -> u32 {
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    let mut qdf_status: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_stop_bss\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (sap_event).event = (((11 as i32)) as u32);
    (sap_event).params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
    return qdf_status;
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_acl_mode(mut sap_ctx: *mut sap_context, mut mode: u32) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_acl_mode\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_ctx)).eSapMacAddrAclMode = mode;
    return (0 as u32);
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_acl_mode(mut sap_ctx: *mut sap_context, mut mode: *mut u32) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_get_acl_mode\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(mode)) = (*(sap_ctx)).eSapMacAddrAclMode;
    return (0 as u32);
}

// source line 1061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_acl_accept_list(mut sap_ctx: *mut sap_context, mut pAcceptList: *mut qdf_mac_addr, mut nAcceptList: *mut u16) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_get_acl_accept_list\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    memcpy(((pAcceptList) as *mut core::ffi::c_void), (((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((((((*(sap_ctx)).nAcceptMac) as i32)).wrapping_mul((6 as i32)))) as u64));
    (*(nAcceptList)) = (*(sap_ctx)).nAcceptMac;
    return (0 as u32);
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_acl_deny_list(mut sap_ctx: *mut sap_context, mut pDenyList: *mut qdf_mac_addr, mut nDenyList: *mut u16) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer from p_cds_gctx\0".as_ptr()) as *const u8), ((b"wlansap_get_acl_deny_list\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    memcpy(((pDenyList) as *mut core::ffi::c_void), (((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((((((*(sap_ctx)).nDenyMac) as i32)).wrapping_mul((6 as i32)))) as u64));
    (*(nDenyList)) = (*(sap_ctx)).nDenyMac;
    return (0 as u32);
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_clear_acl(mut sap_ctx: *mut sap_context) -> u32 {
    let mut i: u16 = 0 as u16;
    if (!(!(sap_ctx).is_null())) {
        return (((1 as i32)) as u32);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sap_ctx)).nDenyMac) as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (*(((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr)).wrapping_offset((((i) as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
    sap_print_acl((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac);
    (*(sap_ctx)).nDenyMac = (0 as u16);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(sap_ctx)).nAcceptMac) as i32)))) { break '__kf_loop_2; }
            qdf_mem_zero((((((&raw mut (*(((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr)).wrapping_offset((((i) as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
    sap_print_acl((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac);
    (*(sap_ctx)).nAcceptMac = (0 as u16);
    return (0 as u32);
}

// source line 1118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_modify_acl(mut sap_ctx: *mut sap_context, mut peer_sta_mac: *mut u8, mut list_type: u32, mut cmd: u32) -> u32 {
    let mut sta_allow_list: bool = ((0 as i32)) != 0;
    let mut sta_deny_list: bool = ((0 as i32)) != 0;
    let mut staWLIndex: u16 = 0 as u16;
    let mut staBLIndex: u16 = 0 as u16;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP Context\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if ((qdf_mem_cmp((((((&raw mut ((*(sap_ctx)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), ((peer_sta_mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: requested peer mac is %pMour own SAP BSSID. Do not denylist or allowlist this BSSID\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
        return (((5 as i32)) as u32);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Modify ACL entered\nBefore modification of ACL\nsize of accept and deny lists %d %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).nAcceptMac) as i32), (((*(sap_ctx)).nDenyMac) as i32));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"*** ALLOW LIST ***\0".as_ptr()) as *const u8));
    sap_print_acl((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"*** DENY LIST ***\0".as_ptr()) as *const u8));
    sap_print_acl((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac);
    sta_allow_list = sap_search_mac_list((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac, peer_sta_mac, (((&raw mut (staWLIndex))) as *mut u16));
    sta_deny_list = sap_search_mac_list((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac, peer_sta_mac, (((&raw mut (staBLIndex))) as *mut u16));
    if (((((sta_allow_list) as i32)) != 0) && ((((sta_deny_list) as i32)) != 0)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer mac %pM found in allow and deny lists.Initial lists passed incorrect. Cannot execute this command.\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"cmd %d\0".as_ptr()) as *const u8), cmd);
    match ((list_type) as i128) {
        1 => '__kf_sw_1: {
            if ((((cmd) == ((0 as u32)))) || (((cmd) == ((((2 as i32)) as u32))))) {
                if (((((*(sap_ctx)).nAcceptMac) as i32)) == ((32 as i32))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Allow list is already maxed out. Cannot accept %pM\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
                    return (((16 as i32)) as u32);
                }
                if sta_allow_list {
                    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: MAC address already present in allow list %pM\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
                    return (0 as u32);
                }
                if sta_deny_list {
                    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: STA present in deny list so first remove from it\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                    sap_remove_mac_from_acl((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (((&raw mut (*(sap_ctx)).nDenyMac)) as *mut u16), staBLIndex);
                }
                __qdf_trace_noop((((57 as i32)) as u32), ((b"... Now add to the allow list\0".as_ptr()) as *const u8));
                sap_add_mac_to_acl((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (((&raw mut (*(sap_ctx)).nAcceptMac)) as *mut u16), peer_sta_mac);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"size of accept and deny lists %d %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).nAcceptMac) as i32), (((*(sap_ctx)).nDenyMac) as i32));
            } else {
                if ((((cmd) == ((((1 as i32)) as u32)))) || (((cmd) == ((((3 as i32)) as u32))))) {
                    if sta_allow_list {
                        let mut delStaParams: csr_del_sta_params = core::mem::zeroed::<csr_del_sta_params>();
                        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Delete from allow list\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                        sap_remove_mac_from_acl((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (((&raw mut (*(sap_ctx)).nAcceptMac)) as *mut u16), staWLIndex);
                        if ((cmd) == ((((1 as i32)) as u32))) {
                            wlansap_populate_del_sta_params(((peer_sta_mac) as *const u8), (((2 as i32)) as u16), (((12 as i32)) as u8), (((&raw mut (delStaParams))) as *mut csr_del_sta_params));
                            wlansap_deauth_sta(sap_ctx, (((&raw mut (delStaParams))) as *mut csr_del_sta_params));
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"size of accept and deny lists %d %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).nAcceptMac) as i32), (((*(sap_ctx)).nDenyMac) as i32));
                        }
                    } else {
                        qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: MAC address to be deleted is not present in the allow list %pM\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
                        return (((16 as i32)) as u32);
                    }
                } else {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cmd type passed\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if ((((cmd) == ((0 as u32)))) || (((cmd) == ((((2 as i32)) as u32))))) {
                let mut delStaParams: csr_del_sta_params = core::mem::zeroed::<csr_del_sta_params>();
                if (((((*(sap_ctx)).nDenyMac) as i32)) == ((32 as i32))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Deny list is already maxed out. Cannot accept %pM\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
                    return (((16 as i32)) as u32);
                }
                if sta_deny_list {
                    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: MAC address already present in deny list %pM\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
                    return (0 as u32);
                }
                if sta_allow_list {
                    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Present in allow list so first remove from it\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                    sap_remove_mac_from_acl((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (((&raw mut (*(sap_ctx)).nAcceptMac)) as *mut u16), staWLIndex);
                }
                if ((cmd) == ((0 as u32))) {
                    wlansap_populate_del_sta_params(((peer_sta_mac) as *const u8), (((2 as i32)) as u16), (((12 as i32)) as u8), (((&raw mut (delStaParams))) as *mut csr_del_sta_params));
                    wlansap_deauth_sta(sap_ctx, (((&raw mut (delStaParams))) as *mut csr_del_sta_params));
                }
                qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: ... Now add to deny list\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                sap_add_mac_to_acl((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (((&raw mut (*(sap_ctx)).nDenyMac)) as *mut u16), peer_sta_mac);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"size of accept and deny lists %d %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).nAcceptMac) as i32), (((*(sap_ctx)).nDenyMac) as i32));
            } else {
                if ((((cmd) == ((((1 as i32)) as u32)))) || (((cmd) == ((((3 as i32)) as u32))))) {
                    if sta_deny_list {
                        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Delete from deny list\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                        sap_remove_mac_from_acl((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (((&raw mut (*(sap_ctx)).nDenyMac)) as *mut u16), staBLIndex);
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"no accept and deny mac %d %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).nAcceptMac) as i32), (((*(sap_ctx)).nDenyMac) as i32));
                    } else {
                        qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: MAC address to be deleted is not present in the deny list %pM\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), peer_sta_mac);
                        return (((16 as i32)) as u32);
                    }
                } else {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cmd type passed\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid list type passed %d\0".as_ptr()) as *const u8), ((b"wlansap_modify_acl\0".as_ptr()) as *const u8), list_type);
                return (((16 as i32)) as u32);
            }
        },
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"After modification of ACL\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"*** ALLOW LIST ***\0".as_ptr()) as *const u8));
    sap_print_acl((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"*** DENY LIST ***\0".as_ptr()) as *const u8));
    sap_print_acl((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac);
    return (0 as u32);
}

// source line 1325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_disassoc_sta(mut sap_ctx: *mut sap_context, mut params: *mut csr_del_sta_params) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_disassoc_sta\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_disassoc_sta\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    return sme_roam_disconnect_sta(MAC_HANDLE(mac), sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), params);
}

// source line 1345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_deauth_sta(mut sap_ctx: *mut sap_context, mut params: *mut csr_del_sta_params) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_deauth_sta\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_deauth_sta\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    return sme_roam_deauth_sta(MAC_HANDLE(mac), sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), params);
}

// source line 1367
unsafe extern "C" fn wlansap_get_target_eht_phy_ch_width() -> u32 {
    let mut max_fw_bw: u32 = sme_get_eht_ch_width();
    if ((max_fw_bw) == ((((4 as i32)) as u32))) {
        return (((7 as i32)) as u32);
    } else {
        if ((max_fw_bw) == ((((2 as i32)) as u32))) {
            return (((3 as i32)) as u32);
        } else {
            return (((2 as i32)) as u32);
        }
    }
    0 as u32
}

// source line 1387
unsafe extern "C" fn wlansap_5g_original_bw_validate(mut sap_context: *mut sap_context, mut chan_freq: u32, mut ch_width: u32) -> u32 {
    if (((((((((((*(sap_context)).csa_reason) != ((((2 as i32)) as u32)))) && ((((*(sap_context)).csa_reason) != ((((4 as i32)) as u32)))))) && ((((wlan_reg_is_5ghz_ch_freq(chan_freq)) as i32)) != 0))) && (((ch_width) >= ((((3 as i32)) as u32)))))) && ((((((*(sap_context)).ch_width_orig) as i32)) < ((3 as i32))))) {
        ch_width = (((2 as i32)) as u32);
    }
    return ch_width;
}

// source line 1414
unsafe extern "C" fn wlansap_2g_original_bw_validate(mut sap_context: *mut sap_context, mut chan_freq: u32, mut ch_width: u32, mut sec_ch_freq: *mut u32) -> u32 {
    if (((((((*(sap_context)).csa_reason) == ((0 as u32)))) && ((((wlan_reg_is_24ghz_ch_freq(chan_freq)) as i32)) != 0))) && ((((((*(sap_context)).ch_width_orig) as i32)) == ((1 as i32))))) {
        ch_width = (((1 as i32)) as u32);
        if ((((((*(sap_context)).ch_params).sec_ch_offset) as i32)) == ((1 as i32))) {
            (*(sec_ch_freq)) = ((chan_freq).wrapping_add((((20 as i32)) as u32)));
        } else {
            if ((((((*(sap_context)).ch_params).sec_ch_offset) as i32)) == ((3 as i32))) {
                (*(sec_ch_freq)) = ((chan_freq).wrapping_sub((((20 as i32)) as u32)));
            } else {
                (*(sec_ch_freq)) = (0 as u32);
            }
        }
    }
    return ch_width;
}

// source line 1436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_csa_chanwidth_from_phymode(mut sap_context: *mut sap_context, mut chan_freq: u32, mut tgt_ch_params: *mut ch_params) -> u32 {
    let mut ch_width: u32 = 0 as u32;
    let mut concurrent_bw: u32 = (0 as u32);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut channel_bonding_mode: u32 = (0 as u32);
    let mut sec_ch_freq: u32 = (0 as u32);
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_get_csa_chanwidth_from_phymode\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if wlan_reg_is_24ghz_ch_freq(chan_freq) {
        ch_width = wlansap_2g_original_bw_validate(sap_context, chan_freq, (0 as u32), (((&raw mut (sec_ch_freq))) as *mut u32));
    } else {
        wlan_mlme_get_channel_bonding_5ghz((*(mac)).psoc, (((&raw mut (channel_bonding_mode))) as *mut u32));
        if (((((((policy_mgr_is_vdev_ll_lt_sap((*(mac)).psoc, (((*(sap_context)).vdev_id) as u32))) as i32)) != 0) || ((((((wlan_reg_is_5ghz_ch_freq(chan_freq)) as i32)) != 0) && ((!((channel_bonding_mode) != 0))))))) || ((((policy_mgr_get_sap_force_20mhz_for_country_id((*(mac)).psoc, (*(sap_context)).vdev, chan_freq)) as i32)) != 0)) {
            ch_width = (0 as u32);
        } else {
            ch_width = wlansap_get_max_bw_by_phymode(sap_context);
        }
        ch_width = wlansap_5g_original_bw_validate(sap_context, chan_freq, ch_width);
        concurrent_bw = wlan_sap_get_concurrent_bw((*(mac)).pdev, (*(mac)).psoc, chan_freq, ch_width);
        ch_width = (if ((ch_width) < (concurrent_bw)) { ch_width } else { concurrent_bw });
        if !(tgt_ch_params).is_null() {
            ch_width = (if ((ch_width) < ((*(tgt_ch_params)).ch_width)) { ch_width } else { (*(tgt_ch_params)).ch_width });
        }
        if ((((ch_width) == ((((7 as i32)) as u32)))) && ((((policy_mgr_is_conn_lead_to_dbs_sbs((*(mac)).psoc, (*(sap_context)).vdev_id, chan_freq)) as i32)) != 0)) {
            ch_width = wlan_mlme_get_ap_oper_ch_width((*(sap_context)).vdev);
        }
    }
    (ch_params).ch_width = ch_width;
    if !(tgt_ch_params).is_null() {
        (ch_params).mhz_freq_seg1 = (*(tgt_ch_params)).mhz_freq_seg1;
    }
    if sap_phymode_is_eht((*(sap_context)).phyMode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, chan_freq, sec_ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    ch_width = (ch_params).ch_width;
    if !(tgt_ch_params).is_null() {
        (*(tgt_ch_params)) = ch_params;
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"csa freq %d bw %d (phymode %d con bw %d tgt bw %d orig %d reason %d) channel bonding 5g %d\0".as_ptr()) as *const u8), chan_freq, ch_width, (*(sap_context)).phyMode, concurrent_bw, (if !(tgt_ch_params).is_null() { (*(tgt_ch_params)).ch_width } else { (((9 as i32)) as u32) }), (((*(sap_context)).ch_width_orig) as i32), (*(sap_context)).csa_reason, channel_bonding_mode);
    return ch_width;
}

// source line 1522
#[inline(always)]
unsafe extern "C" fn sap_start_csa_restart(mut mac: *mut mac_context, mut sap_ctx: *mut sap_context) {
    sme_csa_restart(mac, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)));
}

// source line 1534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_get_csa_reason_str(mut reason: u32) -> *const u8 {
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"STA_CONNECT_DFS_TO_NON_DFS\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"USER_INITIATED\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"PEER_ACTION_FRAME\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"PRE_CAC_SUCCESS\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"CONCURRENT_STA_CHANGED_CHANNEL\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"UNSAFE_CHANNEL\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"LTE_COEX\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"CONCURRENT_NAN_EVENT\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"BAND_RESTRICTED\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"DCS\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"DISABLED\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"PASSIVE\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"GO_BSS_STARTED\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"CSA_REASON_SAP_ACS\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"SAP_FIX_CH_CONC_WITH_GO\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"LL_LT_SAP_EVENT\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1589
unsafe extern "C" fn wlansap_set_chan_params_for_csa(mut mac: *mut mac_context, mut sap_ctx: *mut sap_context, mut target_chan_freq: u32, mut ccfs1: u32, mut target_bw: u32, mut punct_bitmap: u32) -> u32 {
    let mut tmp_ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    (tmp_ch_params).ch_width = target_bw;
    (((*(mac)).sap).SapDfsInfo).new_chanWidth = wlansap_get_csa_chanwidth_from_phymode(sap_ctx, target_chan_freq, (((&raw mut (tmp_ch_params))) as *mut ch_params));
    qdf_mem_zero((((((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (((*(mac)).sap).SapDfsInfo).target_chan_freq = target_chan_freq;
    ((((*(mac)).sap).SapDfsInfo).new_ch_params).mhz_freq_seg1 = ccfs1;
    ((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width = (((*(mac)).sap).SapDfsInfo).new_chanWidth;
    if ((target_bw) != ((((9 as i32)) as u32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP CSA: target bw:%d new width:%d\0".as_ptr()) as *const u8), target_bw, ((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width);
        ((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width = { let __lp = ((&raw mut (((*(mac)).sap).SapDfsInfo).new_chanWidth)) as *mut u32; let __v: u32 = (if ((((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width) < (target_bw)) { ((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width } else { target_bw }); *__lp = __v; __v };
    }
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, target_chan_freq, (0 as u32), (((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), (0 as i32));
    wlan_reg_set_input_punc_bitmap((((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), ((punct_bitmap) as u16));
    return (0 as u32);
}

// source line 1655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_override_csa_strict_for_sap(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context, mut target_chan_freq: u32, mut strict: bool) -> bool {
    let mut existing_vdev_id: u8 = (((255 as i32)) as u8);
    let mut existing_vdev_mode: u32 = (((8 as i32)) as u32);
    let mut con_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    if (((((!(!(mac_ctx).is_null()))) || ((!(!((*(sap_ctx)).vdev).is_null()))))) || (((wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev)) != ((((1 as i32)) as u32))))) {
        return strict;
    }
    if (((*(sap_ctx)).csa_reason) != ((((2 as i32)) as u32))) {
        return strict;
    }
    if (!(policy_mgr_is_force_scc((*(mac_ctx)).psoc))) {
        return strict;
    }
    existing_vdev_id = policy_mgr_fetch_existing_con_info((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), target_chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (con_freq))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if ((((((existing_vdev_id) as i32)) < ((255 as i32)))) && (((((existing_vdev_mode) == ((0 as u32)))) || (((existing_vdev_mode) == ((((2 as i32)) as u32))))))) {
        return strict;
    }
    return ((1 as i32)) != 0;
}

// source line 1691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_channel_change_with_csa(mut sap_ctx: *mut sap_context, mut target_chan_freq: u32, mut ccfs1: u32, mut target_bw: u32, mut punct_bitmap: u32, mut strict: bool) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut valid: bool = false;
    let mut status: u32 = 0 as u32;
    let mut hw_mode_status: u32 = 0 as u32;
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut is_dfs: bool = false;
    let mut tmp_ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut state: u32 = 0 as u32;
    let mut is_cac_reset_needed: bool = ((1 as i32)) != 0;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac_handle = MAC_HANDLE(mac);
    if ((((((((!((*(sap_ctx)).acs_cfg).is_null()) && (((((*((*(sap_ctx)).acs_cfg)).acs_mode) as i32)) != 0))) || ((((policy_mgr_restrict_sap_on_unsafe_chan((*(mac)).psoc)) as i32)) != 0))) || ((((*(sap_ctx)).csa_reason) != ((((2 as i32)) as u32)))))) && ((!(policy_mgr_is_sap_freq_allowed((*(mac)).psoc, wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev), target_chan_freq))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %u is unsafe channel freq\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8), target_chan_freq);
        return (((5 as i32)) as u32);
    }
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, (*(sap_ctx)).chan_freq, (0 as u32), (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (0 as i32));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP CSA: %d BW %d punct 0x%x ---> %d BW %d ccfs1 %d, punc 0x%x, conn on 5GHz:%d, csa_reason:%s(%d) strict %d vdev %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((*(sap_ctx)).ch_params).ch_width, ((wlan_reg_get_reg_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params))) as i32), target_chan_freq, target_bw, ccfs1, punct_bitmap, ((policy_mgr_is_any_mode_active_on_band_along_with_session((*(mac)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (((1 as i32)) as u32))) as i32), sap_get_csa_reason_str((*(sap_ctx)).csa_reason), (*(sap_ctx)).csa_reason, ((strict) as i32), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
    state = wlan_reg_get_channel_state_for_pwrmode((*(mac)).pdev, target_chan_freq, (0 as i32));
    if ((((state) == ((0 as u32)))) || (((state) == ((((4 as i32)) as u32))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"invalid target freq %d state %d\0".as_ptr()) as *const u8), target_chan_freq, state);
        return (((4 as i32)) as u32);
    }
    sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan((*(mac)).psoc);
    (tmp_ch_params).ch_width = target_bw;
    (tmp_ch_params).mhz_freq_seg1 = ccfs1;
    wlan_reg_set_input_punc_bitmap((((&raw mut (tmp_ch_params))) as *mut ch_params), ((punct_bitmap) as u16));
    wlansap_get_csa_chanwidth_from_phymode(sap_ctx, target_chan_freq, (((&raw mut (tmp_ch_params))) as *mut ch_params));
    if ((target_bw) != ((((9 as i32)) as u32))) {
        (tmp_ch_params).ch_width = (if (((tmp_ch_params).ch_width) < (target_bw)) { (tmp_ch_params).ch_width } else { target_bw });
        __qdf_trace_noop((((57 as i32)) as u32), ((b"target ch_width %d to %d \0".as_ptr()) as *const u8), target_bw, (tmp_ch_params).ch_width);
    }
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (tmp_ch_params))) as *mut ch_params), ((1 as i32)) != 0);
    }
    (tmp_ch_params).mhz_freq_seg1 = ccfs1;
    wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, target_chan_freq, (0 as u32), (((&raw mut (tmp_ch_params))) as *mut ch_params), (0 as i32));
    if (((((*(sap_ctx)).chan_freq) == (target_chan_freq))) && (((((*(sap_ctx)).ch_params).ch_width) == ((tmp_ch_params).ch_width)))) {
        if ((((wlan_reg_get_reg_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params))) as u32)) == (punct_bitmap)) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"target freq and bw %d not changed\0".as_ptr()) as *const u8), (tmp_ch_params).ch_width);
            return (((5 as i32)) as u32);
        }
        is_cac_reset_needed = ((0 as i32)) != 0;
    }
    is_dfs = wlan_mlme_check_chan_param_has_dfs((*(mac)).pdev, (((&raw mut (tmp_ch_params))) as *mut ch_params), target_chan_freq);
    if (((!(is_dfs))) || ((((((!(policy_mgr_is_any_mode_active_on_band_along_with_session((*(mac)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (((1 as i32)) as u32))))) || ((((sta_sap_scc_on_dfs_chan) as i32)) != 0))) || ((((*(sap_ctx)).csa_reason) == ((((10 as i32)) as u32))))))) {
        if (!(strict)) {
            valid = wlan_sap_validate_channel_switch(mac_handle, target_chan_freq, sap_ctx);
            if (!(valid)) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel freq switch to %u is not allowed due to concurrent channel interference\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8), target_chan_freq);
                return (((5 as i32)) as u32);
            }
        }
        if (((*(sap_ctx)).fsm_state) == ((((2 as i32)) as u32))) {
            if wlan_is_dnw_in_progress((*(mac)).pdev, (*(sap_ctx)).vdev_id) {
                wlan_dnw_handle_bss_stop((*(mac)).pdev, (*(sap_ctx)).vdev_id);
            }
            status = wlansap_set_chan_params_for_csa(mac, sap_ctx, target_chan_freq, ccfs1, target_bw, punct_bitmap);
            if (((0 as u32)) != (status)) {
                return status;
            }
            hw_mode_status = policy_mgr_check_and_set_hw_mode_for_channel_switch((*(mac)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), target_chan_freq, (((8 as i32)) as u32));
            if ((hw_mode_status) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW change required but failed to set hw mode\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8));
                return hw_mode_status;
            }
            status = policy_mgr_reset_chan_switch_complete_evt((*(mac)).psoc);
            if (((0 as u32)) != (status)) {
                policy_mgr_check_n_start_opportunistic_timer((*(mac)).psoc);
                return status;
            }
            (((*(mac)).sap).SapDfsInfo).csaIERequired = (((1 as i32)) as u8);
            (*(sap_ctx)).sap_radar_found_status = (((1 as i32)) as u8);
            if is_cac_reset_needed {
                sap_cac_reset_current_notify(sap_ctx);
            }
            if (((0 as u32)) == (hw_mode_status)) {
                qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Channel change will continue after HW mode change\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
            sap_start_csa_restart(mac, sap_ctx);
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to request Channel Change, since SAP is not in SAP_STARTED state\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel freq = %d is not valid in the currentregulatory domain, is_dfs %d\0".as_ptr()) as *const u8), ((b"wlansap_set_channel_change_with_csa\0".as_ptr()) as *const u8), target_chan_freq, ((is_dfs) as i32));
        return (((5 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_getstation_ie_information(mut sap_ctx: *mut sap_context, mut len: *mut u32, mut buf: *mut u8) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut ie_len: u32 = (0 as u32);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlan_sap_getstation_ie_information\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if !(len).is_null() {
        ie_len = (*(len));
        (*(len)) = (*(sap_ctx)).nStaWPARSnReqIeLength;
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WPAIE len : %x\0".as_ptr()) as *const u8), ((b"wlan_sap_getstation_ie_information\0".as_ptr()) as *const u8), (*(len)));
        if ((!(buf).is_null()) && (((ie_len) >= ((*(sap_ctx)).nStaWPARSnReqIeLength)))) {
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(sap_ctx)).pStaWpaRsnReqIE)) as *mut u8)) as *const core::ffi::c_void), (*(sap_ctx)).nStaWPARSnReqIeLength);
            qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WPAIE: %pM\0".as_ptr()) as *const u8), ((b"wlan_sap_getstation_ie_information\0".as_ptr()) as *const u8), buf);
            qdf_status = (0 as u32);
        }
    }
    return qdf_status;
}

// source line 2000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_update_next_channel(mut sap_ctx: *mut sap_context, mut channel: u8, mut chan_bw: u32) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlan_sap_update_next_channel\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_ctx)).dfs_vendor_channel = channel;
    (*(sap_ctx)).dfs_vendor_chan_bw = ((chan_bw) as u8);
    return (0 as u32);
}

// source line 2015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_sec_channel(mut sec_ch_offset: u8, mut op_chan_freq: u32, mut sec_chan_freq: *mut u32) {
    match ((((sec_ch_offset) as i32)) as i128) {
        1 => '__kf_sw_1: {
            (*(sec_chan_freq)) = ((op_chan_freq).wrapping_add((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(sec_chan_freq)) = ((op_chan_freq).wrapping_sub((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(sec_chan_freq)) = (0 as u32);
        },
    }
}

// source line 2033
unsafe extern "C" fn wlansap_fill_channel_change_puncture(mut req: *mut channel_change_req, mut ch_param: *mut ch_params) {
    __qdf_trace_noop((((57 as i32)) as u32), ((b"target freq %d bw %d ccfs1 %d reg_punc 0x%x input_punc 0x%x\0".as_ptr()) as *const u8), (*(req)).target_chan_freq, (*(req)).ch_width, (((*(req)).center_freq_seg1) as i32), (((*(ch_param)).reg_punc_bitmap) as i32), (((*(ch_param)).input_punc_bitmap) as i32));
    if ((*(ch_param)).reg_punc_bitmap) != 0 {
        (*(req)).target_punc_bitmap = (*(ch_param)).reg_punc_bitmap;
    } else {
        (*(req)).target_punc_bitmap = (*(ch_param)).input_punc_bitmap;
    }
}

// source line 2065
unsafe extern "C" fn wlansap_fill_channel_change_request(mut sap_ctx: *mut sap_context, mut req: *mut channel_change_req) {
    let mut mac_ctx: *mut mac_context = sap_get_mac_context();
    let mut dot11_cfg: bss_dot11_config = { let mut __init: bss_dot11_config = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut h2e: u8 = 0 as u8;
    (dot11_cfg).vdev_id = sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context));
    (dot11_cfg).bss_op_ch_freq = (*(sap_ctx)).chan_freq;
    (dot11_cfg).phy_mode = (*(sap_ctx)).phyMode;
    (dot11_cfg).privacy = ((*(sap_ctx)).sap_bss_cfg).privacy;
    qdf_mem_copy((((((&raw mut ((dot11_cfg).opr_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(sap_ctx)).sap_bss_cfg).operationalRateSet).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (((*(sap_ctx)).sap_bss_cfg).operationalRateSet).numRates)) as *const u8)) as u32));
    core::ptr::write_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(sap_ctx)).sap_bss_cfg).operationalRateSet).numRates)) as *const u8));
    qdf_mem_copy((((((&raw mut ((dot11_cfg).ext_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(sap_ctx)).sap_bss_cfg).extendedRateSet).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (((*(sap_ctx)).sap_bss_cfg).extendedRateSet).numRates)) as *const u8)) as u32));
    core::ptr::write_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(sap_ctx)).sap_bss_cfg).extendedRateSet).numRates)) as *const u8));
    sme_get_network_params(mac_ctx, (((&raw mut (dot11_cfg))) as *mut bss_dot11_config));
    (*(req)).vdev_id = sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context));
    (*(req)).target_chan_freq = (*(sap_ctx)).chan_freq;
    (*(req)).sec_ch_offset = ((*(sap_ctx)).ch_params).sec_ch_offset;
    (*(req)).ch_width = ((*(sap_ctx)).ch_params).ch_width;
    (*(req)).center_freq_seg0 = ((*(sap_ctx)).ch_params).center_freq_seg0;
    (*(req)).center_freq_seg1 = ((*(sap_ctx)).ch_params).center_freq_seg1;
    wlansap_fill_channel_change_puncture(req, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params));
    (*(req)).dot11mode = (((dot11_cfg).dot11_mode) as u32);
    (*(req)).nw_type = (dot11_cfg).nw_type;
    sap_get_cac_dur_dfs_region(sap_ctx, (((&raw mut (*(req)).cac_duration_ms)) as *mut u32), (((&raw mut (*(req)).dfs_regdomain)) as *mut u32), (*(sap_ctx)).chan_freq, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params));
    mlme_set_cac_required((*(sap_ctx)).vdev, (!((!(((*(req)).cac_duration_ms) != 0)))));
    if (core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut ((*(req)).opr_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).opr_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) as u32));
        qdf_mem_copy((((((&raw mut (((*(sap_ctx)).sap_bss_cfg).operationalRateSet).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).opr_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*(req)).opr_rates).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8));
        core::ptr::write_unaligned(((&raw mut (((*(sap_ctx)).sap_bss_cfg).operationalRateSet).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8));
    } else {
        qdf_mem_zero((((((&raw mut ((*(sap_ctx)).sap_bss_cfg).operationalRateSet)) as *mut sSirMacRateSet)) as *mut core::ffi::c_void), (((13u64)) as u32));
    }
    if (core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut ((*(req)).ext_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).ext_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) as u32));
        qdf_mem_copy((((((&raw mut (((*(sap_ctx)).sap_bss_cfg).extendedRateSet).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).ext_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*(req)).ext_rates).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8));
        core::ptr::write_unaligned(((&raw mut (((*(sap_ctx)).sap_bss_cfg).extendedRateSet).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8));
    } else {
        qdf_mem_zero((((((&raw mut ((*(sap_ctx)).sap_bss_cfg).extendedRateSet)) as *mut sSirMacRateSet)) as *mut core::ffi::c_void), (((13u64)) as u32));
    }
    if (*(sap_ctx)).require_h2e {
        h2e = (((251 as i32)) as u8);
        if ((((core::ptr::read_unaligned(((&raw mut ((*(req)).ext_rates).numRates)) as *const u8)) as i32)) < ((12 as i32))) {
            (*((((&raw mut ((*(req)).ext_rates).rate)) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut ((*(req)).ext_rates).numRates)) as *const u8)) as isize)) = h2e;
            { let __up = ((&raw mut ((*(req)).ext_rates).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
            __qdf_trace_noop((((57 as i32)) as u32), ((b"H2E bss membership add to ext support rate\0".as_ptr()) as *const u8));
        } else {
            if ((((core::ptr::read_unaligned(((&raw mut ((*(req)).opr_rates).numRates)) as *const u8)) as i32)) < ((12 as i32))) {
                (*((((&raw mut ((*(req)).opr_rates).rate)) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut ((*(req)).opr_rates).numRates)) as *const u8)) as isize)) = h2e;
                { let __up = ((&raw mut ((*(req)).opr_rates).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
                __qdf_trace_noop((((57 as i32)) as u32), ((b"H2E bss membership add to support rate\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rates full, can not add H2E bss membership\0".as_ptr()) as *const u8), ((b"wlansap_fill_channel_change_request\0".as_ptr()) as *const u8));
            }
        }
    }
    return;
}

// source line 2162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_channel_change_request(mut sap_ctx: *mut sap_context, mut target_chan_freq: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut phy_mode: u32 = 0 as u32;
    let mut ch_params: *mut ch_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_params);
    let mut ch_change_req: *mut channel_change_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_change_req);
    if (!((target_chan_freq) != 0)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel 0 requested\0".as_ptr()) as *const u8), ((b"wlansap_channel_change_request\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_channel_change_request\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_channel_change_request\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    phy_mode = (*(sap_ctx)).phyMode;
    if (((((wlan_reg_is_5ghz_ch_freq(target_chan_freq)) as i32)) != 0) && (((((phy_mode) == ((((8 as i32)) as u32)))) || (((phy_mode) == ((((32 as i32)) as u32))))))) {
        phy_mode = (((2 as i32)) as u32);
    } else {
        if (((((wlan_reg_is_24ghz_ch_freq(target_chan_freq)) as i32)) != 0) && (((phy_mode) == ((((2 as i32)) as u32))))) {
            phy_mode = (((8 as i32)) as u32);
        }
    }
    (*(sap_ctx)).phyMode = phy_mode;
    if (!(((*(sap_ctx)).chan_freq) != 0)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel list\0".as_ptr()) as *const u8), ((b"wlansap_channel_change_request\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    ch_params = (((&raw mut (((*(mac_ctx)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params);
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap(ch_params, ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, target_chan_freq, (0 as u32), ch_params, (0 as i32));
    (*(sap_ctx)).ch_params_before_ch_switch = (*(sap_ctx)).ch_params;
    (*(sap_ctx)).freq_before_ch_switch = (*(sap_ctx)).chan_freq;
    (*(sap_ctx)).ch_params = (*(ch_params));
    (*(sap_ctx)).chan_freq = target_chan_freq;
    wlansap_get_sec_channel((*(ch_params)).sec_ch_offset, (*(sap_ctx)).chan_freq, (((&raw mut (*(sap_ctx)).sec_ch_freq)) as *mut u32));
    sap_dfs_set_current_channel(((sap_ctx) as *mut core::ffi::c_void));
    ch_change_req = ((__qdf_mem_malloc((64u64), ((b"wlansap_channel_change_request\0".as_ptr()) as *const u8), (((2225 as i32)) as u32))) as *mut channel_change_req);
    if (!(!(ch_change_req).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlansap_fill_channel_change_request(sap_ctx, ch_change_req);
    status = sme_send_channel_change_req(MAC_HANDLE(mac_ctx), ch_change_req);
    __qdf_mem_free(((ch_change_req) as *mut core::ffi::c_void));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"chan_freq:%d phy_mode %d width:%d offset:%d seg0:%d seg1:%d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, phy_mode, (*(ch_params)).ch_width, (((*(ch_params)).sec_ch_offset) as i32), (((*(ch_params)).center_freq_seg0) as i32), (((*(ch_params)).center_freq_seg1) as i32));
    if policy_mgr_update_indoor_concurrency((*(mac_ctx)).psoc, wlan_vdev_get_id((*(sap_ctx)).vdev), (*(sap_ctx)).freq_before_ch_switch, (((2 as i32)) as u32)) {
        wlan_reg_recompute_current_chan_list((*(mac_ctx)).psoc, (*(mac_ctx)).pdev);
    }
    return status;
}

// source line 2248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_start_beacon_req(mut sap_ctx: *mut sap_context) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut dfs_cac_wait_status: u8 = 0 as u8;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_start_beacon_req\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_start_beacon_req\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!(((*(sap_ctx)).sap_radar_found_status) != 0)) {
        dfs_cac_wait_status = (((1 as i32)) as u8);
        wlan_pre_cac_complete_set((*(sap_ctx)).vdev, ((0 as i32)) != 0);
        status = sme_roam_start_beacon_req(MAC_HANDLE(mac), (*(sap_ctx)).bssid, dfs_cac_wait_status);
    }
    return status;
}

// source line 2278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_dfs_send_csa_ie_request(mut sap_ctx: *mut sap_context) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut new_cac_ms: u32 = 0 as u32;
    let mut dfs_region: u32 = 0 as u32;
    let mut input_punc: u16 = 0 as u16;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_dfs_send_csa_ie_request\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_dfs_send_csa_ie_request\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    ((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width = (((*(mac)).sap).SapDfsInfo).new_chanWidth;
    input_punc = wlan_reg_get_input_punc_bitmap((((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params));
    wlan_reg_set_input_punc_bitmap((((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), (0 as u16));
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, (((*(mac)).sap).SapDfsInfo).target_chan_freq, (0 as u32), (((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), (0 as i32));
    sap_get_cac_dur_dfs_region(sap_ctx, (((&raw mut (new_cac_ms))) as *mut u32), (((&raw mut (dfs_region))) as *mut u32), (((*(mac)).sap).SapDfsInfo).target_chan_freq, (((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params));
    mlme_set_cac_required((*(sap_ctx)).vdev, (!((!((new_cac_ms) != 0)))));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"chan freq:%d req:%d width:%d off:%d cac %d\0".as_ptr()) as *const u8), (((*(mac)).sap).SapDfsInfo).target_chan_freq, (((((*(mac)).sap).SapDfsInfo).csaIERequired) as i32), ((((*(mac)).sap).SapDfsInfo).new_ch_params).ch_width, ((((((*(mac)).sap).SapDfsInfo).new_ch_params).sec_ch_offset) as i32), new_cac_ms);
    wlan_reg_set_input_punc_bitmap((((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), input_punc);
    return sme_roam_csa_ie_request(MAC_HANDLE(mac), (*(sap_ctx)).bssid, (((*(mac)).sap).SapDfsInfo).target_chan_freq, (((*(mac)).sap).SapDfsInfo).csaIERequired, (((&raw mut (((*(mac)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params), new_cac_ms);
}

// source line 2332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_dfs_ignore_cac(mut mac_handle: *mut opaque_mac_handle, mut ignore_cac: *mut u8) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if !(mac_handle).is_null() {
        mac = MAC_CONTEXT(mac_handle);
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_handle pointer\0".as_ptr()) as *const u8), ((b"wlansap_get_dfs_ignore_cac\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(ignore_cac)) = (((*(mac)).sap).SapDfsInfo).ignore_cac;
    return (0 as u32);
}

// source line 2348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_dfs_ignore_cac(mut mac_handle: *mut opaque_mac_handle, mut ignore_cac: u8) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if !(mac_handle).is_null() {
        mac = MAC_CONTEXT(mac_handle);
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_handle pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_ignore_cac\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (((*(mac)).sap).SapDfsInfo).ignore_cac = (((if ((((ignore_cac) as i32)) >= ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
    return (0 as u32);
}

// source line 2365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_dfs_cac_state(mut mac_handle: *mut opaque_mac_handle, mut sapcontext: *mut sap_context, mut cac_state: *mut bool) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if !(mac_handle).is_null() {
        mac = MAC_CONTEXT(mac_handle);
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_handle pointer\0".as_ptr()) as *const u8), ((b"wlansap_get_dfs_cac_state\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!(!(sapcontext).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sapcontext pointer\0".as_ptr()) as *const u8), ((b"wlansap_get_dfs_cac_state\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(cac_state)) = sap_is_dfs_cac_wait_state(sapcontext);
    return (0 as u32);
}

// source line 2387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_is_auto_channel_select(mut sapcontext: *mut sap_context) -> bool {
    if (!(!(sapcontext).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"sap_is_auto_channel_select\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(sapcontext)).chan_freq) == ((0 as u32)));
}

// source line 2424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_set_acs_with_more_param(mut mac_handle: *mut opaque_mac_handle, mut acs_with_more_param: bool) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if !(mac_handle).is_null() {
        mac_ctx = MAC_CONTEXT(mac_handle);
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_handle or mac_ctx pointer NULL\0".as_ptr()) as *const u8), ((b"wlan_sap_set_acs_with_more_param\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    ((*(mac_ctx)).sap).acs_with_more_param = acs_with_more_param;
    return (0 as u32);
}

// source line 2440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_dfs_preferred_channel_location(mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = 0 as u32;
    let mut dfs_region: u32 = 0 as u32;
    let mut dfs_preferred_channels_location: u8 = (0 as u8);
    if !(mac_handle).is_null() {
        mac = MAC_CONTEXT(mac_handle);
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_handle pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_preferred_channel_location\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    wlan_reg_get_dfs_region((*(mac)).pdev, (((&raw mut (dfs_region))) as *mut u32));
    ucfg_mlme_get_pref_chan_location((*(mac)).psoc, (((&raw mut (dfs_preferred_channels_location))) as *mut u8));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"dfs_preferred_channels_location %d dfs region %d\0".as_ptr()) as *const u8), ((dfs_preferred_channels_location) as i32), dfs_region);
    if ((((dfs_region) == ((((3 as i32)) as u32)))) || (((dfs_region) == ((((6 as i32)) as u32))))) {
        (((*(mac)).sap).SapDfsInfo).sap_operating_chan_preferred_location = dfs_preferred_channels_location;
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs:Set Preferred Operating Channel location=%d\0".as_ptr()) as *const u8), (((((*(mac)).sap).SapDfsInfo).sap_operating_chan_preferred_location) as i32));
        status = (0 as u32);
    } else {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs:NOT JAPAN REG, Invalid Set preferred chans location\0".as_ptr()) as *const u8));
        status = (((5 as i32)) as u32);
    }
    return status;
}

// source line 2484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_dfs_target_chnl(mut mac_handle: *mut opaque_mac_handle, mut target_chan_freq: u32) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if !(mac_handle).is_null() {
        mac = MAC_CONTEXT(mac_handle);
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_handle pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_target_chnl\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if ((target_chan_freq) > ((0 as u32))) {
        (((*(mac)).sap).SapDfsInfo).user_provided_target_chan_freq = target_chan_freq;
    } else {
        (((*(mac)).sap).SapDfsInfo).user_provided_target_chan_freq = (0 as u32);
    }
    return (0 as u32);
}

// source line 2506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_update_sap_config_add_ie(mut config: *mut sap_config, mut pAdditionIEBuffer: *const u8, mut additionIELength: u16, mut updateType: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut bufferValid: u8 = (0 as u8);
    let mut bufferLength: u16 = (0 as u16);
    let mut pBuffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(config).is_null())) {
        return (((5 as i32)) as u32);
    }
    if ((!(pAdditionIEBuffer).is_null()) && (((((additionIELength) as i32)) != ((0 as i32))))) {
        if ((((additionIELength) as i32)) > ((0 as i32))) {
            bufferLength = additionIELength;
            pBuffer = ((__qdf_mem_malloc(((bufferLength) as u64), ((b"wlansap_update_sap_config_add_ie\0".as_ptr()) as *const u8), (((2524 as i32)) as u32))) as *mut u8);
            if (!(!(pBuffer).is_null())) {
                return (((2 as i32)) as u32);
            }
            qdf_mem_copy(((pBuffer) as *mut core::ffi::c_void), ((pAdditionIEBuffer) as *const core::ffi::c_void), ((bufferLength) as u32));
            bufferValid = (((1 as i32)) as u8);
            __qdf_trace_noop((((57 as i32)) as u32), ((b"update_type: %d\0".as_ptr()) as *const u8), updateType);
            qdf_trace_hex_dump((((57 as i32)) as u32), (((8 as i32)) as u32), ((pBuffer) as *mut core::ffi::c_void), ((bufferLength) as i32));
        }
    }
    match ((updateType) as i128) {
        1 => '__kf_sw_1: {
            if !((*(config)).pProbeRespBcnIEsBuffer).is_null() {
                __qdf_mem_free((*(config)).pProbeRespBcnIEsBuffer);
            }
            if (bufferValid) != 0 {
                (*(config)).probeRespBcnIEsLen = bufferLength;
                (*(config)).pProbeRespBcnIEsBuffer = ((pBuffer) as *mut core::ffi::c_void);
            } else {
                (*(config)).probeRespBcnIEsLen = (0 as u16);
                (*(config)).pProbeRespBcnIEsBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if !((*(config)).pProbeRespIEsBuffer).is_null() {
                __qdf_mem_free((*(config)).pProbeRespIEsBuffer);
            }
            if (bufferValid) != 0 {
                (*(config)).probeRespIEsBufferLen = bufferLength;
                (*(config)).pProbeRespIEsBuffer = ((pBuffer) as *mut core::ffi::c_void);
            } else {
                (*(config)).probeRespIEsBufferLen = (0 as u16);
                (*(config)).pProbeRespIEsBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if !((*(config)).pAssocRespIEsBuffer).is_null() {
                __qdf_mem_free((*(config)).pAssocRespIEsBuffer);
            }
            if (bufferValid) != 0 {
                (*(config)).assocRespIEsLen = bufferLength;
                (*(config)).pAssocRespIEsBuffer = ((pBuffer) as *mut core::ffi::c_void);
            } else {
                (*(config)).assocRespIEsLen = (0 as u16);
                (*(config)).pAssocRespIEsBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"No matching buffer type %d\0".as_ptr()) as *const u8), updateType);
            if !(pBuffer).is_null() {
                __qdf_mem_free(((pBuffer) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 2581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_reset_sap_config_add_ie(mut config: *mut sap_config, mut updateType: u32) -> u32 {
    if (!(!(config).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Config pointer\0".as_ptr()) as *const u8), ((b"wlansap_reset_sap_config_add_ie\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match ((updateType) as i128) {
        5 => 0,
        2 => 1,
        3 => 2,
        1 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            if !((*(config)).pProbeRespIEsBuffer).is_null() {
                __qdf_mem_free((*(config)).pProbeRespIEsBuffer);
                (*(config)).probeRespIEsBufferLen = (0 as u16);
                (*(config)).pProbeRespIEsBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            if (((((5 as i32)) as u32)) != (updateType)) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 2 {
            if !((*(config)).pAssocRespIEsBuffer).is_null() {
                __qdf_mem_free((*(config)).pAssocRespIEsBuffer);
                (*(config)).assocRespIEsLen = (0 as u16);
                (*(config)).pAssocRespIEsBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            if (((((5 as i32)) as u32)) != (updateType)) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 3 {
            if !((*(config)).pProbeRespBcnIEsBuffer).is_null() {
                __qdf_mem_free((*(config)).pProbeRespBcnIEsBuffer);
                (*(config)).probeRespBcnIEsLen = (0 as u16);
                (*(config)).pProbeRespBcnIEsBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            if (((((5 as i32)) as u32)) != (updateType)) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 4 {
            if (((((5 as i32)) as u32)) != (updateType)) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid buffer type %d\0".as_ptr()) as *const u8), ((b"wlansap_reset_sap_config_add_ie\0".as_ptr()) as *const u8), updateType);
            }
            break '__kf_sw_1;
        }
    }
    return (0 as u32);
}

// source line 2772
unsafe extern "C" fn wlansap_update_start_range_6ghz(mut start_ch_freq: *mut u32, mut bandStartChannel: *mut u32) {
    (*(bandStartChannel)) = (((42 as i32)) as u32);
    (*(start_ch_freq)) = (if (((((*(start_ch_freq))).wrapping_sub((((60 as i32)) as u32)))) > (wlan_reg_ch_to_freq((((42 as i32)) as u32)))) { (((*(start_ch_freq))).wrapping_sub((((60 as i32)) as u32))) } else { wlan_reg_ch_to_freq((((42 as i32)) as u32)) });
}

// source line 2782
unsafe extern "C" fn wlansap_update_end_range_6ghz(mut end_ch_freq: *mut u32, mut bandEndChannel: *mut u32) {
    (*(bandEndChannel)) = (((101 as i32)) as u32);
    (*(end_ch_freq)) = (if (((((*(end_ch_freq))).wrapping_add((((60 as i32)) as u32)))) <= (wlan_reg_ch_to_freq((((101 as i32)) as u32)))) { (((*(end_ch_freq))).wrapping_add((((60 as i32)) as u32))) } else { wlan_reg_ch_to_freq((((101 as i32)) as u32)) });
}

// source line 2820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_extend_to_acs_range(mut mac_handle: *mut opaque_mac_handle, mut start_ch_freq: *mut u32, mut end_ch_freq: *mut u32, mut bandStartChannel: *mut u32, mut bandEndChannel: *mut u32) {
    let mut tmp_start_ch_freq: u32 = (0 as u32);
    let mut tmp_end_ch_freq: u32 = (0 as u32);
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_ctx\0".as_ptr()) as *const u8), ((b"wlansap_extend_to_acs_range\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(start_ch_freq))) <= (wlan_reg_ch_to_freq((((13 as i32)) as u32)))) {
        (*(bandStartChannel)) = (0 as u32);
        tmp_start_ch_freq = (if (((*(start_ch_freq))) > (wlan_reg_ch_to_freq((((4 as i32)) as u32)))) { (((*(start_ch_freq))).wrapping_sub((((20 as i32)) as u32))) } else { wlan_reg_ch_to_freq((0 as u32)) });
    } else {
        if (((*(start_ch_freq))) <= (wlan_reg_ch_to_freq((((41 as i32)) as u32)))) {
            (*(bandStartChannel)) = (((14 as i32)) as u32);
            tmp_start_ch_freq = (if (((((*(start_ch_freq))).wrapping_sub((((60 as i32)) as u32)))) > (wlan_reg_ch_to_freq((((14 as i32)) as u32)))) { (((*(start_ch_freq))).wrapping_sub((((60 as i32)) as u32))) } else { wlan_reg_ch_to_freq((((14 as i32)) as u32)) });
        } else {
            if wlan_reg_is_6ghz_chan_freq((((*(start_ch_freq))) as u16)) {
                tmp_start_ch_freq = (*(start_ch_freq));
                wlansap_update_start_range_6ghz((((&raw mut (tmp_start_ch_freq))) as *mut u32), bandStartChannel);
            } else {
                (*(bandStartChannel)) = (0 as u32);
                tmp_start_ch_freq = (if (((*(start_ch_freq))) > (wlan_reg_ch_to_freq((((4 as i32)) as u32)))) { (((*(start_ch_freq))).wrapping_sub((((20 as i32)) as u32))) } else { wlan_reg_ch_to_freq((0 as u32)) });
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected start freq %d\0".as_ptr()) as *const u8), ((b"wlansap_extend_to_acs_range\0".as_ptr()) as *const u8), (*(start_ch_freq)));
            }
        }
    }
    if (((*(end_ch_freq))) <= (wlan_reg_ch_to_freq((((13 as i32)) as u32)))) {
        (*(bandEndChannel)) = (((13 as i32)) as u32);
        tmp_end_ch_freq = (if (((((*(end_ch_freq))).wrapping_add((((20 as i32)) as u32)))) <= (wlan_reg_ch_to_freq((((13 as i32)) as u32)))) { (((*(end_ch_freq))).wrapping_add((((20 as i32)) as u32))) } else { wlan_reg_ch_to_freq((((13 as i32)) as u32)) });
    } else {
        if (((*(end_ch_freq))) <= (wlan_reg_ch_to_freq((((41 as i32)) as u32)))) {
            (*(bandEndChannel)) = (((41 as i32)) as u32);
            tmp_end_ch_freq = (if (((((*(end_ch_freq))).wrapping_add((((60 as i32)) as u32)))) <= (wlan_reg_ch_to_freq((((41 as i32)) as u32)))) { (((*(end_ch_freq))).wrapping_add((((60 as i32)) as u32))) } else { wlan_reg_ch_to_freq((((41 as i32)) as u32)) });
        } else {
            if wlan_reg_is_6ghz_chan_freq((((*(end_ch_freq))) as u16)) {
                tmp_end_ch_freq = (*(end_ch_freq));
                wlansap_update_end_range_6ghz((((&raw mut (tmp_end_ch_freq))) as *mut u32), bandEndChannel);
            } else {
                (*(bandEndChannel)) = (((41 as i32)) as u32);
                tmp_end_ch_freq = (if (((((*(end_ch_freq))).wrapping_add((((60 as i32)) as u32)))) <= (wlan_reg_ch_to_freq((((41 as i32)) as u32)))) { (((*(end_ch_freq))).wrapping_add((((60 as i32)) as u32))) } else { wlan_reg_ch_to_freq((((41 as i32)) as u32)) });
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected end freq %d\0".as_ptr()) as *const u8), ((b"wlansap_extend_to_acs_range\0".as_ptr()) as *const u8), (*(end_ch_freq)));
            }
        }
    }
    (*(start_ch_freq)) = tmp_start_ch_freq;
    (*(end_ch_freq)) = tmp_end_ch_freq;
    if wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, (*(start_ch_freq))) {
        '__kf_loop_1: while (((!(wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, tmp_start_ch_freq)))) && (((tmp_start_ch_freq) < ((*(start_ch_freq)))))) {
            { let __old = tmp_start_ch_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); tmp_start_ch_freq = __nv; __nv };
        }
        (*(start_ch_freq)) = tmp_start_ch_freq;
    }
    if wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, (*(end_ch_freq))) {
        '__kf_loop_2: while (((!(wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, tmp_end_ch_freq)))) && (((tmp_end_ch_freq) > ((*(end_ch_freq)))))) {
            { let __old = tmp_end_ch_freq; let __nv = __old.wrapping_sub((((20 as i32)) as u32)); tmp_end_ch_freq = __nv; __nv };
        }
        (*(end_ch_freq)) = tmp_end_ch_freq;
    }
}

// source line 2912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_set_vendor_acs(mut sap_context: *mut sap_context, mut is_vendor_acs: bool) -> u32 {
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlan_sap_set_vendor_acs\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_context)).vendor_acs_dfs_lte_enabled = is_vendor_acs;
    return (0 as u32);
}

// source line 2925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_dfs_nol(mut sap_ctx: *mut sap_context, mut conf: u32) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_nol\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_nol\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if ((conf) == ((0 as u32))) {
        let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: clear the DFS NOL\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_nol\0".as_ptr()) as *const u8));
        pdev = (*(mac)).pdev;
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_nol\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
        utils_dfs_clear_nol_channels(pdev);
    } else {
        if ((conf) == ((((1 as i32)) as u32))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Randomize the DFS NOL\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_nol\0".as_ptr()) as *const u8));
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported type %d\0".as_ptr()) as *const u8), ((b"wlansap_set_dfs_nol\0".as_ptr()) as *const u8), conf);
        }
    }
    return (0 as u32);
}

// source line 2963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_populate_del_sta_params(mut mac: *const u8, mut reason_code: u16, mut subtype: u8, mut params: *mut csr_del_sta_params) {
    if (!(!(mac).is_null())) {
        qdf_set_macaddr_broadcast((((&raw mut (*(params)).peerMacAddr)) as *mut qdf_mac_addr));
    } else {
        qdf_mem_copy((((((&raw mut ((*(params)).peerMacAddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    if ((((reason_code) as i32)) == ((0 as i32))) {
        (*(params)).reason_code = (((3 as i32)) as u16);
    } else {
        (*(params)).reason_code = reason_code;
    }
    if ((((((subtype) as i32)) == ((12 as i32)))) || (((((subtype) as i32)) == ((10 as i32))))) {
        (*(params)).subtype = subtype;
    } else {
        (*(params)).subtype = (((12 as i32)) as u8);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Delete STA with RC:%hu subtype:%hhu MAC::%pM\0".as_ptr()) as *const u8), (((*(params)).reason_code) as i32), (((*(params)).subtype) as i32), (((&raw mut ((*(params)).peerMacAddr).bytes)) as *mut u8));
}

// source line 2989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_undo_acs(mut sap_ctx: *mut sap_context, mut sap_cfg: *mut sap_config) {
    let mut acs_cfg: *mut sap_acs_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_acs_cfg);
    if (!(!(sap_ctx).is_null())) {
        return;
    }
    acs_cfg = (((&raw mut (*(sap_cfg)).acs_cfg)) as *mut sap_acs_cfg);
    if (!(!(acs_cfg).is_null())) {
        return;
    }
    if !((*(acs_cfg)).freq_list).is_null() {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Clearing ACS cfg ch freq list\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(acs_cfg)).freq_list) as *mut core::ffi::c_void));
        (*(acs_cfg)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    if !((*(acs_cfg)).master_freq_list).is_null() {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Clearing master ACS cfg chan freq list\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(acs_cfg)).master_freq_list) as *mut core::ffi::c_void));
        (*(acs_cfg)).master_freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    if !((*(sap_ctx)).freq_list).is_null() {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Clearing sap context ch freq list\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(sap_ctx)).freq_list) as *mut core::ffi::c_void));
        (*(sap_ctx)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    (*(acs_cfg)).ch_list_count = (0 as u8);
    (*(acs_cfg)).master_ch_list_count = (0 as u8);
    (*(acs_cfg)).acs_mode = (0 as u8);
    (*(acs_cfg)).master_ch_list_updated = ((0 as i32)) != 0;
    (*(sap_ctx)).num_of_channel = (0 as u8);
    wlansap_dcs_set_vdev_wlan_interference_mitigation(sap_ctx, ((0 as i32)) != 0);
}

// source line 3023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_acs_chselect(mut sap_context: *mut sap_context, mut acs_event_callback: Option<unsafe extern "C" fn(*mut sap_context, *mut sap_event) -> u32>, mut config: *mut sap_config) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_acs_chselect\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_acs_chselect\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(sap_context)).acs_cfg = (((&raw mut (*(config)).acs_cfg)) as *mut sap_acs_cfg);
    (*(sap_context)).ch_width_orig = ((*(config)).acs_cfg).ch_width;
    if (((*(sap_context)).fsm_state) != ((((2 as i32)) as u32))) {
        (*(sap_context)).phyMode = ((*(config)).acs_cfg).hw_mode;
    }
    wlansap_set_scan_acs_channel_params(config, sap_context);
    (*(sap_context)).sap_event_cb = acs_event_callback;
    qdf_status = sap_channel_sel(sap_context);
    if (((((10 as i32)) as u32)) == (qdf_status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DFS not supported in the current operating mode\0".as_ptr()) as *const u8), ((b"wlansap_acs_chselect\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    } else {
        if (((((9 as i32)) as u32)) == (qdf_status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan Req Failed/ACS Overridden\0".as_ptr()) as *const u8), ((b"wlansap_acs_chselect\0".as_ptr()) as *const u8));
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Selected channel frequency = %d\0".as_ptr()) as *const u8), ((b"wlansap_acs_chselect\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq);
            return sap_signal_hdd_event(sap_context, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((21 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return qdf_status;
}

// source line 3107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sap_enable_phy_error_logs(mut mac_handle: *mut opaque_mac_handle, mut enable_log: u32) {
    let mut error: i32 = 0 as i32;
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    ((*(mac_ctx)).sap).enable_dfs_phy_error_logs = (!((!((enable_log) != 0))));
    tgt_dfs_control((*(mac_ctx)).pdev, (((13 as i32)) as u32), (((((&raw mut (enable_log))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (error))) as *mut i32));
}

// source line 3132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_chan_width(mut sap_ctx: *mut sap_context) -> u32 {
    return wlan_sap_get_vht_ch_width(sap_ctx);
}

// source line 3138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_max_bw_by_phymode(mut sap_ctx: *mut sap_context) -> u32 {
    let mut max_fw_bw: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_get_max_bw_by_phymode\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((((((((((((*(sap_ctx)).phyMode) == ((((256 as i32)) as u32)))) || ((((*(sap_ctx)).phyMode) == ((((512 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((2048 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((4096 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((8192 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((16384 as i32)) as u32))))) {
        max_fw_bw = sme_get_vht_ch_width();
        if ((max_fw_bw) >= ((((2 as i32)) as u32))) {
            ch_width = (((3 as i32)) as u32);
        } else {
            ch_width = (((2 as i32)) as u32);
        }
        if (((((*(sap_ctx)).phyMode) == ((((8192 as i32)) as u32)))) || ((((*(sap_ctx)).phyMode) == ((((16384 as i32)) as u32))))) {
            ch_width = (if ((wlansap_get_target_eht_phy_ch_width()) > (ch_width)) { wlansap_get_target_eht_phy_ch_width() } else { ch_width });
        }
    } else {
        if (((((*(sap_ctx)).phyMode) == ((((16 as i32)) as u32)))) || ((((*(sap_ctx)).phyMode) == ((((64 as i32)) as u32))))) {
            ch_width = (((1 as i32)) as u32);
        } else {
            ch_width = (0 as u32);
        }
    }
    return ch_width;
}

// source line 3175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_invalid_session(mut sap_ctx: *mut sap_context) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_set_invalid_session\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sap_context::__fld_set_sessionId(((sap_ctx) as *mut sap_context), (((255 as i32)) as u8));
    return (0 as u32);
}

// source line 3187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_release_vdev_ref(mut sap_ctx: *mut sap_context) -> u32 {
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP pointer\0".as_ptr()) as *const u8), ((b"wlansap_release_vdev_ref\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sap_release_vdev_ref(sap_ctx);
    return (0 as u32);
}

// source line 3199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_cleanup_cac_timer(mut sap_ctx: *mut sap_context) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid SAP context\0".as_ptr()) as *const u8));
        return;
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_cleanup_cac_timer\0".as_ptr()) as *const u8));
        return;
    }
    if ((((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running) != 0 {
        (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
        if (!((*(sap_ctx)).dfs_cac_offload)) {
            qdf_mc_timer_stop((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
            qdf_mc_timer_destroy((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
        }
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sapdfs, force cleanup running dfs cac timer\0".as_ptr()) as *const u8), ((b"wlansap_cleanup_cac_timer\0".as_ptr()) as *const u8));
    }
}

// source line 3234
unsafe extern "C" fn wlansap_validate_owe_ie(mut ie: *const u8, mut remaining_ie_len: u32) -> i32 {
    let mut ie_id: u8 = 0 as u8;
    let mut ie_len: u8 = 0 as u8;
    let mut ie_ext_id: u8 = (0 as u8);
    if ((remaining_ie_len) < ((((2 as i32)) as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE too short\0".as_ptr()) as *const u8), ((b"wlansap_validate_owe_ie\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ie_id = (*(ie).wrapping_offset(((0 as i32)) as isize));
    ie_len = (*(ie).wrapping_offset(((1 as i32)) as isize));
    match ((((ie_id) as i32)) as i128) {
        48 => '__kf_sw_1: {
            if ((((((ie_len) as i32)) < ((2 as i32)))) || (((((ie_len) as i32)) > ((138 as i32))))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid RSN IE len %d\0".as_ptr()) as *const u8), ((b"wlansap_validate_owe_ie\0".as_ptr()) as *const u8), ((ie_len) as i32));
                return ((22 as i32)).wrapping_neg();
            }
            { let __old = ie_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        255 => '__kf_sw_1: {
            ie_ext_id = (*(ie).wrapping_offset(((2 as i32)) as isize));
            if ((((ie_ext_id) as i32)) != ((32 as i32))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DH IE ID %d\0".as_ptr()) as *const u8), ((b"wlansap_validate_owe_ie\0".as_ptr()) as *const u8), ((ie_ext_id) as i32));
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((ie_len) as i32)) < ((2 as i32)))) || (((((ie_len) as i32)) > ((257 as i32))))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DH IE len %d\0".as_ptr()) as *const u8), ((b"wlansap_validate_owe_ie\0".as_ptr()) as *const u8), ((ie_len) as i32));
                return ((22 as i32)).wrapping_neg();
            }
            { let __old = ie_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IE %d\0".as_ptr()) as *const u8), ((b"wlansap_validate_owe_ie\0".as_ptr()) as *const u8), ((ie_id) as i32));
            return ((22 as i32)).wrapping_neg();
        },
    }
    if ((((ie_len) as u32)) > (remaining_ie_len)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IE len\0".as_ptr()) as *const u8), ((b"wlansap_validate_owe_ie\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return ((ie_len) as i32);
}

// source line 3292
unsafe extern "C" fn wlansap_validate_owe_ies(mut ie: *const u8, mut ie_len: u32) -> bool {
    let mut remaining_ie: *const u8 = ie;
    let mut remaining_ie_len: u32 = ie_len;
    let mut validated_len: i32 = 0 as i32;
    let mut validated: bool = ((1 as i32)) != 0;
    '__kf_loop_1: while (remaining_ie_len) != 0 {
        validated_len = wlansap_validate_owe_ie(remaining_ie, remaining_ie_len);
        if ((validated_len) < ((0 as i32))) {
            validated = ((0 as i32)) != 0;
            break '__kf_loop_1;
        }
        { let __old = remaining_ie; let __nv = __old.wrapping_offset((validated_len) as isize); remaining_ie = __nv; __nv };
        { let __old = remaining_ie_len; let __nv = __old.wrapping_sub(((validated_len) as u32)); remaining_ie_len = __nv; __nv };
    }
    return validated;
}

// source line 3313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_update_owe_info(mut sap_ctx: *mut sap_context, mut peer: *mut u8, mut ie: *const u8, mut ie_len: u32, mut owe_status: u16) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut owe_assoc_ind: *mut owe_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut owe_assoc_ind);
    let mut assoc_ind: *mut assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = (0 as u32);
    if (!(wlansap_validate_owe_ies(ie, ie_len))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid OWE IE\0".as_ptr()) as *const u8), ((b"wlansap_update_owe_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context\0".as_ptr()) as *const u8), ((b"wlansap_update_owe_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_update_owe_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), (((&raw mut (next_node))) as *mut *mut list_head)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find assoc ind list\0".as_ptr()) as *const u8), ((b"wlansap_update_owe_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            node = next_node;
            owe_assoc_ind = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut owe_assoc_ind) };
            if ((qdf_mem_cmp(((peer) as *const core::ffi::c_void), (((((&raw mut (*((*(owe_assoc_ind)).assoc_ind)).peerMacAddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                status = qdf_list_remove_node((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), node);
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove assoc ind\0".as_ptr()) as *const u8), ((b"wlansap_update_owe_info\0".as_ptr()) as *const u8));
                    return status;
                }
                assoc_ind = (*(owe_assoc_ind)).assoc_ind;
                __qdf_mem_free(((owe_assoc_ind) as *mut core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), node, (((&raw mut (next_node))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    if !(assoc_ind).is_null() {
        (*(assoc_ind)).owe_ie = ie;
        (*(assoc_ind)).owe_ie_len = ie_len;
        (*(assoc_ind)).owe_status = owe_status;
        status = sme_update_owe_info(mac, assoc_ind);
        if !((*(assoc_ind)).assocReqPtr).is_null() {
            __qdf_mem_free((((*(assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
        }
        __qdf_mem_free(((assoc_ind) as *mut core::ffi::c_void));
    } else {
        status = (((14 as i32)) as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"No match owe node\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 3390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_update_ft_info(mut sap_ctx: *mut sap_context, mut peer: *mut u8, mut ie: *const u8, mut ie_len: u32, mut ft_status: u16) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ft_assoc_ind: *mut ft_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ft_assoc_ind);
    let mut assoc_ind: *mut assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context\0".as_ptr()) as *const u8), ((b"wlansap_update_ft_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_update_ft_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = qdf_wait_single_event((((&raw mut (*(sap_ctx)).ft_pending_event)) as *mut qdf_evt), (((500 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for ft pending event timeout\0".as_ptr()) as *const u8), ((b"wlansap_update_ft_info\0".as_ptr()) as *const u8));
        wlansap_ft_cleanup(sap_ctx);
        return (((5 as i32)) as u32);
    }
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), (((&raw mut (next_node))) as *mut *mut list_head)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find ft assoc ind list\0".as_ptr()) as *const u8), ((b"wlansap_update_ft_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            node = next_node;
            ft_assoc_ind = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ft_assoc_ind) };
            if ((qdf_mem_cmp(((peer) as *const core::ffi::c_void), (((((&raw mut (*((*(ft_assoc_ind)).assoc_ind)).peerMacAddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                status = qdf_list_remove_node((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), node);
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove ft assoc ind\0".as_ptr()) as *const u8), ((b"wlansap_update_ft_info\0".as_ptr()) as *const u8));
                    return status;
                }
                assoc_ind = (*(ft_assoc_ind)).assoc_ind;
                __qdf_mem_free(((ft_assoc_ind) as *mut core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), node, (((&raw mut (next_node))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    if !(assoc_ind).is_null() {
        (*(assoc_ind)).ft_ie = ie;
        (*(assoc_ind)).ft_ie_len = ie_len;
        (*(assoc_ind)).ft_status = ft_status;
        status = sme_update_ft_info(mac, assoc_ind);
        if !((*(assoc_ind)).assocReqPtr).is_null() {
            __qdf_mem_free((((*(assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
        }
        __qdf_mem_free(((assoc_ind) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 3457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_is_channel_present_in_acs_list(mut freq: u32, mut ch_freq_list: *mut u32, mut ch_count: u8) -> bool {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ch_count) as i32)))) { break '__kf_loop_1; }
            if (((*(ch_freq_list).wrapping_offset((i) as isize))) == (freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_filter_ch_based_acs(mut sap_ctx: *mut sap_context, mut ch_freq_list: *mut u32, mut ch_cnt: *mut u32) -> u32 {
    let mut ch_index: u64 = 0 as u64;
    let mut target_ch_cnt: u64 = (0 as u64);
    if (((((!(!(sap_ctx).is_null()))) || ((!(!(ch_freq_list).is_null()))))) || ((!(!(ch_cnt).is_null())))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameters\0".as_ptr()) as *const u8), ((b"wlansap_filter_ch_based_acs\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if (!(((*((*(sap_ctx)).acs_cfg)).acs_mode) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"acs not enabled, no filtering required\0".as_ptr()) as *const u8));
        return (0 as u32);
    } else {
        if (((!(!((*((*(sap_ctx)).acs_cfg)).master_freq_list).is_null()))) || ((!(((*((*(sap_ctx)).acs_cfg)).master_ch_list_count) != 0)))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty acs channel list\0".as_ptr()) as *const u8), ((b"wlansap_filter_ch_based_acs\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
    }
    {
        ch_index = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_index; let __nv = (__old).wrapping_add(1); ch_index = __nv; __old }; }
            if !(((ch_index) < ((((*(ch_cnt))) as u64)))) { break '__kf_loop_1; }
            if wlansap_is_channel_present_in_acs_list((*(ch_freq_list).wrapping_offset((ch_index) as isize)), (*((*(sap_ctx)).acs_cfg)).master_freq_list, (*((*(sap_ctx)).acs_cfg)).master_ch_list_count) {
                (*(ch_freq_list).wrapping_offset(({ let __old = target_ch_cnt; let __nv = (__old).wrapping_add(1); target_ch_cnt = __nv; __old }) as isize)) = (*(ch_freq_list).wrapping_offset((ch_index) as isize));
            }
        }
    }
    (*(ch_cnt)) = ((target_ch_cnt) as u32);
    return (0 as u32);
}

// source line 3504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_is_6ghz_included_in_acs_range(mut sap_ctx: *mut sap_context) -> bool {
    let mut i: u32 = 0 as u32;
    let mut ch_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (((((((!(!(sap_ctx).is_null()))) || ((!(!((*(sap_ctx)).acs_cfg).is_null()))))) || ((!(!((*((*(sap_ctx)).acs_cfg)).master_freq_list).is_null()))))) || ((!(((*((*(sap_ctx)).acs_cfg)).master_ch_list_count) != 0)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameters\0".as_ptr()) as *const u8), ((b"wlansap_is_6ghz_included_in_acs_range\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ch_freq_list = (*((*(sap_ctx)).acs_cfg)).master_freq_list;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(sap_ctx)).acs_cfg)).master_ch_list_count) as u32)))) { break '__kf_loop_1; }
            if wlan_reg_is_6ghz_chan_freq((((*(ch_freq_list).wrapping_offset((i) as isize))) as u16)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3536
unsafe extern "C" fn wlansap_select_chan_with_best_bandwidth(mut sap_ctx: *mut sap_context, mut ch_freq_list: *mut u32, mut ch_cnt: u32, mut selected_freq: *mut u32, mut selected_ch_width: *mut u32) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut ch_width: u32 = 0 as u32;
    let mut center_freq: u32 = 0 as u32;
    let mut bw_val: u32 = 0 as u32;
    let mut bw_start: u32 = 0 as u32;
    let mut bw_end: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut unsafe_chan: [u16; 102] = core::mem::zeroed::<[u16; 102]>();
    let mut unsafe_chan_cnt: u16 = 0 as u16;
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
                unsafe_chan = { let mut __init: [u16; 102] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
                unsafe_chan_cnt = (0 as u16);
                qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"wlansap_select_chan_with_best_bandwidth\0".as_ptr()) as *const u8))) as *mut __qdf_device);
                if (((!(!(selected_ch_width).is_null()))) || ((!(!(selected_freq).is_null())))) {
                    return (((4 as i32)) as u32);
                }
                if (!(!(qdf_ctx).is_null())) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid qdf_ctx\0".as_ptr()) as *const u8), ((b"wlansap_select_chan_with_best_bandwidth\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                if (!(!(sap_ctx).is_null())) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sap_ctx\0".as_ptr()) as *const u8), ((b"wlansap_select_chan_with_best_bandwidth\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                mac = sap_get_mac_context();
                if (!(!(mac).is_null())) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_select_chan_with_best_bandwidth\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                if (((((policy_mgr_mode_specific_connection_count((*(mac)).psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) || ((policy_mgr_mode_specific_connection_count((*(mac)).psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0))) || ((policy_mgr_mode_specific_connection_count((*(mac)).psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"sta/p2p mode active, skip!\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                pld_get_wlan_unsafe_channel((*(qdf_ctx)).dev, (((&raw mut (unsafe_chan))) as *mut u16), (((&raw mut (unsafe_chan_cnt))) as *mut u16), (((204 as u64)) as u16));
                unsafe_chan_cnt = (((if ((((unsafe_chan_cnt) as i32)) < ((102 as i32))) { ((unsafe_chan_cnt) as i32) } else { (102 as i32) })) as u16);
                if (!((unsafe_chan_cnt) != 0)) {
                    return (((4 as i32)) as u32);
                }
                ch_width = (((*(sap_ctx)).ch_width_orig) as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: next_lower_bw
            1 => {
                {
                    i = (0 as u16);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (ch_cnt))) { break '__kf_loop_1; }
                        if (!(wlan_reg_is_same_band_freqs((*(sap_ctx)).chan_freq, (*(ch_freq_list).wrapping_offset((i) as isize))))) {
                            continue '__kf_loop_1;
                        }
                        if (((((wlan_reg_is_6ghz_chan_freq((((*(ch_freq_list).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_psc_chan_freq((((*(ch_freq_list).wrapping_offset((i) as isize))) as u16)))))) {
                            continue '__kf_loop_1;
                        }
                        qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
                        (ch_params).ch_width = ch_width;
                        wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, (*(ch_freq_list).wrapping_offset((i) as isize)), (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
                        if (((!(wlan_reg_is_24ghz_ch_freq((*(ch_freq_list).wrapping_offset((i) as isize)))))) && (((wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(mac)).pdev, (*(ch_freq_list).wrapping_offset((i) as isize)), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) != ((((3 as i32)) as u32))))) {
                            continue '__kf_loop_1;
                        }
                        bw_val = ((wlan_reg_get_bw_value((ch_params).ch_width)) as u32);
                        if (!(((ch_params).mhz_freq_seg0) != 0)) {
                            continue '__kf_loop_1;
                        }
                        if ((bw_val) < (((wlan_reg_get_bw_value(ch_width)) as u32))) {
                            continue '__kf_loop_1;
                        }
                        if ((ch_params).mhz_freq_seg1) != 0 {
                            center_freq = (ch_params).mhz_freq_seg1;
                        } else {
                            center_freq = (ch_params).mhz_freq_seg0;
                        }
                        bw_start = ((((center_freq).wrapping_sub({ let __a: u32 = bw_val; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((10 as i32)) as u32)));
                        bw_end = ((((center_freq).wrapping_add({ let __a: u32 = bw_val; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_sub((((10 as i32)) as u32)));
                        {
                            j = (0 as u16);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as i32)) < (((unsafe_chan_cnt) as i32)))) { break '__kf_loop_2; }
                                if (((((((*((((&raw mut (unsafe_chan))) as *mut u16)).wrapping_offset((j) as isize))) as u32)) >= (bw_start))) && ((((((*((((&raw mut (unsafe_chan))) as *mut u16)).wrapping_offset((j) as isize))) as u32)) <= (bw_end)))) {
                                    break '__kf_loop_2;
                                }
                            }
                        }
                        if ((((j) as i32)) < (((unsafe_chan_cnt) as i32))) {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"ch_freq %d bw %d bw start %d, bw end %d unsafe %d\0".as_ptr()) as *const u8), (*(ch_freq_list).wrapping_offset((i) as isize)), bw_val, bw_start, bw_end, (((*((((&raw mut (unsafe_chan))) as *mut u16)).wrapping_offset((j) as isize))) as i32));
                            continue '__kf_loop_1;
                        }
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"ch_freq %d bw %d bw start %d, bw end %d\0".as_ptr()) as *const u8), (*(ch_freq_list).wrapping_offset((i) as isize)), bw_val, bw_start, bw_end);
                        (*(selected_freq)) = (*(ch_freq_list).wrapping_offset((i) as isize));
                        (*(selected_ch_width)) = (ch_params).ch_width;
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"selected freq %d bw %d\0".as_ptr()) as *const u8), (*(selected_freq)), (*(selected_ch_width)));
                        return (0 as u32);
                    }
                }
                ch_width = wlan_reg_get_next_lower_bandwidth(ch_width);
                if (!(((((((wlan_reg_get_bw_value(ch_width)) as i32)) < ((20 as i32)))) || (((ch_width) == ((((8 as i32)) as u32))))))) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                return (((4 as i32)) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 3670
unsafe extern "C" fn wlansap_get_safe_channel(mut sap_ctx: *mut sap_context, mut ch_width: *mut u32, mut pref_band: u32) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut pcl_freqs: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut status: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut pcl_len: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut selected_freq: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut first_valid_dfs_5g_freq: u32 = (0 as u32);
    let mut first_valid_non_dfs_5g_freq: u32 = (0 as u32);
    let mut first_valid_6g_freq: u32 = (0 as u32);
    let mut first_valid_6g_psc_freq: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameter\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac_handle = MAC_HANDLE(mac);
    mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(mac)).psoc, (((1 as i32)) as u32), (*(sap_ctx)).vdev_id);
    status = policy_mgr_get_valid_chans((*(mac)).psoc, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting valid channels\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = wlansap_filter_ch_based_acs(sap_ctx, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to filter ch from acs %d\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel\0".as_ptr()) as *const u8), status);
        return (0 as u32);
    }
    if (pcl_len) != 0 {
        vdev_id = (*(sap_ctx)).vdev_id;
        status = policy_mgr_get_valid_chans_from_range((*(mac)).psoc, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), mode, vdev_id);
        if (((((0 as u32)) != (status))) || ((!((pcl_len) != 0)))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get valid channel: %d len %d\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel\0".as_ptr()) as *const u8), status, pcl_len);
            return (0 as u32);
        }
        hdd_remove_vlp_depriority_channels((*(mac)).pdev, (((((&raw mut (pcl_freqs))) as *mut u32)) as *mut u16), (((&raw mut (pcl_len))) as *mut u32));
        status = wlansap_select_chan_with_best_bandwidth(sap_ctx, (((&raw mut (pcl_freqs))) as *mut u32), pcl_len, (((&raw mut (selected_freq))) as *mut u32), ch_width);
        if (((0 as u32)) == (status)) {
            return selected_freq;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (pcl_len))) { break '__kf_loop_1; }
                if (((!((first_valid_non_dfs_5g_freq) != 0))) && ((((wlan_reg_is_5ghz_ch_freq((*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    if (!(wlan_reg_is_dfs_in_secondary_list_for_freq((*(mac)).pdev, (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize))))) {
                        first_valid_non_dfs_5g_freq = (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize));
                        if ((pref_band) == ((((1 as i32)) as u32))) {
                            break '__kf_loop_1;
                        }
                    } else {
                        if (!((first_valid_dfs_5g_freq) != 0)) {
                            first_valid_dfs_5g_freq = (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                }
                if wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize))) as u16)) {
                    if (!((first_valid_6g_freq) != 0)) {
                        first_valid_6g_freq = (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                    if (((((wlan_reg_is_6ghz_psc_chan_freq((((*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((!((first_valid_6g_psc_freq) != 0)))) {
                        first_valid_6g_psc_freq = (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            }
        }
        selected_freq = (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        if ((pref_band) == ((((2 as i32)) as u32))) {
            if (first_valid_6g_psc_freq) != 0 {
                selected_freq = first_valid_6g_psc_freq;
            } else {
                if (first_valid_6g_freq) != 0 {
                    selected_freq = first_valid_6g_freq;
                } else {
                    if (first_valid_non_dfs_5g_freq) != 0 {
                        selected_freq = first_valid_non_dfs_5g_freq;
                    } else {
                        if (first_valid_dfs_5g_freq) != 0 {
                            selected_freq = first_valid_dfs_5g_freq;
                        }
                    }
                }
            }
        } else {
            if ((pref_band) == ((((1 as i32)) as u32))) {
                if (first_valid_non_dfs_5g_freq) != 0 {
                    selected_freq = first_valid_non_dfs_5g_freq;
                } else {
                    if (first_valid_dfs_5g_freq) != 0 {
                        selected_freq = first_valid_dfs_5g_freq;
                    }
                }
            }
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"select %d from valid channel list, pref band = %d\0".as_ptr()) as *const u8), selected_freq, pref_band);
        return selected_freq;
    }
    return (0 as u32);
}

// source line 3831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_safe_channel_from_pcl_and_acs_range(mut sap_ctx: *mut sap_context, mut ch_width: *mut u32) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut pcl: sir_pcl_list = { let mut __init: sir_pcl_list = core::mem::zeroed();
__init.pcl_len = (0 as u32);
__init };
    let mut pcl_freqs: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut select_freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut pcl_len: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameter\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_and_acs_range\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_and_acs_range\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac_handle = MAC_HANDLE(mac);
    if ((policy_mgr_get_connection_count((*(mac)).psoc)) == ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"only SAP present return best channel from ACS list\0".as_ptr()) as *const u8));
        return wlansap_get_safe_channel(sap_ctx, ch_width, (((2 as i32)) as u32));
    }
    mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(mac)).psoc, (((1 as i32)) as u32), (*(sap_ctx)).vdev_id);
    status = policy_mgr_get_pcl_for_scc_in_same_mode((*(mac)).psoc, mode, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get PCL failed\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_and_acs_range\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (pcl_len) != 0 {
        hdd_remove_vlp_depriority_channels((*(mac)).pdev, (((((&raw mut (pcl_freqs))) as *mut u32)) as *mut u16), (((&raw mut (pcl_len))) as *mut u32));
        status = wlansap_filter_ch_based_acs(sap_ctx, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to filter ch from acs %d\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_and_acs_range\0".as_ptr()) as *const u8), status);
            return (0 as u32);
        }
        if ((wlansap_select_chan_with_best_bandwidth(sap_ctx, (((&raw mut (pcl_freqs))) as *mut u32), pcl_len, (((&raw mut (select_freq))) as *mut u32), ch_width)) == ((0 as u32))) {
            return select_freq;
        }
        if (pcl_len) != 0 {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"select %d from valid ch freq list\0".as_ptr()) as *const u8), (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            return (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"no safe channel from PCL found in ACS range\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"pcl length is zero!\0".as_ptr()) as *const u8));
    }
    return wlansap_get_safe_channel(sap_ctx, ch_width, (((2 as i32)) as u32));
}

// source line 3912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_2g_first_safe_chan_freq(mut sap_ctx: *mut sap_context) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut acs_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut acs_list_count: u8 = 0 as u8;
    '__lbl_err: {
        pdev = ((*((*(sap_ctx)).vdev)).vdev_objmgr).wlan_pdev;
        psoc = ((*(pdev)).pdev_objmgr).wlan_psoc;
        cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"wlansap_get_2g_first_safe_chan_freq\0".as_ptr()) as *const u8), (((3927 as i32)) as u32))) as *mut regulatory_channel);
        if (!(!(cur_chan_list).is_null())) {
            return (((2437 as i32)) as u32);
        }
        if ((wlan_reg_get_current_chan_list(pdev, cur_chan_list)) != ((0 as u32))) {
            freq = (((2437 as i32)) as u32);
            break '__lbl_err;
        }
        acs_freq_list = (*((*(sap_ctx)).acs_cfg)).master_freq_list;
        acs_list_count = (*((*(sap_ctx)).acs_cfg)).master_ch_list_count;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
                freq = ((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq;
                state = wlan_reg_get_channel_state_for_pwrmode(pdev, freq, (0 as i32));
                if ((((((((((((state) != ((0 as u32)))) && (((state) != ((((1 as i32)) as u32)))))) && (((state) != ((((4 as i32)) as u32)))))) && ((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0))) && ((((policy_mgr_is_safe_channel(psoc, freq)) as i32)) != 0))) && ((((wlansap_is_channel_present_in_acs_list(freq, acs_freq_list, acs_list_count)) as i32)) != 0)) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"found a 2g channel: %d\0".as_ptr()) as *const u8), freq);
                    break '__lbl_err;
                }
            }
        }
        freq = (((2437 as i32)) as u32);
    } // label: err
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
    return freq;
    0 as u32
}

// source line 3963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_safe_channel_from_pcl_for_sap(mut sap_ctx: *mut sap_context) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut pcl: sir_pcl_list = { let mut __init: sir_pcl_list = core::mem::zeroed();
__init.pcl_len = (0 as u32);
__init };
    let mut pcl_freqs: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameter\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_for_sap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_for_sap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    pdev = ((*((*(sap_ctx)).vdev)).vdev_objmgr).wlan_pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_for_sap\0".as_ptr()) as *const u8));
    }
    mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(mac)).psoc, (((1 as i32)) as u32), (*(sap_ctx)).vdev_id);
    status = policy_mgr_get_pcl_for_vdev_id((*(mac)).psoc, mode, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get PCL failed\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_for_sap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (pcl_len) != 0 {
        status = policy_mgr_filter_passive_ch(pdev, (((&raw mut (pcl_freqs))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to filter passive channels\0".as_ptr()) as *const u8), ((b"wlansap_get_safe_channel_from_pcl_for_sap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if (pcl_len) != 0 {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"select %d from valid ch freq list\0".as_ptr()) as *const u8), (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            return (*((((&raw mut (pcl_freqs))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"no active channels found in PCL\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"pcl length is zero!\0".as_ptr()) as *const u8));
    }
    if ((mode) == ((((6 as i32)) as u32))) {
        return (0 as u32);
    }
    return wlansap_get_2g_first_safe_chan_freq(sap_ctx);
}

// source line 4027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_update_sap_chan_list(mut sap_config: *mut sap_config, mut freq_list: *mut u32, mut count: u16) -> i32 {
    let mut acs_cfg_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut master_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut old_acs_2g_only: bool = ((0 as i32)) != 0;
    let mut acs_2g_only_new: bool = ((1 as i32)) != 0;
    acs_cfg_freq_list = ((__qdf_mem_malloc(((((count) as u64)).wrapping_mul((4u64))), ((b"wlansap_update_sap_chan_list\0".as_ptr()) as *const u8), (((4035 as i32)) as u32))) as *mut u32);
    if (!(!(acs_cfg_freq_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(sap_config)).acs_cfg).ch_list_count) != 0 {
        __qdf_mem_free(((((*(sap_config)).acs_cfg).freq_list) as *mut core::ffi::c_void));
        ((*(sap_config)).acs_cfg).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        ((*(sap_config)).acs_cfg).ch_list_count = (0 as u8);
    }
    ((*(sap_config)).acs_cfg).freq_list = acs_cfg_freq_list;
    master_freq_list = ((__qdf_mem_malloc(((((count) as u64)).wrapping_mul((4u64))), ((b"wlansap_update_sap_chan_list\0".as_ptr()) as *const u8), (((4045 as i32)) as u32))) as *mut u32);
    if (!(!(master_freq_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(sap_config)).acs_cfg).master_ch_list_count) != 0 {
        old_acs_2g_only = ((1 as i32)) != 0;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*(sap_config)).acs_cfg).master_ch_list_count) as u32)))) { break '__kf_loop_1; }
                if ((!(((*(sap_config)).acs_cfg).master_freq_list).is_null()) && ((!(wlan_reg_is_24ghz_ch_freq((*(((*(sap_config)).acs_cfg).master_freq_list).wrapping_offset((i) as isize))))))) {
                    old_acs_2g_only = ((0 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        __qdf_mem_free(((((*(sap_config)).acs_cfg).master_freq_list) as *mut core::ffi::c_void));
        ((*(sap_config)).acs_cfg).master_freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        ((*(sap_config)).acs_cfg).master_ch_list_count = (0 as u8);
    }
    ((*(sap_config)).acs_cfg).master_freq_list = master_freq_list;
    qdf_mem_copy(((((*(sap_config)).acs_cfg).freq_list) as *mut core::ffi::c_void), ((freq_list) as *const core::ffi::c_void), (((((4u64)).wrapping_mul(((count) as u64)))) as u32));
    qdf_mem_copy(((((*(sap_config)).acs_cfg).master_freq_list) as *mut core::ffi::c_void), ((freq_list) as *const core::ffi::c_void), (((((4u64)).wrapping_mul(((count) as u64)))) as u32));
    ((*(sap_config)).acs_cfg).master_ch_list_count = ((count) as u8);
    ((*(sap_config)).acs_cfg).ch_list_count = ((count) as u8);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(sap_config)).acs_cfg).master_ch_list_count) as u32)))) { break '__kf_loop_2; }
            if ((!(((*(sap_config)).acs_cfg).master_freq_list).is_null()) && ((!(wlan_reg_is_24ghz_ch_freq((*(((*(sap_config)).acs_cfg).master_freq_list).wrapping_offset((i) as isize))))))) {
                acs_2g_only_new = ((0 as i32)) != 0;
                break '__kf_loop_2;
            }
        }
    }
    ((*(sap_config)).acs_cfg).master_ch_list_updated = (((((old_acs_2g_only) as i32)) != 0) && ((!(acs_2g_only_new))));
    sap_dump_acs_channel((((&raw mut (*(sap_config)).acs_cfg)) as *mut sap_acs_cfg));
    return (0 as i32);
}

// source line 4107
unsafe extern "C" fn wlansap_get_valid_freq(mut psoc: *mut wlan_objmgr_psoc, mut sap_ctx: *mut sap_context, mut freq: *mut u32) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut pcl: sir_pcl_list = core::mem::zeroed::<sir_pcl_list>();
    let mut pcl_freqs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status: u32 = 0 as u32;
    let mut pcl_len: u32 = 0 as u32;
    '__lbl_done: {
        pcl = { let mut __init: sir_pcl_list = core::mem::zeroed();
__init.pcl_len = (0 as u32);
__init };
        pcl_len = (0 as u32);
        if (((!(!((*(sap_ctx)).acs_cfg).is_null()))) || ((!(((*((*(sap_ctx)).acs_cfg)).master_ch_list_count) != 0)))) {
            return;
        }
        if (!((*((*(sap_ctx)).acs_cfg)).master_ch_list_updated)) {
            return;
        }
        (*((*(sap_ctx)).acs_cfg)).master_ch_list_updated = ((0 as i32)) != 0;
        pcl_freqs = ((__qdf_mem_malloc((408 as u64), ((b"wlansap_get_valid_freq\0".as_ptr()) as *const u8), (((4126 as i32)) as u32))) as *mut u32);
        if (!(!(pcl_freqs).is_null())) {
            return;
        }
        mac = sap_get_mac_context();
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_get_valid_freq\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        status = policy_mgr_reset_sap_mandatory_channels(psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to reset mandatory channels\0".as_ptr()) as *const u8), ((b"wlansap_get_valid_freq\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        status = policy_mgr_get_pcl_for_vdev_id((*(mac)).psoc, (((1 as i32)) as u32), pcl_freqs, (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as i32)) as u32), sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get PCL failed for session %d\0".as_ptr()) as *const u8), ((b"wlansap_get_valid_freq\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
            break '__lbl_done;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (pcl_len))) { break '__kf_loop_1; }
                {
                    j = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((((*((*(sap_ctx)).acs_cfg)).master_ch_list_count) as i32)))) { break '__kf_loop_2; }
                        if (((*((*((*(sap_ctx)).acs_cfg)).master_freq_list).wrapping_offset((j) as isize))) == ((*(pcl_freqs).wrapping_offset((i) as isize)))) {
                            (*(freq)) = (*(pcl_freqs).wrapping_offset((i) as isize));
                            break '__lbl_done;
                        }
                    }
                }
            }
        }
    } // label: done
    __qdf_mem_free(((pcl_freqs) as *mut core::ffi::c_void));
    pcl_freqs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
}

// source line 4169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_chan_band_restrict(mut sap_ctx: *mut sap_context, mut csa_reason: *mut u32) -> u32 {
    let mut restart_freq: u32 = 0 as u32;
    let mut intf_ch_freq: u16 = 0 as u16;
    let mut phy_mode: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut cc_mode: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut sap_band: u32 = 0 as u32;
    let mut band: u32 = 0 as u32;
    let mut sta_sap_scc_on_indoor_channel: bool = false;
    let mut freq: u32 = (0 as u32);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_ctx NULL parameter\0".as_ptr()) as *const u8), ((b"wlansap_get_chan_band_restrict\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (!(!(csa_reason).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: csa_reason is NULL\0".as_ptr()) as *const u8), ((b"wlansap_get_chan_band_restrict\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if cds_is_driver_recovering() {
        return (0 as u32);
    }
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wlansap_get_chan_band_restrict\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        return (0 as u32);
    }
    if ((ucfg_reg_get_band((*(mac)).pdev, (((&raw mut (band))) as *mut u32))) != ((0 as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get current band config\0".as_ptr()) as *const u8), ((b"wlansap_get_chan_band_restrict\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    sta_sap_scc_on_indoor_channel = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl((*(mac)).psoc);
    sap_band = wlan_reg_freq_to_band((*(sap_ctx)).chan_freq);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP/Go current band: %d, pdev band capability: %d, cur freq %d (is valid %d), prev freq %d (is valid %d)\0".as_ptr()) as *const u8), sap_band, band, (*(sap_ctx)).chan_freq, ((wlan_reg_is_enable_in_secondary_list_for_freq((*(mac)).pdev, (*(sap_ctx)).chan_freq)) as i32), (*(sap_ctx)).chan_freq_before_switch_band, ((wlan_reg_is_enable_in_secondary_list_for_freq((*(mac)).pdev, (*(sap_ctx)).chan_freq_before_switch_band)) as i32));
    if ((((sap_band) == ((((1 as i32)) as u32)))) && (((((band) as u64)) == ((1 as u64))))) {
        (*(sap_ctx)).chan_freq_before_switch_band = (*(sap_ctx)).chan_freq;
        (*(sap_ctx)).chan_width_before_switch_band = ((*(sap_ctx)).ch_params).ch_width;
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Save chan info before switch: %d, width: %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((*(sap_ctx)).ch_params).ch_width);
        restart_freq = wlansap_get_2g_first_safe_chan_freq(sap_ctx);
        if ((restart_freq) == ((0 as u32))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"use default chan 6\0".as_ptr()) as *const u8));
            restart_freq = (((2437 as i32)) as u32);
        }
        (*(csa_reason)) = (((9 as i32)) as u32);
    } else {
        if ((((((sap_band) == ((0 as u32)))) && ((((((band) as u64)) & ((2 as u64)))) != 0))) && (((*(sap_ctx)).chan_freq_before_switch_band) != 0)) {
            if (!(wlan_reg_is_disable_in_secondary_list_for_freq((*(mac)).pdev, (*(sap_ctx)).chan_freq_before_switch_band))) {
                restart_freq = (*(sap_ctx)).chan_freq_before_switch_band;
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Restore chan freq: %d\0".as_ptr()) as *const u8), restart_freq);
                (*(csa_reason)) = (((9 as i32)) as u32);
            } else {
                let mut pref_band: u32 = wlan_reg_freq_to_band((*(sap_ctx)).chan_freq_before_switch_band);
                restart_freq = policy_mgr_get_alternate_channel_for_sap((*(mac)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (*(sap_ctx)).chan_freq, pref_band);
                if (restart_freq) != 0 {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"restart SAP on freq %d\0".as_ptr()) as *const u8), restart_freq);
                    (*(csa_reason)) = (((9 as i32)) as u32);
                } else {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Did not get valid freq for band %d remain on same channel\0".as_ptr()) as *const u8), pref_band);
                    return (0 as u32);
                }
            }
        } else {
            if ((!((*(sap_ctx)).acs_cfg).is_null()) && (((((*((*(sap_ctx)).acs_cfg)).master_ch_list_updated) as i32)) != 0)) {
                wlansap_get_valid_freq((*(mac)).psoc, sap_ctx, (((&raw mut (freq))) as *mut u32));
                if (!((freq) != 0)) {
                    return (0 as u32);
                }
                restart_freq = freq;
                __qdf_trace_noop((((57 as i32)) as u32), ((b"restart SAP on freq %d\0".as_ptr()) as *const u8), restart_freq);
                (*(csa_reason)) = (((9 as i32)) as u32);
            } else {
                if (((((wlan_reg_is_disable_in_secondary_list_for_freq((*(mac)).pdev, (*(sap_ctx)).chan_freq)) as i32)) != 0) && ((!(utils_dfs_is_freq_in_nol((*(mac)).pdev, (*(sap_ctx)).chan_freq))))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"channel is disabled\0".as_ptr()) as *const u8));
                    (*(csa_reason)) = (((11 as i32)) as u32);
                    return wlansap_get_safe_channel_from_pcl_and_acs_range(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                } else {
                    if wlan_reg_is_passive_for_freq((*(mac)).pdev, (*(sap_ctx)).chan_freq) {
                        (*(sap_ctx)).chan_freq_before_switch_band = (*(sap_ctx)).chan_freq;
                        (*(sap_ctx)).chan_width_before_switch_band = ((*(sap_ctx)).ch_params).ch_width;
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"Save chan info before switch: %d, width: %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((*(sap_ctx)).ch_params).ch_width);
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"channel is passive\0".as_ptr()) as *const u8));
                        (*(csa_reason)) = (((12 as i32)) as u32);
                        return wlansap_get_safe_channel_from_pcl_for_sap(sap_ctx);
                    } else {
                        if (!(policy_mgr_is_sap_freq_allowed((*(mac)).psoc, wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev), (*(sap_ctx)).chan_freq))) {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"channel is unsafe\0".as_ptr()) as *const u8));
                            (*(csa_reason)) = (((6 as i32)) as u32);
                            return wlansap_get_safe_channel_from_pcl_and_acs_range(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                        } else {
                            if ((((sap_band) == ((((2 as i32)) as u32)))) && ((((wlan_reg_get_keep_6ghz_sta_cli_connection((*(mac)).pdev)) as i32)) != 0)) {
                                (ch_params).ch_width = ((*(sap_ctx)).ch_params).ch_width;
                                wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, (*(sap_ctx)).chan_freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
                                if ((((*(sap_ctx)).ch_params).ch_width) != ((ch_params).ch_width)) {
                                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Bonded 6GHz channels are disabled\0".as_ptr()) as *const u8));
                                    (*(csa_reason)) = (((9 as i32)) as u32);
                                    return wlansap_get_safe_channel_from_pcl_and_acs_range(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                                } else {
                                    __qdf_trace_noop((((57 as i32)) as u32), ((b"No need switch SAP/Go channel\0".as_ptr()) as *const u8));
                                    return (*(sap_ctx)).chan_freq;
                                }
                            } else {
                                __qdf_trace_noop((((57 as i32)) as u32), ((b"No need switch SAP/Go channel\0".as_ptr()) as *const u8));
                                return (*(sap_ctx)).chan_freq;
                            }
                        }
                    }
                }
            }
        }
    }
    cc_mode = (*(sap_ctx)).cc_switch_mode;
    phy_mode = (*(sap_ctx)).phyMode;
    vdev_id = wlan_vdev_get_id((*(sap_ctx)).vdev);
    intf_ch_freq = sme_check_concurrent_channel_overlap(MAC_HANDLE(mac), ((restart_freq) as u16), phy_mode, cc_mode, vdev_id);
    if (intf_ch_freq) != 0 {
        restart_freq = ((intf_ch_freq) as u32);
    }
    if ((restart_freq) == ((*(sap_ctx)).chan_freq)) {
        restart_freq = (0 as u32);
        (*(csa_reason)) = (0 as u32);
    }
    if (restart_freq) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev: %d, CSA target freq: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), restart_freq);
    }
    return restart_freq;
}

// source line 4340
#[inline(always)]
unsafe extern "C" fn wlansap_ch_in_avoid_ranges(mut ch_freq: u32, mut ch_avoid_ranges: *mut pld_ch_avoid_ind_type) -> bool {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ch_avoid_ranges)).ch_avoid_range_cnt))) { break '__kf_loop_1; }
            if ((((ch_freq) >= (((*((((&raw mut (*(ch_avoid_ranges)).avoid_freq_range)) as *mut pld_ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq))) && (((ch_freq) <= (((*((((&raw mut (*(ch_avoid_ranges)).avoid_freq_range)) as *mut pld_ch_avoid_freq_type)).wrapping_offset((i) as isize))).end_freq)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_filter_vendor_unsafe_ch_freq(mut sap_context: *mut sap_context, mut sap_config: *mut sap_config) -> bool {
    let mut ch_avoid_ranges: pld_ch_avoid_ind_type = core::mem::zeroed::<pld_ch_avoid_ind_type>();
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"wlansap_filter_vendor_unsafe_ch_freq\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut count: u32 = 0 as u32;
    if (!(!(qdf_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        return ((0 as i32)) != 0;
    }
    count = policy_mgr_get_sap_mode_count((*(mac)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if ((count) != (policy_mgr_get_connection_count((*(mac)).psoc))) {
        return ((0 as i32)) != 0;
    }
    (ch_avoid_ranges).ch_avoid_range_cnt = (0 as u32);
    ret = pld_get_wlan_unsafe_channel_sap((*(qdf_ctx)).dev, (((&raw mut (ch_avoid_ranges))) as *mut pld_ch_avoid_ind_type));
    if (ret) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"failed to get vendor unsafe ch range, ret %d\0".as_ptr()) as *const u8), ret);
        return ((0 as i32)) != 0;
    }
    if (!(((ch_avoid_ranges).ch_avoid_range_cnt) != 0)) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((ch_avoid_ranges).ch_avoid_range_cnt))) { break '__kf_loop_1; }
            __qdf_trace_noop((((57 as i32)) as u32), ((b"vendor unsafe range[%d] %d %d\0".as_ptr()) as *const u8), i, ((*((((&raw mut (ch_avoid_ranges).avoid_freq_range)) as *mut pld_ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq, ((*((((&raw mut (ch_avoid_ranges).avoid_freq_range)) as *mut pld_ch_avoid_freq_type)).wrapping_offset((i) as isize))).end_freq);
        }
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(sap_config)).acs_cfg).ch_list_count) as u32)))) { break '__kf_loop_2; }
            if (!(wlansap_ch_in_avoid_ranges((*(((*(sap_config)).acs_cfg).freq_list).wrapping_offset((i) as isize)), (((&raw mut (ch_avoid_ranges))) as *mut pld_ch_avoid_ind_type)))) {
                (*(((*(sap_config)).acs_cfg).freq_list).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(((*(sap_config)).acs_cfg).freq_list).wrapping_offset((i) as isize));
            }
        }
    }
    ((*(sap_config)).acs_cfg).ch_list_count = ((j) as u8);
    return ((1 as i32)) != 0;
}

// source line 4403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_dcs_set_vdev_wlan_interference_mitigation(mut sap_context: *mut sap_context, mut wlan_interference_mitigation_enable: bool) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context pointer\0".as_ptr()) as *const u8), ((b"wlansap_dcs_set_vdev_wlan_interference_mitigation\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_dcs_set_vdev_wlan_interference_mitigation\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*((((&raw mut (((*(mac)).sap).dcs_info).wlan_interference_mitigation_enable)) as *mut bool)).wrapping_offset((sap_context::__fld_get_sessionId(((sap_context) as *const sap_context))) as isize)) = wlan_interference_mitigation_enable;
    return (0 as u32);
}

// source line 4427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_dcs_set_wlan_interference_mitigation_on_band(mut sap_context: *mut sap_context, mut sap_cfg: *mut sap_config) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wlan_interference_mitigation_enable: bool = ((0 as i32)) != 0;
    if (!(wlan_reg_is_24ghz_ch_freq(((*(sap_cfg)).acs_cfg).pri_ch_freq))) {
        wlan_interference_mitigation_enable = ((1 as i32)) != 0;
    }
    status = wlansap_dcs_set_vdev_wlan_interference_mitigation(sap_context, wlan_interference_mitigation_enable);
    return status;
}

// source line 4443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_dcs_set_vdev_starting(mut sap_context: *mut sap_context, mut vdev_starting: bool) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context pointer\0".as_ptr()) as *const u8), ((b"wlansap_dcs_set_vdev_starting\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_dcs_set_vdev_starting\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*((((&raw mut (((*(mac)).sap).dcs_info).is_vdev_starting)) as *mut bool)).wrapping_offset((sap_context::__fld_get_sessionId(((sap_context) as *const sap_context))) as isize)) = vdev_starting;
    return (0 as u32);
}

// source line 4465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_dcs_is_wlan_interference_mitigation_enabled(mut sap_context: *mut sap_context) -> bool {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context pointer\0".as_ptr()) as *const u8), ((b"wlansap_dcs_is_wlan_interference_mitigation_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_dcs_is_wlan_interference_mitigation_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*((((&raw mut (((*(mac)).sap).dcs_info).wlan_interference_mitigation_enable)) as *mut bool)).wrapping_offset((sap_context::__fld_get_sessionId(((sap_context) as *const sap_context))) as isize));
}

// source line 4485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_dcs_get_freq(mut sap_context: *mut sap_context) -> u32 {
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context pointer\0".as_ptr()) as *const u8), ((b"wlansap_dcs_get_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(sap_context)).dcs_ch_freq;
}

// source line 4496
unsafe extern "C" fn wlansap_update_current_freq_cu(mut mac_ctx: *mut mac_context, mut vdev_id: u8, mut ch_freq: u32) {
    let mut cu: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    cu = wlan_ll_sap_get_cu_for_freq((*(mac_ctx)).pdev, ch_freq);
    status = wlan_ll_sap_set_cur_freq_unused_cu((*(mac_ctx)).psoc, vdev_id, cu);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"failed to update freq %d cu\0".as_ptr()) as *const u8), ch_freq);
    }
}

// source line 4510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_set_acs_ch_freq(mut mac_ctx: *mut mac_context, mut sap_context: *mut sap_context, mut ch_freq: u32) {
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap_debug\0".as_ptr()) as *const u8), ((b"wlansap_set_acs_ch_freq\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(sap_context)).fsm_state) == ((((2 as i32)) as u32))) {
        (*(sap_context)).dcs_ch_freq = ch_freq;
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Selecting DCS freq %d\0".as_ptr()) as *const u8), (*(sap_context)).dcs_ch_freq);
    } else {
        (*(sap_context)).chan_freq = ch_freq;
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Selecting ACS freq %d\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq);
    }
    if (((ch_freq) != 0) && ((((policy_mgr_is_vdev_ll_lt_sap((*(mac_ctx)).psoc, (((*(sap_context)).vdev_id) as u32))) as i32)) != 0)) {
        wlansap_update_current_freq_cu(mac_ctx, (*(sap_context)).vdev_id, ch_freq);
    }
}

// source line 4549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_phymode_is_eht(mut phymode: u32) -> bool {
    return ((((phymode) == ((((8192 as i32)) as u32)))) || (((phymode) == ((((16384 as i32)) as u32)))));
}

// source line 4555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_acs_is_puncture_applicable(mut acs_cfg: *mut sap_acs_cfg) -> bool {
    let mut is_eht_bw_80: bool = ((0 as i32)) != 0;
    if (!(!(acs_cfg).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"sap_acs_is_puncture_applicable\0".as_ptr()) as *const u8));
        return is_eht_bw_80;
    }
    match (((((*(acs_cfg)).ch_width) as i32)) as i128) {
        2 | 4 | 3 | 7 => '__kf_sw_1: {
            is_eht_bw_80 = (*(acs_cfg)).is_eht_enabled;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return is_eht_bw_80;
}

// source line 4578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_acs_set_puncture_support(mut sap_ctx: *mut sap_context, mut ch_params: *mut ch_params) {
    if (((!(!(sap_ctx).is_null()))) || ((!(!(ch_params).is_null())))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"sap_acs_set_puncture_support\0".as_ptr()) as *const u8));
        return;
    }
    if sap_acs_is_puncture_applicable((*(sap_ctx)).acs_cfg) {
        (*(ch_params)).is_create_punc_bitmap = ((1 as i32)) != 0;
    }
}

// source line 4591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_update_ll_lt_sap_acs_result(mut sap_ctx: *mut sap_context, mut last_acs_freq: u32) {
    let mut mac: *mut mac_context = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_update_ll_lt_sap_acs_result\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap context\0".as_ptr()) as *const u8), ((b"wlansap_update_ll_lt_sap_acs_result\0".as_ptr()) as *const u8));
        return;
    }
    wlansap_set_acs_ch_freq(mac, sap_ctx, last_acs_freq);
    (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = last_acs_freq;
    (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (0 as u32);
}

// source line 4612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_sort_channel_list(mut vdev_id: u8, mut list: *mut qdf_list_s, mut ch_info: *mut sap_sel_ch_info) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = 0 as u32;
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_sort_channel_list\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = sap_sort_channel_list(mac_ctx, vdev_id, list, ch_info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to sort sap channel list\0".as_ptr()) as *const u8), ((b"wlansap_sort_channel_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_free_chan_info(mut ch_param: *mut sap_sel_ch_info) {
    sap_chan_sel_exit(ch_param);
}

// source line 4640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_get_user_config_acs_ch_list(mut vdev_id: u8, mut filter: *mut scan_filter) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut ch_count: u8 = (0 as u8);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"wlansap_get_user_config_acs_ch_list\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        return (((4 as i32)) as u32);
    }
    sap_ctx = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((vdev_id) as isize))).sap_context) as *mut sap_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d sap_ctx is NULL\0".as_ptr()) as *const u8), ((b"wlansap_get_user_config_acs_ch_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((29 as i32)) as u32);
    }
    if (!(!((*(sap_ctx)).acs_cfg).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d acs_cfg is NULL\0".as_ptr()) as *const u8), ((b"wlansap_get_user_config_acs_ch_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((29 as i32)) as u32);
    }
    ch_count = (*((*(sap_ctx)).acs_cfg)).master_ch_list_count;
    if (((!((ch_count) != 0))) || (((((ch_count) as i32)) > ((102 as i32))))) {
        return (((4 as i32)) as u32);
    }
    (*(filter)).num_of_channels = ((ch_count) as u16);
    qdf_mem_copy((((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)) as *mut core::ffi::c_void), (((*((*(sap_ctx)).acs_cfg)).master_freq_list) as *const core::ffi::c_void), (((((((*(filter)).num_of_channels) as u64)).wrapping_mul((4u64)))) as u32));
    return (0 as u32);
}

