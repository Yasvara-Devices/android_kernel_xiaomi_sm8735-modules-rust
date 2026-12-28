// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 170
unsafe extern "C" fn mlo_wsi_link_info_init(mut mlo_mgr: *mut mlo_mgr_context) {
}

// source line 174
unsafe extern "C" fn mlo_wsi_link_info_deinit(mut mlo_mgr: *mut mlo_mgr_context) {
}

// source line 179
unsafe extern "C" fn mlo_global_ctx_deinit() {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        return;
    }
    if qdf_list_empty((((&raw mut (*(mlo_mgr_ctx)).ml_dev_list)) as *mut qdf_list_s)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ML dev list is not empty\0".as_ptr()) as *const u8));
    }
    mlo_wsi_link_info_deinit(mlo_mgr_ctx);
    mlo_setup_deinit();
    mlo_msgq_free();
    ml_peerid_lock_destroy(mlo_mgr_ctx);
    ml_link_lock_destroy(mlo_mgr_ctx);
    ml_aid_lock_destroy(mlo_mgr_ctx);
    qdf_list_destroy((((&raw mut (*(mlo_mgr_ctx)).ml_dev_list)) as *mut qdf_list_s));
    __qdf_mem_free(((mlo_mgr_ctx) as *mut core::ffi::c_void));
    wlan_objmgr_set_mlo_ctx((core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mgr_context));
}

// source line 203
unsafe extern "C" fn mlo_global_ctx_init() {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mgr_context);
    if !(wlan_objmgr_get_mlo_ctx()).is_null() {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Global object is already created\0".as_ptr()) as *const u8), ((b"mlo_global_ctx_init\0".as_ptr()) as *const u8));
        return;
    }
    mlo_mgr_ctx = ((__qdf_mem_malloc((1192u64), ((b"mlo_global_ctx_init\0".as_ptr()) as *const u8), (((215 as i32)) as u32))) as *mut mlo_mgr_context);
    if (!(!(mlo_mgr_ctx).is_null())) {
        return;
    }
    wlan_objmgr_set_mlo_ctx(mlo_mgr_ctx);
    qdf_list_create((((&raw mut (*(mlo_mgr_ctx)).ml_dev_list)) as *mut qdf_list_s), (((3 as i32)) as u32));
    (*(mlo_mgr_ctx)).max_mlo_peer_id = (((1024 as i32)) as u16);
    (*(mlo_mgr_ctx)).last_mlo_peer_id = (0 as u16);
    ml_peerid_lock_create(mlo_mgr_ctx);
    ml_link_lock_create(mlo_mgr_ctx);
    ml_aid_lock_create(mlo_mgr_ctx);
    (*(mlo_mgr_ctx)).mlo_is_force_primary_umac = ((0 as i32)) != 0;
    (*(mlo_mgr_ctx)).force_non_assoc_prim_umac = ((0 as i32)) != 0;
    mlo_msgq_init();
    mlo_wsi_link_info_init(mlo_mgr_ctx);
}

// source line 249
unsafe extern "C" fn wlan_mlo_check_psoc_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((1 as i32)) != 0;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_psoc_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(wlan_mlo_check_psoc_capable(psoc))) {
        return (0 as u32);
    }
    mlo_tx_ops = target_if_mlo_get_tx_ops(psoc);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_psoc_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(mlo_tx_ops)).register_events).is_some())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_events function is null!\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_psoc_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(mlo_tx_ops)).register_events).unwrap_unchecked())(psoc);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_psoc_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_tx_ops = target_if_mlo_get_tx_ops(psoc);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_psoc_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(mlo_tx_ops)).unregister_events).is_some())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister_events function is null!\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_psoc_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(mlo_tx_ops)).unregister_events).unwrap_unchecked())(psoc);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_register_link_switch_notifier(mut comp_id: u32, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_link_switch_req, u32) -> u32>) -> u32 {
    let mut g_mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(g_mlo_mgr_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global mlo mgr not initialized\0".as_ptr()) as *const u8), ((b"mlo_mgr_register_link_switch_notifier\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((!((cb).is_some()))) || (((comp_id) >= ((((54 as i32)) as u32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid component\0".as_ptr()) as *const u8), ((b"mlo_mgr_register_link_switch_notifier\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((comp_id) as isize))).in_use {
        return (((6 as i32)) as u32);
    }
    ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((comp_id) as isize))).in_use = ((1 as i32)) != 0;
    ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((comp_id) as isize))).cb = cb;
    return (0 as u32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_unregister_link_switch_notifier(mut comp_id: u32) -> u32 {
    let mut g_mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(g_mlo_mgr_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global mlo mgr not initialized\0".as_ptr()) as *const u8), ((b"mlo_mgr_unregister_link_switch_notifier\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((comp_id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid component\0".as_ptr()) as *const u8), ((b"mlo_mgr_unregister_link_switch_notifier\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((4 as i32)) as u32);
    }
    if (!(((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((comp_id) as isize))).in_use)) {
        return (((4 as i32)) as u32);
    }
    ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((comp_id) as isize))).in_use = ((0 as i32)) != 0;
    ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((comp_id) as isize))).cb = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_link_switch_req, u32) -> u32>::None);
    return (0 as u32);
}

// source line 354
unsafe extern "C" fn mlo_mgr_init_link_switch_notifier() -> u32 {
    let mut i: i32 = 0 as i32;
    let mut g_mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(g_mlo_mgr_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((i) as isize))).in_use = ((0 as i32)) != 0;
            ((*((((&raw mut (*(g_mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((i) as isize))).cb = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_link_switch_req, u32) -> u32>::None);
        }
    }
    return (0 as u32);
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_init() -> u32 {
    let mut status: u32 = 0 as u32;
    mlo_global_ctx_init();
    status = wlan_objmgr_register_vdev_create_handler((((40 as i32)) as u32), Some(wlan_mlo_mgr_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_register_vdev_destroy_handler((((40 as i32)) as u32), Some(wlan_mlo_mgr_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Failed to register VDEV destroy handler\0".as_ptr()) as *const u8));
        wlan_objmgr_unregister_vdev_create_handler((((40 as i32)) as u32), Some(wlan_mlo_mgr_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        return status;
    }
    status = mlo_mgr_init_link_switch_notifier();
    if (((0 as u32)) == (status)) {
        status = mlo_mgr_register_link_switch_notifier((((40 as i32)) as u32), Some(mlo_mgr_link_switch_notification));
        return status;
    }
    if ((status) == ((((11 as i32)) as u32))) {
        status = (0 as u32);
    }
    return status;
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO global object is not allocated\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_mlo_mgr_unregister_link_switch_notifier((((40 as i32)) as u32));
    mlo_global_ctx_deinit();
    status = wlan_objmgr_unregister_vdev_create_handler((((40 as i32)) as u32), Some(wlan_mlo_mgr_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((40 as i32)) as u32), Some(wlan_mlo_mgr_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev delete handler\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_deinit\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_list_peek_head(mut ml_list: *mut qdf_list_s) -> *mut wlan_mlo_dev_context {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if ((qdf_list_peek_front(ml_list, (((&raw mut (ml_node))) as *mut *mut list_head))) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    }
    mld_ctx = { {
}
(((((((ml_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_mlo_dev_context) };
    return mld_ctx;
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_next_mld_ctx(mut ml_list: *mut qdf_list_s, mut mld_cur: *mut wlan_mlo_dev_context) -> *mut wlan_mlo_dev_context {
    let mut mld_next: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut node: *mut list_head = (((&raw mut (*(mld_cur)).node)) as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(node).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    }
    if ((qdf_list_peek_next(ml_list, node, (((&raw mut (next_node))) as *mut *mut list_head))) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    }
    mld_next = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_mlo_dev_context) };
    return mld_next;
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_sta_mld_ctx_count() -> u8 {
    let mut mld_cur: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mld_next: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut count: u8 = (0 as u8);
    if (!(!(mlo_mgr_ctx).is_null())) {
        return count;
    }
    ml_link_lock_acquire(mlo_mgr_ctx);
    ml_list = (((&raw mut (*(mlo_mgr_ctx)).ml_dev_list)) as *mut qdf_list_s);
    mld_cur = wlan_mlo_list_peek_head(ml_list);
    '__kf_loop_1: while !(mld_cur).is_null() {
        if !((*(mld_cur)).sta_ctx).is_null() {
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        mld_next = wlan_mlo_get_next_mld_ctx(ml_list, mld_cur);
        mld_cur = mld_next;
    }
    ml_link_lock_release(mlo_mgr_ctx);
    return count;
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_mld_ctx_by_mldaddr(mut mldaddr: *mut qdf_mac_addr) -> *mut wlan_mlo_dev_context {
    let mut mld_cur: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mld_next: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    }
    ml_link_lock_acquire(mlo_mgr_ctx);
    ml_list = (((&raw mut (*(mlo_mgr_ctx)).ml_dev_list)) as *mut qdf_list_s);
    mld_cur = wlan_mlo_list_peek_head(ml_list);
    '__kf_loop_1: while !(mld_cur).is_null() {
        if (((0 as i32)) == (qdf_mem_cmp((((((&raw mut (*(mld_cur)).mld_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((mldaddr) as *const core::ffi::c_void), (((6 as i32)) as u64)))) {
            ml_link_lock_release(mlo_mgr_ctx);
            return mld_cur;
        }
        mld_next = wlan_mlo_get_next_mld_ctx(ml_list, mld_cur);
        mld_cur = mld_next;
    }
    ml_link_lock_release(mlo_mgr_ctx);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_is_mld_ctx_exist(mut mldaddr: *mut qdf_mac_addr) -> bool {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    mld_ctx = wlan_mlo_get_mld_ctx_by_mldaddr(mldaddr);
    if !(mld_ctx).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_ml_peer_exist_on_diff_ml_ctx(mut peer_addr: *mut u8, mut peer_vdev_id: *mut u8) -> bool {
    let mut ml_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut idx: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut mld_cur: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mld_next: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret_status: bool = false;
    let mut same_ml_ctx: bool = false;
    let mut g_mlo_ctx: *mut mlo_mgr_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mgr_context);
    '__lbl_g_ml_ref: {
        '__lbl_check_same_ml_ctx: {
            ret_status = ((0 as i32)) != 0;
            same_ml_ctx = ((0 as i32)) != 0;
            g_mlo_ctx = wlan_objmgr_get_mlo_ctx();
            if (((((!(!(g_mlo_ctx).is_null()))) || ((!(!(peer_addr).is_null()))))) || ((((qdf_is_macaddr_zero(((((peer_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                return ret_status;
            }
            ml_link_lock_acquire(g_mlo_ctx);
            ml_list = (((&raw mut (*(g_mlo_ctx)).ml_dev_list)) as *mut qdf_list_s);
            if (!((qdf_list_size(ml_list)) != 0)) {
                break '__lbl_g_ml_ref;
            }
            mld_cur = wlan_mlo_list_peek_head(ml_list);
            '__kf_loop_1: while !(mld_cur).is_null() {
                mlo_dev_lock_acquire(mld_cur);
                if qdf_is_macaddr_equal((((((&raw mut (*(mld_cur)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((peer_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    if !(peer_vdev_id).is_null() {
                        count = (((2 as u64)) as u32);
                        {
                            idx = (0 as u32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                                if !(((idx) < (count))) { break '__kf_loop_2; }
                                vdev = (*((((&raw mut (*(mld_cur)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize));
                                if (!(!(vdev).is_null())) {
                                    continue '__kf_loop_2;
                                }
                                if (((((*(peer_vdev_id))) as i32)) == (((wlan_vdev_get_id(vdev)) as i32))) {
                                    same_ml_ctx = ((1 as i32)) != 0;
                                    break '__kf_loop_2;
                                }
                            }
                        }
                    }
                    mlo_dev_lock_release(mld_cur);
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d exists with mac %pM\0".as_ptr()) as *const u8), ((b"mlo_mgr_ml_peer_exist_on_diff_ml_ctx\0".as_ptr()) as *const u8), (((*(mld_cur)).mld_id) as i32), peer_addr);
                    ret_status = ((1 as i32)) != 0;
                    break '__lbl_check_same_ml_ctx;
                }
                mlo_peer_list = (((&raw mut (*(mld_cur)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
                ml_peerlist_lock_acquire(mlo_peer_list);
                if !(mlo_get_mlpeer(mld_cur, ((((peer_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))).is_null() {
                    if !(peer_vdev_id).is_null() {
                        count = (((2 as u64)) as u32);
                        {
                            idx = (0 as u32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                                if !(((idx) < (count))) { break '__kf_loop_3; }
                                vdev = (*((((&raw mut (*(mld_cur)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize));
                                if (!(!(vdev).is_null())) {
                                    continue '__kf_loop_3;
                                }
                                if (((((*(peer_vdev_id))) as i32)) == (((wlan_vdev_get_id(vdev)) as i32))) {
                                    same_ml_ctx = ((1 as i32)) != 0;
                                    break '__kf_loop_3;
                                }
                            }
                        }
                    }
                    ml_peerlist_lock_release(mlo_peer_list);
                    mlo_dev_lock_release(mld_cur);
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD ID %d ML Peer exists with mac %pM\0".as_ptr()) as *const u8), ((b"mlo_mgr_ml_peer_exist_on_diff_ml_ctx\0".as_ptr()) as *const u8), (((*(mld_cur)).mld_id) as i32), peer_addr);
                    ret_status = ((1 as i32)) != 0;
                    break '__lbl_check_same_ml_ctx;
                }
                ml_peerlist_lock_release(mlo_peer_list);
                mld_next = wlan_mlo_get_next_mld_ctx(ml_list, mld_cur);
                mlo_dev_lock_release(mld_cur);
                mld_cur = mld_next;
            }
        } // label: check_same_ml_ctx
        if same_ml_ctx {
            ret_status = ((0 as i32)) != 0;
        }
    } // label: g_ml_ref
    ml_link_lock_release(g_mlo_ctx);
    return ret_status;
    false
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_update_action_frame_from_user(mut vdev: *mut wlan_objmgr_vdev, mut frame: *mut u8, mut frame_len: u32) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut da: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sa: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(wlan_vdev_mlme_is_mlo_vdev(vdev)))) || (((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))))) {
        return;
    }
    if ((frame_len) <= ((((25 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Not a valid Action frame len: %d\0".as_ptr()) as *const u8), frame_len);
        return;
    }
    if (((((*(frame).wrapping_offset(((24 as i32)) as isize))) as i32)) == ((4 as i32))) {
        return;
    }
    da = (frame).wrapping_offset(((4 as i32)) as isize);
    sa = (frame).wrapping_offset(((10 as i32)) as isize);
    bssid = (frame).wrapping_offset(((16 as i32)) as isize);
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Peer not found\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Change MLD addr to link addr for non-Public action frame\0".as_ptr()) as *const u8));
    qdf_ether_addr_copy(((da) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void));
    qdf_ether_addr_copy(((sa) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void));
    qdf_ether_addr_copy(((bssid) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void));
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
}

// source line 763
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_update_action_frame_to_user(mut vdev: *mut wlan_objmgr_vdev, mut frame: *mut u8, mut frame_len: u32) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut da: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sa: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(wlan_vdev_mlme_is_mlo_vdev(vdev)))) || (((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))))) {
        return;
    }
    if ((frame_len) <= ((((25 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Not a valid Action frame len: %d\0".as_ptr()) as *const u8), frame_len);
        return;
    }
    if (((((*(frame).wrapping_offset(((24 as i32)) as isize))) as i32)) == ((4 as i32))) {
        return;
    }
    da = (frame).wrapping_offset(((4 as i32)) as isize);
    sa = (frame).wrapping_offset(((10 as i32)) as isize);
    bssid = (frame).wrapping_offset(((16 as i32)) as isize);
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Peer not found\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Change link addr to MLD addr for non-Public action frame\0".as_ptr()) as *const u8));
    qdf_ether_addr_copy(((da) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_mldaddr(vdev)) as *const core::ffi::c_void));
    qdf_ether_addr_copy(((sa) as *mut core::ffi::c_void), ((wlan_peer_mlme_get_mldaddr(peer)) as *const core::ffi::c_void));
    qdf_ether_addr_copy(((bssid) as *mut core::ffi::c_void), ((wlan_peer_mlme_get_mldaddr(peer)) as *const core::ffi::c_void));
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
}

// source line 812
unsafe extern "C" fn mlo_ap_ctx_deinit(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    wlan_mlo_vdev_aid_mgr_deinit(ml_dev);
    mlo_ap_lock_destroy((*(ml_dev)).ap_ctx);
    __qdf_mem_free((((*(ml_dev)).ap_ctx) as *mut core::ffi::c_void));
    (*(ml_dev)).ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ap);
    return (0 as u32);
}

// source line 822
unsafe extern "C" fn mlo_ap_ctx_init(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    let mut ap_ctx: *mut wlan_mlo_ap = ((__qdf_mem_malloc((184u64), ((b"mlo_ap_ctx_init\0".as_ptr()) as *const u8), (((826 as i32)) as u32))) as *mut wlan_mlo_ap);
    if (!(!(ap_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO AP ctx alloc failure\0".as_ptr()) as *const u8), ((b"mlo_ap_ctx_init\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(ml_dev)).ap_ctx = ap_ctx;
    mlo_ap_lock_create((*(ml_dev)).ap_ctx);
    if ((wlan_mlo_vdev_aid_mgr_init(ml_dev)) != ((0 as u32))) {
        mlo_ap_ctx_deinit(ml_dev);
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 905
#[inline(always)]
unsafe extern "C" fn mlo_dev_config_check(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((wlan_mlo_check_valid_config(ml_dev, wlan_vdev_get_pdev(vdev), opmode)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 918
#[inline(always)]
unsafe extern "C" fn wlan_mlo_pdev_check(mut ref_pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return (0 as u32);
}

// source line 925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_check_valid_config(mut ml_dev: *mut wlan_mlo_dev_context, mut pdev: *mut wlan_objmgr_pdev, mut opmode: u32) -> u32 {
    let mut id: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(ml_dev).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlo_dev_lock_acquire(ml_dev);
    '__kf_loop_1: while ((id) < ((((2 as i32)) as u32))) {
        vdev = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize));
        if !(vdev).is_null() {
            if (wlan_mlo_pdev_check(pdev, vdev)) != 0 {
                mlo_dev_lock_release(ml_dev);
                return (((16 as i32)) as u32);
            }
            if ((wlan_vdev_mlme_get_opmode(vdev)) != (opmode)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid opmode %d type found expected %d, investigate config\0".as_ptr()) as *const u8), ((b"wlan_mlo_check_valid_config\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_opmode(vdev), opmode);
                mlo_dev_lock_release(ml_dev);
                return (((16 as i32)) as u32);
            }
        }
        { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
    }
    mlo_dev_lock_release(ml_dev);
    return (0 as u32);
}

// source line 962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_t2lm_reset_established_and_upcoming_mapping(mut ml_dev: *mut wlan_mlo_dev_context) {
    let mut t2lm: *mut wlan_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_info);
    qdf_mem_zero((((((&raw mut ((*(ml_dev)).t2lm_ctx).established_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
    t2lm = (((&raw mut (((*(ml_dev)).t2lm_ctx).established_t2lm).t2lm)) as *mut wlan_t2lm_info);
    (*(t2lm)).direction = (((2 as i32)) as u32);
    (*(t2lm)).default_link_mapping = ((1 as i32)) != 0;
    qdf_mem_zero((((((&raw mut ((*(ml_dev)).t2lm_ctx).upcoming_t2lm)) as *mut wlan_mlo_t2lm_ie)) as *mut core::ffi::c_void), (((56u64)) as u32));
}

// source line 988
#[inline(always)]
unsafe extern "C" fn mlo_t2lm_ctx_init(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev) {
    let mut t2lm: *mut wlan_t2lm_info = (((&raw mut (((*(ml_dev)).t2lm_ctx).established_t2lm).t2lm)) as *mut wlan_t2lm_info);
    qdf_mem_zero((((((&raw mut (*(ml_dev)).t2lm_ctx)) as *mut wlan_t2lm_context)) as *mut core::ffi::c_void), (((816u64)) as u32));
    (*(t2lm)).direction = (((2 as i32)) as u32);
    (*(t2lm)).default_link_mapping = ((1 as i32)) != 0;
    (*(t2lm)).link_mapping_size = ((0 as i32)) != 0;
    ((*(ml_dev)).t2lm_ctx).mlo_dev_ctx = ml_dev;
    (((*(ml_dev)).t2lm_ctx).t2lm_timer).t2lm_ctx = (((&raw mut (*(ml_dev)).t2lm_ctx)) as *mut wlan_t2lm_context);
    wlan_mlo_t2lm_timer_init(vdev);
    wlan_mlo_t2lm_register_link_update_notify_handler(ml_dev);
}

// source line 1015
#[inline(always)]
unsafe extern "C" fn mlo_epcs_ctx_init(mut ml_dev: *mut wlan_mlo_dev_context) {
    let mut epcs_ctx: *mut wlan_epcs_context = (((&raw mut (*(ml_dev)).epcs_ctx)) as *mut wlan_epcs_context);
    qdf_mem_zero(((epcs_ctx) as *mut core::ffi::c_void), (((264u64)) as u32));
    epcs_dev_lock_create(epcs_ctx);
}

// source line 1043
#[inline(always)]
unsafe extern "C" fn mlo_ptqm_migration_init(mut ml_dev: *mut wlan_mlo_dev_context) {
}

// source line 1117
unsafe extern "C" fn mlo_add_to_bridge_vdev_list(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return (0 as u32);
}

// source line 1123
unsafe extern "C" fn mld_delete_from_bridge_vdev_list(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return (0 as u32);
}

// source line 1129
unsafe extern "C" fn mlo_dev_ctx_init(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut status: u32 = (0 as u32);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut g_mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut id: u8 = (0 as u8);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if wlan_vdev_mlme_is_mlo_bridge_vdev(vdev) {
        status = mlo_add_to_bridge_vdev_list(vdev);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init bridge vap ctx\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8));
        }
        return status;
    }
    mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    ml_dev = wlan_mlo_get_mld_ctx_by_mldaddr(mld_addr);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if !(ml_dev).is_null() {
        if ((mlo_dev_config_check(ml_dev, vdev)) != ((0 as u32))) {
            return (((16 as i32)) as u32);
        }
        mlo_dev_lock_acquire(ml_dev);
        '__kf_loop_1: while ((((id) as i32)) < ((2 as i32))) {
            if !((*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize))).is_null() {
                { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize)) = vdev;
            { let __lp = ((&raw mut (*(ml_dev)).wlan_vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(vdev)).mlo_dev_ctx = ml_dev;
            if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
                wlan_mlo_vdev_alloc_aid_mgr(ml_dev, vdev);
            }
            break '__kf_loop_1;
        }
        mlo_dev_lock_release(ml_dev);
        return (0 as u32);
    }
    if ((qdf_list_size((((&raw mut (*(g_mlo_ctx)).ml_dev_list)) as *mut qdf_list_s))) >= ((((3 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No more MLD allowed\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    ml_dev = ((__qdf_mem_malloc((3264u64), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8), (((1187 as i32)) as u32))) as *mut wlan_mlo_dev_context);
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for ML dev\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    qdf_copy_macaddr((((&raw mut (*(ml_dev)).mld_addr)) as *mut qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr));
    (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset(((0 as i32)) as isize)) = vdev;
    { let __lp = ((&raw mut (*(ml_dev)).wlan_vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(vdev)).mlo_dev_ctx = ml_dev;
    mlo_dev_lock_create(ml_dev);
    tsf_recalculation_lock_create(ml_dev);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        (*(ml_dev)).sta_ctx = ((__qdf_mem_malloc((1392u64), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8), (((1201 as i32)) as u32))) as *mut wlan_mlo_sta);
        if (!(!((*(ml_dev)).sta_ctx).is_null())) {
            tsf_recalculation_lock_destroy(ml_dev);
            mlo_dev_lock_destroy(ml_dev);
            __qdf_mem_free(((ml_dev) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        wlan_minidump_log((((*(ml_dev)).sta_ctx) as *mut core::ffi::c_void), (1392u64), ((psoc) as *mut core::ffi::c_void), (((6 as i32)) as u32), ((b"wlan_mlo_sta\0".as_ptr()) as *const u8));
        copied_conn_req_lock_create((*(ml_dev)).sta_ctx);
        mlo_sta_reset_requested_emlsr_mode(ml_dev);
    } else {
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
            if ((mlo_ap_ctx_init(ml_dev)) != ((0 as u32))) {
                tsf_recalculation_lock_destroy(ml_dev);
                mlo_dev_lock_destroy(ml_dev);
                __qdf_mem_free(((ml_dev) as *mut core::ffi::c_void));
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for ap ctx\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8));
                return (((2 as i32)) as u32);
            }
            wlan_minidump_log((((*(ml_dev)).ap_ctx) as *mut core::ffi::c_void), (184u64), ((psoc) as *mut core::ffi::c_void), (((5 as i32)) as u32), ((b"wlan_mlo_ap\0".as_ptr()) as *const u8));
        }
    }
    if ((cdp_mlo_dev_ctxt_create(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), ((mld_addr) as *mut u8))) != ((0 as u32))) {
        tsf_recalculation_lock_destroy(ml_dev);
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
            wlan_minidump_remove((((*(ml_dev)).sta_ctx) as *mut core::ffi::c_void), (1392u64), ((psoc) as *mut core::ffi::c_void), (((6 as i32)) as u32), ((b"wlan_mlo_sta\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(ml_dev)).sta_ctx) as *mut core::ffi::c_void));
        } else {
            if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
                wlan_minidump_remove((((*(ml_dev)).ap_ctx) as *mut core::ffi::c_void), (184u64), ((psoc) as *mut core::ffi::c_void), (((5 as i32)) as u32), ((b"wlan_mlo_ap\0".as_ptr()) as *const u8));
                mlo_ap_ctx_deinit(ml_dev);
            }
        }
        mlo_dev_lock_destroy(ml_dev);
        __qdf_mem_free(((ml_dev) as *mut core::ffi::c_void));
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_init\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    wlan_minidump_log(((ml_dev) as *mut core::ffi::c_void), (3264u64), ((psoc) as *mut core::ffi::c_void), (((4 as i32)) as u32), ((b"wlan_mlo_dev_context\0".as_ptr()) as *const u8));
    wlan_minidump_log(((g_mlo_ctx) as *mut core::ffi::c_void), (1192u64), ((psoc) as *mut core::ffi::c_void), (((8 as i32)) as u32), ((b"mlo_mgr_context\0".as_ptr()) as *const u8));
    (*(ml_dev)).mlo_max_recom_simult_links = (((2 as i32)) as u8);
    (*(ml_dev)).mlo_extmld_cap_advertisement = ((0 as i32)) != 0;
    mlo_dev_mlpeer_list_init(ml_dev);
    ml_link_lock_acquire(g_mlo_ctx);
    if ((qdf_list_size((((&raw mut (*(g_mlo_ctx)).ml_dev_list)) as *mut qdf_list_s))) < ((((3 as i32)) as u32))) {
        qdf_list_insert_back((((&raw mut (*(g_mlo_ctx)).ml_dev_list)) as *mut qdf_list_s), (((&raw mut (*(ml_dev)).node)) as *mut list_head));
    }
    ml_link_lock_release(g_mlo_ctx);
    mlo_t2lm_ctx_init(ml_dev, vdev);
    mlo_epcs_ctx_init(ml_dev);
    mlo_ptqm_migration_init(ml_dev);
    mlo_mgr_link_switch_init(psoc, ml_dev);
    return status;
}

// source line 1315
#[inline(always)]
unsafe extern "C" fn mlo_ptqm_migration_deinit(mut ml_dev: *mut wlan_mlo_dev_context) {
}

// source line 1328
#[inline(always)]
unsafe extern "C" fn mlo_t2lm_ctx_deinit(mut vdev: *mut wlan_objmgr_vdev, mut ml_dev: *mut wlan_mlo_dev_context) {
    wlan_mlo_t2lm_timer_deinit(vdev);
    wlan_unregister_t2lm_link_update_notify_handler(ml_dev, ((((*(ml_dev)).t2lm_ctx).link_update_callback_index) as u8));
}

// source line 1343
#[inline(always)]
unsafe extern "C" fn mlo_epcs_ctx_deinit(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) {
    epcs_dev_lock_destroy((((&raw mut (*(mlo_dev_ctx)).epcs_ctx)) as *mut wlan_epcs_context));
}

// source line 1349
unsafe extern "C" fn ml_free_copied_reassoc_rsp(mut sta_ctx: *mut wlan_mlo_sta) {
    wlan_cm_free_connect_resp((*(sta_ctx)).copied_reassoc_rsp);
}

// source line 1360
unsafe extern "C" fn mlo_dev_ctx_deinit(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut status: u32 = (0 as u32);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut g_mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut id: u8 = (0 as u8);
    let mut connect_req: *mut wlan_cm_connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    ml_dev = wlan_mlo_get_mld_ctx_by_mldaddr(mld_addr);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLD dev context by mld addr %pM\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_deinit\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
        if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLD dev context from vdev\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_deinit\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        ml_dev = (*(vdev)).mlo_dev_ctx;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"deleting vdev from MLD device ctx %pM\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    wlan_minidump_remove(((ml_dev) as *mut core::ffi::c_void), (3264u64), ((psoc) as *mut core::ffi::c_void), (((4 as i32)) as u32), ((b"wlan_mlo_dev_context\0".as_ptr()) as *const u8));
    wlan_minidump_remove(((g_mlo_ctx) as *mut core::ffi::c_void), (1192u64), ((psoc) as *mut core::ffi::c_void), (((8 as i32)) as u32), ((b"mlo_mgr_context\0".as_ptr()) as *const u8));
    mlo_dev_lock_acquire(ml_dev);
    '__kf_loop_1: while ((((id) as i32)) < ((2 as i32))) {
        if (((*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize))) == (vdev)) {
            if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
                wlan_mlo_vdev_free_aid_mgr(ml_dev, vdev);
            }
            (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            { let __lp = ((&raw mut (*(ml_dev)).wlan_vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(vdev)).mlo_dev_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
            break '__kf_loop_1;
        }
        { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
    }
    mlo_dev_lock_release(ml_dev);
    if wlan_vdev_mlme_is_mlo_bridge_vdev(vdev) {
        status = mld_delete_from_bridge_vdev_list(vdev);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deinit bridge vap ctx\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_deinit\0".as_ptr()) as *const u8));
        }
    }
    ml_link_lock_acquire(g_mlo_ctx);
    if (((!(((*(ml_dev)).wlan_vdev_count) != 0))) && ((!(((*(ml_dev)).wlan_bridge_vdev_count) != 0)))) {
        if !((*(ml_dev)).ap_ctx).is_null() {
            mlo_ap_ctx_deinit(ml_dev);
        }
        mlo_dev_mlpeer_list_deinit(ml_dev);
        qdf_list_remove_node((((&raw mut (*(g_mlo_ctx)).ml_dev_list)) as *mut qdf_list_s), (((&raw mut (*(ml_dev)).node)) as *mut list_head));
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
            connect_req = (*((*(ml_dev)).sta_ctx)).connect_req;
            wlan_cm_free_connect_req(connect_req);
            mlo_free_copied_conn_req((*(ml_dev)).sta_ctx);
            if !((*((*(ml_dev)).sta_ctx)).disconn_req).is_null() {
                __qdf_mem_free((((*((*(ml_dev)).sta_ctx)).disconn_req) as *mut core::ffi::c_void));
            }
            if !(((*((*(ml_dev)).sta_ctx)).assoc_rsp).ptr).is_null() {
                __qdf_mem_free(((((*((*(ml_dev)).sta_ctx)).assoc_rsp).ptr) as *mut core::ffi::c_void));
            }
            ml_free_copied_reassoc_rsp((*(ml_dev)).sta_ctx);
            copied_conn_req_lock_destroy((*(ml_dev)).sta_ctx);
            wlan_minidump_remove((((*(ml_dev)).sta_ctx) as *mut core::ffi::c_void), (1392u64), ((psoc) as *mut core::ffi::c_void), (((6 as i32)) as u32), ((b"wlan_mlo_sta\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(ml_dev)).sta_ctx) as *mut core::ffi::c_void));
            (*(ml_dev)).sta_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
        } else {
            if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
                wlan_minidump_remove((((*(ml_dev)).ap_ctx) as *mut core::ffi::c_void), (184u64), ((psoc) as *mut core::ffi::c_void), (((5 as i32)) as u32), ((b"wlan_mlo_ap\0".as_ptr()) as *const u8));
                __qdf_mem_free((((*(ml_dev)).ap_ctx) as *mut core::ffi::c_void));
            }
        }
        mlo_ptqm_migration_deinit(ml_dev);
        mlo_mgr_link_switch_deinit(ml_dev);
        mlo_t2lm_ctx_deinit(vdev, ml_dev);
        mlo_epcs_ctx_deinit(ml_dev);
        if ((cdp_mlo_dev_ctxt_destroy(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), ((mld_addr) as *mut u8))) != ((0 as u32))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"mlo_dev_ctx_deinit\0".as_ptr()) as *const u8));
            {
                {
                }
            }
        }
        tsf_recalculation_lock_destroy(ml_dev);
        mlo_dev_lock_destroy(ml_dev);
        __qdf_mem_free(((ml_dev) as *mut core::ffi::c_void));
    }
    ml_link_lock_release(g_mlo_ctx);
    return status;
}

// source line 1483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_vdev_created_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mld_addr: *mut qdf_mac_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr)) {
        return (0 as u32);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD addr%pM\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    status = mlo_dev_ctx_init(vdev);
    wlan_vdev_set_link_id(vdev, (((255 as i32)) as u8));
    return status;
}

// source line 1503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_vdev_destroyed_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mld_addr: *mut qdf_mac_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr)) {
        return (0 as u32);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLD addr%pM\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    status = mlo_dev_ctx_deinit(vdev);
    return status;
}

// source line 1522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_update_mld_addr(mut old_mac: *mut qdf_mac_addr, mut new_mac: *mut qdf_mac_addr) -> u32 {
    let mut ml_dev: *mut wlan_mlo_dev_context = wlan_mlo_get_mld_ctx_by_mldaddr(old_mac);
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev context not found for MLD:%pM\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_update_mld_addr\0".as_ptr()) as *const u8), (((&raw mut (*(old_mac)).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    mlo_dev_lock_acquire(ml_dev);
    qdf_copy_macaddr((((&raw mut (*(ml_dev)).mld_addr)) as *mut qdf_mac_addr), ((new_mac) as *const qdf_mac_addr));
    mlo_dev_lock_release(ml_dev);
    return (0 as u32);
}

// source line 1540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_mld_vdev_attach(mut vdev: *mut wlan_objmgr_vdev, mut mld_addr: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_mld_vdev_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    wlan_vdev_mlme_set_mldaddr(vdev, (((((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    wlan_vdev_obj_unlock(vdev);
    status = mlo_dev_ctx_init(vdev);
    if ((cdp_mlo_dev_ctxt_attach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_vdev_get_id(vdev), ((mld_addr) as *mut u8))) != ((0 as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach DP vdev  (%pM) to MLO Dev ctxt (%pM)\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_mld_vdev_attach\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_macaddr(vdev), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    }
    return status;
}

// source line 1570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_mld_vdev_detach(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_mld_vdev_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = mlo_dev_ctx_deinit(vdev);
    mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if ((cdp_mlo_dev_ctxt_detach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_vdev_get_id(vdev), ((mld_addr) as *mut u8))) != ((0 as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach DP vdev (%pM) from MLO Dev ctxt (%pM)\0".as_ptr()) as *const u8), ((b"wlan_mlo_mgr_mld_vdev_detach\0".as_ptr()) as *const u8), wlan_vdev_mlme_get_macaddr(vdev), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    }
    wlan_vdev_obj_lock(vdev);
    wlan_vdev_mlme_reset_mldaddr(vdev);
    wlan_vdev_mlme_op_flags_clear(vdev, (((67108864 as i32)) as u32));
    wlan_vdev_obj_unlock(vdev);
    return status;
}

// source line 1612
unsafe extern "C" fn wlan_mlo_get_active_vdev_id(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut i: u8 = 0 as u8;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return (((255 as i32)) as u8);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            if (*(link_info)).is_link_active {
                return (*(link_info)).vdev_id;
            }
        }
    }
    return (((255 as i32)) as u8);
}

// source line 1631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlo_get_active_vdev_id(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    return wlan_mlo_get_active_vdev_id(vdev);
}

