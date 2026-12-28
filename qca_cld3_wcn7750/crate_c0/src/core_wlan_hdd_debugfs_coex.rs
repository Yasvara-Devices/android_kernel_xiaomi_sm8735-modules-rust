// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_coex
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_coex.c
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
    pub static mut hdd_mws_debugfs_coex_state_fops: qdf_debugfs_fops = unsafe { { let mut __init: qdf_debugfs_fops = core::mem::zeroed();
__init.show = Some(hdd_debugfs_mws_coex_state_read);
__init } };
    pub static mut hdd_mws_debugfs_fops_coex_dpwb_fops: qdf_debugfs_fops = unsafe { { let mut __init: qdf_debugfs_fops = core::mem::zeroed();
__init.show = Some(hdd_debugfs_mws_coex_dpwb_read);
__init } };
    pub static mut hdd_mws_debugfs_tdm_state_fpos: qdf_debugfs_fops = unsafe { { let mut __init: qdf_debugfs_fops = core::mem::zeroed();
__init.show = Some(hdd_debugfs_mws_tdm_state_read);
__init } };
    pub static mut hdd_mws_debugfs_idrx_state_fpos: qdf_debugfs_fops = unsafe { { let mut __init: qdf_debugfs_fops = core::mem::zeroed();
__init.show = Some(hdd_debugfs_mws_coex_idrx_read);
__init } };
    pub static mut hdd_mws_debugfs_antenna_sharing_fpos: qdf_debugfs_fops = unsafe { { let mut __init: qdf_debugfs_fops = core::mem::zeroed();
__init.show = Some(hdd_debugfs_mws_antenna_sharing_read);
__init } };
}
use __globals::hdd_mws_debugfs_coex_state_fops;
use __globals::hdd_mws_debugfs_fops_coex_dpwb_fops;
use __globals::hdd_mws_debugfs_tdm_state_fpos;
use __globals::hdd_mws_debugfs_idrx_state_fpos;
use __globals::hdd_mws_debugfs_antenna_sharing_fpos;

// source line 69
unsafe extern "C" fn hdd_debugfs_mws_coex_info_cb(mut coex_info_data: *mut core::ffi::c_void, mut context: *mut core::ffi::c_void, mut cmd_id: u32) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut coex_priv: *mut mws_coex_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_state_priv);
    let mut dpwb_priv: *mut mws_coex_dpwb_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_dpwb_state_priv);
    let mut tdm_priv: *mut mws_coex_tdm_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_tdm_state_priv);
    let mut idrx_priv: *mut mws_coex_idrx_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_idrx_state_priv);
    let mut antenna_priv: *mut mws_antenna_sharing_info_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_antenna_sharing_info_priv);
    if (!(!(coex_info_data).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: data is null\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete request\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    match ((cmd_id) as i128) {
        1 => '__kf_sw_1: {
            coex_priv = ((osif_request_priv(request)) as *mut mws_coex_state_priv);
            qdf_mem_copy((((((&raw mut (*(coex_priv)).coex_state)) as *mut mws_coex_state)) as *mut core::ffi::c_void), ((coex_info_data) as *const core::ffi::c_void), (((32u64)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dpwb_priv = ((osif_request_priv(request)) as *mut mws_coex_dpwb_state_priv);
            qdf_mem_copy((((((&raw mut (*(dpwb_priv)).dpwb_state)) as *mut mws_coex_dpwb_state)) as *mut core::ffi::c_void), ((coex_info_data) as *const core::ffi::c_void), (((44u64)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            tdm_priv = ((osif_request_priv(request)) as *mut mws_coex_tdm_state_priv);
            qdf_mem_copy((((((&raw mut (*(tdm_priv)).tdm_state)) as *mut mws_coex_tdm_state)) as *mut core::ffi::c_void), ((coex_info_data) as *const core::ffi::c_void), (((12u64)) as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            idrx_priv = ((osif_request_priv(request)) as *mut mws_coex_idrx_state_priv);
            qdf_mem_copy((((((&raw mut (*(idrx_priv)).idrx_state)) as *mut mws_coex_idrx_state)) as *mut core::ffi::c_void), ((coex_info_data) as *const core::ffi::c_void), (((44u64)) as u32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            antenna_priv = ((osif_request_priv(request)) as *mut mws_antenna_sharing_info_priv);
            qdf_mem_copy((((((&raw mut (*(antenna_priv)).antenna_sharing)) as *mut mws_antenna_sharing_info)) as *mut core::ffi::c_void), ((coex_info_data) as *const core::ffi::c_void), (((56u64)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 122
unsafe extern "C" fn __hdd_debugfs_mws_coex_state_read(mut hdd_ctx: *mut hdd_context, mut file: *mut seq_file) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut coex_state: *mut mws_coex_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_state);
    let mut r#priv: *mut mws_coex_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_state_priv);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((32u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_exit: {
        adapter = hdd_get_first_valid_adapter(hdd_ctx);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get adapter\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_state_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_state_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((*(file)).index) > ((0 as i64))) {
            return (0 as u32);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_state_read\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        cookie = osif_request_cookie(request);
        status = sme_get_mws_coex_info((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((1 as i32)) as u32), Some(hdd_debugfs_mws_coex_info_cb), cookie);
        if (((0 as u32)) != (status)) {
            rc = qdf_status_to_os_return(status);
            break '__lbl_exit;
        }
        rc = osif_request_wait_for_response(request);
        if (rc) != 0 {
            qdf_debugfs_printf(file, ((b"Timedout while retrieving MWS coex state\0".as_ptr()) as *const u8));
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        r#priv = ((osif_request_priv(request)) as *mut mws_coex_state_priv);
        coex_state = (((&raw mut (*(r#priv)).coex_state)) as *mut mws_coex_state);
        qdf_debugfs_printf(file, ((b"vdev_id = %u\ncoex_scheme_bitmap = %u\nactive_conflict_count = %u\npotential_conflict_count = %u\nchavd_group0_bitmap = %u\nchavd_group1_bitmap = %u\nchavd_group2_bitmap = %u\nchavd_group3_bitmap = %u\n\0".as_ptr()) as *const u8), (*(coex_state)).vdev_id, (*(coex_state)).coex_scheme_bitmap, (*(coex_state)).active_conflict_count, (*(coex_state)).potential_conflict_count, (*(coex_state)).chavd_group0_bitmap, (*(coex_state)).chavd_group1_bitmap, (*(coex_state)).chavd_group2_bitmap, (*(coex_state)).chavd_group3_bitmap);
    } // label: exit
    osif_request_put(request);
    return qdf_status_from_os_return(rc);
    0 as u32
}

// source line 201
unsafe extern "C" fn hdd_debugfs_mws_coex_state_read(mut file: *mut seq_file, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_debugfs_mws_coex_state_read\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return qdf_status_from_os_return(ret);
    }
    status = __hdd_debugfs_mws_coex_state_read(hdd_ctx, file);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_debugfs_mws_coex_state_read\0".as_ptr()) as *const u8));
    return qdf_status_from_os_return(ret);
}

// source line 219
unsafe extern "C" fn __hdd_debugfs_mws_coex_dpwb_read(mut hdd_ctx: *mut hdd_context, mut file: *mut seq_file) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut dpwb_state: *mut mws_coex_dpwb_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_dpwb_state);
    let mut dpwb_priv: *mut mws_coex_dpwb_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_dpwb_state_priv);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((44u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_exit: {
        adapter = hdd_get_first_valid_adapter(hdd_ctx);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get adapter\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_dpwb_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_dpwb_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((*(file)).index) > ((0 as i64))) {
            return (0 as u32);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_dpwb_read\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        cookie = osif_request_cookie(request);
        status = sme_get_mws_coex_info((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((2 as i32)) as u32), Some(hdd_debugfs_mws_coex_info_cb), cookie);
        if (((0 as u32)) != (status)) {
            rc = qdf_status_to_os_return(status);
            break '__lbl_exit;
        }
        rc = osif_request_wait_for_response(request);
        if (rc) != 0 {
            qdf_debugfs_printf(file, ((b"Timedout while retrieving MWS coex dpwb state\0".as_ptr()) as *const u8));
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        dpwb_priv = ((osif_request_priv(request)) as *mut mws_coex_dpwb_state_priv);
        dpwb_state = (((&raw mut (*(dpwb_priv)).dpwb_state)) as *mut mws_coex_dpwb_state);
        qdf_debugfs_printf(file, ((b"vdev_id = %u\ncurrent_dpwb_state = %d\npnp1_value = %d\nlte_dutycycle = %d\nsinr_wlan_on = %d\nbler_count = %u\nblock_count = %u\nwlan_rssi_level = %u\nwlan_rssi = %d\nis_tdm_running = %u\n\0".as_ptr()) as *const u8), (*(dpwb_state)).vdev_id, (*(dpwb_state)).current_dpwb_state, (*(dpwb_state)).pnp1_value, (*(dpwb_state)).lte_dutycycle, (*(dpwb_state)).sinr_wlan_on, (*(dpwb_state)).sinr_wlan_off, (*(dpwb_state)).bler_count, (*(dpwb_state)).block_count, (*(dpwb_state)).wlan_rssi_level, (*(dpwb_state)).wlan_rssi, (*(dpwb_state)).is_tdm_running);
    } // label: exit
    osif_request_put(request);
    return qdf_status_from_os_return(rc);
    0 as u32
}

// source line 302
unsafe extern "C" fn hdd_debugfs_mws_coex_dpwb_read(mut file: *mut seq_file, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_debugfs_mws_coex_dpwb_read\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return qdf_status_from_os_return(ret);
    }
    status = __hdd_debugfs_mws_coex_dpwb_read(hdd_ctx, file);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_debugfs_mws_coex_dpwb_read\0".as_ptr()) as *const u8));
    return qdf_status_from_os_return(ret);
}

// source line 320
unsafe extern "C" fn __hdd_debugfs_mws_tdm_state_read(mut hdd_ctx: *mut hdd_context, mut file: *mut seq_file) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut tdm_state: *mut mws_coex_tdm_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_tdm_state);
    let mut tdm_priv: *mut mws_coex_tdm_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_tdm_state_priv);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((12u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_exit: {
        adapter = hdd_get_first_valid_adapter(hdd_ctx);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get adapter\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_tdm_state_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_tdm_state_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((*(file)).index) > ((0 as i64))) {
            return (0 as u32);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_tdm_state_read\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        cookie = osif_request_cookie(request);
        status = sme_get_mws_coex_info((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((3 as i32)) as u32), Some(hdd_debugfs_mws_coex_info_cb), cookie);
        if (((0 as u32)) != (status)) {
            rc = qdf_status_to_os_return(status);
            break '__lbl_exit;
        }
        rc = osif_request_wait_for_response(request);
        if (rc) != 0 {
            qdf_debugfs_printf(file, ((b"Timedout while retrieving MWS coex tdm state\0".as_ptr()) as *const u8));
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        tdm_priv = ((osif_request_priv(request)) as *mut mws_coex_tdm_state_priv);
        tdm_state = (((&raw mut (*(tdm_priv)).tdm_state)) as *mut mws_coex_tdm_state);
        qdf_debugfs_printf(file, ((b"vdev_id = %u\ntdm_policy_bitmap = %u\ntdm_sf_bitmap = %u\n\0".as_ptr()) as *const u8), (*(tdm_state)).vdev_id, (*(tdm_state)).tdm_policy_bitmap, (*(tdm_state)).tdm_sf_bitmap);
    } // label: exit
    osif_request_put(request);
    return qdf_status_from_os_return(rc);
    0 as u32
}

// source line 389
unsafe extern "C" fn hdd_debugfs_mws_tdm_state_read(mut file: *mut seq_file, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_debugfs_mws_tdm_state_read\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return qdf_status_from_os_return(ret);
    }
    status = __hdd_debugfs_mws_tdm_state_read(hdd_ctx, file);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_debugfs_mws_tdm_state_read\0".as_ptr()) as *const u8));
    return qdf_status_from_os_return(ret);
}

// source line 407
unsafe extern "C" fn __hdd_debugfs_mws_coex_idrx_read(mut hdd_ctx: *mut hdd_context, mut file: *mut seq_file) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut idrx_priv: *mut mws_coex_idrx_state_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_idrx_state_priv);
    let mut idrx_state: *mut mws_coex_idrx_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_coex_idrx_state);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((44u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_exit: {
        adapter = hdd_get_first_valid_adapter(hdd_ctx);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get adapter\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_idrx_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_idrx_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((*(file)).index) > ((0 as i64))) {
            return (0 as u32);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_coex_idrx_read\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        cookie = osif_request_cookie(request);
        status = sme_get_mws_coex_info((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((4 as i32)) as u32), Some(hdd_debugfs_mws_coex_info_cb), cookie);
        if (((0 as u32)) != (status)) {
            rc = qdf_status_to_os_return(status);
            break '__lbl_exit;
        }
        rc = osif_request_wait_for_response(request);
        if (rc) != 0 {
            qdf_debugfs_printf(file, ((b"Timedout while retrieving MWS coex idrx state\0".as_ptr()) as *const u8));
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        idrx_priv = ((osif_request_priv(request)) as *mut mws_coex_idrx_state_priv);
        idrx_state = (((&raw mut (*(idrx_priv)).idrx_state)) as *mut mws_coex_idrx_state);
        qdf_debugfs_printf(file, ((b"vdev_id = %u\nsub0_techid = %u\nsub0_policy = %u\nsub0_is_link_critical = %u\nsub0_static_power = %u\nsub0_rssi = %d\nsub1_techid = %d\nsub1_policy = %d\nsub1_is_link_critical = %d\nsub1_static_power = %u\nsub1_rssi = %d\n\0".as_ptr()) as *const u8), (*(idrx_state)).vdev_id, (*(idrx_state)).sub0_techid, (*(idrx_state)).sub0_policy, (*(idrx_state)).sub0_is_link_critical, (*(idrx_state)).sub0_static_power, (*(idrx_state)).sub0_rssi, (*(idrx_state)).sub1_techid, (*(idrx_state)).sub1_policy, (*(idrx_state)).sub1_is_link_critical, (*(idrx_state)).sub1_static_power, (*(idrx_state)).sub1_rssi);
    } // label: exit
    osif_request_put(request);
    return qdf_status_from_os_return(rc);
    0 as u32
}

// source line 491
unsafe extern "C" fn hdd_debugfs_mws_coex_idrx_read(mut file: *mut seq_file, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_debugfs_mws_coex_idrx_read\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return qdf_status_from_os_return(ret);
    }
    status = __hdd_debugfs_mws_coex_idrx_read(hdd_ctx, file);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_debugfs_mws_coex_idrx_read\0".as_ptr()) as *const u8));
    return qdf_status_from_os_return(ret);
}

// source line 509
unsafe extern "C" fn __hdd_debugfs_mws_antenna_sharing_read(mut hdd_ctx: *mut hdd_context, mut file: *mut seq_file) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut antenna_sharing: *mut mws_antenna_sharing_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_antenna_sharing_info);
    let mut antenna_priv: *mut mws_antenna_sharing_info_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_antenna_sharing_info_priv);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((56u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_exit: {
        adapter = hdd_get_first_valid_adapter(hdd_ctx);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get adapter\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_antenna_sharing_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_antenna_sharing_read\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((*(file)).index) > ((0 as i64))) {
            return (0 as u32);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__hdd_debugfs_mws_antenna_sharing_read\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        cookie = osif_request_cookie(request);
        status = sme_get_mws_coex_info((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((5 as i32)) as u32), Some(hdd_debugfs_mws_coex_info_cb), cookie);
        if (((0 as u32)) != (status)) {
            rc = qdf_status_to_os_return(status);
            break '__lbl_exit;
        }
        rc = osif_request_wait_for_response(request);
        if (rc) != 0 {
            qdf_debugfs_printf(file, ((b"Timedout while retrieving MWS coex antenna sharing state\0".as_ptr()) as *const u8));
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        antenna_priv = ((osif_request_priv(request)) as *mut mws_antenna_sharing_info_priv);
        antenna_sharing = (((&raw mut (*(antenna_priv)).antenna_sharing)) as *mut mws_antenna_sharing_info);
        qdf_debugfs_printf(file, ((b"vdev_id = %u\ncoex_flags = %u\ncoex_config = %u\ntx_chain_mask = %u\nrx_chain_mask = %u\nrx_nss = %u\nforce_mrc = %u\nrssi_type = %u\nchain0_rssi = %d\nchain1_rssi = %d\ncombined_rssi = %d\nimbalance = %u\nmrc_threshold = %d\ngrant_duration = %u\n\0".as_ptr()) as *const u8), (*(antenna_sharing)).vdev_id, (*(antenna_sharing)).coex_flags, (*(antenna_sharing)).coex_config, (*(antenna_sharing)).tx_chain_mask, (*(antenna_sharing)).rx_chain_mask, (*(antenna_sharing)).rx_nss, (*(antenna_sharing)).force_mrc, (*(antenna_sharing)).rssi_type, (*(antenna_sharing)).chain0_rssi, (*(antenna_sharing)).chain1_rssi, (*(antenna_sharing)).combined_rssi, (*(antenna_sharing)).imbalance, (*(antenna_sharing)).mrc_threshold, (*(antenna_sharing)).grant_duration);
    } // label: exit
    osif_request_put(request);
    return qdf_status_from_os_return(rc);
    0 as u32
}

// source line 601
unsafe extern "C" fn hdd_debugfs_mws_antenna_sharing_read(mut file: *mut seq_file, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_debugfs_mws_antenna_sharing_read\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return qdf_status_from_os_return(ret);
    }
    status = __hdd_debugfs_mws_antenna_sharing_read(hdd_ctx, file);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_debugfs_mws_antenna_sharing_read\0".as_ptr()) as *const u8));
    return qdf_status_from_os_return(ret);
}

// source line 639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_mws_coex_info_init(mut hdd_ctx: *mut hdd_context) {
    (hdd_mws_debugfs_coex_state_fops).r#priv = ((hdd_ctx) as *mut core::ffi::c_void);
    (hdd_mws_debugfs_fops_coex_dpwb_fops).r#priv = ((hdd_ctx) as *mut core::ffi::c_void);
    (hdd_mws_debugfs_tdm_state_fpos).r#priv = ((hdd_ctx) as *mut core::ffi::c_void);
    (hdd_mws_debugfs_idrx_state_fpos).r#priv = ((hdd_ctx) as *mut core::ffi::c_void);
    (hdd_mws_debugfs_antenna_sharing_fpos).r#priv = ((hdd_ctx) as *mut core::ffi::c_void);
    if (!(!(qdf_debugfs_create_file(((b"mws_coex_state\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry), (((&raw mut (hdd_mws_debugfs_coex_state_fops))) as *mut qdf_debugfs_fops))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create the mws coex state file\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_init\0".as_ptr()) as *const u8));
    }
    if (!(!(qdf_debugfs_create_file(((b"mws_coex_dpwb_state\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry), (((&raw mut (hdd_mws_debugfs_fops_coex_dpwb_fops))) as *mut qdf_debugfs_fops))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create the mws coex dpwb file\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_init\0".as_ptr()) as *const u8));
    }
    if (!(!(qdf_debugfs_create_file(((b"mws_coex_tdm_state\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry), (((&raw mut (hdd_mws_debugfs_tdm_state_fpos))) as *mut qdf_debugfs_fops))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create the mws coex tdm file\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_init\0".as_ptr()) as *const u8));
    }
    if (!(!(qdf_debugfs_create_file(((b"mws_coex_idrx\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry), (((&raw mut (hdd_mws_debugfs_idrx_state_fpos))) as *mut qdf_debugfs_fops))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create the mws coex idrx file\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_init\0".as_ptr()) as *const u8));
    }
    if (!(!(qdf_debugfs_create_file(((b"mws_coex_antenna_sharing\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry), (((&raw mut (hdd_mws_debugfs_antenna_sharing_fpos))) as *mut qdf_debugfs_fops))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create the mws coex antenna sharing file\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mws_coex_info_init\0".as_ptr()) as *const u8));
    }
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_mws_coex_info_deinit(mut hdd_ctx: *mut hdd_context) {
}

