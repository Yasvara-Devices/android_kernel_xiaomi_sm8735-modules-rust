// ===========================================================================
// LAYER 1: Module Core Logic — cam_jpeg_context
// Source: qcom/opensource/camera-kernel/drivers/cam_jpeg/cam_jpeg_context.c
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
    pub static jpeg_dev_name: [u8; 9] = [99u8, 97u8, 109u8, 45u8, 106u8, 112u8, 101u8, 103u8, 0u8];
    pub static mut cam_jpeg_ctx_state_machine: [cam_ctx_ops; 6] = unsafe { { let mut __init: [cam_ctx_ops; 6] = core::mem::zeroed();
__init[0].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].ioctl_ops.acquire_dev = Some(__cam_jpeg_ctx_acquire_dev_in_available);
__init[1].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].mini_dump_ops = Some(cam_jpeg_context_mini_dump);
__init[2].ioctl_ops.release_dev = Some(__cam_jpeg_ctx_release_dev_in_acquired);
__init[2].ioctl_ops.config_dev = Some(__cam_jpeg_ctx_config_dev_in_acquired);
__init[2].ioctl_ops.stop_dev = Some(__cam_jpeg_ctx_stop_dev_in_acquired);
__init[2].ioctl_ops.flush_dev = Some(__cam_jpeg_ctx_flush_dev_in_acquired);
__init[2].ioctl_ops.dump_dev = Some(__cam_jpeg_ctx_dump_dev_in_acquired);
__init[2].irq_ops = Some(__cam_jpeg_ctx_handle_hw_event);
__init[2].pagefault_ops = Some(cam_jpeg_context_dump_active_request);
__init[2].mini_dump_ops = Some(cam_jpeg_context_mini_dump);
__init[2].evt_inject_ops = Some(cam_jpeg_context_inject_evt);
__init } };
}
use __globals::jpeg_dev_name;
use __globals::cam_jpeg_ctx_state_machine;

// source line 22
unsafe extern "C" fn cam_jpeg_context_dump_active_request(mut data: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((data) as *mut cam_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut pf_args: *mut cam_hw_dump_pf_args = ((args) as *mut cam_hw_dump_pf_args);
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(pf_args).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_dump_active_request\0".as_ptr()) as *const u8), (33 as i32), ((b"Invalid ctx %pK or pf args %pK\0".as_ptr()) as *const u8), ctx, pf_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_context_dump_active_request\0".as_ptr()) as *const u8), (38 as i32), ((b"iommu fault for jpeg ctx %d state %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).state);
 };
    {
        { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_context_dump_active_request\0".as_ptr()) as *const u8), (43 as i32), ((b"Active req_id: %lld, ctx_id: %u\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id);
 };
            rc = cam_context_dump_pf_info_to_hw(ctx, pf_args, (((&raw mut (*(req)).pf_data)) as *mut cam_hw_mgr_pf_request_info));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_dump_active_request\0".as_ptr()) as *const u8), (48 as i32), ((b"Failed to dump pf info ctx_id: %u state: %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).state);
 };
            }
        }
    }
    if ((*(pf_args)).pf_context_info).ctx_found {
        rc = cam_context_send_pf_evt(ctx, pf_args);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_dump_active_request\0".as_ptr()) as *const u8), (56 as i32), ((b"Failed to notify PF event to userspace rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    return rc;
}

// source line 62
unsafe extern "C" fn cam_jpeg_context_mini_dump(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (((!(!(r#priv).is_null()))) || (!(args).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_jpeg_context_mini_dump\0".as_ptr()) as *const u8), (68 as i32), ((b"Invalid param priv %pK args %pK\0".as_ptr()) as *const u8), r#priv, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((r#priv) as *mut cam_context);
    rc = cam_context_mini_dump(ctx, args);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_mini_dump\0".as_ptr()) as *const u8), (75 as i32), ((b"Mini Dump failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 80
unsafe extern "C" fn __cam_jpeg_ctx_acquire_dev_in_available(mut ctx: *mut cam_context, mut args: *mut cam_acquire_dev_cmd_unified) -> i32 {
    let mut rc: i32 = cam_context_acquire_dev_to_hw(ctx, args);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"__cam_jpeg_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (87 as i32), ((b"Unable to Acquire device %d\0".as_ptr()) as *const u8), rc);
 };
    } else {
        (*(ctx)).state = (((2 as i32)) as u32);
    }
    return rc;
}

// source line 94
unsafe extern "C" fn __cam_jpeg_ctx_release_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    cam_common_release_evt_params((*(ctx)).dev_hdl);
    rc = cam_context_release_dev_to_hw(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"__cam_jpeg_ctx_release_dev_in_acquired\0".as_ptr()) as *const u8), (103 as i32), ((b"Unable to release device %d\0".as_ptr()) as *const u8), rc);
 };
    }
    (*(ctx)).state = (((1 as i32)) as u32);
    return rc;
}

// source line 110
unsafe extern "C" fn __cam_jpeg_ctx_dump_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = cam_context_dump_dev_to_hw(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"__cam_jpeg_ctx_dump_dev_in_acquired\0".as_ptr()) as *const u8), (118 as i32), ((b"Failed to dump device, rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 123
unsafe extern "C" fn __cam_jpeg_ctx_flush_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_flush_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flush_args: cam_context_utils_flush_args = core::mem::zeroed::<cam_context_utils_flush_args>();
    (flush_args).cmd = cmd;
    (flush_args).flush_active_req = ((1 as i32)) != 0;
    rc = cam_context_flush_dev_to_hw(ctx, (((&raw mut (flush_args))) as *mut cam_context_utils_flush_args));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_jpeg_ctx_flush_dev_in_acquired\0".as_ptr()) as *const u8), (134 as i32), ((b"Failed to flush device\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 139
unsafe extern "C" fn __cam_jpeg_ctx_config_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    return cam_context_prepare_dev_to_hw(ctx, cmd);
}

// source line 145
unsafe extern "C" fn __cam_jpeg_ctx_handle_buf_done_in_acquired(mut ctx: *mut core::ffi::c_void, mut done_evt_data: *mut core::ffi::c_void) -> i32 {
    let mut buf_done: *mut cam_jpeg_hw_buf_done_evt_data = ((done_evt_data) as *mut cam_jpeg_hw_buf_done_evt_data);
    return cam_context_buf_done_from_hw(((ctx) as *mut cam_context), (*(buf_done)).buf_done_data, (*(buf_done)).evt_id);
}

// source line 153
unsafe extern "C" fn __cam_jpeg_ctx_handle_evt_inducement(mut ctx: *mut core::ffi::c_void, mut inject_evt_arg: *mut core::ffi::c_void) -> i32 {
    return cam_context_apply_evt_injection(((ctx) as *mut cam_context), inject_evt_arg);
}

// source line 158
unsafe extern "C" fn __cam_jpeg_ctx_handle_hw_event(mut ctx: *mut core::ffi::c_void, mut evt_id: u32, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(evt_data).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"__cam_jpeg_ctx_handle_hw_event\0".as_ptr()) as *const u8), (165 as i32), ((b"Invalid parameters ctx %s evt_data: %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_data).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((evt_id) as i128) {
        0 => '__kf_sw_1: {
            rc = __cam_jpeg_ctx_handle_buf_done_in_acquired(ctx, evt_data);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = __cam_jpeg_ctx_handle_evt_inducement(ctx, evt_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"__cam_jpeg_ctx_handle_hw_event\0".as_ptr()) as *const u8), (177 as i32), ((b"Invalid event id: %u\0".as_ptr()) as *const u8), evt_id);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 184
unsafe extern "C" fn __cam_jpeg_ctx_stop_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = cam_context_stop_dev_to_hw(ctx);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"__cam_jpeg_ctx_stop_dev_in_acquired\0".as_ptr()) as *const u8), (191 as i32), ((b"Failed in Stop dev, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return rc;
}

// source line 198
unsafe extern "C" fn cam_jpeg_context_validate_event_notify_injection(mut ctx: *mut cam_context, mut evt_params: *mut cam_hw_inject_evt_param) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut evt_type: u32 = 0 as u32;
    let mut req_id: u64 = (*(evt_params)).req_id;
    evt_type = (((*(evt_params)).u).evt_notify).evt_notify_type;
    match ((evt_type) as i128) {
        4 => '__kf_sw_1: {
            {
                let mut node_evt_params: *mut cam_hw_inject_node_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).node_evt_params)) as *mut cam_hw_inject_node_evt_param);
                match (((*(node_evt_params)).event_type) as i128) {
                    1 => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (220 as i32), ((b"Invalid event type %u for node event injection event cause: %u req id: %llu ctx id: %u dev hdl: %d\0".as_ptr()) as *const u8), (*(node_evt_params)).event_type, (*(node_evt_params)).event_cause, req_id, (*(ctx)).ctx_id, (*(ctx)).dev_hdl);
 };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (227 as i32), ((b"Inject Node evt: event type: %u event cause: %u req id: %llu ctx id: %u dev hdl: %d\0".as_ptr()) as *const u8), (*(node_evt_params)).event_type, (*(node_evt_params)).event_cause, req_id, (*(ctx)).ctx_id, (*(ctx)).dev_hdl);
 };
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut pf_evt_params: *mut cam_hw_inject_pf_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).pf_evt_params)) as *mut cam_hw_inject_pf_evt_param);
                let mut non_fatal_en: bool = false;
                rc = cam_smmu_is_cb_non_fatal_fault_en((*(ctx)).img_iommu_hdl, (((&raw mut (non_fatal_en))) as *mut bool));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (239 as i32), ((b"Fail to query whether device's cb has non-fatal enabled rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                if (!(non_fatal_en)) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (245 as i32), ((b"Fail to inject page fault event notification. Page fault is fatal for JPEG\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (251 as i32), ((b"Inject PF evt: req_id: %llu ctx id: %u dev hdl: %d ctx found: %hhu\0".as_ptr()) as *const u8), req_id, (*(ctx)).ctx_id, (*(ctx)).dev_hdl, (((*(pf_evt_params)).ctx_found) as i32));
 };
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (255 as i32), ((b"Event notification type not supported: %u\0".as_ptr()) as *const u8), evt_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 262
unsafe extern "C" fn cam_jpeg_context_inject_evt(mut context: *mut core::ffi::c_void, mut evt_args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    let mut evt_params: *mut cam_hw_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
    let mut buf_err_params: *mut cam_hw_inject_buffer_error_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_buffer_error_param);
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(evt_args).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_inject_evt\0".as_ptr()) as *const u8), (272 as i32), ((b"invalid params ctx %s event args %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    evt_params = ((evt_args) as *mut cam_hw_inject_evt_param);
    if (((((*(evt_params)).inject_id) as i32)) == ((0 as i32))) {
        buf_err_params = (((&raw mut ((*(evt_params)).u).buf_err_evt)) as *mut cam_hw_inject_buffer_error_param);
        if (((((*(buf_err_params)).sync_error) > ((((153 as i32)) as u32)))) || ((((*(buf_err_params)).sync_error) < ((((203 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_context_inject_evt\0".as_ptr()) as *const u8), (283 as i32), ((b"Inject buffer sync error %u ctx id: %u req id %llu\0".as_ptr()) as *const u8), (*(buf_err_params)).sync_error, (*(ctx)).ctx_id, (*(evt_params)).req_id);
 };
        } else {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_inject_evt\0".as_ptr()) as *const u8), (286 as i32), ((b"Invalid buffer sync error %u\0".as_ptr()) as *const u8), (*(buf_err_params)).sync_error);
 };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        rc = cam_jpeg_context_validate_event_notify_injection(ctx, evt_params);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_inject_evt\0".as_ptr()) as *const u8), (293 as i32), ((b"Event notification injection failed validation rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    if ((*((*(ctx)).hw_mgr_intf)).hw_inject_evt).is_some() {
        (((*((*(ctx)).hw_mgr_intf)).hw_inject_evt).unwrap_unchecked())((*(ctx)).ctxt_to_hw_map, evt_args);
    }
    return rc;
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_context_init(mut ctx: *mut cam_jpeg_context, mut ctx_base: *mut cam_context, mut hw_intf: *mut cam_hw_mgr_intf, mut ctx_id: u32, mut img_iommu_hdl: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_err: {
        if (((!(!(ctx).is_null()))) || ((!(!(ctx_base).is_null())))) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_init\0".as_ptr()) as *const u8), (361 as i32), ((b"Invalid Context\0".as_ptr()) as *const u8));
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (1416u64));
        (*(ctx)).base = ctx_base;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(ctx)).req_base)) as *mut cam_ctx_request)).wrapping_offset((i) as isize))).req_priv = (((((((((&raw mut (*(ctx)).jpeg_req)) as *mut cam_jpeg_request_data)).wrapping_offset((i) as isize))) as *mut cam_jpeg_request_data)) as *mut core::ffi::c_void);
            }
        }
        rc = cam_context_init(ctx_base, (((&raw const (jpeg_dev_name))) as *const u8), (((9 as i32)) as u64), ctx_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_kmd_ops), hw_intf, (((&raw mut (*(ctx)).req_base)) as *mut cam_ctx_request), (((8 as i32)) as u32), img_iommu_hdl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_init\0".as_ptr()) as *const u8), (376 as i32), ((b"Camera Context Base init failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        (*(ctx_base)).state_machine = (((&raw mut (cam_jpeg_ctx_state_machine))) as *mut cam_ctx_ops);
        (*(ctx_base)).ctx_priv = ((ctx) as *mut core::ffi::c_void);
        (*(ctx_base)).max_hw_update_entries = (((20 as i32)) as u32);
        (*(ctx_base)).max_in_map_entries = (((20 as i32)) as u32);
        (*(ctx_base)).max_out_map_entries = (((20 as i32)) as u32);
    } // label: err
    return rc;
    0 as i32
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_context_deinit(mut ctx: *mut cam_jpeg_context) -> i32 {
    if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).base).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_context_deinit\0".as_ptr()) as *const u8), (393 as i32), ((b"Invalid params: %pK\0".as_ptr()) as *const u8), ctx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_context_deinit((*(ctx)).base);
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (1416u64));
    return (0 as i32);
}

