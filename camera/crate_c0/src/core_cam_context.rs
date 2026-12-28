// ===========================================================================
// LAYER 1: Module Core Logic — cam_context
// Source: qcom/opensource/camera-kernel/drivers/cam_core/cam_context.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn cam_context_handle_hw_event(mut context: *mut core::ffi::c_void, mut evt_id: u32, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).state_machine).is_null())))) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_hw_event\0".as_ptr()) as *const u8), (23 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).irq_ops).is_some() {
        rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).irq_ops).unwrap_unchecked())(((ctx) as *mut core::ffi::c_void), evt_id, evt_data);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_hw_event\0".as_ptr()) as *const u8), (33 as i32), ((b"No function to handle event %d in dev %d, state %d\0".as_ptr()) as *const u8), evt_id, (*(ctx)).dev_hdl, (*(ctx)).state);
 };
}
 };
    }
    return rc;
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_shutdown(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd: cam_release_dev_cmd = core::mem::zeroed::<cam_release_dev_cmd>();
    if (((((*(ctx)).state) > ((((1 as i32)) as u32)))) && ((((*(ctx)).state) < ((((6 as i32)) as u32))))) {
        (cmd).session_handle = (*(ctx)).session_hdl;
        (cmd).dev_handle = (*(ctx)).dev_hdl;
        rc = cam_context_handle_release_dev(ctx, (((&raw mut (cmd))) as *mut cam_release_dev_cmd));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_shutdown\0".as_ptr()) as *const u8), (49 as i32), ((b"context release failed for dev_name %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        } else {
            cam_context_putref(ctx);
        }
    } else {
        { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_shutdown\0".as_ptr()) as *const u8), (55 as i32), ((b"dev %s context id %u state %d invalid to release hdl\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).state);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    if (((*(ctx)).dev_hdl) != (((1 as i32)).wrapping_neg())) {
        rc = cam_destroy_device_hdl((*(ctx)).dev_hdl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_shutdown\0".as_ptr()) as *const u8), (64 as i32), ((b"destroy device hdl failed for node %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        } else {
            (*(ctx)).dev_hdl = ((1 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_get_dev_info(mut ctx: *mut cam_context, mut info: *mut cam_req_mgr_device_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_get_dev_info\0".as_ptr()) as *const u8), (78 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(info).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_get_dev_info\0".as_ptr()) as *const u8), (83 as i32), ((b"Invalid get device info payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).get_dev_info).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).get_dev_info).unwrap_unchecked())(ctx, info);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_get_dev_info\0".as_ptr()) as *const u8), (93 as i32), ((b"No get device info in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_link(mut ctx: *mut cam_context, mut link: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_link\0".as_ptr()) as *const u8), (107 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(link).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_link\0".as_ptr()) as *const u8), (112 as i32), ((b"Invalid link payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).link).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).link).unwrap_unchecked())(ctx, link);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_link\0".as_ptr()) as *const u8), (121 as i32), ((b"No crm link in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_unlink(mut ctx: *mut cam_context, mut unlink: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_unlink\0".as_ptr()) as *const u8), (135 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(unlink).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_unlink\0".as_ptr()) as *const u8), (140 as i32), ((b"Invalid unlink payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).unlink).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).unlink).unwrap_unchecked())(ctx, unlink);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_unlink\0".as_ptr()) as *const u8), (150 as i32), ((b"No crm unlink in dev %d, name %s, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_apply_req(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_apply_req\0".as_ptr()) as *const u8), (164 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(apply).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_apply_req\0".as_ptr()) as *const u8), (169 as i32), ((b"Invalid apply request payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).apply_req).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).apply_req).unwrap_unchecked())(ctx, apply);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_apply_req\0".as_ptr()) as *const u8), (179 as i32), ((b"No crm apply req in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_notify_frame_skip(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_notify_frame_skip\0".as_ptr()) as *const u8), (194 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(apply).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_notify_frame_skip\0".as_ptr()) as *const u8), (199 as i32), ((b"Invalid apply request payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).notify_frame_skip).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).notify_frame_skip).unwrap_unchecked())(ctx, apply);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_crm_notify_frame_skip\0".as_ptr()) as *const u8), (210 as i32), ((b"No crm notify_frame_skip in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_flush_req(mut ctx: *mut cam_context, mut flush: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_flush_req\0".as_ptr()) as *const u8), (222 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).flush_req).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).flush_req).unwrap_unchecked())(ctx, flush);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (3 as i32), ((b"cam_context_handle_crm_flush_req\0".as_ptr()) as *const u8), (232 as i32), ((b"No crm flush req in dev %d, state %d, name %s\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state, (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_process_evt(mut ctx: *mut cam_context, mut process_evt: *mut cam_req_mgr_link_evt_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_process_evt\0".as_ptr()) as *const u8), (246 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).process_evt).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).process_evt).unwrap_unchecked())(ctx, process_evt);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_crm_process_evt\0".as_ptr()) as *const u8), (257 as i32), ((b"No crm process evt in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_crm_dump_req(mut ctx: *mut cam_context, mut dump: *mut cam_req_mgr_dump_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_dump_req\0".as_ptr()) as *const u8), (270 as i32), ((b"Invalid Context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_dump_req\0".as_ptr()) as *const u8), (275 as i32), ((b"Context %s ctx_id %d is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).dump_req).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).crm_ops).dump_req).unwrap_unchecked())(ctx, dump);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_crm_dump_req\0".as_ptr()) as *const u8), (285 as i32), ((b"No crm dump req for %s dev %d, state %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_mini_dump_from_hw(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_mini_dump_from_hw\0".as_ptr()) as *const u8), (299 as i32), ((b"Context [id %d name:%s] is not ready\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(ctx)).state) >= ((((1 as i32)) as u32)))) && ((((*(ctx)).state) < ((((6 as i32)) as u32))))) {
        if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).mini_dump_ops).is_some() {
            rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).mini_dump_ops).unwrap_unchecked())(((ctx) as *mut core::ffi::c_void), args);
        } else {
            { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_mini_dump_from_hw\0".as_ptr()) as *const u8), (308 as i32), ((b"No dump ctx in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        }
    }
    return rc;
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_dump_pf_info(mut data: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((data) as *mut cam_context);
    let mut pf_args: *mut cam_hw_dump_pf_args = ((args) as *mut cam_hw_dump_pf_args);
    let mut rc: i32 = (0 as i32);
    if (!(!(pf_args).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_dump_pf_info\0".as_ptr()) as *const u8), (320 as i32), ((b"PF args is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_dump_pf_info\0".as_ptr()) as *const u8), (325 as i32), ((b"Context is NULL\0".as_ptr()) as *const u8));
 };
        if ((*(pf_args)).pf_context_info).force_send_pf_evt {
            rc = cam_context_send_pf_evt(ctx, pf_args);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_dump_pf_info\0".as_ptr()) as *const u8), (330 as i32), ((b"Failed to notify PF event to userspace rc: %d\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_dump_pf_info\0".as_ptr()) as *const u8), (336 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if (((((*(ctx)).state) > ((((1 as i32)) as u32)))) && ((((*(ctx)).state) < ((((6 as i32)) as u32))))) {
        if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).pagefault_ops).is_some() {
            rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).pagefault_ops).unwrap_unchecked())(((ctx) as *mut core::ffi::c_void), ((pf_args) as *mut core::ffi::c_void));
        } else {
            { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_dump_pf_info\0".as_ptr()) as *const u8), (348 as i32), ((b"No dump ctx in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        }
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_message(mut ctx: *mut cam_context, mut msg_type: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_message\0".as_ptr()) as *const u8), (362 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(ctx)).state) > ((((1 as i32)) as u32)))) && ((((*(ctx)).state) < ((((6 as i32)) as u32))))) {
        if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).msg_cb_ops).is_some() {
            rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).msg_cb_ops).unwrap_unchecked())(((ctx) as *mut core::ffi::c_void), msg_type, data);
        } else {
            { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_handle_message\0".as_ptr()) as *const u8), (374 as i32), ((b"No message handler for ctx %d, state %d msg_type :%d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state, msg_type);
 };
        }
    }
    return rc;
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_acquire_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_acquire_dev_cmd_unified) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_acquire_dev\0".as_ptr()) as *const u8), (388 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_acquire_dev\0".as_ptr()) as *const u8), (393 as i32), ((b"Invalid acquire device command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).acquire_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).acquire_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_acquire_dev\0".as_ptr()) as *const u8), (403 as i32), ((b"No acquire device in dev %d, state %d\0".as_ptr()) as *const u8), (*(cmd)).dev_handle, (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ctx)).req_size))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
        }
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_acquire_hw(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_acquire_hw\0".as_ptr()) as *const u8), (428 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(args).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_acquire_hw\0".as_ptr()) as *const u8), (433 as i32), ((b"Invalid acquire device hw command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).acquire_hw).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).acquire_hw).unwrap_unchecked())(ctx, args);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_acquire_hw\0".as_ptr()) as *const u8), (443 as i32), ((b"No acquire hw for dev %s, state %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_release_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_release_dev\0".as_ptr()) as *const u8), (458 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_release_dev\0".as_ptr()) as *const u8), (463 as i32), ((b"Invalid release device command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).release_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).release_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_release_dev\0".as_ptr()) as *const u8), (473 as i32), ((b"No release device in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_release_hw(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_release_hw\0".as_ptr()) as *const u8), (487 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(args).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_release_hw\0".as_ptr()) as *const u8), (492 as i32), ((b"Invalid release HW command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).release_hw).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).release_hw).unwrap_unchecked())(ctx, args);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_release_hw\0".as_ptr()) as *const u8), (502 as i32), ((b"No release hw for dev %s, state %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_flush_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_flush_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_flush_dev\0".as_ptr()) as *const u8), (516 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_flush_dev\0".as_ptr()) as *const u8), (521 as i32), ((b"Invalid flush device command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).flush_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).flush_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_handle_flush_dev\0".as_ptr()) as *const u8), (531 as i32), ((b"No flush device in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_config_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_config_dev\0".as_ptr()) as *const u8), (544 as i32), ((b"context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_config_dev\0".as_ptr()) as *const u8), (549 as i32), ((b"Invalid config device command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).config_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).config_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (3 as i32), ((b"cam_context_handle_config_dev\0".as_ptr()) as *const u8), (559 as i32), ((b"No config device in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        rc = ((71 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_start_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).state_machine).is_null())))) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_start_dev\0".as_ptr()) as *const u8), (573 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_start_dev\0".as_ptr()) as *const u8), (578 as i32), ((b"Invalid start device command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).start_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).start_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_start_dev\0".as_ptr()) as *const u8), (589 as i32), ((b"No start device in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_stop_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).state_machine).is_null())))) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_stop_dev\0".as_ptr()) as *const u8), (602 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_stop_dev\0".as_ptr()) as *const u8), (607 as i32), ((b"Invalid stop device command payload\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).stop_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).stop_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_handle_stop_dev\0".as_ptr()) as *const u8), (618 as i32), ((b"No stop device in dev %d, name %s state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
    }
    (*(ctx)).last_flush_req = (0 as u32);
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_info_dump(mut context: *mut core::ffi::c_void, mut id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).state_machine).is_null())))) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_info_dump\0".as_ptr()) as *const u8), (633 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).dumpinfo_ops).is_some() {
        rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).dumpinfo_ops).unwrap_unchecked())(((ctx) as *mut core::ffi::c_void), id);
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_handle_info_dump\0".as_ptr()) as *const u8), (646 as i32), ((b"Dump for id %u failed on ctx_id %u name %s state %d\0".as_ptr()) as *const u8), id, (*(ctx)).ctx_id, (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
    }
    return rc;
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_dump_dev(mut ctx: *mut cam_context, mut cmd: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(ctx).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_dump_dev\0".as_ptr()) as *const u8), (657 as i32), ((b"Invalid Context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_dump_dev\0".as_ptr()) as *const u8), (663 as i32), ((b"Context %s ctx_id %d is not ready\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cmd).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_dump_dev\0".as_ptr()) as *const u8), (670 as i32), ((b"Context %s ctx_id %d Invalid dump command payload\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_dump_dev\0".as_ptr()) as *const u8), (676 as i32), ((b"dump device in dev %d, name %s state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
}
 };
    if ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).dump_dev).is_some() {
        rc = (((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).ioctl_ops).dump_dev).unwrap_unchecked())(ctx, cmd);
    } else {
        { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_handle_dump_dev\0".as_ptr()) as *const u8), (682 as i32), ((b"No dump device in dev %d, name %s state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_handle_hw_recovery(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        ctx = ((r#priv) as *mut cam_context);
        rc = (0 as i32);
        if (!(!(ctx).is_null())) {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_handle_hw_recovery\0".as_ptr()) as *const u8), (694 as i32), ((b"null context\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
        if (((*(ctx)).state) != ((((5 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_hw_recovery\0".as_ptr()) as *const u8), (701 as i32), ((b"skipping recovery for ctx:%d dev:%s in state:%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).state);
 };
}
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_handle_hw_recovery\0".as_ptr()) as *const u8), (704 as i32), ((b"try hw recovery for ctx:%d dev:%s\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
        if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).recovery_ops).is_some() {
            rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).recovery_ops).unwrap_unchecked())(r#priv, data);
        } else {
            { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_handle_hw_recovery\0".as_ptr()) as *const u8), (709 as i32), ((b"no recovery op in state:%d for ctx:%d dev:%s\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        }
    } // label: end
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_init(mut ctx: *mut cam_context, mut dev_name: *const u8, mut dev_id: u64, mut ctx_id: u32, mut crm_node_intf: *mut cam_req_mgr_kmd_ops, mut hw_mgr_intf: *mut cam_hw_mgr_intf, mut req_list: *mut cam_ctx_request, mut req_size: u32, mut img_iommu_hdl: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(ctx).is_null()))) || ((!(!(hw_mgr_intf).is_null()))))) || ((!(!(req_list).is_null())))) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_init\0".as_ptr()) as *const u8), (728 as i32), ((b"Invalid input parameters\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (512u64));
    (*(ctx)).dev_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).link_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).session_hdl = ((1 as i32)).wrapping_neg();
    INIT_LIST_HEAD((((&raw mut (*(ctx)).list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex), ((b"&ctx->ctx_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).sync_mutex)) as *mut mutex), ((b"&ctx->sync_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        (*((((&raw mut (*(ctx)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    sized_strscpy((((&raw mut (*(ctx)).dev_name)) as *mut u8), dev_name, (((20 as i32)) as u64));
    (*(ctx)).dev_id = dev_id;
    (*(ctx)).ctx_id = ctx_id;
    (*(ctx)).last_flush_req = (0 as u32);
    (*(ctx)).ctx_crm_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    (*(ctx)).crm_ctx_intf = crm_node_intf;
    (*(ctx)).hw_mgr_intf = hw_mgr_intf;
    (*(ctx)).irq_cb_intf = Some(cam_context_handle_hw_event);
    INIT_LIST_HEAD((((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
    (*(ctx)).req_list = req_list;
    (*(ctx)).req_size = req_size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (req_size))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
            ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).ctx = ctx;
            ((*((*(ctx)).req_list).wrapping_offset((i) as isize))).index = ((i) as u32);
        }
    }
    (*(ctx)).state = (((1 as i32)) as u32);
    (*(ctx)).state_machine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_ops);
    (*(ctx)).ctx_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(ctx)).img_iommu_hdl = img_iommu_hdl;
    (*(ctx)).dbg_timestamp = (0 as u64);
    (*(ctx)).dbg_frame = (0 as u64);
    (*(ctx)).exlink = ((1 as i32)).wrapping_neg();
    (*(ctx)).batchsize = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_deinit(mut ctx: *mut cam_context) -> i32 {
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_deinit\0".as_ptr()) as *const u8), (788 as i32), ((b"Device did not shutdown cleanly\0".as_ptr()) as *const u8));
 };
    }
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (512u64));
    return (0 as i32);
}

// source line 795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_putref(mut ctx: *mut cam_context) {
    if (kref_read((((((&raw mut (*(ctx)).refcount)) as *mut kref)) as *const kref))) != 0 {
        kref_put((((&raw mut (*(ctx)).refcount)) as *mut kref), Some(cam_node_put_ctxt_to_free_list));
    } else {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"ctx %s %d state %d devhdl %X\n\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).state, (*(ctx)).dev_hdl);
    __kabi_asm_camera_c0_cam_context_1();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_putref\0".as_ptr()) as *const u8), (806 as i32), ((b"ctx device hdl %ld, ref count %d, dev_name %s\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, refcount_read((((((&raw mut ((*(ctx)).refcount).refcount)) as *mut refcount_struct)) as *const refcount_struct)), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
}

// source line 809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_getref(mut ctx: *mut cam_context) {
    if ((kref_get_unless_zero((((&raw mut (*(ctx)).refcount)) as *mut kref))) == ((0 as i32))) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s fail\n\0".as_ptr()) as *const u8), ((b"cam_context_getref\0".as_ptr()) as *const u8));
    __kabi_asm_camera_c0_cam_context_2();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_context_getref\0".as_ptr()) as *const u8), (818 as i32), ((b"ctx device hdl %ld, ref count %d, dev_name %s\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, refcount_read((((((&raw mut ((*(ctx)).refcount).refcount)) as *mut refcount_struct)) as *const refcount_struct)), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
}
 };
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_context_add_evt_inject(mut ctx: *mut cam_context, mut evt_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(ctx)).state_machine).is_null())) {
        { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_context_add_evt_inject\0".as_ptr()) as *const u8), (826 as i32), ((b"Context is not ready\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    if (((((*(ctx)).state) > ((((1 as i32)) as u32)))) && ((((*(ctx)).state) < ((((6 as i32)) as u32))))) {
        if (((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).evt_inject_ops).is_some() {
            rc = ((((*((*(ctx)).state_machine).wrapping_offset(((*(ctx)).state) as isize))).evt_inject_ops).unwrap_unchecked())(((ctx) as *mut core::ffi::c_void), evt_args);
        } else {
            { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_context_add_evt_inject\0".as_ptr()) as *const u8), (838 as i32), ((b"No evt inject ops in dev %d, state %d\0".as_ptr()) as *const u8), (*(ctx)).dev_hdl, (*(ctx)).state);
 };
        }
    } else {
        rc = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ctx)).ctx_mutex)) as *mut mutex));
    return rc;
}

