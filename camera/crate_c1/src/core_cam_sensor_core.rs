// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor/cam_sensor_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c1_t12_trace_cam_apply_req"]
    fn trace_cam_apply_req(entity: *const u8, id: u32, req_id: u64, link_hdl: i32);
    #[link_name = "__kabi_wrap_camera_c1_t12_trace_cam_i2c_write_log_event"]
    fn trace_cam_i2c_write_log_event(flag_name: *const u8, device_name: *const u8, req_id: u64, j: i32, w_r_status: *const u8, reg_addr: u32, reg_data: u32);
    #[link_name = "__kabi_wrap_camera_c1_t12_trace_cam_notify_frame_skip"]
    fn trace_cam_notify_frame_skip(entity: *const u8, req_id: u64);
    #[link_name = "__kabi_wrap_camera_c1_t12_trace_opcode_name"]
    fn trace_opcode_name(opcode_value: i32, opcode_name: *const u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut sensor_apply_settings_control_count: i32 = (64 as i32);
    pub static mut sensor_apply_settings_control: [i32; 64] = unsafe { { let mut __init: [i32; 64] = core::mem::zeroed();
__init[0] = (0 as i32);
__init } };
    pub static __param_arr_sensor_apply_settings_control: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((64 as u64)) as u32);
__init.num = (((((&raw mut (sensor_apply_settings_control_count))) as *mut i32)) as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (sensor_apply_settings_control))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_sensor_apply_settings_control: [u8; 30] = [115u8, 101u8, 110u8, 115u8, 111u8, 114u8, 95u8, 97u8, 112u8, 112u8, 108u8, 121u8, 95u8, 115u8, 101u8, 116u8, 116u8, 105u8, 110u8, 103u8, 115u8, 95u8, 99u8, 111u8, 110u8, 116u8, 114u8, 111u8, 108u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_sensor_apply_settings_control: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_sensor_apply_settings_control))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_sensor_apply_settings_control))) as *const kparam_array));
__init } };
}
use __globals::sensor_apply_settings_control_count;
use __globals::sensor_apply_settings_control;
use __globals::__param_arr_sensor_apply_settings_control;
use __globals::__param_str_sensor_apply_settings_control;
use __globals::__param_sensor_apply_settings_control;

// source line 40
unsafe extern "C" fn cam_sensor_notify_v4l2_error_event(mut s_ctrl: *mut cam_sensor_ctrl_t, mut error_type: u32, mut error_code: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut req_msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    (req_msg).session_hdl = ((*(s_ctrl)).bridge_intf).session_hdl;
    (((req_msg).u).err_msg).device_hdl = ((*(s_ctrl)).bridge_intf).device_hdl;
    (((req_msg).u).err_msg).link_hdl = ((*(s_ctrl)).bridge_intf).link_hdl;
    (((req_msg).u).err_msg).error_type = error_type;
    (((req_msg).u).err_msg).request_id = (((*(s_ctrl)).last_applied_req) as u32);
    (((req_msg).u).err_msg).resource_size = (0 as u32);
    (((req_msg).u).err_msg).error_code = error_code;
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_notify_v4l2_error_event\0".as_ptr()) as *const u8), (58 as i32), ((b"v4l2 error event [type: %u code: %u] for req: %llu on %s\0".as_ptr()) as *const u8), error_type, error_code, (*(s_ctrl)).last_applied_req, (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_notify_v4l2_error_event\0".as_ptr()) as *const u8), (67 as i32), ((b"Notifying v4l2 error [type: %u code: %u] failed for req id:%llu on %s\0".as_ptr()) as *const u8), error_type, error_code, (*(s_ctrl)).last_applied_req, (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
    }
    return rc;
}

// source line 72
unsafe extern "C" fn cam_sensor_notify_msg_req_mgr(mut msg_type: u32, mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut msg: cam_req_mgr_notify_msg = { let mut __init: cam_req_mgr_notify_msg = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
    (msg).link_hdl = ((*(s_ctrl)).bridge_intf).link_hdl;
    (msg).dev_hdl = ((*(s_ctrl)).bridge_intf).device_hdl;
    (msg).msg_type = msg_type;
    if ((!(((*(s_ctrl)).bridge_intf).crm_cb).is_null()) && (((*(((*(s_ctrl)).bridge_intf).crm_cb)).add_req).is_some())) {
        rc = (((*(((*(s_ctrl)).bridge_intf).crm_cb)).notify_msg).unwrap_unchecked())((((&raw mut (msg))) as *mut cam_req_mgr_notify_msg));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_notify_msg_req_mgr\0".as_ptr()) as *const u8), (88 as i32), ((b"Notifying req mgr message: %u failed rc: %d\0".as_ptr()) as *const u8), msg_type, rc);
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_notify_msg_req_mgr\0".as_ptr()) as *const u8), (93 as i32), ((b"Successfully notified message : %u to req mgr\0".as_ptr()) as *const u8), msg_type);
 };
}
 };
    return rc;
}

// source line 98
unsafe extern "C" fn cam_sensor_update_req_mgr(mut s_ctrl: *mut cam_sensor_ctrl_t, mut csl_packet: *mut cam_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut add_req: cam_req_mgr_add_request = core::mem::zeroed::<cam_req_mgr_add_request>();
    memset((((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (add_req).link_hdl = ((*(s_ctrl)).bridge_intf).link_hdl;
    (add_req).req_id = ((*(csl_packet)).header).request_id;
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_update_req_mgr\0".as_ptr()) as *const u8), (109 as i32), ((b" Rxed Req Id: %llu\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id);
 };
}
 };
    (add_req).dev_hdl = ((*(s_ctrl)).bridge_intf).device_hdl;
    if ((!(((*(s_ctrl)).bridge_intf).crm_cb).is_null()) && (((*(((*(s_ctrl)).bridge_intf).crm_cb)).add_req).is_some())) {
        rc = (((*(((*(s_ctrl)).bridge_intf).crm_cb)).add_req).unwrap_unchecked())((((&raw mut (add_req))) as *mut cam_req_mgr_add_request));
        if (rc) != 0 {
            if ((rc) == (((53 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_update_req_mgr\0".as_ptr()) as *const u8), (118 as i32), ((b"Adding request: %llu failed with request manager rc: %d, it has been flushed\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, rc);
 };
            } else {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_update_req_mgr\0".as_ptr()) as *const u8), (122 as i32), ((b"Adding request: %llu failed with request manager rc: %d\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, rc);
 };
            }
            return rc;
        }
    }
    cam_debug_record_key_message((5 as i32), (((((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info)) as *mut core::ffi::c_void), (((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), ((((1 as i32)).wrapping_neg()) as u64), ((1 as i32)).wrapping_neg(), (3 as i32));
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_update_req_mgr\0".as_ptr()) as *const u8), (132 as i32), ((b"Successfully add req: %llu to req mgr\0".as_ptr()) as *const u8), (add_req).req_id);
 };
}
 };
    return rc;
}

// source line 136
unsafe extern "C" fn cam_sensor_release_stream_rsc(mut s_ctrl: *mut cam_sensor_ctrl_t) {
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut rc: i32 = 0 as i32;
    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).streamoff_settings)) as *mut i2c_settings_array);
    if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
        (*(i2c_set)).is_settings_valid = ((1 as i32)).wrapping_neg();
        rc = delete_request(i2c_set);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_release_stream_rsc\0".as_ptr()) as *const u8), (148 as i32), ((b"failed while deleting Streamoff settings\0".as_ptr()) as *const u8));
 };
        }
    }
    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).streamon_settings)) as *mut i2c_settings_array);
    if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
        (*(i2c_set)).is_settings_valid = ((1 as i32)).wrapping_neg();
        rc = delete_request(i2c_set);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_release_stream_rsc\0".as_ptr()) as *const u8), (157 as i32), ((b"failed while deleting Streamon settings\0".as_ptr()) as *const u8));
 };
        }
    }
}

// source line 161
unsafe extern "C" fn cam_sensor_release_per_frame_resource(mut s_ctrl: *mut cam_sensor_ctrl_t) {
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if ((((*(s_ctrl)).i2c_data).deferred_frame_update) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                i2c_set = ((((((*(s_ctrl)).i2c_data).deferred_frame_update).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
                if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                    (*(i2c_set)).is_settings_valid = ((1 as i32)).wrapping_neg();
                    rc = delete_request(i2c_set);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_release_per_frame_resource\0".as_ptr()) as *const u8), (176 as i32), ((b"delete deferred frame_update setting for request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                    }
                }
            }
        }
    }
    if ((((*(s_ctrl)).i2c_data).per_frame) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                i2c_set = ((((((*(s_ctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
                if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                    (*(i2c_set)).is_settings_valid = ((1 as i32)).wrapping_neg();
                    rc = delete_request(i2c_set);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_release_per_frame_resource\0".as_ptr()) as *const u8), (190 as i32), ((b"delete per frame setting for request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                    }
                }
            }
        }
    }
    if ((((*(s_ctrl)).i2c_data).frame_skip) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
                i2c_set = ((((((*(s_ctrl)).i2c_data).frame_skip).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
                if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                    (*(i2c_set)).is_settings_valid = ((1 as i32)).wrapping_neg();
                    rc = delete_request(i2c_set);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_release_per_frame_resource\0".as_ptr()) as *const u8), (204 as i32), ((b"delete frame skip setting for request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                    }
                }
            }
        }
    }
    if ((((*(s_ctrl)).i2c_data).bubble_update) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_4; }
                i2c_set = ((((((*(s_ctrl)).i2c_data).bubble_update).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
                if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                    (*(i2c_set)).is_settings_valid = ((1 as i32)).wrapping_neg();
                    rc = delete_request(i2c_set);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_release_per_frame_resource\0".as_ptr()) as *const u8), (218 as i32), ((b"delete bubble update setting for request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                    }
                }
            }
        }
    }
}

// source line 224
unsafe extern "C" fn cam_sensor_handle_res_info(mut res_info: *mut cam_sensor_res_info, mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut idx: u32 = (0 as u32);
    if (((!(!(s_ctrl).is_null()))) || ((!(!(res_info).is_null())))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_handle_res_info\0".as_ptr()) as *const u8), (233 as i32), ((b"Invalid params: res_info: %s, s_ctrl: %s\0".as_ptr()) as *const u8), (if !(res_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(s_ctrl).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = (({ let __a: i64 = (*(s_ctrl)).last_updated_req; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).res_index = core::ptr::read_unaligned(((&raw mut (*(res_info)).res_index)) as *const u16);
    sized_strscpy((((&raw mut ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).caps)) as *mut u8), (((((&raw mut (*(res_info)).caps)) as *mut u8)) as *const u8), (64 as u64));
    ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).width = core::ptr::read_unaligned(((&raw mut (*(res_info)).width)) as *const u32);
    ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).height = core::ptr::read_unaligned(((&raw mut (*(res_info)).height)) as *const u32);
    ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).fps = core::ptr::read_unaligned(((&raw mut (*(res_info)).fps)) as *const u32);
    ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).request_id = (*(s_ctrl)).last_updated_req;
    if ((core::ptr::read_unaligned(((&raw mut (*(res_info)).num_valid_params)) as *const u32)) > ((0 as u32))) {
        if (((((core::ptr::read_unaligned(((&raw mut (*(res_info)).valid_param_mask)) as *const u32)) as u64)) & ((1 as u64)))) != 0 {
            ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).feature_mask = (*((((&raw mut (*(res_info)).params)) as *mut u16)).wrapping_offset(((0 as i32)) as isize));
        }
        if (((((core::ptr::read_unaligned(((&raw mut (*(res_info)).valid_param_mask)) as *const u32)) as u64)) & ((2 as u64)))) != 0 {
            (*(s_ctrl)).num_batched_frames = (((*((((&raw mut (*(res_info)).params)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32);
        }
    }
    (*(s_ctrl)).is_res_info_updated = ((1 as i32)) != 0;
    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_handle_res_info\0".as_ptr()) as *const u8), (265 as i32), ((b"Sensor[%s-%d] Feature: 0x%x updated for request id: %lu, res index: %u, width: %d, height: %d, capability: %s, fps: %u\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(s_ctrl)).soc_info).index, ((((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).feature_mask) as i32), ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).request_id, ((((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).res_index) as i32), ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).width, ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).height, (((&raw mut ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).caps)) as *mut u8), ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).fps);
 };
    return rc;
}

// source line 270
unsafe extern "C" fn cam_sensor_handle_frame_info(mut s_ctrl: *mut cam_sensor_ctrl_t, mut frame_info: *mut cam_sensor_frame_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut msg: cam_req_mgr_notify_msg = { let mut __init: cam_req_mgr_notify_msg = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_handle_frame_info\0".as_ptr()) as *const u8), (280 as i32), ((b"sensor:%d req:%llu frame info: frame sync shift:%llu frame duration:%llu blanking duration:%llu\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, (*(s_ctrl)).last_updated_req, core::ptr::read_unaligned(((&raw mut (*(frame_info)).frame_sync_shift)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(frame_info)).frame_duration)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(frame_info)).blanking_duration)) as *const u64));
 };
}
 };
    if (((!(!(((*(s_ctrl)).bridge_intf).crm_cb).is_null()))) || ((!(((*(((*(s_ctrl)).bridge_intf).crm_cb)).notify_msg).is_some())))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_handle_frame_info\0".as_ptr()) as *const u8), (288 as i32), ((b"Invalid crm_cb:%p or notify_msg:%p\0".as_ptr()) as *const u8), ((*(s_ctrl)).bridge_intf).crm_cb, (if !(((*(s_ctrl)).bridge_intf).crm_cb).is_null() { (*(((*(s_ctrl)).bridge_intf).crm_cb)).notify_msg } else { (Option::<unsafe extern "C" fn(*mut cam_req_mgr_notify_msg) -> i32>::None) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (msg).link_hdl = ((*(s_ctrl)).bridge_intf).link_hdl;
    (msg).req_id = (((*(s_ctrl)).last_updated_req) as u64);
    (msg).dev_hdl = ((*(s_ctrl)).bridge_intf).device_hdl;
    (msg).msg_type = (0 as u32);
    (((msg).u).frame_info).frame_sync_shift = core::ptr::read_unaligned(((&raw mut (*(frame_info)).frame_sync_shift)) as *const u64);
    (((msg).u).frame_info).frame_duration = core::ptr::read_unaligned(((&raw mut (*(frame_info)).frame_duration)) as *const u64);
    (((msg).u).frame_info).blanking_duration = core::ptr::read_unaligned(((&raw mut (*(frame_info)).blanking_duration)) as *const u64);
    if ((((((*(s_ctrl)).stream_off_on_flush) as i32)) != 0) && ((((*(s_ctrl)).sensor_state) == ((((2 as i32)) as u32))))) {
        (((msg).u).frame_info).use_for_wd = ((1 as i32)) != 0;
    }
    rc = (((*(((*(s_ctrl)).bridge_intf).crm_cb)).notify_msg).unwrap_unchecked())((((&raw mut (msg))) as *mut cam_req_mgr_notify_msg));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_handle_frame_info\0".as_ptr()) as *const u8), (306 as i32), ((b"Failed to notify msg SENSOR_FRAME_INFO to CRM at req:%llu, rc:%d\0".as_ptr()) as *const u8), (*(s_ctrl)).last_updated_req, rc);
 };
        return rc;
    }
    return rc;
}

// source line 313
unsafe extern "C" fn cam_sensor_generic_blob_handler(mut user_data: *mut core::ffi::c_void, mut blob_type: u32, mut blob_size: u32, mut blob_data: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut s_ctrl: *mut cam_sensor_ctrl_t = ((user_data) as *mut cam_sensor_ctrl_t);
    if (((!(!(blob_data).is_null()))) || ((!((blob_size) != 0)))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_generic_blob_handler\0".as_ptr()) as *const u8), (322 as i32), ((b"Invalid blob info %pK %u\0".as_ptr()) as *const u8), blob_data, blob_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((blob_type) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut res_info: *mut cam_sensor_res_info = ((blob_data) as *mut cam_sensor_res_info);
                if ((((blob_size) as u64)) < ((92u64))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_generic_blob_handler\0".as_ptr()) as *const u8), (333 as i32), ((b"RES_INFO: Invalid blob size expected: 0x%x actual: 0x%x\0".as_ptr()) as *const u8), (92u64), blob_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_sensor_handle_res_info(res_info, s_ctrl);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut frame_info: *mut cam_sensor_frame_info = ((blob_data) as *mut cam_sensor_frame_info);
                if ((((blob_size) as u64)) < ((64u64))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_generic_blob_handler\0".as_ptr()) as *const u8), (346 as i32), ((b"FRAME_INFO: Invalid blob size expected: 0x%x actual: 0x%x\0".as_ptr()) as *const u8), (64u64), blob_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_sensor_handle_frame_info(s_ctrl, frame_info);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_generic_blob_handler\0".as_ptr()) as *const u8), (354 as i32), ((b"Invalid blob type %d\0".as_ptr()) as *const u8), blob_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 361
unsafe extern "C" fn cam_sensor_pkt_parse(mut s_ctrl: *mut cam_sensor_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut generic_ptr: u64 = 0 as u64;
    let mut ioctl_ctrl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_set_per_req: [*mut i2c_settings_array; 4] = core::mem::zeroed::<[*mut i2c_settings_array; 4]>();
    let mut len_of_buff: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut prev_updated_req: i64 = 0 as i64;
    let mut cmd_buf_type: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut i2c_data: *mut i2c_data_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
    let mut is_sensor_read: bool = false;
    let mut i2c_reg_settings_deferred: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_reg_settings_bubble: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_reg_settings_frame_skip: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    '__lbl_put_ref: {
        '__lbl_end: {
            rc = (0 as i32);
            ioctl_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
            csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
            io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
            i2c_reg_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
            len_of_buff = (0 as u64);
            remain_len = (0 as u64);
            i2c_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
            is_sensor_read = ((0 as i32)) != 0;
            ioctl_ctrl = ((arg) as *mut cam_control);
            if (((*(ioctl_ctrl)).handle_type) != ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (384 as i32), ((b"Invalid Handle Type\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (copy_from_user((((((&raw mut (config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(ioctl_ctrl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                return ((14 as i32)).wrapping_neg();
            }
            rc = cam_mem_get_cpu_buf((((config).packet_handle) as i32), (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (398 as i32), ((b"Failed in getting the packet: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            remain_len = len_of_buff;
            if (((((64u64)) > (len_of_buff))) || ((((config).offset) >= (((len_of_buff).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (408 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), len_of_buff);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_ref;
            }
            { let __old = remain_len; let __nv = __old.wrapping_sub((config).offset); remain_len = __nv; __nv };
            csl_packet_u = ((((generic_ptr).wrapping_add((((((config).offset) as u32)) as u64)))) as *mut cam_packet);
            rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (418 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_put_ref;
            }
            if ((((((((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) != ((((2 as i32)) as u32)))) && (((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) != ((((5 as i32)) as u32)))))) && (((((*(csl_packet)).header).request_id) <= ((((*(s_ctrl)).last_flush_req) as u64)))))) && ((((*(s_ctrl)).last_flush_req) != ((0 as u32))))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (430 as i32), ((b"reject request %lld, last request to flush %u\0".as_ptr()) as *const u8), ((*(csl_packet)).header).request_id, (*(s_ctrl)).last_flush_req);
 };
                rc = ((53 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((*(csl_packet)).header).request_id) > ((((*(s_ctrl)).last_flush_req) as u64))) {
                (*(s_ctrl)).last_flush_req = (0 as u32);
            }
            if ((((((*(csl_packet)).header).request_id) as i64)) < ((0 as i64))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (443 as i32), ((b"Invalid request_id: %lld for opcode: 0x%x on %s, rejecting packet\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).request_id) as i64), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            prev_updated_req = (*(s_ctrl)).last_updated_req;
            (*(s_ctrl)).is_res_info_updated = ((0 as i32)) != 0;
            i2c_data = (((&raw mut (*(s_ctrl)).i2c_data)) as *mut i2c_data_settings);
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (452 as i32), ((b"Header OpCode: %d\0".as_ptr()) as *const u8), ((*(csl_packet)).header).op_code);
 };
}
 };
            match ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) as i128) {
                2 => '__kf_sw_1: {
                    {
                        i2c_reg_settings = (((&raw mut (*(i2c_data)).init_settings)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        break '__kf_sw_1;
                    }
                },
                4 => '__kf_sw_1: {
                    {
                        i2c_reg_settings = (((&raw mut (*(i2c_data)).config_settings)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        break '__kf_sw_1;
                    }
                },
                0 => '__kf_sw_1: {
                    {
                        if (((*(s_ctrl)).streamon_count) > ((0 as u32))) {
                            delete_request((((&raw mut (*(i2c_data)).streamon_settings)) as *mut i2c_settings_array));
                            (*(s_ctrl)).streamon_count = (0 as u32);
                        }
                        (*(s_ctrl)).streamon_count = (((*(s_ctrl)).streamon_count).wrapping_add((((1 as i32)) as u32)));
                        i2c_reg_settings = (((&raw mut (*(i2c_data)).streamon_settings)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        break '__kf_sw_1;
                    }
                },
                5 => '__kf_sw_1: {
                    {
                        if (((*(s_ctrl)).streamoff_count) > ((0 as u32))) {
                            delete_request((((&raw mut (*(i2c_data)).streamoff_settings)) as *mut i2c_settings_array));
                            (*(s_ctrl)).streamoff_count = (0 as u32);
                        }
                        (*(s_ctrl)).streamoff_count = (((*(s_ctrl)).streamoff_count).wrapping_add((((1 as i32)) as u32)));
                        i2c_reg_settings = (((&raw mut (*(i2c_data)).streamoff_settings)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        break '__kf_sw_1;
                    }
                },
                6 => '__kf_sw_1: {
                    {
                        i2c_reg_settings = (((&raw mut (*(i2c_data)).read_settings)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (496 as i32), ((b"number of IO configs: %d:\0".as_ptr()) as *const u8), (*(csl_packet)).num_io_configs);
 };
}
 };
                        if (((*(csl_packet)).num_io_configs) == ((0 as u32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (498 as i32), ((b"No I/O configs to process\0".as_ptr()) as *const u8));
 };
                            break '__lbl_end;
                        }
                        io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
                        if ((io_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (507 as i32), ((b"I/O config is invalid(NULL)\0".as_ptr()) as *const u8));
 };
                            break '__lbl_end;
                        }
                        is_sensor_read = ((1 as i32)) != 0;
                        break '__kf_sw_1;
                    }
                },
                1 => '__kf_sw_1: {
                    {
                        if (((*(s_ctrl)).sensor_state) < ((((2 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (518 as i32), ((b"Rxed Update packets without linking in state: %d\0".as_ptr()) as *const u8), (*(s_ctrl)).sensor_state);
 };
                            break '__lbl_end;
                        }
                        i2c_reg_settings = (((((*(i2c_data)).per_frame).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (527 as i32), ((b"Received Packet: %lld req: %lld\0".as_ptr()) as *const u8), { let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((*(csl_packet)).header).request_id);
 };
}
 };
                        if (((*(i2c_reg_settings)).is_settings_valid) == ((1 as i32))) {
                            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((0 as i32)) as isize)) = (((((*(i2c_data)).per_frame).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((1 as i32)) as isize)) = (((((*(i2c_data)).deferred_frame_update).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((2 as i32)) as isize)) = (((((*(i2c_data)).frame_skip).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((3 as i32)) as isize)) = (((((*(i2c_data)).bubble_update).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                            {
                                i = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                                    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (541 as i32), ((b"setting list idx:%d, request_id:%lld, is_settings_valid:%d\0".as_ptr()) as *const u8), i, (*((*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize)))).request_id, (*((*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize)))).is_settings_valid);
 };
}
 };
                                    if ((((*((*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize)))).request_id) != 0) && ((((*((*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize)))).is_settings_valid) == ((1 as i32))))) {
                                        (*((*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize)))).request_id = (0 as i64);
                                        rc = delete_request((*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize)));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (547 as i32), ((b"Delete request Failed during parse pkt rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                        }
                                    }
                                }
                            }
                        }
                        break '__kf_sw_1;
                    }
                },
                7 => '__kf_sw_1: {
                    {
                        if (((*(s_ctrl)).sensor_state) < ((((2 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (557 as i32), ((b"Rxed Update packets without linking in state: %d\0".as_ptr()) as *const u8), (*(s_ctrl)).sensor_state);
 };
                            break '__lbl_end;
                        }
                        i2c_reg_settings = (((((*(i2c_data)).frame_skip).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (566 as i32), ((b"Received not ready packet: %lld req: %lld\0".as_ptr()) as *const u8), { let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((*(csl_packet)).header).request_id);
 };
}
 };
                        break '__kf_sw_1;
                    }
                },
                11 => '__kf_sw_1: {
                    {
                        if (((*(s_ctrl)).sensor_state) < ((((2 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (573 as i32), ((b"Rxed Update packets without linking in state: %d\0".as_ptr()) as *const u8), (*(s_ctrl)).sensor_state);
 };
                            break '__lbl_end;
                        }
                        i2c_reg_settings = (((((*(i2c_data)).bubble_update).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (582 as i32), ((b"Received bubble update packet: %lld req: %lld\0".as_ptr()) as *const u8), { let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, ((*(csl_packet)).header).request_id);
 };
}
 };
                        break '__kf_sw_1;
                    }
                },
                127 => '__kf_sw_1: {
                    {
                        if (((*(s_ctrl)).sensor_state) < ((((2 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (589 as i32), ((b"Rxed Update packets without linking in state: %d\0".as_ptr()) as *const u8), (*(s_ctrl)).sensor_state);
 };
                            break '__lbl_end;
                        }
                        i2c_reg_settings = (((((*(i2c_data)).per_frame).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        rc = cam_sensor_update_req_mgr(s_ctrl, csl_packet);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (602 as i32), ((b"Failed in adding request to req_mgr\0".as_ptr()) as *const u8));
 };
                        }
                        break '__kf_sw_1;
                    }
                },
                _ => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (607 as i32), ((b"Invalid Packet Header opcode: %d\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                },
            }
            cmd_desc = ((((((((&raw mut (*(csl_packet)).payload)) as *mut [u64; 1])) as *mut u8)).wrapping_offset(((*(csl_packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (618 as i32), ((b"cam:%d req:%llu number of command buffers:%d\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, ((*(csl_packet)).header).request_id, (*(csl_packet)).num_cmd_buf);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_3; }
                    if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                        continue '__kf_loop_3;
                    }
                    rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (626 as i32), ((b"invalud cmd[%d] buf\0".as_ptr()) as *const u8), i);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    cmd_buf_type = ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data;
                    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (633 as i32), ((b"cam:%d cmd_buf_type:%d\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, cmd_buf_type);
 };
}
 };
                    match ((cmd_buf_type) as i128) {
                        0 => '__kf_sw_4: {
                            {
                                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), io_cfg);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (640 as i32), ((b"Fail parsing I2C Pkt: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                                if (((((is_sensor_read) as i32)) != 0) && (((io_cfg) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg))))) {
                                    mutex_lock((((&raw mut (*(s_ctrl)).read_buf_lock)) as *mut mutex));
                                    rc = cam_sensor_util_add_read_buf_to_list((((&raw mut (*(s_ctrl)).read_buf_list)) as *mut list_head), (*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (649 as i32), ((b"Add read buf to list failed rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                        mutex_unlock((((&raw mut (*(s_ctrl)).read_buf_lock)) as *mut mutex));
                                        break '__lbl_end;
                                    }
                                    mutex_unlock((((&raw mut (*(s_ctrl)).read_buf_lock)) as *mut mutex));
                                }
                                break '__kf_sw_4;
                            }
                        },
                        2 => '__kf_sw_4: {
                            {
                                i2c_reg_settings_deferred = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                                i2c_reg_settings_deferred = (((((*(i2c_data)).deferred_frame_update).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                                if ((*(i2c_reg_settings_deferred)).is_settings_valid) != 0 {
                                    (*(i2c_reg_settings_deferred)).request_id = (0 as i64);
                                    rc = delete_request(i2c_reg_settings_deferred);
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (670 as i32), ((b"Delete request rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                    }
                                    { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (674 as i32), ((b"Sensor[%s] receiving duplicate deferred meta settings for req: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(csl_packet)).header).request_id);
 };
                                }
                                (*(i2c_reg_settings_deferred)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings_deferred, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), io_cfg);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (682 as i32), ((b"Fail parsing I2C Pkt: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                                break '__kf_sw_4;
                            }
                        },
                        1 => '__kf_sw_4: {
                            {
                                (*(s_ctrl)).last_updated_req = ((((*(csl_packet)).header).request_id) as i64);
                                idx = (({ let __a: i64 = (*(s_ctrl)).last_updated_req; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32);
                                rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), Some(cam_sensor_generic_blob_handler), ((s_ctrl) as *mut core::ffi::c_void));
                                if (rc) != 0 {
                                    ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).request_id = (0 as i64);
                                }
                                break '__kf_sw_4;
                            }
                        },
                        4 => '__kf_sw_4: {
                            {
                                i2c_reg_settings_bubble = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                                i2c_reg_settings_bubble = (((((*(i2c_data)).bubble_update).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                                if ((*(i2c_reg_settings_bubble)).is_settings_valid) != 0 {
                                    { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (707 as i32), ((b"Sensor[%s] receiving duplicate bubble meta settings for req: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(csl_packet)).header).request_id);
 };
                                }
                                (*(i2c_reg_settings_bubble)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings_bubble, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), io_cfg);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (712 as i32), ((b"Fail parsing I2C Pkt: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                                break '__kf_sw_4;
                            }
                        },
                        3 => '__kf_sw_4: {
                            {
                                i2c_reg_settings_frame_skip = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                                i2c_reg_settings_frame_skip = (((((*(i2c_data)).frame_skip).wrapping_offset(({ let __a: u64 = ((*(csl_packet)).header).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut i2c_settings_array);
                                if ((*(i2c_reg_settings_frame_skip)).is_settings_valid) != 0 {
                                    { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (726 as i32), ((b"Sensor[%s] receiving duplicate frame skip meta settings for req: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(csl_packet)).header).request_id);
 };
                                }
                                (*(i2c_reg_settings_frame_skip)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings_frame_skip, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), io_cfg);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (732 as i32), ((b"Fail parsing I2C Pkt: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                                break '__kf_sw_4;
                            }
                        },
                        _ => '__kf_sw_4: {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (739 as i32), ((b"invalid cmd buf type %d\0".as_ptr()) as *const u8), cmd_buf_type);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        },
                    }
                }
            }
            if (((!((*(s_ctrl)).is_res_info_updated))) && (((((*(csl_packet)).header).request_id) != ((0 as u64))))) {
                (*(s_ctrl)).last_updated_req = ((((*(csl_packet)).header).request_id) as i64);
                (*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset(({ let __a: i64 = (*(s_ctrl)).last_updated_req; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize)) = (*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset(({ let __a: i64 = prev_updated_req; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as isize));
            }
            if ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
                rc = cam_sensor_update_req_mgr(s_ctrl, csl_packet);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_pkt_parse\0".as_ptr()) as *const u8), (770 as i32), ((b"Failed in adding request to req_mgr\0".as_ptr()) as *const u8));
 };
                    break '__lbl_end;
                }
            }
            if ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) == ((((7 as i32)) as u32))) {
                (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
            }
            if ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) == ((((11 as i32)) as u32))) {
                (*(i2c_reg_settings)).request_id = ((((*(csl_packet)).header).request_id) as i64);
            }
        } // label: end
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: put_ref
    cam_mem_put_cpu_buf((((config).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 794
unsafe extern "C" fn cam_sensor_i2c_modes_util(mut io_master_info: *mut camera_io_master, mut i2c_list: *mut i2c_settings_list) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if (((*(i2c_list)).op_code) == ((0 as u32))) {
        rc = camera_io_dev_write(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_modes_util\0".as_ptr()) as *const u8), (807 as i32), ((b"Failed to random write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    } else {
        if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
            rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_modes_util\0".as_ptr()) as *const u8), (818 as i32), ((b"Failed to seq write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
        } else {
            if (((*(i2c_list)).op_code) == ((((1 as i32)) as u32))) {
                rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((1 as i32)) as u8));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_modes_util\0".as_ptr()) as *const u8), (829 as i32), ((b"Failed to burst write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            } else {
                if (((*(i2c_list)).op_code) == ((((5 as i32)) as u32))) {
                    size = ((*(i2c_list)).i2c_settings).size;
                    {
                        i = (0 as u32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (size))) { break '__kf_loop_1; }
                            rc = camera_io_dev_poll(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_i2c_modes_util\0".as_ptr()) as *const u8), (845 as i32), ((b"i2c poll apply setting Fail: %d\0".as_ptr()) as *const u8), rc);
 };
                                return rc;
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_update_i2c_info(mut i2c_info: *mut cam_cmd_i2c_info, mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cci_client: *mut cam_sensor_cci_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_cci_client);
    let mut qup_client: *mut cam_sensor_qup_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client);
    if ((((*(s_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        cci_client = ((*(s_ctrl)).io_master_info).cci_client;
        if (!(!(cci_client).is_null())) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_update_i2c_info\0".as_ptr()) as *const u8), (865 as i32), ((b"failed: cci_client %pK\0".as_ptr()) as *const u8), cci_client);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(cci_client)).cci_i2c_master = (*(s_ctrl)).cci_i2c_master;
        (*(cci_client)).sid = ((((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) >> (((1 as i32)) as u32))) as u16);
        (*(cci_client)).retries = (((3 as i32)) as u16);
        (*(cci_client)).id_map = (0 as u16);
        (*(cci_client)).i2c_freq_mode = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_update_i2c_info\0".as_ptr()) as *const u8), (875 as i32), ((b"CCI: %d Master: %d slave_addr: 0x%x freq_mode: %d\0".as_ptr()) as *const u8), (((*(cci_client)).cci_device) as i32), (*(cci_client)).cci_i2c_master, core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).i2c_freq_mode)) as *const u8)) as i32));
 };
}
 };
    } else {
        if ((((*(s_ctrl)).io_master_info).master_type) == ((2 as i32))) {
            qup_client = ((*(s_ctrl)).io_master_info).qup_client;
            if (!(!(qup_client).is_null())) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_update_i2c_info\0".as_ptr()) as *const u8), (880 as i32), ((b"failed: qup_client %pK\0".as_ptr()) as *const u8), qup_client);
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*((*(qup_client)).i2c_client)).addr = ((core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32)) as u16);
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_update_i2c_info\0".as_ptr()) as *const u8), (884 as i32), ((b"Slave addr: 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32));
 };
}
 };
        }
    }
    ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr = core::ptr::read_unaligned(((&raw mut (*(i2c_info)).slave_addr)) as *const u32);
    return rc;
}

// source line 892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_update_slave_info(mut probe_info: *mut core::ffi::c_void, mut cmd: u32, mut s_ctrl: *mut cam_sensor_ctrl_t, mut probe_ver: u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sensor_probe_info: *mut cam_cmd_probe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_probe);
    let mut sensor_probe_info_v2: *mut cam_cmd_probe_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_probe_v2);
    memset((((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
    memset((((((&raw mut ((*(s_ctrl)).io_master_info).sensor_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
    if ((((probe_ver) as i32)) == ((3 as i32))) {
        sensor_probe_info = ((probe_info) as *mut cam_cmd_probe);
        ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_reg_addr = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info)).reg_addr)) as *const u32);
        ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info)).expected_data)) as *const u32);
        ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_mask = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info)).data_mask)) as *const u32);
        (*(s_ctrl)).pipeline_delay = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info)).reserved)) as *const u16);
        (*(s_ctrl)).modeswitch_delay = (0 as u16);
        (*(s_ctrl)).vc_switch_delay = (0 as u16);
        (*(s_ctrl)).sensor_probe_addr_type = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info)).addr_type)) as *const u8);
        (*(s_ctrl)).sensor_probe_data_type = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info)).data_type)) as *const u8);
        (*(s_ctrl)).probe_sensor_slave_addr = (0 as u32);
    } else {
        if ((((probe_ver) as i32)) == ((8 as i32))) {
            sensor_probe_info_v2 = ((probe_info) as *mut cam_cmd_probe_v2);
            ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_reg_addr = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).reg_addr)) as *const u32);
            ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).expected_data)) as *const u32);
            ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_mask = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).data_mask)) as *const u32);
            (*(s_ctrl)).pipeline_delay = ((((((core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).pipeline_delay)) as *const u16)) as i32)) & ((255 as i32)))) as u16);
            (*(s_ctrl)).modeswitch_delay = ((((((core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).pipeline_delay)) as *const u16)) as i32)) >> (((8 as i32)) as u32))) as u16);
            (*(s_ctrl)).sensor_probe_addr_type = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).addr_type)) as *const u8);
            (*(s_ctrl)).sensor_probe_data_type = core::ptr::read_unaligned(((&raw mut (*(sensor_probe_info_v2)).data_type)) as *const u8);
            memcpy((((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(sensor_probe_info_v2)).sensor_name)) as *mut u8)) as *const core::ffi::c_void), (((31 as i32)) as u64));
            (*(s_ctrl)).probe_sensor_slave_addr = (*((((&raw mut (*(sensor_probe_info_v2)).reserved)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*(s_ctrl)).vc_switch_delay = (((((*((((&raw mut (*(sensor_probe_info_v2)).reserved)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u16);
            memcpy((((((&raw mut ((*(s_ctrl)).io_master_info).sensor_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(sensor_probe_info_v2)).sensor_name)) as *mut u8)) as *const core::ffi::c_void), (((31 as i32)) as u64));
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_update_slave_info\0".as_ptr()) as *const u8), (960 as i32), ((b"%s Sensor Addr: 0x%x sensor_id: 0x%x sensor_mask: 0x%x sensor_pipeline_delay:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_reg_addr, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_mask, (((*(s_ctrl)).pipeline_delay) as i32));
 };
}
 };
    return rc;
}

// source line 965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_handle_cmd_buffers_for_probe(mut cmd_buf: *mut core::ffi::c_void, mut s_ctrl: *mut cam_sensor_ctrl_t, mut cmd_buf_num: i32, mut cmd: u32, mut cmd_buf_length: u32, mut remain_len: u64, mut probe_ver: u32, mut cmd_desc: *mut cam_cmd_buf_desc, mut csl_packet: *mut cam_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut required_size: u64 = (0 as u64);
    match ((cmd_buf_num) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut i2c_info: *mut cam_cmd_i2c_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_info);
                let mut probe_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if ((probe_ver) == ((((3 as i32)) as u32))) {
                    required_size = (28 as u64);
                } else {
                    if ((probe_ver) == ((((8 as i32)) as u32))) {
                        required_size = (80 as u64);
                    }
                }
                if ((remain_len) < (required_size)) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (990 as i32), ((b"not enough buffer for cam_cmd_i2c_info\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                i2c_info = ((cmd_buf) as *mut cam_cmd_i2c_info);
                rc = cam_sensor_update_i2c_info(i2c_info, s_ctrl);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (996 as i32), ((b"Failed in Updating the i2c Info\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
                probe_info = (((cmd_buf) as *mut u8).wrapping_offset(((8u64)) as isize) as *mut core::ffi::c_void);
                rc = cam_sensor_update_slave_info(probe_info, cmd, s_ctrl, ((probe_ver) as u8));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1003 as i32), ((b"Updating the slave Info\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                rc = cam_sensor_update_power_settings(cmd_buf, cmd_buf_length, (((&raw mut (*((*(s_ctrl)).sensordata)).power_info)) as *mut cam_sensor_power_ctrl_t), remain_len);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1014 as i32), ((b"Failed in updating power settings\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                let mut i2c_data: *mut i2c_data_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
                let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1025 as i32), ((b"reg_bank unlock settings\0".as_ptr()) as *const u8));
 };
}
 };
                i2c_data = (((&raw mut (*(s_ctrl)).i2c_data)) as *mut i2c_data_settings);
                i2c_reg_settings = (((&raw mut (*(i2c_data)).reg_bank_unlock_settings)) as *mut i2c_settings_array);
                (*(i2c_reg_settings)).request_id = (0 as i64);
                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), io_cfg);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1033 as i32), ((b"Failed in updating reg_bank unlock settings\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                let mut i2c_data: *mut i2c_data_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
                let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1043 as i32), ((b"reg_bank lock settings\0".as_ptr()) as *const u8));
 };
}
 };
                i2c_data = (((&raw mut (*(s_ctrl)).i2c_data)) as *mut i2c_data_settings);
                i2c_reg_settings = (((&raw mut (*(i2c_data)).reg_bank_lock_settings)) as *mut i2c_settings_array);
                (*(i2c_reg_settings)).request_id = (0 as i64);
                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), io_cfg);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1051 as i32), ((b"Failed in updating reg_bank lock settings\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                let mut i2c_data: *mut i2c_data_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_data_settings);
                let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1062 as i32), ((b"probe read settings\0".as_ptr()) as *const u8));
 };
}
 };
                i2c_data = (((&raw mut (*(s_ctrl)).i2c_data)) as *mut i2c_data_settings);
                i2c_reg_settings = (((&raw mut (*(i2c_data)).read_settings)) as *mut i2c_settings_array);
                (*(i2c_reg_settings)).request_id = (0 as i64);
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1068 as i32), ((b"number of IO configs: %d:\0".as_ptr()) as *const u8), (*(csl_packet)).num_io_configs);
 };
}
 };
                if (((*(csl_packet)).num_io_configs) == ((0 as u32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1070 as i32), ((b"No I/O configs to process\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
                if ((io_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1079 as i32), ((b"I/O config is invalid(NULL)\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_sensor_i2c_command_parser((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), io_cfg);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1087 as i32), ((b"Failed in probe read settings\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_cmd_buffers_for_probe\0".as_ptr()) as *const u8), (1094 as i32), ((b"Invalid command buffer\0".as_ptr()) as *const u8));
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_handle_mem_ptr(mut handle: u64, mut cmd: u32, mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut len: u64 = 0 as u64;
    let mut pkt: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut pkt_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cmd_buf1: u64 = 0 as u64;
    let mut packet: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut probe_ver: u32 = 0 as u32;
    '__lbl_put_ref: {
        '__lbl_end: {
            rc = (0 as i32);
            pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            pkt_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
            cmd_buf1 = (0 as u64);
            packet = (0 as u64);
            remain_len = (0 as u64);
            probe_ver = (0 as u32);
            rc = cam_mem_get_cpu_buf(((handle) as i32), (((&raw mut (packet))) as *mut u64), (((&raw mut (len))) as *mut u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1118 as i32), ((b"Failed to get the command Buffer\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            pkt_u = ((packet) as *mut cam_packet);
            if ((pkt_u) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1124 as i32), ((b"packet pos is invalid\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_ref;
            }
            rc = cam_packet_util_copy_pkt_to_kmd(pkt_u, (((&raw mut (pkt))) as *mut *mut cam_packet), len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1131 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_put_ref;
            }
            if ((((len) < ((64u64)))) || ((((((*(pkt)).cmd_buf_offset) as u64)) >= (((len).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1137 as i32), ((b"Not enough buf provided\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((pkt) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(pkt)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_cmd_buf_desc);
            if ((cmd_desc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1145 as i32), ((b"command descriptor pos is invalid\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            probe_ver = ((((*(pkt)).header).op_code) & ((((16777215 as i32)) as u32)));
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1151 as i32), ((b"Received Header opcode: %u\0".as_ptr()) as *const u8), probe_ver);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(pkt)).num_cmd_buf))) { break '__kf_loop_1; }
                    rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                    if (rc) != 0 {
                        break '__lbl_end;
                    }
                    if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                        continue '__kf_loop_1;
                    }
                    rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (cmd_buf1))) as *mut u64), (((&raw mut (len))) as *mut u64));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1164 as i32), ((b"Failed to parse the command Buffer Header\0".as_ptr()) as *const u8));
 };
                        break '__lbl_end;
                    }
                    if ((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) >= (len)) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1169 as i32), ((b"offset past length of buffer\0".as_ptr()) as *const u8));
 };
                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    remain_len = ((len).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                    if ((((((*(cmd_desc).wrapping_offset((i) as isize))).length) as u64)) > (remain_len)) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1177 as i32), ((b"Not enough buffer provided for cmd\0".as_ptr()) as *const u8));
 };
                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    cmd_buf = ((cmd_buf1) as *mut u32);
                    { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u32 = ((*(cmd_desc).wrapping_offset((i) as isize))).offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                    ptr = ((cmd_buf) as *mut core::ffi::c_void);
                    rc = cam_handle_cmd_buffers_for_probe(ptr, s_ctrl, i, cmd, ((*(cmd_desc).wrapping_offset((i) as isize))).length, remain_len, probe_ver, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), pkt);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_handle_mem_ptr\0".as_ptr()) as *const u8), (1193 as i32), ((b"Failed to parse the command Buffer Header\0".as_ptr()) as *const u8));
 };
                        cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                        break '__lbl_end;
                    }
                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                }
            }
        } // label: end
        cam_common_mem_free(((pkt) as *mut core::ffi::c_void));
    } // label: put_ref
    cam_mem_put_cpu_buf(((handle) as i32));
    return rc;
    0 as i32
}

// source line 1207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_query_cap(mut s_ctrl: *mut cam_sensor_ctrl_t, mut query_cap: *mut cam_sensor_query_cap) {
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).pos_roll)) as *mut u32, (((*((*(s_ctrl)).sensordata)).pos_roll) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).pos_pitch)) as *mut u32, (((*((*(s_ctrl)).sensordata)).pos_pitch) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).pos_yaw)) as *mut u32, (((*((*(s_ctrl)).sensordata)).pos_yaw) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).secure_camera)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).actuator_slot_id)) as *mut u32, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).csiphy_slot_id)) as *mut u32, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).eeprom_slot_id)) as *mut u32, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).flash_slot_id)) as *mut u32, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).ois_slot_id)) as *mut u32, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((6 as i32)) as isize))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query_cap)).slot_info)) as *mut u32, ((*(s_ctrl)).soc_info).index);
}

// source line 1228
unsafe extern "C" fn cam_sensor_id_by_mask(mut s_ctrl: *mut cam_sensor_ctrl_t, mut chipid: u32) -> u16 {
    let mut sensor_id: u16 = ((((chipid) & ((((65535 as i32)) as u32)))) as u16);
    let mut sensor_id_mask: i16 = ((((*((*(s_ctrl)).sensordata)).slave_info).sensor_id_mask) as i16);
    if (!((sensor_id_mask) != 0)) {
        sensor_id_mask = (((!(((sensor_id_mask) as i32)))) as i16);
    }
    { let __old = sensor_id; let __nv = (__old & (((((sensor_id_mask) as i32)) as u16))); sensor_id = __nv; __nv };
    { let __old = sensor_id_mask; let __nv = (__old & ((((((sensor_id_mask) as i32)).wrapping_neg()) as i16))); sensor_id_mask = __nv; __nv };
    { let __old = sensor_id_mask; let __nv = __old.wrapping_sub((((1 as i32)) as i16)); sensor_id_mask = __nv; __nv };
    '__kf_loop_1: while (sensor_id_mask) != 0 {
        { let __old = sensor_id_mask; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as i16); sensor_id_mask = __nv; __nv };
        { let __old = sensor_id; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); sensor_id = __nv; __nv };
    }
    return sensor_id;
}

// source line 1247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_shutdown(mut s_ctrl: *mut cam_sensor_ctrl_t) {
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*((*(s_ctrl)).sensordata)).power_info)) as *mut cam_sensor_power_ctrl_t);
    let mut rc: i32 = (0 as i32);
    if (((((*(s_ctrl)).sensor_state) == ((0 as u32)))) && ((((((*(s_ctrl)).is_probe_succeed) as i32)) == ((0 as i32))))) {
        return;
    }
    cam_sensor_release_stream_rsc(s_ctrl);
    cam_sensor_release_per_frame_resource(s_ctrl);
    if (((*(s_ctrl)).sensor_state) != ((0 as u32))) {
        cam_sensor_power_down(s_ctrl);
    }
    if ((((*(s_ctrl)).bridge_intf).device_hdl) != (((1 as i32)).wrapping_neg())) {
        rc = cam_destroy_device_hdl(((*(s_ctrl)).bridge_intf).device_hdl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_shutdown\0".as_ptr()) as *const u8), (1267 as i32), ((b"dhdl already destroyed: rc = %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    ((*(s_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
    ((*(s_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
    ((*(s_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_setting_size = (0 as u16);
    (*(power_info)).power_down_setting_size = (0 as u16);
    (*(s_ctrl)).streamon_count = (0 as u32);
    (*(s_ctrl)).streamoff_count = (0 as u32);
    (*(s_ctrl)).is_probe_succeed = (0 as u8);
    (*(s_ctrl)).last_flush_req = (0 as u32);
    (*(s_ctrl)).sensor_state = (0 as u32);
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_match_id(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut chipid: u32 = (0 as u32);
    let mut slave_info: *mut cam_camera_slave_info = (((&raw mut (*((*(s_ctrl)).sensordata)).slave_info)) as *mut cam_camera_slave_info);
    if (!(!(slave_info).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_match_id\0".as_ptr()) as *const u8), (1296 as i32), ((b" failed: %pK\0".as_ptr()) as *const u8), slave_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(s_ctrl)).hw_no_ops {
        return rc;
    }
    if ((((*(s_ctrl)).io_master_info).master_type) == ((2 as i32))) {
        if (((*(s_ctrl)).probe_sensor_slave_addr) != ((0 as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_match_id\0".as_ptr()) as *const u8), (1307 as i32), ((b"%s read id: 0x%x -> 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (((*((*(((*(s_ctrl)).io_master_info).qup_client)).i2c_client)).addr) as i32), (*(s_ctrl)).probe_sensor_slave_addr);
 };
}
 };
            (*((*(((*(s_ctrl)).io_master_info).qup_client)).i2c_client)).addr = (((*(s_ctrl)).probe_sensor_slave_addr) as u16);
        }
    } else {
        if ((((*(s_ctrl)).io_master_info).master_type) == ((1 as i32))) {
            if (((*(s_ctrl)).probe_sensor_slave_addr) != ((0 as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_match_id\0".as_ptr()) as *const u8), (1315 as i32), ((b"%s read id: 0x%x -> 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (((((*(((*(s_ctrl)).io_master_info).cci_client)).sid) as i32)) << (((1 as i32)) as u32)), (*(s_ctrl)).probe_sensor_slave_addr);
 };
}
 };
                (*(((*(s_ctrl)).io_master_info).cci_client)).sid = (((((*(s_ctrl)).probe_sensor_slave_addr) >> (((1 as i32)) as u32))) as u16);
            }
        }
    }
    rc = camera_io_dev_read((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), (*(slave_info)).sensor_id_reg_addr, (((&raw mut (chipid))) as *mut u32), (((*(s_ctrl)).sensor_probe_addr_type) as u32), (((*(s_ctrl)).sensor_probe_data_type) as u32), ((1 as i32)) != 0);
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_match_id\0".as_ptr()) as *const u8), (1328 as i32), ((b"%s read id: 0x%x expected id 0x%x:\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), chipid, (*(slave_info)).sensor_id);
 };
}
 };
    if ((((cam_sensor_id_by_mask(s_ctrl, chipid)) as u32)) != ((*(slave_info)).sensor_id)) {
        { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_match_id\0".as_ptr()) as *const u8), (1342 as i32), ((b"%s read id: 0x%x expected id 0x%x:\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), chipid, (*(slave_info)).sensor_id);
 };
        rc = ((19 as i32)).wrapping_neg();
    }
    if (((*(s_ctrl)).id) < ((((16 as i32)) as u32))) {
        (*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((((*(s_ctrl)).id).wrapping_add((((32 as i32)) as u32)))) as isize)) = rc;
    }
    return rc;
}

// source line 1353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_stream_off(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ms: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((*(s_ctrl)).sensor_state) != ((((4 as i32)) as u32)))) && ((((*(s_ctrl)).sensor_state) != ((((2 as i32)) as u32))))) {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_stream_off\0".as_ptr()) as *const u8), (1364 as i32), ((b"Not in right state to stop %s state: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (*(s_ctrl)).sensor_state);
 };
            break '__lbl_end;
        }
        if (((((!((*(s_ctrl)).stream_off_on_flush))) && (((((*(s_ctrl)).i2c_data).streamoff_settings).is_settings_valid) != 0))) && ((((((*(s_ctrl)).i2c_data).streamoff_settings).request_id) == ((0 as i64))))) {
            rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), (((5 as i32)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_stream_off\0".as_ptr()) as *const u8), (1376 as i32), ((b"cannot apply streamoff settings for %s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
            }
        }
        cam_sensor_release_per_frame_resource(s_ctrl);
        (*(s_ctrl)).last_flush_req = (0 as u32);
        (*(s_ctrl)).sensor_state = (((1 as i32)) as u32);
        (*(s_ctrl)).stream_off_on_flush = ((0 as i32)) != 0;
        memset((((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)) as *mut core::ffi::c_void), (0 as i32), (2816u64));
        ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
        { let mut tmp: u64 = (((ts).tv_sec) as u64);
ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__1: u32 = (((60 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 }) as u64);
{ let __v: u64 = (({ let mut __base__3: u32 = (((24 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64); hrs = __v; __v } };
        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_stream_off\0".as_ptr()) as *const u8), (1393 as i32), ((b"%llu:%llu:%llu.%llu CAM_STOP_DEV Success for %s sensor_id:0x%x,sensor_slave_addr:0x%x\0".as_ptr()) as *const u8), hrs, min, sec, ms, (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr);
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 1399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_driver_cmd(mut s_ctrl: *mut cam_sensor_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pkt_opcode: i32 = 0 as i32;
    let mut cmd: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ms: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut sensor_acq_dev: cam_sensor_acquire_dev = core::mem::zeroed::<cam_sensor_acquire_dev>();
    let mut bridge_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut sensor_cap: cam_sensor_query_cap = core::mem::zeroed::<cam_sensor_query_cap>();
    let mut timer: cam_req_mgr_timer_notify = core::mem::zeroed::<cam_req_mgr_timer_notify>();
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    '__lbl_free_power_settings: {
        '__lbl_release_mutex: {
            rc = (0 as i32);
            pkt_opcode = (0 as i32);
            cmd = ((arg) as *mut cam_control);
            power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
            microsec = (0 as i64);
            if (((!(!(s_ctrl).is_null()))) || ((!(!(arg).is_null())))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1411 as i32), ((b"s_ctrl is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            power_info = (((&raw mut (*((*(s_ctrl)).sensordata)).power_info)) as *mut cam_sensor_power_ctrl_t);
            if (((*(cmd)).op_code) != ((((267 as i32)) as u32))) {
                if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1420 as i32), ((b"Invalid handle type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
            match (((*(cmd)).op_code) as i128) {
                267 => '__kf_sw_1: {
                    {
                        if (((((((*(s_ctrl)).id) < ((((16 as i32)) as u32)))) && ((((1 as i32)) == ((*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((*(s_ctrl)).id) as isize))))))) && ((((3 as i32)) == ((*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((((*(s_ctrl)).id).wrapping_add((((16 as i32)) as u32)))) as isize)))))) {
                            (*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((*(s_ctrl)).id) as isize)) = (0 as i32);
                            (*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((((*(s_ctrl)).id).wrapping_add((((16 as i32)) as u32)))) as isize)) = (0 as i32);
                            (*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((((*(s_ctrl)).id).wrapping_add((((32 as i32)) as u32)))) as isize)) = (0 as i32);
                            (*((((&raw mut (sensor_apply_settings_control))) as *mut i32)).wrapping_offset(((((*(s_ctrl)).id).wrapping_add((((48 as i32)) as u32)))) as isize)) = (0 as i32);
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1437 as i32), ((b"camera id: %d skip probe once\0".as_ptr()) as *const u8), (*(s_ctrl)).id);
 };
                            (*(s_ctrl)).is_probe_succeed = (((1 as i32)) as u8);
                            (*(s_ctrl)).sensor_state = (0 as u32);
                        }
                        if (((((*(s_ctrl)).is_probe_succeed) as i32)) == ((1 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1445 as i32), ((b"Sensor %s already Probed in the slot\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                            break '__kf_sw_1;
                        }
                        if (((*(cmd)).handle_type) == ((((2 as i32)) as u32))) {
                            rc = cam_handle_mem_ptr((*(cmd)).handle, (*(cmd)).op_code, s_ctrl);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1454 as i32), ((b"Get Buffer Handle Failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                        } else {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1459 as i32), ((b"Invalid Command Type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        rc = msm_camera_fill_vreg_params((((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info), ((*((*(s_ctrl)).sensordata)).power_info).power_setting, ((*((*(s_ctrl)).sensordata)).power_info).power_setting_size);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1472 as i32), ((b"Fail in filling vreg params for %s PUP rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                            break '__lbl_free_power_settings;
                        }
                        rc = msm_camera_fill_vreg_params((((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info), ((*((*(s_ctrl)).sensordata)).power_info).power_down_setting, ((*((*(s_ctrl)).sensordata)).power_info).power_down_setting_size);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1484 as i32), ((b"Fail in filling vreg params for %s PDOWN rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                            break '__lbl_free_power_settings;
                        }
                        rc = cam_sensor_power_up(s_ctrl);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1496 as i32), ((b"Power up failed for %s sensor_id: 0x%x, slave_addr: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr);
 };
                            break '__lbl_free_power_settings;
                        }
                        if ((((*(s_ctrl)).i2c_data).reg_bank_unlock_settings).is_settings_valid) != 0 {
                            rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), (((9 as i32)) as u32));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1504 as i32), ((b"REG_bank unlock failed\0".as_ptr()) as *const u8));
 };
                                cam_sensor_power_down(s_ctrl);
                                break '__lbl_free_power_settings;
                            }
                            rc = delete_request((((&raw mut ((*(s_ctrl)).i2c_data).reg_bank_unlock_settings)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1511 as i32), ((b"failed while deleting REG_bank unlock settings\0".as_ptr()) as *const u8));
 };
                                cam_sensor_power_down(s_ctrl);
                                break '__lbl_free_power_settings;
                            }
                        }
                        rc = cam_sensor_match_id(s_ctrl);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1525 as i32), ((b"Probe failed for %s slot:%d, slave_addr:0x%x, sensor_id:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(s_ctrl)).soc_info).index, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id);
 };
                            cam_sensor_power_down(s_ctrl);
                            break '__lbl_free_power_settings;
                        }
                        if ((((*(s_ctrl)).i2c_data).reg_bank_lock_settings).is_settings_valid) != 0 {
                            rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), (((10 as i32)) as u32));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1534 as i32), ((b"REG_bank lock failed\0".as_ptr()) as *const u8));
 };
                                cam_sensor_power_down(s_ctrl);
                                break '__lbl_free_power_settings;
                            }
                            rc = delete_request((((&raw mut ((*(s_ctrl)).i2c_data).reg_bank_lock_settings)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1541 as i32), ((b"failed while deleting REG_bank lock settings\0".as_ptr()) as *const u8));
 };
                                cam_sensor_power_down(s_ctrl);
                                break '__lbl_free_power_settings;
                            }
                        }
                        if ((((*(s_ctrl)).i2c_data).read_settings).is_settings_valid) != 0 {
                            if (!((*(s_ctrl)).hw_no_ops)) {
                                rc = cam_sensor_i2c_read_data((((&raw mut ((*(s_ctrl)).i2c_data).read_settings)) as *mut i2c_settings_array), (((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master));
                            }
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1555 as i32), ((b"%s: cannot read data: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                                delete_request((((&raw mut ((*(s_ctrl)).i2c_data).read_settings)) as *mut i2c_settings_array));
                                return ((22 as i32)).wrapping_neg();
                            }
                            rc = delete_request((((&raw mut ((*(s_ctrl)).i2c_data).read_settings)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1564 as i32), ((b"%s: Fail in deleting the read settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                        rc = cam_sensor_power_down(s_ctrl);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1573 as i32), ((b"Fail in %s sensor Power Down\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                            break '__lbl_free_power_settings;
                        }
                        (*(s_ctrl)).is_probe_succeed = (((1 as i32)) as u8);
                        (*(s_ctrl)).sensor_state = (0 as u32);
                        rc = cam_cci_dev_rename_debugfs_entry((*(s_ctrl)).cci_debug, (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1588 as i32), ((b"Create sensor debugfs failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            rc = (0 as i32);
                        }
                        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1598 as i32), ((b"Probe success for %s slot:%d,slave_addr:0x%x,sensor_id:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(s_ctrl)).soc_info).index, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id);
 };
                    }
                    break '__kf_sw_1;
                },
                258 => '__kf_sw_1: {
                    {
                        if (((((((*(s_ctrl)).is_probe_succeed) as i32)) == ((0 as i32)))) || ((((*(s_ctrl)).sensor_state) != ((0 as u32))))) {
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1610 as i32), ((b"Not in right state to aquire %s state: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (*(s_ctrl)).sensor_state);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        if ((((*(s_ctrl)).bridge_intf).device_hdl) != (((1 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1618 as i32), ((b"%s Device is already acquired\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        rc = ((copy_from_user((((((&raw mut (sensor_acq_dev))) as *mut cam_sensor_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) as i32);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1626 as i32), ((b"Failed Copying from user\0".as_ptr()) as *const u8));
 };
                            break '__lbl_release_mutex;
                        }
                        (bridge_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (sensor_acq_dev).session_handle)) as *const u32)) as i32);
                        (bridge_params).ops = (((((&raw mut ((*(s_ctrl)).bridge_intf).ops)) as *mut cam_req_mgr_kmd_ops)) as *mut core::ffi::c_void);
                        (bridge_params).v4l2_sub_dev_flag = (0 as i32);
                        (bridge_params).media_entity_flag = (0 as i32);
                        (bridge_params).r#priv = ((s_ctrl) as *mut core::ffi::c_void);
                        (bridge_params).dev_id = (((5 as i32)) as u64);
                        core::ptr::write_unaligned(((&raw mut (sensor_acq_dev).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (bridge_params))) as *mut cam_create_dev_hdl))) as u32));
                        if ((core::ptr::read_unaligned(((&raw mut (sensor_acq_dev).device_handle)) as *const u32)) <= ((0 as u32))) {
                            rc = ((14 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1641 as i32), ((b"Can not create device handle\0".as_ptr()) as *const u8));
 };
                            break '__lbl_release_mutex;
                        }
                        ((*(s_ctrl)).bridge_intf).device_hdl = ((core::ptr::read_unaligned(((&raw mut (sensor_acq_dev).device_handle)) as *const u32)) as i32);
                        ((*(s_ctrl)).bridge_intf).session_hdl = ((core::ptr::read_unaligned(((&raw mut (sensor_acq_dev).session_handle)) as *const u32)) as i32);
                        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1648 as i32), ((b"%s Device Handle: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (sensor_acq_dev).device_handle)) as *const u32));
 };
}
 };
                        if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (sensor_acq_dev))) as *mut cam_sensor_acquire_dev)) as *const core::ffi::c_void), (24u64))) != 0 {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1652 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                            rc = ((14 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        lock_power_sync_mutex(((*(s_ctrl)).io_master_info).cci_client, (((*(s_ctrl)).cci_i2c_master) as i32));
                        rc = cam_sensor_power_up(s_ctrl);
                        unlock_power_sync_mutex(((*(s_ctrl)).io_master_info).cci_client, (((*(s_ctrl)).cci_i2c_master) as i32));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1666 as i32), ((b"Sensor Power up failed for %s sensor_id:0x%x, slave_addr:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr);
 };
                            break '__lbl_release_mutex;
                        }
                        (*(s_ctrl)).sensor_state = (((1 as i32)) as u32);
                        (*(s_ctrl)).last_flush_req = (0 as u32);
                        (*(s_ctrl)).is_stopped_by_user = ((0 as i32)) != 0;
                        (*(s_ctrl)).last_updated_req = (0 as i64);
                        (*(s_ctrl)).last_applied_req = (0 as i64);
                        (*(s_ctrl)).num_batched_frames = (0 as u32);
                        (*(s_ctrl)).last_applied_done_timestamp = (0 as u64);
                        (*(s_ctrl)).stream_off_on_flush = ((0 as i32)) != 0;
                        memset((((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)) as *mut core::ffi::c_void), (0 as i32), (2816u64));
                        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1683 as i32), ((b"CAM_ACQUIRE_DEV Success for %s sensor_id:0x%x,sensor_slave_addr:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr);
 };
                    }
                    break '__kf_sw_1;
                },
                262 => '__kf_sw_1: {
                    {
                        if (((((*(s_ctrl)).sensor_state) == ((0 as u32)))) || ((((*(s_ctrl)).sensor_state) == ((((4 as i32)) as u32))))) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1692 as i32), ((b"Not in right state to release %s state: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (*(s_ctrl)).sensor_state);
 };
                            break '__lbl_release_mutex;
                        }
                        if ((((*(s_ctrl)).bridge_intf).link_hdl) != (((1 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1701 as i32), ((b"%s Device [%d] still active on link 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (*(s_ctrl)).sensor_state, ((*(s_ctrl)).bridge_intf).link_hdl);
 };
                            rc = ((11 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        rc = cam_sensor_power_down(s_ctrl);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1713 as i32), ((b"Sensor Power Down failed for %s sensor_id: 0x%x, slave_addr:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr);
 };
                            break '__lbl_release_mutex;
                        }
                        cam_sensor_release_per_frame_resource(s_ctrl);
                        cam_sensor_release_stream_rsc(s_ctrl);
                        if ((((*(s_ctrl)).bridge_intf).device_hdl) == (((1 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1724 as i32), ((b"Invalid Handles: %s link hdl: %d device hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(s_ctrl)).bridge_intf).device_hdl, ((*(s_ctrl)).bridge_intf).link_hdl);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        rc = cam_destroy_device_hdl(((*(s_ctrl)).bridge_intf).device_hdl);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1732 as i32), ((b"Failed in destroying %s device hdl\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                        }
                        ((*(s_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                        ((*(s_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                        ((*(s_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
                        (*(s_ctrl)).sensor_state = (0 as u32);
                        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1742 as i32), ((b"CAM_RELEASE_DEV Success for %s sensor_id:0x%x, slave_addr:0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr);
 };
                        (*(s_ctrl)).streamon_count = (0 as u32);
                        (*(s_ctrl)).streamoff_count = (0 as u32);
                        (*(s_ctrl)).last_flush_req = (0 as u32);
                        (*(s_ctrl)).last_applied_done_timestamp = (0 as u64);
                        (*(s_ctrl)).stream_off_on_flush = ((0 as i32)) != 0;
                    }
                    break '__kf_sw_1;
                },
                257 => '__kf_sw_1: {
                    {
                        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1753 as i32), ((b"%s Sensor Queried\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
                        cam_sensor_query_cap(s_ctrl, (((&raw mut (sensor_cap))) as *mut cam_sensor_query_cap));
                        if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (sensor_cap))) as *mut cam_sensor_query_cap)) as *const core::ffi::c_void), (40u64))) != 0 {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1757 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                            rc = ((14 as i32)).wrapping_neg();
                            break '__lbl_release_mutex;
                        }
                        break '__kf_sw_1;
                    }
                },
                259 => '__kf_sw_1: {
                    {
                        if (((((((*(s_ctrl)).sensor_state) == ((0 as u32)))) || ((((*(s_ctrl)).sensor_state) == ((((4 as i32)) as u32)))))) || ((((*(s_ctrl)).sensor_state) == ((((2 as i32)) as u32))))) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1772 as i32), ((b"Not in right state to start %s state: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (*(s_ctrl)).sensor_state);
 };
                            break '__lbl_release_mutex;
                        }
                        if ((((((*(s_ctrl)).i2c_data).streamon_settings).is_settings_valid) != 0) && ((((((*(s_ctrl)).i2c_data).streamon_settings).request_id) == ((0 as i64))))) {
                            rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), (0 as u32));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1783 as i32), ((b"cannot apply streamon settings for %s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                break '__lbl_release_mutex;
                            }
                        }
                        (*(s_ctrl)).sensor_state = (((4 as i32)) as u32);
                        if (*(s_ctrl)).stream_off_after_eof {
                            (*(s_ctrl)).is_stopped_by_user = ((0 as i32)) != 0;
                        }
                        if ((!(((*(s_ctrl)).bridge_intf).crm_cb).is_null()) && (((*(((*(s_ctrl)).bridge_intf).crm_cb)).notify_timer).is_some())) {
                            (timer).link_hdl = ((*(s_ctrl)).bridge_intf).link_hdl;
                            (timer).dev_hdl = ((*(s_ctrl)).bridge_intf).device_hdl;
                            (timer).state = ((1 as i32)) != 0;
                            rc = (((*(((*(s_ctrl)).bridge_intf).crm_cb)).notify_timer).unwrap_unchecked())((((&raw mut (timer))) as *mut cam_req_mgr_timer_notify));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1801 as i32), ((b"%s Enable CRM SOF freeze timer failed rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                                break '__lbl_release_mutex;
                            }
                        }
                        ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
                        { let mut tmp: u64 = (((ts).tv_sec) as u64);
ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__1: u32 = (((60 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 }) as u64);
{ let __v: u64 = (({ let mut __base__3: u32 = (((24 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64); hrs = __v; __v } };
                        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1815 as i32), ((b"%llu:%llu:%llu.%llu CAM_START_DEV Success for %s sensor_id:0x%x,sensor_slave_addr:0x%x num_batched_frames:%d\0".as_ptr()) as *const u8), hrs, min, sec, ms, (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr, (*(s_ctrl)).num_batched_frames);
 };
                    }
                    break '__kf_sw_1;
                },
                260 => '__kf_sw_1: {
                    {
                        if (*(s_ctrl)).stream_off_after_eof {
                            (*(s_ctrl)).is_stopped_by_user = ((1 as i32)) != 0;
                            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1823 as i32), ((b"Ignore stop dev cmd, sensor %s already in streamed off state\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
                            break '__lbl_release_mutex;
                        }
                        rc = cam_sensor_stream_off(s_ctrl);
                        if (rc) != 0 {
                            break '__lbl_release_mutex;
                        }
                    }
                    break '__kf_sw_1;
                },
                261 => '__kf_sw_1: {
                    {
                        rc = cam_sensor_pkt_parse(s_ctrl, arg);
                        if ((rc) < ((0 as i32))) {
                            if ((rc) == (((53 as i32)).wrapping_neg())) {
                                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1838 as i32), ((b"%s:Failed pkt parse. rc: %d, it has been flushed\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                            } else {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1842 as i32), ((b"%s:Failed pkt parse. rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                            }
                            break '__lbl_release_mutex;
                        }
                        if ((((((*(s_ctrl)).i2c_data).init_settings).is_settings_valid) != 0) && ((((((*(s_ctrl)).i2c_data).init_settings).request_id) == ((0 as i64))))) {
                            ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
                            { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1849 as i32), ((b"%s start initial settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
                            pkt_opcode = (2 as i32);
                            rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), ((pkt_opcode) as u32));
                            if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(s_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                                { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1863 as i32), ((b"%s: Reapplying the Init settings due to cci hw reset\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                                rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), ((pkt_opcode) as u32));
                            }
                            (((*(s_ctrl)).i2c_data).init_settings).request_id = ((((1 as i32)).wrapping_neg()) as i64);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1873 as i32), ((b"%s: cannot apply init settings rc= %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                                delete_request((((&raw mut ((*(s_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                                break '__lbl_release_mutex;
                            }
                            rc = delete_request((((&raw mut ((*(s_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1881 as i32), ((b"%s: Fail in deleting the Init settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                break '__lbl_release_mutex;
                            }
                            ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
                            { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                            { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1888 as i32), ((b"%s end initial settings, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
                        }
                        if ((((((*(s_ctrl)).i2c_data).config_settings).is_settings_valid) != 0) && ((((((*(s_ctrl)).i2c_data).config_settings).request_id) == ((0 as i64))))) {
                            if (((*(s_ctrl)).sensor_state) == ((((4 as i32)) as u32))) {
                                delete_request((((&raw mut ((*(s_ctrl)).i2c_data).config_settings)) as *mut i2c_settings_array));
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1898 as i32), ((b"%s: get config setting in start state\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                break '__lbl_release_mutex;
                            }
                            ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
                            { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1903 as i32), ((b"%s start config settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
                            rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), (((4 as i32)) as u32));
                            ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
                            { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                            { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1911 as i32), ((b"%s end config settings, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
                            (((*(s_ctrl)).i2c_data).config_settings).request_id = ((((1 as i32)).wrapping_neg()) as i64);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1918 as i32), ((b"%s: cannot apply config settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                delete_request((((&raw mut ((*(s_ctrl)).i2c_data).config_settings)) as *mut i2c_settings_array));
                                break '__lbl_release_mutex;
                            }
                            rc = delete_request((((&raw mut ((*(s_ctrl)).i2c_data).config_settings)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1927 as i32), ((b"%s: Fail in deleting the config settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                break '__lbl_release_mutex;
                            }
                            (*(s_ctrl)).sensor_state = (((3 as i32)) as u32);
                        }
                        if ((((*(s_ctrl)).i2c_data).read_settings).is_settings_valid) != 0 {
                            if (!((*(s_ctrl)).hw_no_ops)) {
                                rc = cam_sensor_i2c_read_data((((&raw mut ((*(s_ctrl)).i2c_data).read_settings)) as *mut i2c_settings_array), (((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master));
                            }
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1940 as i32), ((b"%s: cannot read data: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), rc);
 };
                                delete_request((((&raw mut ((*(s_ctrl)).i2c_data).read_settings)) as *mut i2c_settings_array));
                                break '__lbl_release_mutex;
                            }
                            rc = delete_request((((&raw mut ((*(s_ctrl)).i2c_data).read_settings)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1949 as i32), ((b"%s: Fail in deleting the read settings\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                                break '__lbl_release_mutex;
                            }
                        }
                        if ((((((*(s_ctrl)).stream_off_on_flush) as i32)) != 0) && ((((*(s_ctrl)).sensor_state) == ((((3 as i32)) as u32))))) {
                            rc = cam_sensor_notify_msg_req_mgr((((2 as i32)) as u32), s_ctrl);
                            if (!((rc) != 0)) {
                                (*(s_ctrl)).stream_off_on_flush = ((0 as i32)) != 0;
                            }
                        }
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_driver_cmd\0".as_ptr()) as *const u8), (1964 as i32), ((b"%s: Invalid Opcode: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (*(cmd)).op_code);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_release_mutex;
                },
            }
        } // label: release_mutex
        mutex_lock((((&raw mut (*(s_ctrl)).read_buf_lock)) as *mut mutex));
        cam_sensor_util_release_read_buf((((&raw mut (*(s_ctrl)).read_buf_list)) as *mut list_head));
        mutex_unlock((((&raw mut (*(s_ctrl)).read_buf_lock)) as *mut mutex));
        mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
        return rc;
    } // label: free_power_settings
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting_size = (0 as u16);
    (*(power_info)).power_setting_size = (0 as u16);
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_publish_dev_info(mut info: *mut cam_req_mgr_device_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    if (!(!(info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    s_ctrl = ((cam_get_device_priv((*(info)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_publish_dev_info\0".as_ptr()) as *const u8), (1999 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).dev_id = (((1 as i32)) as u32);
    snprintf((((&raw mut (*(info)).name)) as *mut u8), (256u64), ((b"%s(%s)\0".as_ptr()) as *const u8), ((b"cam-sensor\0".as_ptr()) as *mut u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
    if (((*(s_ctrl)).num_batched_frames) >= ((((2 as i32)) as u32))) {
        (*(info)).p_delay = (((1 as i32)) as u32);
        (*(info)).m_delay = (((*(s_ctrl)).modeswitch_delay) as u32);
    } else {
        if (((((((*(s_ctrl)).pipeline_delay) as i32)) >= ((1 as i32)))) && ((((((*(s_ctrl)).pipeline_delay) as i32)) <= ((3 as i32))))) {
            (*(info)).p_delay = (((*(s_ctrl)).pipeline_delay) as u32);
            (*(info)).m_delay = (((*(s_ctrl)).modeswitch_delay) as u32);
        } else {
            (*(info)).p_delay = (((2 as i32)) as u32);
            (*(info)).m_delay = (((2 as i32)) as u32);
        }
    }
    (*(info)).trigger = (((1 as i32)) as u32);
    (*(info)).resume_sync_on = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_sensor_publish_dev_info\0".as_ptr()) as *const u8), (2020 as i32), ((b"num batched frames %d p_delay is %d\0".as_ptr()) as *const u8), (*(s_ctrl)).num_batched_frames, (*(info)).p_delay);
 };
}
 };
    return rc;
}

// source line 2025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_establish_link(mut link: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    if (!(!(link).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    s_ctrl = ((cam_get_device_priv((*(link)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_establish_link\0".as_ptr()) as *const u8), (2035 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    if ((*(link)).link_enable) != 0 {
        ((*(s_ctrl)).bridge_intf).link_hdl = (*(link)).link_hdl;
        ((*(s_ctrl)).bridge_intf).crm_cb = (*(link)).crm_cb;
    } else {
        ((*(s_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(s_ctrl)).bridge_intf).crm_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    }
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 2052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_power(mut sd: *mut v4l2_subdev, mut on: i32) -> i32 {
    let mut s_ctrl: *mut cam_sensor_ctrl_t = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power\0".as_ptr()) as *const u8), (2056 as i32), ((b"s_ctrl ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    if (((!((on) != 0))) && ((((*(s_ctrl)).sensor_state) == ((((4 as i32)) as u32))))) {
        cam_sensor_power_down(s_ctrl);
        (*(s_ctrl)).sensor_state = (((1 as i32)) as u32);
    }
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 2070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_power_up(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut slave_info: *mut cam_camera_slave_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camera_slave_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut i3c_probe_completion: *mut completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    '__lbl_powerup_failure: {
        '__lbl_cci_failure: {
            rc = (0 as i32);
            soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
            i3c_probe_completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
            microsec = (0 as i64);
            ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
            { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2082 as i32), ((b"%s start power_up\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
            if (!(!(s_ctrl).is_null())) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2086 as i32), ((b"failed: %pK\0".as_ptr()) as *const u8), s_ctrl);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (*(s_ctrl)).hw_no_ops {
                return rc;
            }
            power_info = (((&raw mut (*((*(s_ctrl)).sensordata)).power_info)) as *mut cam_sensor_power_ctrl_t);
            slave_info = (((&raw mut (*((*(s_ctrl)).sensordata)).slave_info)) as *mut cam_camera_slave_info);
            if (((!(!(power_info).is_null()))) || ((!(!(slave_info).is_null())))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2097 as i32), ((b"failed: %pK %pK\0".as_ptr()) as *const u8), power_info, slave_info);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (*(s_ctrl)).bob_pwm_switch {
                if (cam_sensor_bob_pwm_mode_switch(soc_info, (*(s_ctrl)).bob_reg_index, ((1 as i32)) != 0)) != 0 {
                    { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2104 as i32), ((b"BoB PWM setup failed\0".as_ptr()) as *const u8));
 };
                }
            }
            if (((*(s_ctrl)).aon_camera_id) != ((((255 as i32)) as u32))) {
                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2110 as i32), ((b"Setup for Main Camera with csiphy index: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize)));
 };
                rc = cam_sensor_util_aon_ops(((1 as i32)) != 0, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2116 as i32), ((b"Main camera access operation is not successful rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
            }
            if ((((*(s_ctrl)).io_master_info).master_type) == ((4 as i32))) {
                i3c_probe_completion = cam_sensor_get_i3c_completion(((*(s_ctrl)).soc_info).index);
            }
            if ((((((*(s_ctrl)).io_master_info).master_type) == ((4 as i32)))) && (((((*(s_ctrl)).io_master_info).qup_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client))))) {
                (*(((*(s_ctrl)).io_master_info).qup_client)).i3c_wait_for_hotjoin = ((1 as i32)) != 0;
            }
            rc = cam_sensor_core_power_up(power_info, soc_info, i3c_probe_completion);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2135 as i32), ((b"core power up failed:%d\0".as_ptr()) as *const u8), rc);
 };
                cam_hw_notify_v4l2_error_event(((b"cam-sensor\0".as_ptr()) as *mut u8), ((s_ctrl) as *mut core::ffi::c_void), (((1 as i32)) as u32), (0 as u32), (*(power_info)).fail_type);
                break '__lbl_powerup_failure;
            }
            rc = camera_io_init((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2145 as i32), ((b"cci_init failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_cci_failure;
            }
            ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
            { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2152 as i32), ((b"%s end power_up, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
            return rc;
        } // label: cci_failure
        if (cam_sensor_util_power_down(power_info, soc_info)) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2159 as i32), ((b"power down failure\0".as_ptr()) as *const u8));
 };
        }
    } // label: powerup_failure
    if (((*(s_ctrl)).aon_camera_id) != ((((255 as i32)) as u32))) {
        if (cam_sensor_util_aon_ops(((0 as i32)) != 0, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as u32))) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_up\0".as_ptr()) as *const u8), (2166 as i32), ((b"Main camera disable CPAS operation is not successful\0".as_ptr()) as *const u8));
 };
        }
    }
    return rc;
    0 as i32
}

// source line 2172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_power_down(mut s_ctrl: *mut cam_sensor_ctrl_t) -> i32 {
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut ret: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2182 as i32), ((b"%s start power_down\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
}
 };
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2186 as i32), ((b"failed: s_ctrl %pK\0".as_ptr()) as *const u8), s_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(s_ctrl)).hw_no_ops {
        return rc;
    }
    power_info = (((&raw mut (*((*(s_ctrl)).sensordata)).power_info)) as *mut cam_sensor_power_ctrl_t);
    soc_info = (((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    if (!(!(power_info).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2204 as i32), ((b"failed: %s power_info %pK\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), power_info);
 };
        rc = ((22 as i32)).wrapping_neg();
    } else {
        ret = cam_sensor_util_power_down(power_info, soc_info);
        if ((ret) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2210 as i32), ((b"%s core power down failed:%d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ret);
 };
            rc = ret;
        }
    }
    if (((*(s_ctrl)).aon_camera_id) != ((((255 as i32)) as u32))) {
        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2218 as i32), ((b"Setup for AON FW with csiphy index: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize)));
 };
        ret = cam_sensor_util_aon_ops(((0 as i32)) != 0, (((*((((&raw mut (*((*(s_ctrl)).sensordata)).subdev_id)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as u32));
        if (ret) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2223 as i32), ((b"Main camera disable CPAS operation failed ret: %d\0".as_ptr()) as *const u8), ret);
 };
            rc = ret;
        }
    }
    if (*(s_ctrl)).bob_pwm_switch {
        ret = cam_sensor_bob_pwm_mode_switch(soc_info, (*(s_ctrl)).bob_reg_index, ((0 as i32)) != 0);
        if (ret) != 0 {
            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2234 as i32), ((b"%s BoB PWM setup failed ret: %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ret);
 };
        }
    }
    camera_io_release((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master));
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_sensor_power_down\0".as_ptr()) as *const u8), (2242 as i32), ((b"%s end power_down, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
    return rc;
}

// source line 2248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_apply_settings(mut s_ctrl: *mut cam_sensor_ctrl_t, mut req_id: i64, mut opcode: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut offset: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut top: u64 = (0 as u64);
    let mut del_req_id: u64 = (0 as u64);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_set_per_req: [*mut i2c_settings_array; 4] = core::mem::zeroed::<[*mut i2c_settings_array; 4]>();
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut current_time: i64 = 0 as i64;
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut j: i32 = (0 as i32);
    if ((req_id) == ((0 as i64))) {
        match ((opcode) as i128) {
            0 => '__kf_sw_1: {
                {
                    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).streamon_settings)) as *mut i2c_settings_array);
                    trace_opcode_name(((opcode) as i32), ((b"CAM_SENSOR_PACKET_OPCODE_SENSOR_STREAMON\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                }
            },
            2 => '__kf_sw_1: {
                {
                    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).init_settings)) as *mut i2c_settings_array);
                    trace_opcode_name(((opcode) as i32), ((b"CAM_SENSOR_PACKET_OPCODE_SENSOR_INITIAL_CONFIG\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                }
            },
            4 => '__kf_sw_1: {
                {
                    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).config_settings)) as *mut i2c_settings_array);
                    trace_opcode_name(((opcode) as i32), ((b"CAM_SENSOR_PACKET_OPCODE_SENSOR_CONFIG\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                }
            },
            5 => '__kf_sw_1: {
                {
                    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).streamoff_settings)) as *mut i2c_settings_array);
                    trace_opcode_name(((opcode) as i32), ((b"CAM_SENSOR_PACKET_OPCODE_SENSOR_STREAMOFF\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                }
            },
            9 => '__kf_sw_1: {
                {
                    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).reg_bank_unlock_settings)) as *mut i2c_settings_array);
                    break '__kf_sw_1;
                }
            },
            10 => '__kf_sw_1: {
                {
                    i2c_set = (((&raw mut ((*(s_ctrl)).i2c_data).reg_bank_lock_settings)) as *mut i2c_settings_array);
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                return (0 as i32);
            },
        }
        if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
            {
                i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    match (((*(i2c_list)).op_code) as i128) {
                        0 | 1 | 2 => '__kf_sw_3: {
                            {
                                {
                                    j = (0 as i32);
                                    let mut __kf_first_4: bool = true;
                                    '__kf_loop_4: loop {
                                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                        if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_4; }
                                        trace_cam_i2c_write_log_event(((b"[SENSORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *const u8), ((req_id) as u64), j, ((b"WRITE\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                                        if (((((12304 as i32)) as u32)) == (((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr)) {
                                            { cam_print_log((3 as i32), (5 as i32), (2 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2324 as i32), ((b"_DBG_ sensorname[%s] [%04d] [CDBG] 0x%04X 0x%04X 0x%02X reqid %d\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), j, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).delay, req_id);
 };
                                        }
                                    }
                                }
                                break '__kf_sw_3;
                            }
                        },
                        3 | 4 => '__kf_sw_3: {
                            {
                                {
                                    j = (0 as i32);
                                    let mut __kf_first_5: bool = true;
                                    '__kf_loop_5: loop {
                                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                        if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_5; }
                                        trace_cam_i2c_write_log_event(((b"[SENSORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *const u8), ((req_id) as u64), j, ((b"READ\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                                    }
                                }
                                break '__kf_sw_3;
                            }
                        },
                        5 => '__kf_sw_3: {
                            {
                                {
                                    j = (0 as i32);
                                    let mut __kf_first_6: bool = true;
                                    '__kf_loop_6: loop {
                                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                        if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_6; }
                                        trace_cam_i2c_write_log_event(((b"[SENSORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *const u8), ((req_id) as u64), j, ((b"POLL\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                                    }
                                }
                                break '__kf_sw_3;
                            }
                        },
                        _ => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                    }
                    if (!((*(s_ctrl)).hw_no_ops)) {
                        cam_debug_record_key_message((5 as i32), (((((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info)) as *mut core::ffi::c_void), ((i2c_list) as *mut core::ffi::c_void), ((req_id) as u64), ((((*(i2c_list)).i2c_settings).size) as i32), (6 as i32));
                        rc = cam_sensor_i2c_modes_util((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                        cam_debug_record_key_message((5 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((req_id) as u64), ((1 as i32)).wrapping_neg(), (7 as i32));
                    }
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2364 as i32), ((b"Failed to apply settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        cam_hw_notify_v4l2_error_event(((b"cam-sensor\0".as_ptr()) as *mut u8), ((s_ctrl) as *mut core::ffi::c_void), (0 as u32), (((1 as i32)) as u32), cam_hw_get_cci_ops(i2c_list));
                        return rc;
                    }
                }
            }
        }
        ktime_get_clocktai_ts64((((&raw mut (*(i2c_set)).applied_timestamp)) as *mut timespec64));
    } else {
        if ((req_id) > ((0 as i64))) {
            offset = (({ let __a: i64 = req_id; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as i32);
            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((0 as i32)) as isize)) = ((*(s_ctrl)).i2c_data).per_frame;
            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((1 as i32)) as isize)) = ((*(s_ctrl)).i2c_data).frame_skip;
            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((2 as i32)) as isize)) = ((*(s_ctrl)).i2c_data).bubble_update;
            (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset(((3 as i32)) as isize)) = ((*(s_ctrl)).i2c_data).deferred_frame_update;
            if ((opcode) == ((((7 as i32)) as u32))) {
                i2c_set = ((*(s_ctrl)).i2c_data).frame_skip;
            } else {
                if ((opcode) == ((((11 as i32)) as u32))) {
                    i2c_set = ((*(s_ctrl)).i2c_data).bubble_update;
                    if (((!(((((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid) == ((1 as i32)))))) && (((((*(i2c_set).wrapping_offset((offset) as isize))).request_id) == (req_id)))) {
                        i2c_set = ((*(s_ctrl)).i2c_data).per_frame;
                    }
                } else {
                    if ((opcode) == ((((12 as i32)) as u32))) {
                        i2c_set = ((*(s_ctrl)).i2c_data).deferred_frame_update;
                    } else {
                        i2c_set = ((*(s_ctrl)).i2c_data).per_frame;
                    }
                }
            }
            if ((((((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid) == ((1 as i32)))) && (((((*(i2c_set).wrapping_offset((offset) as isize))).request_id) == (req_id)))) {
                {
                    i2c_list = { {
}
((((((((*((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_7; }
                        match (((*(i2c_list)).op_code) as i128) {
                            0 | 1 | 2 => '__kf_sw_8: {
                                {
                                    {
                                        j = (0 as i32);
                                        let mut __kf_first_9: bool = true;
                                        '__kf_loop_9: loop {
                                            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                            if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_9; }
                                            trace_cam_i2c_write_log_event(((b"[SENSORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *const u8), ((req_id) as u64), j, ((b"WRITE\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                                        }
                                    }
                                    break '__kf_sw_8;
                                }
                            },
                            3 | 4 => '__kf_sw_8: {
                                {
                                    {
                                        j = (0 as i32);
                                        let mut __kf_first_10: bool = true;
                                        '__kf_loop_10: loop {
                                            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                            if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_10; }
                                            trace_cam_i2c_write_log_event(((b"[SENSORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *const u8), ((req_id) as u64), j, ((b"READ\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                                        }
                                    }
                                    break '__kf_sw_8;
                                }
                            },
                            5 => '__kf_sw_8: {
                                {
                                    {
                                        j = (0 as i32);
                                        let mut __kf_first_11: bool = true;
                                        '__kf_loop_11: loop {
                                            if __kf_first_11 { __kf_first_11 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                            if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_11; }
                                            trace_cam_i2c_write_log_event(((b"[SENSORSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8)) as *const u8), ((req_id) as u64), j, ((b"POLL\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                                        }
                                    }
                                    break '__kf_sw_8;
                                }
                            },
                            _ => '__kf_sw_8: {
                                break '__kf_sw_8;
                            },
                        }
                        if (!((*(s_ctrl)).hw_no_ops)) {
                            cam_debug_record_key_message((5 as i32), (((((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info)) as *mut core::ffi::c_void), ((i2c_list) as *mut core::ffi::c_void), ((req_id) as u64), ((((*(i2c_list)).i2c_settings).size) as i32), (6 as i32));
                            rc = cam_sensor_i2c_modes_util((((&raw mut (*(s_ctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                            cam_debug_record_key_message((5 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((req_id) as u64), ((1 as i32)).wrapping_neg(), (7 as i32));
                        }
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2448 as i32), ((b"Failed to apply settings: %d\0".as_ptr()) as *const u8), rc);
 };
                            cam_hw_notify_v4l2_error_event(((b"cam-sensor\0".as_ptr()) as *mut u8), ((s_ctrl) as *mut core::ffi::c_void), (0 as u32), (((1 as i32)) as u32), cam_hw_get_cci_ops(i2c_list));
                            return rc;
                        }
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2456 as i32), ((b"applied req_id: %llu\0".as_ptr()) as *const u8), req_id);
 };
}
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2459 as i32), ((b"Invalid/NOP request to apply: %lld\0".as_ptr()) as *const u8), req_id);
 };
}
 };
            }
            current_time = ktime_get();
            current_ts = ns_to_timespec64(current_time);
            (*(s_ctrl)).last_applied_done_timestamp = (((((((current_ts).tv_sec).wrapping_mul((1000000000 as i64)))).wrapping_add((current_ts).tv_nsec))) as u64);
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2470 as i32), ((b"Apply req:%lld done on %ld:%06ld last_applied_done_timestamp:0x%llx\0".as_ptr()) as *const u8), req_id, (current_ts).tv_sec, { let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (*(s_ctrl)).last_applied_done_timestamp);
 };
}
 };
            (*(s_ctrl)).last_applied_req = req_id;
            ktime_get_clocktai_ts64((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).applied_timestamp)) as *mut timespec64));
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2476 as i32), ((b"Sensor[%d] updating last_applied [req id: %lld last_applied: %lld] with opcode:%d\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, req_id, (*(s_ctrl)).last_applied_req, opcode);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_12: bool = true;
                '__kf_loop_12: loop {
                    if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((32 as i32)))) { break '__kf_loop_12; }
                    if ((((((req_id) >= (((((*(i2c_set).wrapping_offset((i) as isize))).request_id).wrapping_add((((*(s_ctrl)).pipeline_delay) as i64)))))) && (((top) < (((((((*(i2c_set).wrapping_offset((i) as isize))).request_id).wrapping_add((((*(s_ctrl)).pipeline_delay) as i64)))) as u64)))))) && (((((*(i2c_set).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))))) {
                        del_req_id = top;
                        top = ((((*(i2c_set).wrapping_offset((i) as isize))).request_id) as u64);
                    }
                }
            }
            if (((((((top) < (((req_id) as u64)))) as i32)) & (((((req_id) > ((((*(s_ctrl)).pipeline_delay) as i64)))) as i32)))) != 0 {
                if (((((({ let __a: u64 = top; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_sub((({ let __a: i64 = req_id; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u64)))) >= ((((16 as i32)) as u64)))) || ((((({ let __a: u64 = top; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_sub((({ let __a: i64 = req_id; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u64)))) <= (((((16 as i32)).wrapping_neg()) as u64))))) {
                    del_req_id = ((((((req_id).wrapping_sub((((*(s_ctrl)).pipeline_delay) as i64)))).wrapping_sub((((1 as i32)) as i64)))) as u64);
                }
            }
            if (!((del_req_id) != 0)) {
                return rc;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2503 as i32), ((b"top: %llu, del_req_id:%llu\0".as_ptr()) as *const u8), top, del_req_id);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_13: bool = true;
                '__kf_loop_13: loop {
                    if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_13; }
                    i2c_set = (*((((&raw mut (i2c_set_per_req))) as *mut *mut i2c_settings_array)).wrapping_offset((i) as isize));
                    {
                        k = (0 as i32);
                        let mut __kf_first_14: bool = true;
                        '__kf_loop_14: loop {
                            if __kf_first_14 { __kf_first_14 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((32 as i32)))) { break '__kf_loop_14; }
                            if ((((del_req_id) > (((((*(i2c_set).wrapping_offset((k) as isize))).request_id) as u64)))) && (((((*(i2c_set).wrapping_offset((k) as isize))).is_settings_valid) == ((1 as i32))))) {
                                ((*(i2c_set).wrapping_offset((k) as isize))).request_id = (0 as i64);
                                rc = delete_request(((((i2c_set).wrapping_offset((k) as isize))) as *mut i2c_settings_array));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_apply_settings\0".as_ptr()) as *const u8), (2519 as i32), ((b"Delete request Fail:%lld rc:%d i:%d k:%d\0".as_ptr()) as *const u8), del_req_id, rc, i, k);
 };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 2528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_apply_request(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    let mut curr_idx: i32 = 0 as i32;
    let mut last_applied_idx: i32 = 0 as i32;
    let mut opcode: u32 = (((1 as i32)) as u32);
    if (!(!(apply).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    s_ctrl = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_apply_request\0".as_ptr()) as *const u8), (2542 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(apply)).recovery) as i32)) != 0) && ((((*(apply)).request_id) > ((0 as u64))))) {
        if (((*(apply)).request_id) <= ((((*(s_ctrl)).last_applied_req) as u64))) {
            curr_idx = (({ let __a: u64 = (*(apply)).request_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
            last_applied_idx = (({ let __a: i64 = (*(s_ctrl)).last_applied_req; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as i32);
            opcode = (((11 as i32)) as u32);
            { cam_print_log((3 as i32), (24 as i32), (3 as i32), ((b"cam_sensor_apply_request\0".as_ptr()) as *const u8), (2559 as i32), ((b"Sensor[%d] update req id: %lld [last_applied: %lld] with opcode:%d recovery: %d last_applied_res_idx: %u current_res_idx: %u\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, (*(apply)).request_id, (*(s_ctrl)).last_applied_req, opcode, (((*(apply)).recovery) as i32), ((((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((last_applied_idx) as isize))).res_index) as i32), ((((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((curr_idx) as isize))).res_index) as i32));
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_sensor_apply_request\0".as_ptr()) as *const u8), (2566 as i32), ((b"Sensor[%d] update req id: %lld [last_applied: %lld] with opcode:%d recovery: %d\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, (*(apply)).request_id, (*(s_ctrl)).last_applied_req, opcode, (((*(apply)).recovery) as i32));
 };
}
 };
    trace_cam_apply_req(((b"Sensor\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, (*(apply)).request_id, (*(apply)).link_hdl);
    cam_debug_record_key_message((5 as i32), (((((&raw mut (*(s_ctrl)).soc_info)) as *mut cam_hw_soc_info)) as *mut core::ffi::c_void), ((apply) as *mut core::ffi::c_void), (*(apply)).request_id, ((1 as i32)).wrapping_neg(), (4 as i32));
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    rc = cam_sensor_apply_settings(s_ctrl, (((*(apply)).request_id) as i64), opcode);
    (*(apply)).last_applied_done_timestamp = (*(s_ctrl)).last_applied_done_timestamp;
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return rc;
}

// source line 2580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_notify_frame_skip(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    let mut opcode: u32 = (((7 as i32)) as u32);
    if (!(!(apply).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    s_ctrl = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_notify_frame_skip\0".as_ptr()) as *const u8), (2593 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_sensor_notify_frame_skip\0".as_ptr()) as *const u8), (2598 as i32), ((b"Sensor[%d] handle frame skip for req id: %lld\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, (*(apply)).request_id);
 };
}
 };
    trace_cam_notify_frame_skip(((b"Sensor\0".as_ptr()) as *const u8), (*(apply)).request_id);
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    rc = cam_sensor_apply_settings(s_ctrl, (((*(apply)).request_id) as i64), opcode);
    if (((((((((*(s_ctrl)).modeswitch_delay) as i32)) == ((1 as i32)))) && (((((*(apply)).no_further_requests) as i32)) != 0))) || ((((((((*(s_ctrl)).vc_switch_delay) as i32)) == ((1 as i32)))) && ((((((*(s_ctrl)).modeswitch_delay) as i32)) != ((1 as i32))))))) {
        cam_sensor_apply_settings(s_ctrl, (((*(apply)).request_id) as i64), (((12 as i32)) as u32));
        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_notify_frame_skip\0".as_ptr()) as *const u8), (2616 as i32), ((b"Sensor[%d] applying deferred settings from req id: %lld modeswitch_delay%d, vc_switch_delay:%d, no_further_requests:%d\0".as_ptr()) as *const u8), ((*(s_ctrl)).soc_info).index, (*(apply)).request_id, (((*(s_ctrl)).modeswitch_delay) as i32), (((*(s_ctrl)).vc_switch_delay) as i32), (((*(apply)).no_further_requests) as i32));
 };
    }
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return rc;
}

// source line 2624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_flush_request(mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut cancel_req_id_found: u32 = (0 as u32);
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    if (!(!(flush_req).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    s_ctrl = ((cam_get_device_priv((*(flush_req)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2637 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    if (((((*(s_ctrl)).sensor_state) != ((((4 as i32)) as u32)))) && ((((*(s_ctrl)).sensor_state) != ((((3 as i32)) as u32))))) {
        mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
        return rc;
    }
    if ((((*(s_ctrl)).i2c_data).deferred_frame_update) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2649 as i32), ((b"i2c frame data is NULL\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(s_ctrl)).i2c_data).per_frame) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2655 as i32), ((b"i2c frame data is NULL\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(s_ctrl)).i2c_data).frame_skip) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2661 as i32), ((b"i2c not ready data is NULL\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(flush_req)).r#type) == ((0 as u32))) {
        (*(s_ctrl)).last_flush_req = (((*(flush_req)).req_id) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2669 as i32), ((b"last reqest to flush is %lld\0".as_ptr()) as *const u8), (*(flush_req)).req_id);
 };
}
 };
        if ((((((*(s_ctrl)).stream_off_after_eof) as i32)) != 0) || (((((*(flush_req)).enable_sensor_standby) as i32)) != 0)) {
            cam_sensor_stream_off(s_ctrl);
            (*(s_ctrl)).is_stopped_by_user = ((0 as i32)) != 0;
            if (*(flush_req)).enable_sensor_standby {
                (*(s_ctrl)).sensor_state = (((2 as i32)) as u32);
                (*(s_ctrl)).stream_off_on_flush = ((1 as i32)) != 0;
            }
        }
        (*(s_ctrl)).stream_off_on_flush = (*(flush_req)).enable_sensor_standby;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            i2c_set = ((((((*(s_ctrl)).i2c_data).deferred_frame_update).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
            if (((((*(flush_req)).r#type) == ((((1 as i32)) as u32)))) && ((((((*(i2c_set)).request_id) as u64)) != ((*(flush_req)).req_id)))) {
                continue '__kf_loop_1;
            }
            if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                rc = delete_request(i2c_set);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2695 as i32), ((b"delete request for no valid deferred req: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                }
                if (((*(flush_req)).r#type) == ((((1 as i32)) as u32))) {
                    cancel_req_id_found = (((1 as i32)) as u32);
                    break '__kf_loop_1;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
            i2c_set = ((((((*(s_ctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
            if (((((*(flush_req)).r#type) == ((((1 as i32)) as u32)))) && ((((((*(i2c_set)).request_id) as u64)) != ((*(flush_req)).req_id)))) {
                continue '__kf_loop_2;
            }
            if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                rc = delete_request(i2c_set);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2717 as i32), ((b"delete request: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                }
                if (((*(flush_req)).r#type) == ((((1 as i32)) as u32))) {
                    cancel_req_id_found = (((1 as i32)) as u32);
                    break '__kf_loop_2;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
            i2c_set = ((((((*(s_ctrl)).i2c_data).frame_skip).wrapping_offset((i) as isize))) as *mut i2c_settings_array);
            if (((((*(flush_req)).r#type) == ((((1 as i32)) as u32)))) && ((((((*(i2c_set)).request_id) as u64)) != ((*(flush_req)).req_id)))) {
                continue '__kf_loop_3;
            }
            if (((*(i2c_set)).is_settings_valid) == ((1 as i32))) {
                rc = delete_request(i2c_set);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2739 as i32), ((b"delete request for not ready packet: %lld rc: %d\0".as_ptr()) as *const u8), (*(i2c_set)).request_id, rc);
 };
                }
                if (((*(flush_req)).r#type) == ((((1 as i32)) as u32))) {
                    cancel_req_id_found = (((1 as i32)) as u32);
                    break '__kf_loop_3;
                }
            }
        }
    }
    if (((((*(flush_req)).r#type) == ((((1 as i32)) as u32)))) && ((!((cancel_req_id_found) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_flush_request\0".as_ptr()) as *const u8), (2753 as i32), ((b"Flush request id:%lld not found in the pending list\0".as_ptr()) as *const u8), (*(flush_req)).req_id);
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return rc;
}

// source line 2759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_process_evt(mut evt_data: *mut cam_req_mgr_link_evt_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut offset: i32 = 0 as i32;
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    if (!(!(evt_data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    s_ctrl = ((cam_get_device_priv((*(evt_data)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_process_evt\0".as_ptr()) as *const u8), (2771 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_process_evt\0".as_ptr()) as *const u8), (2775 as i32), ((b"Received evt:%d\0".as_ptr()) as *const u8), (*(evt_data)).evt_type);
 };
}
 };
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    match (((*(evt_data)).evt_type) as i128) {
        6 => '__kf_sw_1: {
            if ((((((*(s_ctrl)).stream_off_after_eof) as i32)) != 0) && ((!((*(s_ctrl)).stream_off_on_flush)))) {
                rc = cam_sensor_stream_off(s_ctrl);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_process_evt\0".as_ptr()) as *const u8), (2785 as i32), ((b"Failed to stream off %s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                    cam_sensor_notify_v4l2_error_event(s_ctrl, (((5 as i32)) as u32), (((16384 as u64)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((((((*(evt_data)).u).properties_mask) as u64)) & ((1 as u64)))) != 0 {
                (*(s_ctrl)).stream_off_after_eof = ((1 as i32)) != 0;
            } else {
                (*(s_ctrl)).stream_off_after_eof = ((0 as i32)) != 0;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_sensor_process_evt\0".as_ptr()) as *const u8), (2802 as i32), ((b"sensor %s stream off after eof:%s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), (if ((((*(s_ctrl)).stream_off_after_eof) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
                let mut ms: u64 = 0 as u64;
                let mut sec: u64 = 0 as u64;
                let mut min: u64 = 0 as u64;
                let mut hrs: u64 = 0 as u64;
                if ((((((*(s_ctrl)).i2c_data).streamon_settings).is_settings_valid) != 0) && ((((((*(s_ctrl)).i2c_data).streamon_settings).request_id) == ((0 as i64))))) {
                    rc = cam_sensor_apply_settings(s_ctrl, (0 as i64), (0 as u32));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_process_evt\0".as_ptr()) as *const u8), (2815 as i32), ((b"cannot apply streamon settings for %s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8));
 };
                        break '__kf_sw_1;
                    }
                    (*(s_ctrl)).sensor_state = (((4 as i32)) as u32);
                    (*(s_ctrl)).stream_off_on_flush = ((0 as i32)) != 0;
                    ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
                    { let mut tmp: u64 = (((ts).tv_sec) as u64);
ms = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
                    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_process_evt\0".as_ptr()) as *const u8), (2829 as i32), ((b"%llu:%llu:%llu.%llu CAM_START_DEV for %s sensor_id:0x%x,sensor_slave_addr:0x%x num_batched_frames:%d post flush\0".as_ptr()) as *const u8), hrs, min, sec, ms, (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*((*(s_ctrl)).sensordata)).slave_info).sensor_id, ((*((*(s_ctrl)).sensordata)).slave_info).sensor_slave_addr, (*(s_ctrl)).num_batched_frames);
 };
                }
            }
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            {
                ((*(evt_data)).u).frame_duration_changing = ((0 as i32)) != 0;
                offset = (({ let __a: u64 = (*(evt_data)).req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
                i2c_set = ((*(s_ctrl)).i2c_data).frame_skip;
                if (((((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid) != 0) && (((((((*(i2c_set).wrapping_offset((offset) as isize))).request_id) as u64)) == ((*(evt_data)).req_id)))) {
                    ((*(evt_data)).u).frame_duration_changing = ((1 as i32)) != 0;
                }
                i2c_set = ((*(s_ctrl)).i2c_data).bubble_update;
                if (((((((((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid) != 0) && ((((((*(evt_data)).u).is_recovery) as i32)) != 0))) && ((((*(evt_data)).req_id) <= ((((*(s_ctrl)).last_applied_req) as u64)))))) && (((((((*(i2c_set).wrapping_offset((offset) as isize))).request_id) as u64)) == ((*(evt_data)).req_id)))) {
                    ((*(evt_data)).u).frame_duration_changing = ((1 as i32)) != 0;
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return rc;
}

// source line 2859
unsafe extern "C" fn cam_sensor_dump_request_info(mut s_ctrl: *mut cam_sensor_ctrl_t, mut req_id: u64) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut len: u64 = (0 as u64);
    let mut log_info: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2869 as i32), ((b"\tSensor:%s dump req info for req:%llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), req_id);
 };
    offset = (({ let __a: u64 = req_id; let __b: u64 = (((32 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    i2c_set = ((*(s_ctrl)).i2c_data).per_frame;
    if (((((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid) != 0) && (((((((*(i2c_set).wrapping_offset((offset) as isize))).request_id) as u64)) == (req_id)))) {
        i = (0 as i32);
        {
            i2c_list = { {
}
((((((((*((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2885 as i32), ((b"\tSensor:%s per_frame_setting list:%d setting size:%d req:%llu at time[%llu: %09llu]\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), i, ((*(i2c_list)).i2c_settings).size, req_id, (((*(i2c_set).wrapping_offset((offset) as isize))).applied_timestamp).tv_sec, (((*(i2c_set).wrapping_offset((offset) as isize))).applied_timestamp).tv_nsec);
 };
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_2; }
                        let mut log_info_len: i32 = snprintf((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u64), ((b"%04d: 0x%04x=0x%04x\0".as_ptr()) as *const u8), j, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                        if (((((((512 as i32)) as u64)).wrapping_sub(len))) < (((((log_info_len).wrapping_add((50 as i32)))) as u64))) {
                            len = (0 as u64);
                            { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2895 as i32), ((b"\t Sensor:%s req:%llu %s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), req_id, (((&raw mut (log_info))) as *mut u8));
 };
                        }
                        cam_print_to_buffer((((&raw mut (log_info))) as *mut u8), (((512 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((5 as i32)) as u64), ((b"%04d: 0x%04x=0x%04x\0".as_ptr()) as *const u8), j, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                    }
                }
                len = (0 as u64);
                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2905 as i32), ((b"\tSensor:%s req:%llu %s\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), req_id, (((&raw mut (log_info))) as *mut u8));
 };
            }
        }
    } else {
        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2911 as i32), ((b"\tsensor:%s per_frame_setting is_settings_valid:%d request_id:%llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid, ((*(i2c_set).wrapping_offset((offset) as isize))).request_id);
 };
    }
    i2c_set = ((*(s_ctrl)).i2c_data).frame_skip;
    if (((((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid) != 0) && (((((((*(i2c_set).wrapping_offset((offset) as isize))).request_id) as u64)) == (req_id)))) {
        i = (0 as i32);
        {
            i2c_list = { {
}
((((((((*((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(i2c_set).wrapping_offset((offset) as isize))).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2926 as i32), ((b"\tsensor:%s frame_skip_setting list:%d setting size:%d req:%llu at time[%llu: %09llu]\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), i, ((*(i2c_list)).i2c_settings).size, req_id, (((*(i2c_set).wrapping_offset((offset) as isize))).applied_timestamp).tv_sec, (((*(i2c_set).wrapping_offset((offset) as isize))).applied_timestamp).tv_nsec);
 };
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_4; }
                        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2933 as i32), ((b"\tsensor:%s [%04d/%04d] req:%lld reg addr:0x%04x reg data:0x%04x\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), j, ((*(i2c_list)).i2c_settings).size, req_id, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
 };
                    }
                }
            }
        }
    } else {
        { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request_info\0".as_ptr()) as *const u8), (2939 as i32), ((b"\tsensor:%s frame_skip_setting is_settings_valid:%d request_id:%llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(i2c_set).wrapping_offset((offset) as isize))).is_settings_valid, ((*(i2c_set).wrapping_offset((offset) as isize))).request_id);
 };
    }
}

// source line 2943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_dump_request(mut dump: *mut cam_req_mgr_dump_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut req_id: u64 = 0 as u64;
    let mut s_ctrl: *mut cam_sensor_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_ctrl_t);
    s_ctrl = ((cam_get_device_priv((*(dump)).dev_hdl)) as *mut cam_sensor_ctrl_t);
    if (!(!(s_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_sensor_dump_request\0".as_ptr()) as *const u8), (2952 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request\0".as_ptr()) as *const u8), (2959 as i32), ((b"Sensor:[%s-%d] dump req_info, last applied sensor req:%llu error_req:%llu\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(s_ctrl)).soc_info).index, (*(s_ctrl)).last_applied_req, (*(dump)).req_id);
 };
    idx = (({ let __a: i64 = (*(s_ctrl)).last_updated_req; let __b: i64 = (((32 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_sensor_dump_request\0".as_ptr()) as *const u8), (2968 as i32), ((b"Sensor[%s-%d] Feature: 0x%x updated for request id: %lu, res index: %u, width: %d, height: %d, capability: %s, fps: %u\0".as_ptr()) as *const u8), (((&raw mut (*(s_ctrl)).sensor_name)) as *mut u8), ((*(s_ctrl)).soc_info).index, ((((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).feature_mask) as i32), ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).request_id, ((((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).res_index) as i32), ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).width, ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).height, (((&raw mut ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).caps)) as *mut u8), ((*((((&raw mut (*(s_ctrl)).sensor_res)) as *mut cam_sensor_dev_res_info)).wrapping_offset((idx) as isize))).fps);
 };
    req_id = (((*(s_ctrl)).last_applied_req) as u64);
    mutex_lock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = req_id; let __nv = (__old).wrapping_sub(1); req_id = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
            if !(((((req_id) > ((0 as u64)))) && (((i) <= ((((((*(s_ctrl)).pipeline_delay) as i32)).wrapping_add((1 as i32)))))))) { break '__kf_loop_1; }
            cam_sensor_dump_request_info(s_ctrl, req_id);
        }
    }
    mutex_unlock((((&raw mut (*(s_ctrl)).cam_sensor_mutex)) as *mut mutex));
    return (0 as i32);
}

