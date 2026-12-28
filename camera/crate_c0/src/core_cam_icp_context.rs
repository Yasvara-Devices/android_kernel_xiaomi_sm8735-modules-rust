// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_context
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/cam_icp_context.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t96_trace_cam_context_state"]
    fn trace_cam_context_state(name: *const u8, ctx: *mut cam_context);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cam_icp_ctx_state_machine: [cam_ctx_ops; 6] = unsafe { { let mut __init: [cam_ctx_ops; 6] = core::mem::zeroed();
__init[0].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].ioctl_ops.acquire_dev = Some(__cam_icp_acquire_dev_in_available);
__init[1].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].mini_dump_ops = Some(cam_icp_context_mini_dump);
__init[2].ioctl_ops.release_dev = Some(__cam_icp_release_dev_in_acquired);
__init[2].ioctl_ops.start_dev = Some(__cam_icp_start_dev_in_acquired);
__init[2].ioctl_ops.config_dev = Some(__cam_icp_config_dev_in_ready);
__init[2].ioctl_ops.flush_dev = Some(__cam_icp_flush_dev_in_ready);
__init[2].ioctl_ops.dump_dev = Some(__cam_icp_dump_dev_in_ready);
__init[2].irq_ops = Some(__cam_icp_ctx_handle_hw_event);
__init[2].pagefault_ops = Some(cam_icp_context_dump_active_request);
__init[2].mini_dump_ops = Some(cam_icp_context_mini_dump);
__init[2].evt_inject_ops = Some(cam_icp_context_inject_evt);
__init[3].ioctl_ops.stop_dev = Some(__cam_icp_stop_dev_in_ready);
__init[3].ioctl_ops.release_dev = Some(__cam_icp_release_dev_in_ready);
__init[3].ioctl_ops.config_dev = Some(__cam_icp_config_dev_in_ready);
__init[3].ioctl_ops.flush_dev = Some(__cam_icp_flush_dev_in_ready);
__init[3].ioctl_ops.dump_dev = Some(__cam_icp_dump_dev_in_ready);
__init[3].irq_ops = Some(__cam_icp_ctx_handle_hw_event);
__init[3].pagefault_ops = Some(cam_icp_context_dump_active_request);
__init[3].mini_dump_ops = Some(cam_icp_context_mini_dump);
__init[3].evt_inject_ops = Some(cam_icp_context_inject_evt);
__init[5].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[5].pagefault_ops = Some(cam_icp_context_dump_active_request);
__init[5].mini_dump_ops = Some(cam_icp_context_mini_dump);
__init[5].evt_inject_ops = Some(cam_icp_context_inject_evt);
__init } };
}
use __globals::cam_icp_ctx_state_machine;

// source line 26
unsafe extern "C" fn cam_icp_context_dump_active_request(mut data: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((data) as *mut cam_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut pf_args: *mut cam_hw_dump_pf_args = ((args) as *mut cam_hw_dump_pf_args);
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(pf_args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (36 as i32), ((b"Invalid ctx %pK or pf args %pK\0".as_ptr()) as *const u8), ctx, pf_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(pf_args)).check_pid {
        rc = cam_context_dump_pf_info_to_hw(ctx, pf_args, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_pf_request_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (44 as i32), ((b"[%s] Failed to check PID info\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        }
        if (((*(pf_args)).pf_pid_found_status) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (48 as i32), ((b"[%s] Client with the issue PID is not detected, stop dumping or notifying to the userspace, wait for the next handler to check\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8));
 };
        }
        return (0 as i32);
    }
    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (53 as i32), ((b"[%s] iommu fault for icp ctx %d state %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).state);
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
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (57 as i32), ((b"[%s] ctx[%u]: Active req_id: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
            rc = cam_context_dump_pf_info_to_hw(ctx, pf_args, (((&raw mut (*(req)).pf_data)) as *mut cam_hw_mgr_pf_request_info));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (62 as i32), ((b"[%s] ctx[%u]: Failed to dump pf info.ctx->state: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).state);
 };
            }
        }
    }
    if ((*(pf_args)).pf_context_info).ctx_found {
        rc = cam_context_send_pf_evt(ctx, pf_args);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_dump_active_request\0".as_ptr()) as *const u8), (76 as i32), ((b"[%s] ctx[%u]: Failed to notify PF event to userspace rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, rc);
 };
        }
    }
    return rc;
}

// source line 82
unsafe extern "C" fn cam_icp_context_mini_dump(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    if (((!(!(r#priv).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_mini_dump\0".as_ptr()) as *const u8), (88 as i32), ((b"Invalid priv %pK args %pK\0".as_ptr()) as *const u8), r#priv, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx = ((r#priv) as *mut cam_context);
    rc = cam_context_mini_dump(ctx, args);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_mini_dump\0".as_ptr()) as *const u8), (96 as i32), ((b"[%s] ctx[%u]: Mini Dump failed rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, rc);
 };
    }
    return rc;
}

// source line 101
unsafe extern "C" fn __cam_icp_acquire_dev_in_available(mut ctx: *mut cam_context, mut args: *mut cam_acquire_dev_cmd_unified) -> i32 {
    let mut rc: i32 = cam_context_acquire_dev_to_hw(ctx, args);
    if (!((rc) != 0)) {
        (*(ctx)).state = (((2 as i32)) as u32);
        trace_cam_context_state((((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8), ctx);
    }
    return rc;
}

// source line 115
unsafe extern "C" fn __cam_icp_release_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    cam_common_release_evt_params((*(ctx)).dev_hdl);
    rc = cam_context_release_dev_to_hw(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_release_dev_in_acquired\0".as_ptr()) as *const u8), (125 as i32), ((b"[%s] ctx[%u]: Unable to release device\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
    }
    (*(ctx)).state = (((1 as i32)) as u32);
    trace_cam_context_state((((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8), ctx);
    return rc;
}

// source line 132
unsafe extern "C" fn __cam_icp_start_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = cam_context_start_dev_to_hw(ctx, cmd);
    if (!((rc) != 0)) {
        (*(ctx)).state = (((3 as i32)) as u32);
        trace_cam_context_state((((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8), ctx);
    }
    return rc;
}

// source line 146
unsafe extern "C" fn __cam_icp_dump_dev_in_ready(mut ctx: *mut cam_context, mut cmd: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = cam_context_dump_dev_to_hw(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_dump_dev_in_ready\0".as_ptr()) as *const u8), (155 as i32), ((b"[%s] ctx[%u]: Failed to dump device\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
    }
    return rc;
}

// source line 160
unsafe extern "C" fn __cam_icp_flush_dev_in_ready(mut ctx: *mut cam_context, mut cmd: *mut cam_flush_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flush_args: cam_context_utils_flush_args = core::mem::zeroed::<cam_context_utils_flush_args>();
    (flush_args).cmd = cmd;
    (flush_args).flush_active_req = ((0 as i32)) != 0;
    rc = cam_context_flush_dev_to_hw(ctx, (((&raw mut (flush_args))) as *mut cam_context_utils_flush_args));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_flush_dev_in_ready\0".as_ptr()) as *const u8), (172 as i32), ((b"[%s] ctx[%u]: Failed to flush device\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
    }
    return rc;
}

// source line 177
unsafe extern "C" fn __cam_icp_config_dev_in_ready(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut packet_addr: u64 = 0 as u64;
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut remain_len: u64 = 0 as u64;
    '__lbl_put_cpu_buf: {
        remain_len = (0 as u64);
        rc = cam_mem_get_cpu_buf((((*(cmd)).packet_handle) as i32), (((&raw mut (packet_addr))) as *mut u64), (((&raw mut (len))) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_config_dev_in_ready\0".as_ptr()) as *const u8), (191 as i32), ((b"[%s][%d] Can not get packet address\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
        remain_len = len;
        if ((((len) < ((64u64)))) || ((((*(cmd)).offset) >= (((len).wrapping_sub((64u64))))))) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_icp_config_dev_in_ready\0".as_ptr()) as *const u8), (202 as i32), ((b"[%s] ctx[%u]: Invalid offset, len: %zu cmd offset: %llu sizeof packet: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, len, (*(cmd)).offset, (64u64));
 };
            break '__lbl_put_cpu_buf;
        }
        { let __old = remain_len; let __nv = __old.wrapping_sub((*(cmd)).offset); remain_len = __nv; __nv };
        packet_u = (((((packet_addr) as *mut u8)).wrapping_offset(((((*(cmd)).offset) as u32)) as isize)) as *mut cam_packet);
        rc = cam_packet_util_copy_pkt_to_kmd(packet_u, (((&raw mut (packet))) as *mut *mut cam_packet), remain_len);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_config_dev_in_ready\0".as_ptr()) as *const u8), (211 as i32), ((b"copying packet to kmd failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_put_cpu_buf;
        }
        if ((((((((((*(packet)).header).op_code) & ((((255 as i32)) as u32)))) == ((((2 as i32)) as u32)))) || (((((((*(packet)).header).op_code) & ((((255 as i32)) as u32)))) == ((((3 as i32)) as u32)))))) || (((((((*(packet)).header).op_code) & ((((255 as i32)) as u32)))) == ((((5 as i32)) as u32))))) {
            rc = cam_context_config_dev_to_hw(ctx, cmd);
        } else {
            rc = cam_context_prepare_dev_to_hw(ctx, cmd);
        }
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_config_dev_in_ready\0".as_ptr()) as *const u8), (227 as i32), ((b"[%s] ctx[%u]:Failed to prepare device\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
        }
        cam_common_mem_free(((packet) as *mut core::ffi::c_void));
    } // label: put_cpu_buf
    cam_mem_put_cpu_buf((((*(cmd)).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 235
unsafe extern "C" fn __cam_icp_stop_dev_in_ready(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = cam_context_stop_dev_to_hw(ctx);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_stop_dev_in_ready\0".as_ptr()) as *const u8), (243 as i32), ((b"[%s] ctx[%u]: Failed to stop device\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
    }
    (*(ctx)).state = (((2 as i32)) as u32);
    trace_cam_context_state((((((&raw mut (*(ctx)).dev_name)) as *mut u8)) as *const u8), ctx);
    return rc;
}

// source line 250
unsafe extern "C" fn __cam_icp_release_dev_in_ready(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = __cam_icp_stop_dev_in_ready(ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_start_stop_dev_cmd));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_release_dev_in_ready\0".as_ptr()) as *const u8), (258 as i32), ((b"[%s] ctx[%u]: Failed to stop device\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
    }
    rc = __cam_icp_release_dev_in_acquired(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_release_dev_in_ready\0".as_ptr()) as *const u8), (262 as i32), ((b"Failed to release device\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 267
unsafe extern "C" fn cam_icp_context_get_error_code(mut err_type: u32) -> u32 {
    match ((err_type) as i128) {
        0 => '__kf_sw_1: {
            return (((1024 as u64)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2048 as u64)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 279
unsafe extern "C" fn __cam_icp_notify_v4l2_err_evt(mut ctx: *mut cam_context, mut err_type: u32, mut err_code: u32, mut request_id: u64) -> i32 {
    let mut req_msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    let mut rc: i32 = 0 as i32;
    (req_msg).session_hdl = (*(ctx)).session_hdl;
    (((req_msg).u).err_msg).device_hdl = (*(ctx)).dev_hdl;
    (((req_msg).u).err_msg).error_type = err_type;
    (((req_msg).u).err_msg).link_hdl = (*(ctx)).link_hdl;
    (((req_msg).u).err_msg).request_id = ((request_id) as u32);
    (((req_msg).u).err_msg).resource_size = (0 as u32);
    (((req_msg).u).err_msg).error_code = err_code;
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_notify_v4l2_err_evt\0".as_ptr()) as *const u8), (298 as i32), ((b"[%s] ctx[%u]: Error in notifying the error time for req id:%lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, request_id);
 };
    }
    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"__cam_icp_notify_v4l2_err_evt\0".as_ptr()) as *const u8), (302 as i32), ((b"[%s] ctx[%u]: notifying error to userspace err type: %d, err code: %u, req id: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, err_type, err_code, request_id);
 };
    return rc;
}

// source line 307
unsafe extern "C" fn cam_icp_ctx_handle_fatal_error(mut ctx: *mut core::ffi::c_void, mut err_evt_data: *mut core::ffi::c_void) -> i32 {
    let mut err_evt: *mut cam_icp_hw_error_evt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_error_evt_data);
    let mut err_code: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    err_evt = ((err_evt_data) as *mut cam_icp_hw_error_evt_data);
    err_code = cam_icp_context_get_error_code((*(err_evt)).err_type);
    rc = __cam_icp_notify_v4l2_err_evt(((ctx) as *mut cam_context), (((3 as i32)) as u32), err_code, (*(err_evt)).req_id);
    return rc;
}

// source line 322
unsafe extern "C" fn cam_icp_ctx_handle_buf_done_in_ready(mut ctx: *mut core::ffi::c_void, mut done_evt_data: *mut core::ffi::c_void) -> i32 {
    let mut buf_done: *mut cam_icp_hw_buf_done_evt_data = ((done_evt_data) as *mut cam_icp_hw_buf_done_evt_data);
    return cam_context_buf_done_from_hw(((ctx) as *mut cam_context), (*(buf_done)).buf_done_data, (*(buf_done)).evt_id);
}

// source line 330
unsafe extern "C" fn cam_icp_ctx_handle_error_inducement(mut ctx: *mut core::ffi::c_void, mut inject_evt_arg: *mut core::ffi::c_void) -> i32 {
    return cam_context_apply_evt_injection(((ctx) as *mut cam_context), inject_evt_arg);
}

// source line 335
unsafe extern "C" fn __cam_icp_ctx_handle_hw_event(mut ctx: *mut core::ffi::c_void, mut evt_id: u32, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(evt_data).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_ctx_handle_hw_event\0".as_ptr()) as *const u8), (342 as i32), ((b"Invalid ctx  %s and event data %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_data).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((evt_id) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_icp_ctx_handle_buf_done_in_ready(ctx, evt_data);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_icp_ctx_handle_fatal_error(ctx, evt_data);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = cam_icp_ctx_handle_error_inducement(ctx, evt_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__cam_icp_ctx_handle_hw_event\0".as_ptr()) as *const u8), (357 as i32), ((b"Invalid event id: %u\0".as_ptr()) as *const u8), evt_id);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 364
unsafe extern "C" fn cam_icp_context_validate_event_notify_injection(mut ctx: *mut cam_context, mut evt_params: *mut cam_hw_inject_evt_param) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut evt_type: u32 = 0 as u32;
    let mut req_id: u64 = (*(evt_params)).req_id;
    evt_type = (((*(evt_params)).u).evt_notify).evt_notify_type;
    match ((evt_type) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut err_evt_params: *mut cam_hw_inject_err_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).err_evt_params)) as *mut cam_hw_inject_err_evt_param);
                match (((*(err_evt_params)).err_type) as i128) {
                    3 | 5 => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (387 as i32), ((b"[%s] ctx[%u]: Invalid error type: %u for error event injection err code: %u req id: %llu dev hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(err_evt_params)).err_type, (*(err_evt_params)).err_code, req_id, (*(ctx)).dev_hdl);
 };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (394 as i32), ((b"[%s] ctx[%u]: Inject ERR evt: err code: %u err type: %u req id: %llu dev hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(err_evt_params)).err_code, (*(err_evt_params)).err_type, req_id, (*(ctx)).dev_hdl);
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
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (406 as i32), ((b"[%s] ctx[%u]: Fail to query whether device's cb has non-fatal enabled rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, rc);
 };
                    return rc;
                }
                if (!(non_fatal_en)) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (413 as i32), ((b"[%s] ctx[%u]: Fail to inject page fault event notification. Page fault is fatal for ICP\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (420 as i32), ((b"[%s] ctx[%u]: Inject PF evt: req_id: %llu dev hdl: %d ctx found: %hhu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, req_id, (*(ctx)).dev_hdl, (((*(pf_evt_params)).ctx_found) as i32));
 };
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (425 as i32), ((b"[%s] ctx[%u]: Event notification type not supported: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, evt_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 432
unsafe extern "C" fn cam_icp_context_inject_evt(mut context: *mut core::ffi::c_void, mut evt_args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    let mut evt_params: *mut cam_hw_inject_evt_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_evt_param);
    let mut buf_err_params: *mut cam_hw_inject_buffer_error_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_inject_buffer_error_param);
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(evt_args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_inject_evt\0".as_ptr()) as *const u8), (442 as i32), ((b"invalid params ctx %s event args %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    evt_params = ((evt_args) as *mut cam_hw_inject_evt_param);
    if (((((*(evt_params)).inject_id) as i32)) == ((0 as i32))) {
        buf_err_params = (((&raw mut ((*(evt_params)).u).buf_err_evt)) as *mut cam_hw_inject_buffer_error_param);
        if (((((*(buf_err_params)).sync_error) > ((((102 as i32)) as u32)))) || ((((*(buf_err_params)).sync_error) < ((((152 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_context_inject_evt\0".as_ptr()) as *const u8), (454 as i32), ((b"[%s] ctx[%u]: Inject buffer sync error %u req id %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(buf_err_params)).sync_error, (*(evt_params)).req_id);
 };
        } else {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_inject_evt\0".as_ptr()) as *const u8), (458 as i32), ((b"[%s] ctx[%u]: Invalid buffer sync error %u req id %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(buf_err_params)).sync_error, (*(evt_params)).req_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        rc = cam_icp_context_validate_event_notify_injection(ctx, evt_params);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_inject_evt\0".as_ptr()) as *const u8), (466 as i32), ((b"[%s] ctx[%u]: Event notification injection failed validation rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, rc);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((*((*(ctx)).hw_mgr_intf)).hw_inject_evt).is_some() {
        (((*((*(ctx)).hw_mgr_intf)).hw_inject_evt).unwrap_unchecked())((*(ctx)).ctxt_to_hw_map, evt_args);
    }
    return rc;
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_context_init(mut ctx: *mut cam_icp_context, mut hw_intf: *mut cam_hw_mgr_intf, mut ctx_id: u32, mut img_iommu_hdl: i32, mut icp_dev_name: *const u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        if (((((((!(!(ctx).is_null()))) || ((!(!((*(ctx)).base).is_null()))))) || ((!(!(hw_intf).is_null()))))) || ((!(!(icp_dev_name).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_init\0".as_ptr()) as *const u8), (548 as i32), ((b"Invalid params: ctx: %s hw intf: %s dev name: %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(hw_intf).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(icp_dev_name).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        rc = cam_context_init((*(ctx)).base, icp_dev_name, (((8 as i32)) as u64), ctx_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_kmd_ops), hw_intf, (((&raw mut (*(ctx)).req_base)) as *mut cam_ctx_request), (((8 as i32)) as u32), img_iommu_hdl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_init\0".as_ptr()) as *const u8), (556 as i32), ((b"[%s] Camera Context Base init failed\0".as_ptr()) as *const u8), icp_dev_name);
 };
            break '__lbl_err;
        }
        (*((*(ctx)).base)).state_machine = (((&raw mut (cam_icp_ctx_state_machine))) as *mut cam_ctx_ops);
        (*((*(ctx)).base)).ctx_priv = ((ctx) as *mut core::ffi::c_void);
        (*((*(ctx)).base)).max_hw_update_entries = (((20 as i32)) as u32);
        (*((*(ctx)).base)).max_in_map_entries = (((20 as i32)) as u32);
        (*((*(ctx)).base)).max_out_map_entries = (((20 as i32)) as u32);
        (*(ctx)).ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: err
    return rc;
    0 as i32
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_context_deinit(mut ctx: *mut cam_icp_context) -> i32 {
    if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).base).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_context_deinit\0".as_ptr()) as *const u8), (574 as i32), ((b"Invalid params: %pK\0".as_ptr()) as *const u8), ctx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_context_deinit((*(ctx)).base);
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (1184u64));
    return (0 as i32);
}

