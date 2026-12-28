// ===========================================================================
// LAYER 1: Module Core Logic — cam_tpg_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/cam_tpg_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_shutdown(mut tpg_dev: *mut cam_tpg_device) -> i32 {
    if ((tpg_dev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device))) {
        { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"cam_tpg_shutdown\0".as_ptr()) as *const u8), (16 as i32), ((b"TPG[%d] shutdown cleanup.\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
        if (!((*(tpg_dev)).hw_no_ops)) {
            tpg_hw_reset((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
        }
        (*(tpg_dev)).state = (0 as i32);
    }
    return (0 as i32);
}

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_publish_dev_info(mut info: *mut cam_req_mgr_device_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    if (!(!(info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    tpg_dev = ((cam_get_device_priv((*(info)).dev_hdl)) as *mut cam_tpg_device);
    if (!(!(tpg_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_publish_dev_info\0".as_ptr()) as *const u8), (37 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).dev_id = (((9 as i32)) as u32);
    sized_strscpy((((&raw mut (*(info)).name)) as *mut u8), ((b"cam-tpg\0".as_ptr()) as *const u8), (256 as u64));
    (*(info)).p_delay = (((1 as i32)) as u32);
    (*(info)).trigger = (((1 as i32)) as u32);
    return rc;
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_setup_link(mut link: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    if (!(!(link).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    tpg_dev = ((cam_get_device_priv((*(link)).dev_hdl)) as *mut cam_tpg_device);
    if (!(!(tpg_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_setup_link\0".as_ptr()) as *const u8), (61 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    if ((*(link)).link_enable) != 0 {
        ((*(tpg_dev)).crm_intf).link_hdl = (*(link)).link_hdl;
        ((*(tpg_dev)).crm_intf).crm_cb = (*(link)).crm_cb;
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_setup_link\0".as_ptr()) as *const u8), (69 as i32), ((b"TPG[%d] CRM enable link done\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
}
 };
    } else {
        ((*(tpg_dev)).crm_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(tpg_dev)).crm_intf).crm_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_setup_link\0".as_ptr()) as *const u8), (73 as i32), ((b"TPG[%d] CRM disable link done\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 79
unsafe extern "C" fn cam_tpg_notify_frame_skip(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    if ((apply) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply_request))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_notify_frame_skip\0".as_ptr()) as *const u8), (85 as i32), ((b"invalid parameters\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_dev = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_tpg_device);
    if ((tpg_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_notify_frame_skip\0".as_ptr()) as *const u8), (90 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_notify_frame_skip\0".as_ptr()) as *const u8), (96 as i32), ((b"TPG[%d] Got Skip frame from crm for request %lld\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(apply)).request_id);
 };
}
 };
    return (0 as i32);
}

// source line 100
unsafe extern "C" fn cam_tpg_apply_req(mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    if (!(!(apply).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_apply_req\0".as_ptr()) as *const u8), (106 as i32), ((b"invalid parameters\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_dev = ((cam_get_device_priv((*(apply)).dev_hdl)) as *mut cam_tpg_device);
    if ((tpg_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_apply_req\0".as_ptr()) as *const u8), (113 as i32), ((b"Device data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_apply_req\0".as_ptr()) as *const u8), (119 as i32), ((b"TPG[%d] Got Apply request from crm %lld\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(apply)).request_id);
 };
}
 };
    mutex_lock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    tpg_hw_apply((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), (*(apply)).request_id);
    mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 128
unsafe extern "C" fn cam_tpg_flush_req(mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    if (!(!(flush_req).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_flush_req\0".as_ptr()) as *const u8), (135 as i32), ((b"Invalid flush request handle encountered\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_dev = ((cam_get_device_priv((*(flush_req)).dev_hdl)) as *mut cam_tpg_device);
    if (!(!(tpg_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_flush_req\0".as_ptr()) as *const u8), (142 as i32), ((b"Invalid TPG handle encountered during flush req\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_flush_req\0".as_ptr()) as *const u8), (146 as i32), ((b"Got flush request from crm. Flush Type: %d Req: %lld\0".as_ptr()) as *const u8), (*(flush_req)).r#type, (*(flush_req)).req_id);
 };
}
 };
    mutex_lock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    match (((*(flush_req)).r#type) as i128) {
        0 => '__kf_sw_1: {
            rc = tpg_hw_flush_requests((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), (((*(flush_req)).req_id) as u32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = tpg_hw_flush_requests((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), (((*(flush_req)).req_id) as u32), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_flush_req\0".as_ptr()) as *const u8), (159 as i32), ((b"Invalid TPG flush type [%d] rcvd\0".as_ptr()) as *const u8), (*(flush_req)).r#type);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    if ((rc) != ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_flush_req\0".as_ptr()) as *const u8), (163 as i32), ((b"Flushing active/waiting queue failed\0".as_ptr()) as *const u8));
 };
    }
    mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    return rc;
}

// source line 169
unsafe extern "C" fn cam_tpg_process_crm_evt(mut event: *mut cam_req_mgr_link_evt_data) -> i32 {
    let mut tpg_dev: *mut cam_tpg_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device);
    if (!(!(event).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_process_crm_evt\0".as_ptr()) as *const u8), (175 as i32), ((b"Invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_dev = ((cam_get_device_priv((*(event)).dev_hdl)) as *mut cam_tpg_device);
    if (!(!(tpg_dev).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_process_crm_evt\0".as_ptr()) as *const u8), (181 as i32), ((b"Invalid dev_hdl\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(event)).evt_type) as i128) {
        4 => '__kf_sw_1: {
            if (*(tpg_dev)).hw_no_ops {
                { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_process_crm_evt\0".as_ptr()) as *const u8), (189 as i32), ((b"TPG[%d] SOF Freeze hw_no_ops: %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (((*(tpg_dev)).hw_no_ops) as i32));
 };
}
 };
            } else {
                tpg_hw_dump_status((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_process_crm_evt\0".as_ptr()) as *const u8), (194 as i32), ((b"Got crm event notification: %d\0".as_ptr()) as *const u8), (*(event)).evt_type);
 };
}
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 200
unsafe extern "C" fn cam_tpg_dump_req(mut dump_info: *mut cam_req_mgr_dump_info) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_dump_req\0".as_ptr()) as *const u8), (203 as i32), ((b"Got dump request from CRM\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_crm_intf_init(mut tpg_dev: *mut cam_tpg_device) -> i32 {
    if ((tpg_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_device))) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(tpg_dev)).crm_intf).device_hdl = ((1 as i32)).wrapping_neg();
    ((*(tpg_dev)).crm_intf).link_hdl = ((1 as i32)).wrapping_neg();
    (((*(tpg_dev)).crm_intf).ops).get_dev_info = Some(cam_tpg_publish_dev_info);
    (((*(tpg_dev)).crm_intf).ops).link_setup = Some(cam_tpg_setup_link);
    (((*(tpg_dev)).crm_intf).ops).apply_req = Some(cam_tpg_apply_req);
    (((*(tpg_dev)).crm_intf).ops).notify_frame_skip = Some(cam_tpg_notify_frame_skip);
    (((*(tpg_dev)).crm_intf).ops).flush_req = Some(cam_tpg_flush_req);
    (((*(tpg_dev)).crm_intf).ops).process_evt = Some(cam_tpg_process_crm_evt);
    (((*(tpg_dev)).crm_intf).ops).dump_req = Some(cam_tpg_dump_req);
    return (0 as i32);
}

// source line 227
unsafe extern "C" fn __cam_tpg_handle_query_cap(mut tpg_dev: *mut cam_tpg_device, mut query: *mut cam_tpg_query_cap) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    if (((!(!(tpg_dev).is_null()))) || ((!(!(query).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_query_cap\0".as_ptr()) as *const u8), (234 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(tpg_dev)).soc_info)) as *mut cam_hw_soc_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"__cam_tpg_handle_query_cap\0".as_ptr()) as *const u8), (240 as i32), ((b"Handling tpg query capability for %d slot: %d phy:%d\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(tpg_dev)).slot_id, (*(tpg_dev)).phy_id);
 };
}
 };
    core::ptr::write_unaligned(((&raw mut (*(query)).slot_info)) as *mut u32, (*(soc_info)).index);
    core::ptr::write_unaligned(((&raw mut (*(query)).csiphy_slot_id)) as *mut u32, (((*(tpg_dev)).phy_id) as u32));
    core::ptr::write_unaligned(((&raw mut (*(query)).version)) as *mut u32, (0 as u32));
    if !(((*(tpg_dev)).tpg_hw).hw_info).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(query)).version)) as *mut u32, (*(((*(tpg_dev)).tpg_hw).hw_info)).version);
    } else {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_query_cap\0".as_ptr()) as *const u8), (247 as i32), ((b"Invalid hw info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 254
unsafe extern "C" fn __cam_tpg_handle_acquire_dev(mut tpg_dev: *mut cam_tpg_device, mut acquire: *mut cam_tpg_acquire_dev) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut crm_intf_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    '__lbl_exit: {
        rc = (0 as i32);
        if (((!(!(tpg_dev).is_null()))) || ((!(!(acquire).is_null())))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_acquire_dev\0".as_ptr()) as *const u8), (262 as i32), ((b"invalid input \0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((*(tpg_dev)).state) != ((0 as i32))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_acquire_dev\0".as_ptr()) as *const u8), (269 as i32), ((b"TPG[%d] not in right state[%d] to acquire\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(tpg_dev)).state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (crm_intf_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (*(acquire)).session_handle)) as *const u32)) as i32);
        (crm_intf_params).ops = (((((&raw mut ((*(tpg_dev)).crm_intf).ops)) as *mut cam_req_mgr_kmd_ops)) as *mut core::ffi::c_void);
        (crm_intf_params).v4l2_sub_dev_flag = (0 as i32);
        (crm_intf_params).media_entity_flag = (0 as i32);
        (crm_intf_params).r#priv = ((tpg_dev) as *mut core::ffi::c_void);
        (crm_intf_params).dev_id = (((33 as i32)) as u64);
        core::ptr::write_unaligned(((&raw mut (*(acquire)).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (crm_intf_params))) as *mut cam_create_dev_hdl))) as u32));
        ((*(tpg_dev)).crm_intf).device_hdl = ((core::ptr::read_unaligned(((&raw mut (*(acquire)).device_handle)) as *const u32)) as i32);
        ((*(tpg_dev)).crm_intf).session_hdl = ((core::ptr::read_unaligned(((&raw mut (*(acquire)).session_handle)) as *const u32)) as i32);
        rc = tpg_hw_acquire((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_acquire_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_acquire_dev\0".as_ptr()) as *const u8), (287 as i32), ((b"TPG[%d] hw acquire failed\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
            cam_destroy_device_hdl(((*(tpg_dev)).crm_intf).device_hdl);
            ((*(tpg_dev)).crm_intf).device_hdl = ((1 as i32)).wrapping_neg();
            ((*(tpg_dev)).crm_intf).session_hdl = ((1 as i32)).wrapping_neg();
        } else {
            (*(tpg_dev)).state = (1 as i32);
            { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"__cam_tpg_handle_acquire_dev\0".as_ptr()) as *const u8), (293 as i32), ((b"TPG[%d] Acquire Device done\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 299
unsafe extern "C" fn __cam_tpg_handle_release_dev(mut tpg_dev: *mut cam_tpg_device, mut release: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(release).is_null()))) || ((!(!(tpg_dev).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (306 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(release)).dev_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (311 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(release)).session_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (316 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(tpg_dev)).state) == ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (2 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (321 as i32), ((b"TPG[%d] not in right state[%d] to release\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(tpg_dev)).state);
 };
        return (0 as i32);
    }
    if (((*(tpg_dev)).state) == ((2 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (327 as i32), ((b"TPG[%d] release from start state\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
}
 };
        if (!((*(tpg_dev)).hw_no_ops)) {
            rc = tpg_hw_stop((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (332 as i32), ((b"TPG[%d] unable to stop tpg\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
                return rc;
            }
        }
    }
    rc = tpg_hw_release((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (340 as i32), ((b"TPG[%d] hw release failed\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
    } else {
        cam_destroy_device_hdl(((*(tpg_dev)).crm_intf).device_hdl);
        ((*(tpg_dev)).crm_intf).device_hdl = ((1 as i32)).wrapping_neg();
        ((*(tpg_dev)).crm_intf).session_hdl = ((1 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"__cam_tpg_handle_release_dev\0".as_ptr()) as *const u8), (345 as i32), ((b"TPG[%d] Release Done.\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
        (*(tpg_dev)).state = (0 as i32);
    }
    return rc;
}

// source line 352
unsafe extern "C" fn __cam_tpg_handle_start_dev(mut tpg_dev: *mut cam_tpg_device, mut start: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(start).is_null()))) || ((!(!(tpg_dev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(start)).dev_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_start_dev\0".as_ptr()) as *const u8), (361 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(start)).session_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_start_dev\0".as_ptr()) as *const u8), (366 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(tpg_dev)).state) != ((1 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_start_dev\0".as_ptr()) as *const u8), (371 as i32), ((b"TPG[%d] not in right state[%d] to start\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(tpg_dev)).state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(tpg_dev)).hw_no_ops)) {
        rc = tpg_hw_start((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_start_dev\0".as_ptr()) as *const u8), (379 as i32), ((b"TPG[%d] START_DEV failed hw_no_ops: %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (((*(tpg_dev)).hw_no_ops) as i32));
 };
    } else {
        (*(tpg_dev)).state = (2 as i32);
        { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"__cam_tpg_handle_start_dev\0".as_ptr()) as *const u8), (383 as i32), ((b"TPG[%d] START_DEV done hw_no_ops: %d.\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (((*(tpg_dev)).hw_no_ops) as i32));
 };
    }
    return rc;
}

// source line 389
unsafe extern "C" fn __cam_tpg_handle_stop_dev(mut tpg_dev: *mut cam_tpg_device, mut stop: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(stop).is_null()))) || ((!(!(tpg_dev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(stop)).dev_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_stop_dev\0".as_ptr()) as *const u8), (398 as i32), ((b"Invalid device handle for context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(stop)).session_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_stop_dev\0".as_ptr()) as *const u8), (403 as i32), ((b"Invalid session handle for context\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(tpg_dev)).state) != ((2 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_stop_dev\0".as_ptr()) as *const u8), (408 as i32), ((b"TPG[%d] not in right state[%d] to stop\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(tpg_dev)).state);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    if (((!((rc) != 0))) && ((!((*(tpg_dev)).hw_no_ops)))) {
        rc = tpg_hw_stop((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw));
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_stop_dev\0".as_ptr()) as *const u8), (418 as i32), ((b"TPG[%d] STOP_DEV failed  hw_no_ops: %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (((*(tpg_dev)).hw_no_ops) as i32));
 };
    } else {
        (*(tpg_dev)).state = (1 as i32);
        { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"__cam_tpg_handle_stop_dev\0".as_ptr()) as *const u8), (422 as i32), ((b"TPG[%d] STOP_DEV done hw_no_ops: %d.\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (((*(tpg_dev)).hw_no_ops) as i32));
 };
    }
    return rc;
}

// source line 427
unsafe extern "C" fn cam_tpg_validate_cmd_descriptor(mut cmd_desc: *mut cam_cmd_buf_desc, mut cmd_type: *mut u32, mut cmd_addr: *mut u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut generic_ptr: u64 = 0 as u64;
    let mut len_of_buff: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut cmd_header_size: i64 = 0 as i64;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmd_header_user: *mut tpg_command_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_command_header_t);
    let mut cmd_header: *mut tpg_command_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_command_header_t);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut settings: *mut tpg_settings_config_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_settings_config_t);
    '__lbl_end: {
        rc = (0 as i32);
        len_of_buff = (0 as u64);
        remain_len = (0 as u64);
        cmd_header_size = (0 as i64);
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        cmd_header_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_command_header_t);
        cmd_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_command_header_t);
        if (((((!(!(cmd_desc).is_null()))) || ((!(!(cmd_type).is_null()))))) || ((!(!(cmd_addr).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_mem_get_cpu_buf((*(cmd_desc)).mem_handle, (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (447 as i32), ((b"Failed to get cmd buf Mem address : %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        if (((((*(cmd_desc)).offset) as u64)) >= (len_of_buff)) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (454 as i32), ((b"Buffer Offset: %d past length of buffer %zu\0".as_ptr()) as *const u8), (*(cmd_desc)).offset, len_of_buff);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        remain_len = ((len_of_buff).wrapping_sub((((*(cmd_desc)).offset) as u64)));
        if (((((((*(cmd_desc)).size) as u64)) > (remain_len))) || ((((*(cmd_desc)).length) > ((*(cmd_desc)).size)))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (465 as i32), ((b"Invalid cmd desc, size: %zu remainlen: %zu length: %zu\0".as_ptr()) as *const u8), (*(cmd_desc)).size, remain_len, (*(cmd_desc)).length);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((remain_len) < ((16u64))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (473 as i32), ((b"Invalid buf size, remain len: %zu cmd header size: %zu\0".as_ptr()) as *const u8), remain_len, (16u64));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        cmd_buf = ((generic_ptr) as *mut u32);
        { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(cmd_desc)).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
        cmd_header_user = ((cmd_buf) as *mut tpg_command_header_t);
        cmd_header_size = core::ptr::read_unaligned(((&raw mut (*(cmd_header_user)).size)) as *const i64);
        if ((((cmd_header_size) < ((0 as i64)))) || ((((((!((0 as u64)))).wrapping_sub(((cmd_header_size) as u64)))) < ((((*(cmd_desc)).offset) as u64))))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (489 as i32), ((b"Invalid cmd header size: %zu, offset: %d\0".as_ptr()) as *const u8), cmd_header_size, (*(cmd_desc)).offset);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((((*(cmd_desc)).offset) as u64)).wrapping_add(((cmd_header_size) as u64)))) > (len_of_buff)) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (498 as i32), ((b"Cmd header offset mismatch, offset: %d size: %zu len: %zu\0".as_ptr()) as *const u8), (*(cmd_desc)).offset, cmd_header_size, len_of_buff);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        cmd_header = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((cmd_header_user) as *const core::ffi::c_void), ((cmd_header_size) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((cmd_header_user) as *const core::ffi::c_void), ((cmd_header_size) as u64), (3264 as u32));
}
_res } }) as *mut tpg_command_header_t);
        if (!(!(cmd_header).is_null())) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (505 as i32), ((b"Local cmd_header mem allocation failed\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        core::ptr::write_unaligned(((&raw mut (*(cmd_header)).size)) as *mut i64, cmd_header_size);
        match ((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_type)) as *const u32)) as i128) {
            1 => '__kf_sw_1: {
                {
                    if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64)) as u64)) != ((70u64))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (516 as i32), ((b"Got invalid global config command recv: %d exp: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64), (70u64));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (520 as i32), ((b"Got global config cmd\0".as_ptr()) as *const u8));
 };
                    (*(cmd_type)) = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                }
            },
            2 => '__kf_sw_1: {
                {
                    if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_version)) as *const u32)) == ((((3 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64)) as u64)) != ((1160u64))))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (529 as i32), ((b"Got invalid stream config command recv: %d exp: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64), (1160u64));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    } else {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_version)) as *const u32)) == ((((2 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64)) as u64)) != ((105u64))))) {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (537 as i32), ((b"Got invalid stream config cmd recv: %d exp: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64), (105u64));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        } else {
                            if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_version)) as *const u32)) == ((((1 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64)) as u64)) != ((93u64))))) {
                                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (545 as i32), ((b"Got invalid stream config cmd recv: %d exp: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64), (93u64));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                        }
                    }
                    (*(cmd_type)) = (((2 as i32)) as u32);
                    break '__kf_sw_1;
                }
            },
            3 => '__kf_sw_1: {
                {
                    if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64)) as u64)) != ((54u64))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (555 as i32), ((b"Got invalid illumination config command\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    (*(cmd_type)) = (((3 as i32)) as u32);
                    break '__kf_sw_1;
                }
            },
            4 => '__kf_sw_1: {
                {
                    if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64)) as u64)) != ((48u64))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (568 as i32), ((b"Got invalid settings config command recv: %d exp: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_header)).size)) as *const i64), (48u64));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    settings = ((cmd_header) as *mut tpg_settings_config_t);
                    if (((((((*(cmd_desc)).offset).wrapping_add(core::ptr::read_unaligned(((&raw mut (*(settings)).settings_array_offset)) as *const u32)))) as u64)) > (((len_of_buff).wrapping_sub(((((core::ptr::read_unaligned(((&raw mut (*(settings)).settings_array_size)) as *const u32)) as u64)).wrapping_mul((32u64))))))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (581 as i32), ((b"Got invalid setting config, cmd offset: %u, setting array offset: %u, num reg settings: %u, size of reg setting: %zu, len of buf: %zu\0".as_ptr()) as *const u8), (*(cmd_desc)).offset, core::ptr::read_unaligned(((&raw mut (*(settings)).settings_array_offset)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(settings)).settings_array_size)) as *const u32), (32u64), len_of_buff);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (586 as i32), ((b"Got settings config command\0".as_ptr()) as *const u8));
 };
                    (*(cmd_type)) = (((4 as i32)) as u32);
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                rc = ((22 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_validate_cmd_descriptor\0".as_ptr()) as *const u8), (593 as i32), ((b"invalid config command\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            },
        }
        (*(cmd_addr)) = ((cmd_header) as u64);
    } // label: end
    cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
    return rc;
    0 as i32
}

// source line 603
unsafe extern "C" fn cam_tpg_cmd_buf_parse(mut tpg_dev: *mut cam_tpg_device, mut packet: *mut cam_packet) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut req: *mut tpg_hw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
    let mut cmd_addr: u64 = 0 as u64;
    let mut cmd_type: u32 = 0 as u32;
    let mut cmd_header: *mut tpg_command_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_command_header_t);
    '__lbl_free_request: {
        rc = (0 as i32);
        i = (0 as i32);
        cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request);
        cmd_addr = (0 as u64);
        if (((!(!(tpg_dev).is_null()))) || ((!(!(packet).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        req = tpg_hw_create_request((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), ((*(packet)).header).request_id);
        if ((req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw_request))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (620 as i32), ((b"TPG[%d] Unable to create hw request \0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = tpg_hw_request_set_opcode(req, ((((*(packet)).header).op_code) & ((((255 as i32)) as u32))));
        if ((rc) < ((0 as i32))) {
            break '__lbl_free_request;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (629 as i32), ((b"Queue TPG requests for request id %lld\0".as_ptr()) as *const u8), (*(req)).request_id);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(packet)).num_cmd_buf))) { break '__kf_loop_1; }
                cmd_type = (0 as u32);
                cmd_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_command_header_t);
                cmd_desc = ((((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset((((((i) as u64)).wrapping_mul((6 as u64)))) as isize)) as *mut cam_cmd_buf_desc);
                rc = cam_tpg_validate_cmd_descriptor(cmd_desc, (((&raw mut (cmd_type))) as *mut u32), (((&raw mut (cmd_addr))) as *mut u64));
                if ((rc) < ((0 as i32))) {
                    break '__lbl_free_request;
                }
                cmd_header = ((cmd_addr) as *mut tpg_command_header_t);
                match ((cmd_type) as i128) {
                    1 => '__kf_sw_2: {
                        memcpy((((((&raw mut (*(req)).global_config)) as *mut tpg_global_config_t)) as *mut core::ffi::c_void), ((((cmd_addr) as *mut tpg_global_config_t)) as *const core::ffi::c_void), (70u64));
                        ((*(tpg_dev)).tpg_hw).tpg_clock = core::ptr::read_unaligned(((&raw mut ((*(req)).global_config).tpg_clock)) as *const u64);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        {
                            if ((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_version)) as *const u32)) == ((((3 as i32)) as u32)))) && ((!((*(tpg_dev)).hw_no_ops)))) {
                                rc = tpg_hw_add_stream_v3((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), req, ((cmd_addr) as *mut tpg_stream_config_v3_t));
                                { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (661 as i32), ((b"Stream config v3\0".as_ptr()) as *const u8));
 };
}
 };
                            } else {
                                if ((((((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_version)) as *const u32)) == ((((1 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*(cmd_header)).cmd_version)) as *const u32)) == ((((2 as i32)) as u32)))))) && ((!((*(tpg_dev)).hw_no_ops)))) {
                                    rc = tpg_hw_add_stream((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), req, ((cmd_addr) as *mut tpg_stream_config_t));
                                    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (668 as i32), ((b"Stream config\0".as_ptr()) as *const u8));
 };
}
 };
                                }
                            }
                            if ((rc) < ((0 as i32))) {
                                break '__lbl_free_request;
                            }
                            break '__kf_sw_2;
                        }
                    },
                    4 => '__kf_sw_2: {
                        {
                            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (676 as i32), ((b"TPG[%d] Got TPG Settings Config\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
}
 };
                            if (!((*(tpg_dev)).hw_no_ops)) {
                                rc = tpg_hw_copy_settings_config((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), ((cmd_addr) as *mut tpg_settings_config_t));
                            }
                            break '__kf_sw_2;
                        }
                    },
                    3 => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (685 as i32), ((b"TPG[%d] ILLUMINATION CONFIG not supported now \0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_cmd_buf_parse\0".as_ptr()) as *const u8), (690 as i32), ((b"TPG[%d] invalid command %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, cmd_type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_request;
                        break '__kf_sw_2;
                    },
                }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((cmd_addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void)); } } else { { kvfree(((((cmd_addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void)); } });
                cmd_addr = (0 as u64);
            }
        }
        if (!((*(tpg_dev)).hw_no_ops)) {
            tpg_hw_add_request((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), req);
        }
        return rc;
    } // label: free_request
    if ((cmd_addr) != ((0 as u64))) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((cmd_addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void)); } } else { { kvfree(((((cmd_addr) as *mut core::ffi::c_void)) as *const core::ffi::c_void)); } });
        cmd_addr = (0 as u64);
    }
    tpg_hw_free_request((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), req);
    return rc;
    0 as i32
}

// source line 711
unsafe extern "C" fn cam_tpg_packet_parse(mut tpg_dev: *mut cam_tpg_device, mut config: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut generic_ptr: u64 = 0 as u64;
    let mut len_of_buff: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut add_req: cam_req_mgr_add_request = core::mem::zeroed::<cam_req_mgr_add_request>();
    '__lbl_end: {
        '__lbl_free_kdup: {
            rc = (0 as i32);
            len_of_buff = (0 as u64);
            remain_len = (0 as u64);
            csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            rc = cam_mem_get_cpu_buf((((*(config)).packet_handle) as i32), (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (724 as i32), ((b"Failed in getting the packet: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            if (((((64u64)) > (len_of_buff))) || ((((*(config)).offset) >= (((len_of_buff).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (733 as i32), ((b"Inval cam_packet struct size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), len_of_buff);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            remain_len = len_of_buff;
            { let __old = remain_len; let __nv = __old.wrapping_sub((*(config)).offset); remain_len = __nv; __nv };
            csl_packet_u = ((((generic_ptr).wrapping_add((((((*(config)).offset) as u32)) as u64)))) as *mut cam_packet);
            rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (743 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (753 as i32), ((b"TPG[%d] CONFIG_DEV, Packet opcode = %d num_cmds: %d num_ios: %d num_patch: %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, ((((*(csl_packet)).header).op_code) & ((((255 as i32)) as u32))), (*(csl_packet)).num_cmd_buf, (*(csl_packet)).num_io_configs, (*(csl_packet)).num_patches);
 };
}
 };
            match ((((((*(csl_packet)).header).op_code) & ((((255 as i32)) as u32)))) as i128) {
                1 => '__kf_sw_1: {
                    {
                        if (((*(csl_packet)).num_cmd_buf) <= ((0 as u32))) {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (757 as i32), ((b"Expecting atleast one command in Init packet\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_free_kdup;
                        }
                        rc = cam_tpg_cmd_buf_parse(tpg_dev, csl_packet);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (763 as i32), ((b"CMD buffer parse failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_free_kdup;
                        }
                        if (!((*(tpg_dev)).hw_no_ops)) {
                            tpg_hw_config((((&raw mut (*(tpg_dev)).tpg_hw)) as *mut tpg_hw), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                        break '__kf_sw_1;
                    }
                },
                2 | 3 => '__kf_sw_1: {
                    {
                        add_req = { let mut __init: cam_req_mgr_add_request = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
                        rc = cam_tpg_cmd_buf_parse(tpg_dev, csl_packet);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (777 as i32), ((b"CMD buffer parse failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_free_kdup;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (783 as i32), ((b"TPG[%d] packet request id : %llu\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, ((*(csl_packet)).header).request_id);
 };
}
 };
                        if ((((((((*(tpg_dev)).crm_intf).link_hdl) != (((1 as i32)).wrapping_neg()))) && (((((*(tpg_dev)).crm_intf).device_hdl) != (((1 as i32)).wrapping_neg()))))) && (((((*(tpg_dev)).crm_intf).crm_cb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb))))) {
                            (add_req).link_hdl = ((*(tpg_dev)).crm_intf).link_hdl;
                            (add_req).dev_hdl = ((*(tpg_dev)).crm_intf).device_hdl;
                            (add_req).req_id = ((*(csl_packet)).header).request_id;
                            (((*(((*(tpg_dev)).crm_intf).crm_cb)).add_req).unwrap_unchecked())((((&raw mut (add_req))) as *mut cam_req_mgr_add_request));
                        } else {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (794 as i32), ((b"TPG[%d] add request %d failed\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, ((*(csl_packet)).header).request_id);
 };
                        }
                        break '__kf_sw_1;
                    }
                },
                _ => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_packet_parse\0".as_ptr()) as *const u8), (801 as i32), ((b"TPG[%d] Invalid packet %x\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, ((((*(csl_packet)).header).op_code) & ((((255 as i32)) as u32))));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        } // label: free_kdup
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: end
    cam_mem_put_cpu_buf((((*(config)).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 813
unsafe extern "C" fn __cam_tpg_handle_config_dev(mut tpg_dev: *mut cam_tpg_device, mut config: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(config).is_null()))) || ((!(!(tpg_dev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(config)).dev_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_config_dev\0".as_ptr()) as *const u8), (824 as i32), ((b"TPG[%d] Invalid device handle\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(config)).session_handle) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_config_dev\0".as_ptr()) as *const u8), (830 as i32), ((b"TPG[%d] Invalid session handle\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(tpg_dev)).state) < ((1 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"__cam_tpg_handle_config_dev\0".as_ptr()) as *const u8), (836 as i32), ((b"TPG[%d] not in right state[%d] to configure\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(tpg_dev)).state);
 };
    }
    rc = cam_tpg_packet_parse(tpg_dev, config);
    return rc;
}

// source line 843
unsafe extern "C" fn validate_ioctl_params(mut tpg_dev: *mut cam_tpg_device, mut cmd: *mut cam_control) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (((!(!(tpg_dev).is_null()))) || ((!(!(cmd).is_null())))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"validate_ioctl_params\0".as_ptr()) as *const u8), (850 as i32), ((b"Invalid input args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"validate_ioctl_params\0".as_ptr()) as *const u8), (858 as i32), ((b"TPG[%d] Invalid handle type: %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(cmd)).handle_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"validate_ioctl_params\0".as_ptr()) as *const u8), (861 as i32), ((b"TPG[%d] Opcode: %d\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, (*(cmd)).op_code);
 };
}
 };
    } // label: exit
    return rc;
    0 as i32
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_tpg_core_cfg(mut tpg_dev: *mut cam_tpg_device, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd: *mut cam_control = ((arg) as *mut cam_control);
    rc = validate_ioctl_params(tpg_dev, cmd);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    mutex_lock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    match (((*(cmd)).op_code) as i128) {
        257 => '__kf_sw_1: {
            {
                let mut query: cam_tpg_query_cap = { let mut __init: cam_tpg_query_cap = core::mem::zeroed();
__init.slot_info = (0 as u32);
__init };
                if (copy_from_user((((((&raw mut (query))) as *mut cam_tpg_query_cap)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = __cam_tpg_handle_query_cap(tpg_dev, (((&raw mut (query))) as *mut cam_tpg_query_cap));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (892 as i32), ((b"TPG[%d] querycap is failed(rc = %d)\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, rc);
 };
                    break '__kf_sw_1;
                }
                if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (query))) as *mut cam_tpg_query_cap)) as *const core::ffi::c_void), (24u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            }
        },
        258 => '__kf_sw_1: {
            {
                let mut acquire: cam_tpg_acquire_dev = { let mut __init: cam_tpg_acquire_dev = core::mem::zeroed();
__init.session_handle = (0 as u32);
__init };
                if (copy_from_user((((((&raw mut (acquire))) as *mut cam_tpg_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = __cam_tpg_handle_acquire_dev(tpg_dev, (((&raw mut (acquire))) as *mut cam_tpg_acquire_dev));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (914 as i32), ((b"TPG[%d] acquire device failed(rc = %d)\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, rc);
 };
                    break '__kf_sw_1;
                }
                if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (acquire))) as *mut cam_tpg_acquire_dev)) as *const core::ffi::c_void), (24u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            }
        },
        262 => '__kf_sw_1: {
            {
                let mut release: cam_release_dev_cmd = core::mem::zeroed::<cam_release_dev_cmd>();
                if (copy_from_user((((((&raw mut (release))) as *mut cam_release_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                } else {
                    rc = __cam_tpg_handle_release_dev(tpg_dev, (((&raw mut (release))) as *mut cam_release_dev_cmd));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (934 as i32), ((b"TPG[%d] release device failed(rc = %d)\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, rc);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        259 => '__kf_sw_1: {
            {
                let mut start: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
                if (copy_from_user((((((&raw mut (start))) as *mut cam_start_stop_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                } else {
                    rc = __cam_tpg_handle_start_dev(tpg_dev, (((&raw mut (start))) as *mut cam_start_stop_dev_cmd));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (950 as i32), ((b"TPG[%d] start device failed(rc = %d)\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, rc);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        260 => '__kf_sw_1: {
            {
                let mut stop: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
                if (copy_from_user((((((&raw mut (stop))) as *mut cam_start_stop_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                } else {
                    rc = __cam_tpg_handle_stop_dev(tpg_dev, (((&raw mut (stop))) as *mut cam_start_stop_dev_cmd));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (966 as i32), ((b"TPG[%d] stop device failed(rc = %d)\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, rc);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        261 => '__kf_sw_1: {
            {
                let mut config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
                if (copy_from_user((((((&raw mut (config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                } else {
                    rc = __cam_tpg_handle_config_dev(tpg_dev, (((&raw mut (config))) as *mut cam_config_dev_cmd));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (983 as i32), ((b"TPG[%d] config device failed(rc = %d)\0".as_ptr()) as *const u8), ((*(tpg_dev)).soc_info).index, rc);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"cam_tpg_core_cfg\0".as_ptr()) as *const u8), (988 as i32), ((b"Invalid ioctl : %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(tpg_dev)).mutex)) as *mut mutex));
    return rc;
}

