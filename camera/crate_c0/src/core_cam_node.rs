// ===========================================================================
// LAYER 1: Module Core Logic — cam_node
// Source: qcom/opensource/camera-kernel/drivers/cam_core/cam_node.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t16_trace_cam_apply_req"]
    fn trace_cam_apply_req(entity: *const u8, id: u32, req_id: u64, link_hdl: i32);
}

// source line 16
unsafe extern "C" fn cam_node_print_ctx_state(mut node: *mut cam_node) {
    let mut i: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    { cam_print_log((3 as i32), (1 as i32), (3 as i32), ((b"cam_node_print_ctx_state\0".as_ptr()) as *const u8), (23 as i32), ((b"[%s] state=%d, ctx_size %d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(node)).state, (*(node)).ctx_size);
 };
    mutex_lock((((&raw mut (*(node)).list_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_1; }
            ctx = (((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context);
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (1 as i32), (3 as i32), ((b"cam_node_print_ctx_state\0".as_ptr()) as *const u8), (38 as i32), ((b"[%s][%d] : state=%d, refcount=%d, active_req_list=%d, pending_req_list=%d, wait_req_list=%d, free_req_list=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), i, (*(ctx)).state, atomic_read((((((&raw mut (((*(ctx)).refcount).refcount).refs)) as *mut atomic_t)) as *const atomic_t)), list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head)), list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head)), list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head)), list_empty((((((&raw mut (*(ctx)).free_req_list)) as *mut list_head)) as *const list_head)));
 };
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        }
    }
    mutex_unlock((((&raw mut (*(node)).list_mutex)) as *mut mutex));
}

// source line 44
unsafe extern "C" fn cam_node_get_ctxt_from_free_list(mut node: *mut cam_node) -> *mut cam_context {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    mutex_lock((((&raw mut (*(node)).list_mutex)) as *mut mutex));
    if (!((list_empty((((((&raw mut (*(node)).free_ctx_list)) as *mut list_head)) as *const list_head))) != 0)) {
        ctx = { {
}
((((((((*((((&raw mut (*(node)).free_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_context) };
        list_del_init((((&raw mut (*(ctx)).list)) as *mut list_head));
    }
    mutex_unlock((((&raw mut (*(node)).list_mutex)) as *mut mutex));
    if !(ctx).is_null() {
        kref_init((((&raw mut (*(ctx)).refcount)) as *mut kref));
    }
    return ctx;
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_node_put_ctxt_to_free_list(mut r#ref: *mut kref) {
    let mut ctx: *mut cam_context = { {
}
(((((((r#ref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((380 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_context) };
    let mut node: *mut cam_node = (((*(ctx)).node) as *mut cam_node);
    mutex_lock((((&raw mut (*(node)).list_mutex)) as *mut mutex));
    list_add_tail((((&raw mut (*(ctx)).list)) as *mut list_head), (((&raw mut (*(node)).free_ctx_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(node)).list_mutex)) as *mut mutex));
}

// source line 72
unsafe extern "C" fn __cam_node_handle_query_cap(mut version: u32, mut node: *mut cam_node, mut query: *mut cam_query_cap_cmd) -> i32 {
    let mut hw_mgr_intf: *mut cam_hw_mgr_intf = (((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf);
    let mut rc: i32 = (0 as i32);
    if (!(!(query).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_query_cap\0".as_ptr()) as *const u8), (79 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((version) as i128) {
        257 => '__kf_sw_1: {
            if (!(((*(hw_mgr_intf)).hw_get_caps).is_some())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_query_cap\0".as_ptr()) as *const u8), (87 as i32), ((b"Node %s query cap version: %u get hw cap intf is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), version);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = (((*(hw_mgr_intf)).hw_get_caps).unwrap_unchecked())((*(hw_mgr_intf)).hw_mgr_priv, ((query) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        265 => '__kf_sw_1: {
            if (!(((*(hw_mgr_intf)).hw_get_caps_v2).is_some())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_query_cap\0".as_ptr()) as *const u8), (95 as i32), ((b"Node %s query cap version: %u get hw cap intf is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), version);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = (((*(hw_mgr_intf)).hw_get_caps_v2).unwrap_unchecked())((*(hw_mgr_intf)).hw_mgr_priv, ((query) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_query_cap\0".as_ptr()) as *const u8), (101 as i32), ((b"Invalid version number %u\0".as_ptr()) as *const u8), version);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 108
unsafe extern "C" fn __cam_node_handle_acquire_dev(mut node: *mut cam_node, mut acquire: *mut cam_acquire_dev_cmd_unified) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    '__lbl_err: {
        '__lbl_free_ctx: {
            rc = (0 as i32);
            ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
            if (!(!(acquire).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            ctx = cam_node_get_ctxt_from_free_list(node);
            if (!(!(ctx).is_null())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_dev\0".as_ptr()) as *const u8), (121 as i32), ((b"No free ctx in free list node %s with size:%d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(node)).ctx_size);
 };
                cam_node_print_ctx_state(node);
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            (*(ctx)).last_flush_req = (0 as u32);
            rc = cam_handle_validate((*(acquire)).session_handle, (*(acquire)).session_handle);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_dev\0".as_ptr()) as *const u8), (132 as i32), ((b"Invalid session handle for acquire dev\0".as_ptr()) as *const u8));
 };
                break '__lbl_free_ctx;
            }
            rc = cam_context_handle_acquire_dev(ctx, acquire);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_dev\0".as_ptr()) as *const u8), (139 as i32), ((b"Acquire device failed for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
                break '__lbl_free_ctx;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"__cam_node_handle_acquire_dev\0".as_ptr()) as *const u8), (144 as i32), ((b"[%s] Acquire ctx_id %d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(ctx)).ctx_id);
 };
}
 };
            return (0 as i32);
        } // label: free_ctx
        cam_context_putref(ctx);
    } // label: err
    return rc;
    0 as i32
}

// source line 153
unsafe extern "C" fn __cam_node_handle_acquired_hw_dump(mut node: *mut cam_node) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_1; }
            cam_context_handle_info_dump((((((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
        }
    }
}

// source line 163
unsafe extern "C" fn __cam_node_handle_acquire_hw_v1(mut node: *mut cam_node, mut acquire: *mut cam_acquire_hw_cmd_v1) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(acquire).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(acquire)).session_handle, (*(acquire)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v1\0".as_ptr()) as *const u8), (174 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(acquire)).session_handle, (*(acquire)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v1\0".as_ptr()) as *const u8), (180 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(acquire)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v1\0".as_ptr()) as *const u8), (187 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(acquire)).dev_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v1\0".as_ptr()) as *const u8), (193 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_acquire_hw(ctx, ((acquire) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v1\0".as_ptr()) as *const u8), (200 as i32), ((b"Acquire device failed for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
        __cam_node_handle_acquired_hw_dump(node);
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"__cam_node_handle_acquire_hw_v1\0".as_ptr()) as *const u8), (206 as i32), ((b"[%s] Acquire ctx_id %d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(ctx)).ctx_id);
 };
}
 };
    return (0 as i32);
}

// source line 211
unsafe extern "C" fn __cam_node_handle_acquire_hw_v2(mut node: *mut cam_node, mut acquire: *mut cam_acquire_hw_cmd_v2) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(acquire).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(acquire)).session_handle, (*(acquire)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v2\0".as_ptr()) as *const u8), (222 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(acquire)).session_handle, (*(acquire)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v2\0".as_ptr()) as *const u8), (228 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(acquire)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v2\0".as_ptr()) as *const u8), (235 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(acquire)).dev_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v2\0".as_ptr()) as *const u8), (241 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_acquire_hw(ctx, ((acquire) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_acquire_hw_v2\0".as_ptr()) as *const u8), (248 as i32), ((b"Acquire device failed for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
        __cam_node_handle_acquired_hw_dump(node);
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"__cam_node_handle_acquire_hw_v2\0".as_ptr()) as *const u8), (254 as i32), ((b"[%s] Acquire ctx_id %d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(ctx)).ctx_id);
 };
}
 };
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn __cam_node_handle_start_dev(mut node: *mut cam_node, mut start: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut rc: i32 = 0 as i32;
    if (!(!(start).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(start)).session_handle, (*(start)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_start_dev\0".as_ptr()) as *const u8), (270 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(start)).session_handle, (*(start)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_start_dev\0".as_ptr()) as *const u8), (276 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(start)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_start_dev\0".as_ptr()) as *const u8), (283 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(start)).dev_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_start_dev\0".as_ptr()) as *const u8), (289 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_start_dev(ctx, start);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_start_dev\0".as_ptr()) as *const u8), (295 as i32), ((b"Start failure for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
    }
    return rc;
}

// source line 300
unsafe extern "C" fn __cam_node_handle_stop_dev(mut node: *mut cam_node, mut stop: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut rc: i32 = 0 as i32;
    if (!(!(stop).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(stop)).session_handle, (*(stop)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_stop_dev\0".as_ptr()) as *const u8), (311 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(stop)).session_handle, (*(stop)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_stop_dev\0".as_ptr()) as *const u8), (317 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(stop)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_stop_dev\0".as_ptr()) as *const u8), (324 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(stop)).dev_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_stop_dev\0".as_ptr()) as *const u8), (330 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_stop_dev(ctx, stop);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_stop_dev\0".as_ptr()) as *const u8), (336 as i32), ((b"Stop failure for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
    }
    return rc;
}

// source line 341
unsafe extern "C" fn __cam_node_handle_config_dev(mut node: *mut cam_node, mut config: *mut cam_config_dev_cmd) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut rc: i32 = 0 as i32;
    if (!(!(config).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(config)).session_handle, (*(config)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_config_dev\0".as_ptr()) as *const u8), (352 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(config)).session_handle, (*(config)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_config_dev\0".as_ptr()) as *const u8), (358 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(config)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_config_dev\0".as_ptr()) as *const u8), (365 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(config)).dev_handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_config_dev\0".as_ptr()) as *const u8), (371 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_config_dev(ctx, config);
    if (rc) != 0 {
        if (((*(ctx)).state) == ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (1 as i32), (3 as i32), ((b"__cam_node_handle_config_dev\0".as_ptr()) as *const u8), (380 as i32), ((b"Config failure for node %s, it has been flushed\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
        } else {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_config_dev\0".as_ptr()) as *const u8), (382 as i32), ((b"Config failure for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
        }
    }
    return rc;
}

// source line 387
unsafe extern "C" fn __cam_node_handle_flush_dev(mut node: *mut cam_node, mut flush: *mut cam_flush_dev_cmd) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut rc: i32 = 0 as i32;
    if (!(!(flush).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(flush)).session_handle, (*(flush)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8), (398 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(flush)).session_handle, (*(flush)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8), (404 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(flush)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (1 as i32), (1 as i32), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8), (412 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(flush)).dev_handle);
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (1 as i32), (1 as i32), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8), (419 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_flush_dev(ctx, flush);
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (1 as i32), (1 as i32), ((b"__cam_node_handle_flush_dev\0".as_ptr()) as *const u8), (426 as i32), ((b"Flush failure for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
 };
    }
    return rc;
}

// source line 431
unsafe extern "C" fn __cam_node_handle_release_dev(mut node: *mut cam_node, mut release: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    '__lbl_destroy_dev_hdl: {
        rc = (0 as i32);
        ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
        if (!(!(release).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_handle_validate((*(release)).session_handle, (*(release)).session_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (442 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        rc = cam_handle_validate((*(release)).session_handle, (*(release)).dev_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (448 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        ctx = ((cam_get_device_priv((*(release)).dev_handle)) as *mut cam_context);
        if (!(!(ctx).is_null())) {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (455 as i32), ((b"Can not get context for handle %d node %s\0".as_ptr()) as *const u8), (*(release)).dev_handle, (((&raw mut (*(node)).name)) as *mut u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (461 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(ctx)).state) > ((0 as u32)))) && ((((*(ctx)).state) < ((((6 as i32)) as u32))))) {
            rc = cam_context_handle_release_dev(ctx, release);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (469 as i32), ((b"context release failed for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
            }
        } else {
            { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (473 as i32), ((b"node %s context id %u state %d invalid to release hdl\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).state);
 };
            break '__lbl_destroy_dev_hdl;
        }
        cam_context_putref(ctx);
    } // label: destroy_dev_hdl
    rc = cam_destroy_device_hdl((*(release)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (483 as i32), ((b"destroy device hdl failed for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
    } else {
        (*(ctx)).dev_hdl = ((1 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"__cam_node_handle_release_dev\0".as_ptr()) as *const u8), (489 as i32), ((b"[%s] Release ctx_id=%d, refcount=%d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(ctx)).ctx_id, atomic_read((((((&raw mut (((*(ctx)).refcount).refcount).refs)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
    return rc;
    0 as i32
}

// source line 494
unsafe extern "C" fn __cam_node_handle_dump_dev(mut node: *mut cam_node, mut dump: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(dump).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(dump)).session_handle, (*(dump)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_dump_dev\0".as_ptr()) as *const u8), (505 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(dump)).session_handle, (*(dump)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_dump_dev\0".as_ptr()) as *const u8), (511 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(dump)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_node_handle_dump_dev\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (1 as i32), (1 as i32), ((b"__cam_node_handle_dump_dev\0".as_ptr()) as *const u8), (519 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(dump)).dev_handle);
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_dump_dev(ctx, dump);
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_node_handle_dump_dev\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (1 as i32), (1 as i32), ((b"__cam_node_handle_dump_dev\0".as_ptr()) as *const u8), (526 as i32), ((b"Dump failure for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
 };
    }
    return rc;
}

// source line 531
unsafe extern "C" fn __cam_node_handle_release_hw_v1(mut node: *mut cam_node, mut release: *mut cam_release_hw_cmd_v1) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(release).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_handle_validate((*(release)).session_handle, (*(release)).session_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_hw_v1\0".as_ptr()) as *const u8), (542 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_handle_validate((*(release)).session_handle, (*(release)).dev_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_hw_v1\0".as_ptr()) as *const u8), (548 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    ctx = ((cam_get_device_priv((*(release)).dev_handle)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_hw_v1\0".as_ptr()) as *const u8), (555 as i32), ((b"Can not get context for handle %d node %s\0".as_ptr()) as *const u8), (*(release)).dev_handle, (((&raw mut (*(node)).name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (strcmp((((((&raw mut (*(node)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8))) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_hw_v1\0".as_ptr()) as *const u8), (561 as i32), ((b"node name %s dev name:%s not matching\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_context_handle_release_hw(ctx, ((release) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_release_hw_v1\0".as_ptr()) as *const u8), (567 as i32), ((b"context release failed node %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"__cam_node_handle_release_hw_v1\0".as_ptr()) as *const u8), (571 as i32), ((b"[%s] Release ctx_id=%d, refcount=%d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), (*(ctx)).ctx_id, atomic_read((((((&raw mut (((*(ctx)).refcount).refcount).refs)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
    return rc;
}

// source line 576
unsafe extern "C" fn __cam_node_crm_get_dev_info(mut info: *mut cam_req_mgr_device_info) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(info)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_get_dev_info\0".as_ptr()) as *const u8), (586 as i32), ((b"Can not get context  for handle %d\0".as_ptr()) as *const u8), (*(info)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_context_handle_crm_get_dev_info(ctx, info);
}

// source line 592
unsafe extern "C" fn __cam_node_crm_link_setup(mut setup: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(setup).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(setup)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_link_setup\0".as_ptr()) as *const u8), (604 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(setup)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(setup)).link_enable) != 0 {
        rc = cam_context_handle_crm_link(ctx, setup);
    } else {
        rc = cam_context_handle_crm_unlink(ctx, setup);
    }
    return rc;
}

// source line 616
unsafe extern "C" fn __cam_node_crm_apply_req(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(apply).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_apply_req\0".as_ptr()) as *const u8), (626 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(apply)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    trace_cam_apply_req(((b"Node\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(apply)).request_id, (*(apply)).link_hdl);
    return cam_context_handle_crm_apply_req(ctx, apply);
}

// source line 635
unsafe extern "C" fn __cam_node_crm_notify_frame_skip(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(apply).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_notify_frame_skip\0".as_ptr()) as *const u8), (646 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(apply)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    trace_cam_apply_req(((b"Node\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(apply)).request_id, (*(apply)).link_hdl);
    return cam_context_handle_crm_notify_frame_skip(ctx, apply);
}

// source line 655
unsafe extern "C" fn __cam_node_crm_flush_req(mut flush: *mut cam_req_mgr_flush_request) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(flush).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_flush_req\0".as_ptr()) as *const u8), (660 as i32), ((b"Invalid flush request payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(flush)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_flush_req\0".as_ptr()) as *const u8), (667 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(flush)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_context_handle_crm_flush_req(ctx, flush);
}

// source line 674
unsafe extern "C" fn __cam_node_crm_process_evt(mut evt_data: *mut cam_req_mgr_link_evt_data) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(evt_data).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_process_evt\0".as_ptr()) as *const u8), (680 as i32), ((b"Invalid process event request payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(evt_data)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_process_evt\0".as_ptr()) as *const u8), (687 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(evt_data)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_context_handle_crm_process_evt(ctx, evt_data);
}

// source line 693
unsafe extern "C" fn __cam_node_crm_dump_req(mut dump: *mut cam_req_mgr_dump_info) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (!(!(dump).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_dump_req\0".as_ptr()) as *const u8), (698 as i32), ((b"Invalid dump request payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((cam_get_device_priv((*(dump)).dev_hdl)) as *mut cam_context);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_crm_dump_req\0".as_ptr()) as *const u8), (705 as i32), ((b"Can not get context for handle %d\0".as_ptr()) as *const u8), (*(dump)).dev_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_context_handle_crm_dump_req(ctx, dump);
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_node_deinit(mut node: *mut cam_node) -> i32 {
    if !(node).is_null() {
        memset(((node) as *mut core::ffi::c_void), (0 as i32), (320u64));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_node_deinit\0".as_ptr()) as *const u8), (717 as i32), ((b"deinit complete\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_node_shutdown(mut node: *mut cam_node) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(node).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_1; }
            if ((((*((*(node)).ctx_list).wrapping_offset((i) as isize))).dev_hdl) > ((0 as i32))) {
                rc = cam_context_shutdown((((((*(node)).ctx_list).wrapping_offset((i) as isize))) as *mut cam_context));
                { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_node_shutdown\0".as_ptr()) as *const u8), (735 as i32), ((b"Node [%s] invoking shutdown on context [%d], rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), i, rc);
 };
}
 };
            }
        }
    }
    if cam_presil_mode_enabled() {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_node_shutdown\0".as_ptr()) as *const u8), (740 as i32), ((b"PRESIL-ICP-B2B-HFI-INIT No Shutdown No Deinit No HFIfreeMem\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (((*(node)).hw_mgr_intf).hw_close).is_some() {
        ((((*(node)).hw_mgr_intf).hw_close).unwrap_unchecked())(((*(node)).hw_mgr_intf).hw_mgr_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 751
unsafe extern "C" fn __cam_node_handle_synx_test(mut node: *mut cam_node, mut params: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(node)).ctx_size))) { break '__kf_loop_1; }
            if ((((*((*(node)).ctx_list).wrapping_offset((i) as isize))).dev_hdl) > ((0 as i32))) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_node_handle_synx_test\0".as_ptr()) as *const u8), (759 as i32), ((b"Node [%s] has active context [%d]\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), i);
 };
                return ((11 as i32)).wrapping_neg();
            }
        }
    }
    if (((*(node)).hw_mgr_intf).synx_trigger).is_some() {
        rc = ((((*(node)).hw_mgr_intf).synx_trigger).unwrap_unchecked())(((*(node)).hw_mgr_intf).hw_mgr_priv, params);
    }
    return rc;
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_node_init(mut node: *mut cam_node, mut hw_mgr_intf: *mut cam_hw_mgr_intf, mut ctx_list: *mut cam_context, mut ctx_size: u32, mut name: *mut u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        rc = (0 as i32);
        if (((((!(!(node).is_null()))) || ((!(!(hw_mgr_intf).is_null()))))) || (false)) {
            return ((22 as i32)).wrapping_neg();
        }
        sized_strscpy((((&raw mut (*(node)).name)) as *mut u8), ((name) as *const u8), (20 as u64));
        memcpy((((((&raw mut (*(node)).hw_mgr_intf)) as *mut cam_hw_mgr_intf)) as *mut core::ffi::c_void), ((hw_mgr_intf) as *const core::ffi::c_void), (168u64));
        ((*(node)).crm_node_intf).apply_req = Some(__cam_node_crm_apply_req);
        ((*(node)).crm_node_intf).get_dev_info = Some(__cam_node_crm_get_dev_info);
        ((*(node)).crm_node_intf).link_setup = Some(__cam_node_crm_link_setup);
        ((*(node)).crm_node_intf).flush_req = Some(__cam_node_crm_flush_req);
        ((*(node)).crm_node_intf).process_evt = Some(__cam_node_crm_process_evt);
        ((*(node)).crm_node_intf).dump_req = Some(__cam_node_crm_dump_req);
        ((*(node)).crm_node_intf).notify_frame_skip = Some(__cam_node_crm_notify_frame_skip);
        {
            __mutex_init((((&raw mut (*(node)).list_mutex)) as *mut mutex), ((b"&node->list_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        INIT_LIST_HEAD((((&raw mut (*(node)).free_ctx_list)) as *mut list_head));
        (*(node)).ctx_list = ctx_list;
        (*(node)).ctx_size = ctx_size;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (ctx_size))) { break '__kf_loop_1; }
                if (!(!(((*(ctx_list).wrapping_offset((i) as isize))).state_machine).is_null())) {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_init\0".as_ptr()) as *const u8), (801 as i32), ((b"camera context %d is not initialized\0".as_ptr()) as *const u8), i);
 };
                    rc = ((1 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                INIT_LIST_HEAD((((&raw mut ((*(ctx_list).wrapping_offset((i) as isize))).list)) as *mut list_head));
                list_add_tail((((&raw mut ((*(ctx_list).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(node)).free_ctx_list)) as *mut list_head));
                ((*(ctx_list).wrapping_offset((i) as isize))).node = ((node) as *mut core::ffi::c_void);
            }
        }
        (*(node)).state = (((1 as i32)) as u32);
    } // label: err
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_node_init\0".as_ptr()) as *const u8), (812 as i32), ((b"Exit. (rc = %d)\0".as_ptr()) as *const u8), rc);
 };
}
 };
    return rc;
    0 as i32
}

// source line 816
unsafe extern "C" fn cam_node_translate_acquire_dev_from_v1(mut acquire: *mut cam_acquire_dev_cmd, mut acquire_unified: *mut cam_acquire_dev_cmd_unified) -> i32 {
    (*(acquire_unified)).struct_version = (((1 as i32)) as u32);
    (*(acquire_unified)).session_handle = (*(acquire)).session_handle;
    (*(acquire_unified)).dev_handle = (*(acquire)).dev_handle;
    (*(acquire_unified)).handle_type = (*(acquire)).handle_type;
    (*(acquire_unified)).num_resources = (*(acquire)).num_resources;
    (*(acquire_unified)).resource_hdl = (*(acquire)).resource_hdl;
    return (0 as i32);
}

// source line 829
unsafe extern "C" fn cam_node_translate_acquire_dev_from_v2(mut acquire: *mut cam_acquire_dev_cmd_v2, mut acquire_unified: *mut cam_acquire_dev_cmd_unified) -> i32 {
    (*(acquire_unified)).struct_version = (*(acquire)).struct_version;
    (*(acquire_unified)).session_handle = (*(acquire)).session_handle;
    (*(acquire_unified)).dev_handle = (*(acquire)).dev_handle;
    (*(acquire_unified)).handle_type = (*(acquire)).handle_type;
    (*(acquire_unified)).num_resources = (*(acquire)).num_resources;
    (*(acquire_unified)).resource_hdl = (*(acquire)).resource_hdl;
    return (0 as i32);
}

// source line 843
unsafe extern "C" fn cam_node_translate_acquire_dev_to_v1(mut acquire: *mut cam_acquire_dev_cmd, mut acquire_unified: *mut cam_acquire_dev_cmd_unified) -> i32 {
    (*(acquire)).session_handle = (*(acquire_unified)).session_handle;
    (*(acquire)).dev_handle = (*(acquire_unified)).dev_handle;
    (*(acquire)).handle_type = (*(acquire_unified)).handle_type;
    (*(acquire)).num_resources = (*(acquire_unified)).num_resources;
    (*(acquire)).resource_hdl = (*(acquire_unified)).resource_hdl;
    return (0 as i32);
}

// source line 855
unsafe extern "C" fn cam_node_translate_acquire_dev_to_v2(mut acquire: *mut cam_acquire_dev_cmd_v2, mut acquire_unified: *mut cam_acquire_dev_cmd_unified) -> i32 {
    (*(acquire)).struct_version = (*(acquire_unified)).struct_version;
    (*(acquire)).session_handle = (*(acquire_unified)).session_handle;
    (*(acquire)).dev_handle = (*(acquire_unified)).dev_handle;
    (*(acquire)).handle_type = (*(acquire_unified)).handle_type;
    (*(acquire)).num_resources = (*(acquire_unified)).num_resources;
    (*(acquire)).resource_hdl = (*(acquire_unified)).resource_hdl;
    return (0 as i32);
}

// source line 870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_node_handle_ioctl(mut node: *mut cam_node, mut cmd: *mut cam_control) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut query: cam_query_cap_cmd = core::mem::zeroed::<cam_query_cap_cmd>();
    let mut acquire: cam_acquire_dev_cmd = core::mem::zeroed::<cam_acquire_dev_cmd>();
    let mut acquire_unified: cam_acquire_dev_cmd_unified = core::mem::zeroed::<cam_acquire_dev_cmd_unified>();
    let mut api_version: u32 = 0 as u32;
    let mut acquire_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut acquire_size: u64 = 0 as u64;
    let mut acquire_unified__1: cam_acquire_dev_cmd_unified = core::mem::zeroed::<cam_acquire_dev_cmd_unified>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut api_version__2: u32 = 0 as u32;
    let mut struct_version: u32 = 0 as u32;
    let mut acquire_ptr__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut acquire_size__4: u64 = 0 as u64;
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut start: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
    let mut stop: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
    let mut config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut release: cam_release_dev_cmd = core::mem::zeroed::<cam_release_dev_cmd>();
    let mut api_version__7: u32 = 0 as u32;
    let mut release_size: u64 = 0 as u64;
    let mut release_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__9: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut flush: cam_flush_dev_cmd = core::mem::zeroed::<cam_flush_dev_cmd>();
    let mut dump: cam_dump_req_cmd = core::mem::zeroed::<cam_dump_req_cmd>();
    let mut synx_params: cam_synx_test_params = core::mem::zeroed::<cam_synx_test_params>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                if (!(!(cmd).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (877 as i32), ((b"handle cmd %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
}
 };
                match (((*(cmd)).op_code) as i128) {
                    257 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    265 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    258 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    344 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    337 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    259 => '__kf_sw_1: {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    },
                    260 => '__kf_sw_1: {
                        __kforge_lbl = 9; continue '__kforge_sm;
                    },
                    261 => '__kf_sw_1: {
                        __kforge_lbl = 10; continue '__kforge_sm;
                    },
                    262 => '__kf_sw_1: {
                        __kforge_lbl = 11; continue '__kforge_sm;
                    },
                    338 => '__kf_sw_1: {
                        __kforge_lbl = 12; continue '__kforge_sm;
                    },
                    264 => '__kf_sw_1: {
                        __kforge_lbl = 14; continue '__kforge_sm;
                    },
                    339 => '__kf_sw_1: {
                        __kforge_lbl = 15; continue '__kforge_sm;
                    },
                    341 => '__kf_sw_1: {
                        __kforge_lbl = 16; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 17; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                {
                    if (copy_from_user((((((&raw mut (query))) as *mut cam_query_cap_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (16u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    rc = __cam_node_handle_query_cap((*(cmd)).op_code, node, (((&raw mut (query))) as *mut cam_query_cap_cmd));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (894 as i32), ((b"querycap is failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (query))) as *mut cam_query_cap_cmd)) as *const core::ffi::c_void), (16u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            3 => {
                {
                    if (copy_from_user((((((&raw mut (acquire))) as *mut cam_acquire_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    rc = cam_node_translate_acquire_dev_from_v1((((&raw mut (acquire))) as *mut cam_acquire_dev_cmd), (((&raw mut (acquire_unified))) as *mut cam_acquire_dev_cmd_unified));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (916 as i32), ((b"acquire device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    rc = __cam_node_handle_acquire_dev(node, (((&raw mut (acquire_unified))) as *mut cam_acquire_dev_cmd_unified));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (923 as i32), ((b"acquire device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    rc = cam_node_translate_acquire_dev_to_v1((((&raw mut (acquire))) as *mut cam_acquire_dev_cmd), (((&raw mut (acquire_unified))) as *mut cam_acquire_dev_cmd_unified));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (930 as i32), ((b"acquire device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (acquire))) as *mut cam_acquire_dev_cmd)) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            4 => {
                acquire_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (copy_from_user((((((&raw mut (api_version))) as *mut u32)) as *mut core::ffi::c_void), (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (4u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                if ((api_version) == ((((2 as i32)) as u32))) {
                    acquire_size = (64u64);
                } else {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (955 as i32), ((b"Unsupported api version %d\0".as_ptr()) as *const u8), api_version);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                acquire_ptr = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(acquire_size, (3264 as u32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (960 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(acquire_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(acquire_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
                if (!(!(acquire_ptr).is_null())) {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (962 as i32), ((b"No memory for acquire HW\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                if (copy_from_user(acquire_ptr, (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), acquire_size)) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                rc = cam_node_translate_acquire_dev_from_v2(((acquire_ptr) as *mut cam_acquire_dev_cmd_v2), (((&raw mut (acquire_unified__1))) as *mut cam_acquire_dev_cmd_unified));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (977 as i32), ((b"acquire device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                rc = __cam_node_handle_acquire_dev(node, (((&raw mut (acquire_unified__1))) as *mut cam_acquire_dev_cmd_unified));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (985 as i32), ((b"acquire hw failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                rc = cam_node_translate_acquire_dev_to_v2(((acquire_ptr) as *mut cam_acquire_dev_cmd_v2), (((&raw mut (acquire_unified__1))) as *mut cam_acquire_dev_cmd_unified));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (993 as i32), ((b"acquire device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (copy_to_user((((*(cmd)).handle) as *mut core::ffi::c_void), ((acquire_ptr) as *const core::ffi::c_void), acquire_size)) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: acquire_dev_free
            5 => {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_ptr) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_ptr) as *const core::ffi::c_void)); } });
                __kforge_lbl = 18; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_4
            6 => {
                acquire_ptr__3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (copy_from_user((((((&raw mut (api_version__2))) as *mut u32)) as *mut core::ffi::c_void), (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (4u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                if ((api_version__2) == ((((1 as i32)) as u32))) {
                    acquire_size__4 = (32u64);
                } else {
                    if ((api_version__2) == ((((2 as i32)) as u32))) {
                        acquire_size__4 = (120u64);
                    } else {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1023 as i32), ((b"Unsupported api version %d\0".as_ptr()) as *const u8), api_version__2);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                }
                acquire_ptr__3 = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(acquire_size__4, (3264 as u32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1028 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof(acquire_size__4, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof(acquire_size__4, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } });
                if (!(!(acquire_ptr__3).is_null())) {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1030 as i32), ((b"No memory for acquire HW\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                if (copy_from_user(acquire_ptr__3, (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), acquire_size__4)) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                if ((api_version__2) == ((((1 as i32)) as u32))) {
                    struct_version = (*(((acquire_ptr__3) as *mut cam_acquire_hw_cmd_v1))).struct_version;
                    if ((struct_version) != (api_version__2)) {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1047 as i32), ((b"Unmatched struct api version %u and struct version %u\0".as_ptr()) as *const u8), api_version__2, struct_version);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        __kforge_lbl = 7; continue '__kforge_sm;
                    }
                    rc = __cam_node_handle_acquire_hw_v1(node, ((acquire_ptr__3) as *mut cam_acquire_hw_cmd_v1));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1055 as i32), ((b"acquire hw failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 7; continue '__kforge_sm;
                    }
                } else {
                    if ((api_version__2) == ((((2 as i32)) as u32))) {
                        struct_version = (*(((acquire_ptr__3) as *mut cam_acquire_hw_cmd_v2))).struct_version;
                        if ((struct_version) != (api_version__2)) {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1064 as i32), ((b"Unmatched struct api version %u and struct version %u\0".as_ptr()) as *const u8), api_version__2, struct_version);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            __kforge_lbl = 7; continue '__kforge_sm;
                        }
                        rc = __cam_node_handle_acquire_hw_v2(node, ((acquire_ptr__3) as *mut cam_acquire_hw_cmd_v2));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1072 as i32), ((b"acquire hw failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                            __kforge_lbl = 7; continue '__kforge_sm;
                        }
                    }
                }
                if (copy_to_user((((*(cmd)).handle) as *mut core::ffi::c_void), ((acquire_ptr__3) as *const core::ffi::c_void), acquire_size__4)) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                }
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: acquire_free
            7 => {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_ptr__3) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_ptr__3) as *const core::ffi::c_void)); } });
                __kforge_lbl = 18; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_5
            8 => {
                {
                    if (copy_from_user((((((&raw mut (start))) as *mut cam_start_stop_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    } else {
                        rc = __cam_node_handle_start_dev(node, (((&raw mut (start))) as *mut cam_start_stop_dev_cmd));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1095 as i32), ((b"start device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_6
            9 => {
                {
                    if (copy_from_user((((((&raw mut (stop))) as *mut cam_start_stop_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    } else {
                        rc = __cam_node_handle_stop_dev(node, (((&raw mut (stop))) as *mut cam_start_stop_dev_cmd));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1109 as i32), ((b"stop device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_7
            10 => {
                {
                    if (copy_from_user((((((&raw mut (config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    } else {
                        rc = __cam_node_handle_config_dev(node, (((&raw mut (config))) as *mut cam_config_dev_cmd));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1123 as i32), ((b"config device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_8
            11 => {
                {
                    if (copy_from_user((((((&raw mut (release))) as *mut cam_release_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    } else {
                        rc = __cam_node_handle_release_dev(node, (((&raw mut (release))) as *mut cam_release_dev_cmd));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1137 as i32), ((b"release device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_9
            12 => {
                release_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (copy_from_user((((((&raw mut (api_version__7))) as *mut u32)) as *mut core::ffi::c_void), (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (4u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                if ((api_version__7) == ((((1 as i32)) as u32))) {
                    release_size = (16u64);
                } else {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1156 as i32), ((b"Unsupported api version %d\0".as_ptr()) as *const u8), api_version__7);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                release_ptr = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(release_size, (3264 as u32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1161 as i32)) } else { { { let mut _res__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__9: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__8 = __kvmalloc_node_noprof(release_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__8 = __kvmalloc_node_noprof(release_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__8 } } });
                if (!(!(release_ptr).is_null())) {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1163 as i32), ((b"No memory for release HW\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                if (copy_from_user(release_ptr, (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), release_size)) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 13; continue '__kforge_sm;
                }
                if ((api_version__7) == ((((1 as i32)) as u32))) {
                    rc = __cam_node_handle_release_hw_v1(node, ((release_ptr) as *mut cam_release_hw_cmd_v1));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1178 as i32), ((b"release device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: release_free
            13 => {
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((release_ptr) as *const core::ffi::c_void)); } } else { { kvfree(((release_ptr) as *const core::ffi::c_void)); } });
                __kforge_lbl = 18; continue '__kforge_sm;
                __kforge_lbl = 14;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_10
            14 => {
                {
                    if (copy_from_user((((((&raw mut (flush))) as *mut cam_flush_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (32u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    } else {
                        rc = __cam_node_handle_flush_dev(node, (((&raw mut (flush))) as *mut cam_flush_dev_cmd));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1195 as i32), ((b"flush device failed(rc = %d)\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 15;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_11
            15 => {
                {
                    if (!(cam_debugfs_available())) {
                        { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1204 as i32), ((b"Dump request disabled\0".as_ptr()) as *const u8));
 };
}
 };
                        return (0 as i32);
                    }
                    if (copy_from_user((((((&raw mut (dump))) as *mut cam_dump_req_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (40u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    rc = __cam_node_handle_dump_dev(node, (((&raw mut (dump))) as *mut cam_dump_req_cmd));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1216 as i32), ((b"Dump device %s failed(rc = %d) \0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), rc);
 };
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (dump))) as *mut cam_dump_req_cmd)) as *const core::ffi::c_void), (40u64))) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1223 as i32), ((b"Dump device %s copy_to_user fail\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 16;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_12
            16 => {
                {
                    if (copy_from_user((((((&raw mut (synx_params))) as *mut cam_synx_test_params)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (72u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        __kforge_lbl = 18; continue '__kforge_sm;
                    }
                    rc = __cam_node_handle_synx_test(node, (((((&raw mut (synx_params))) as *mut cam_synx_test_params)) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1240 as i32), ((b"Synx test on %s failed(rc = %d)\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8), rc);
 };
                    }
                    __kforge_lbl = 18; continue '__kforge_sm;
                }
                __kforge_lbl = 17;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_13
            17 => {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_node_handle_ioctl\0".as_ptr()) as *const u8), (1244 as i32), ((b"Unknown op code %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
                rc = ((22 as i32)).wrapping_neg();
                __kforge_lbl = 18;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            18 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

