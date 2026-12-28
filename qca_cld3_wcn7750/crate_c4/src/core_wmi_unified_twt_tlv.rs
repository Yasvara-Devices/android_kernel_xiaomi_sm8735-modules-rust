// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_twt_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_twt_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
unsafe extern "C" fn send_twt_enable_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_enable_param) -> u32 {
    let mut cmd: *mut wmi_twt_enable_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_enable_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((80u64)) as u32), ((b"send_twt_enable_cmd_tlv\0".as_ptr()) as *const u8), (((34 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"send_twt_enable_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_enable_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47513676 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (*(params)).pdev_id);
    (*(cmd)).sta_cong_timer_ms = (*(params)).sta_cong_timer_ms;
    (*(cmd)).mbss_support = (*(params)).mbss_support;
    (*(cmd)).default_slot_size = (*(params)).default_slot_size;
    (*(cmd)).congestion_thresh_setup = (*(params)).congestion_thresh_setup;
    (*(cmd)).congestion_thresh_teardown = (*(params)).congestion_thresh_teardown;
    (*(cmd)).congestion_thresh_critical = (*(params)).congestion_thresh_critical;
    (*(cmd)).interference_thresh_teardown = (*(params)).interference_thresh_teardown;
    (*(cmd)).interference_thresh_setup = (*(params)).interference_thresh_setup;
    (*(cmd)).min_no_sta_setup = (*(params)).min_no_sta_setup;
    (*(cmd)).min_no_sta_teardown = (*(params)).min_no_sta_teardown;
    (*(cmd)).no_of_bcast_mcast_slots = (*(params)).no_of_bcast_mcast_slots;
    (*(cmd)).min_no_twt_slots = (*(params)).min_no_twt_slots;
    (*(cmd)).max_no_sta_twt = (*(params)).max_no_sta_twt;
    (*(cmd)).mode_check_interval = (*(params)).mode_check_interval;
    (*(cmd)).add_sta_slot_interval = (*(params)).add_sta_slot_interval;
    (*(cmd)).remove_sta_slot_interval = (*(params)).remove_sta_slot_interval;
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((twt_enable_param::__bf_get_b_twt_enable(((params) as *const twt_enable_param))) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((64 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(params)).r_twt_enable) as u32)) & ((1 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((twt_enable_param::__bf_get_b_twt_legacy_mbss_enable(((params) as *const twt_enable_param))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((twt_enable_param::__bf_get_b_twt_ax_mbss_enable(((params) as *const twt_enable_param))) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    if (*(params)).ext_conf_present {
        {
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(params)).twt_role) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(params)).twt_oper) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
        }
    }
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((80u64)) as u32), (((253953 as i32)) as u32), ((b"send_twt_enable_cmd_tlv\0".as_ptr()) as *const u8), (((81 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_TWT_ENABLE_CMDID\0".as_ptr()) as *const u8), ((b"send_twt_enable_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return status;
}

// source line 91
unsafe extern "C" fn wmi_convert_dis_reason_code(mut reason: u32) -> u32 {
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 109
unsafe extern "C" fn send_twt_disable_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_disable_param) -> u32 {
    let mut cmd: *mut wmi_twt_disable_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_disable_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((16u64)) as u32), ((b"send_twt_disable_cmd_tlv\0".as_ptr()) as *const u8), (((116 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"send_twt_disable_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_disable_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47579148 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_host_pdev_id_to_target).unwrap_unchecked())(wmi_handle, (*(params)).pdev_id);
    if (*(params)).ext_conf_present {
        {
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(params)).twt_role) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(params)).twt_oper) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
        }
    }
    (*(cmd)).reason_code = wmi_convert_dis_reason_code((*(params)).dis_reason_code);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"pdev id %d, flags %d reason code %d\0".as_ptr()) as *const u8), (*(cmd)).pdev_id, (*(cmd)).flags, (*(cmd)).reason_code);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((16u64)) as u32), (((253954 as i32)) as u32), ((b"send_twt_disable_cmd_tlv\0".as_ptr()) as *const u8), (((145 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_TWT_DISABLE_CMDID\0".as_ptr()) as *const u8), ((b"send_twt_disable_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return status;
}

// source line 165
unsafe extern "C" fn twt_add_dialog_set_bcast_twt_params(mut params: *mut twt_add_dialog_param, mut cmd: *mut wmi_twt_add_dialog_cmd_fixed_param) {
}

// source line 172
unsafe extern "C" fn send_twt_add_dialog_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_add_dialog_param) -> u32 {
    let mut cmd: *mut wmi_twt_add_dialog_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_add_dialog_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((88u64)) as u32), ((b"send_twt_add_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((179 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"send_twt_add_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_add_dialog_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47644756 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).dialog_id = (*(params)).dialog_id;
    (*(cmd)).wake_intvl_us = (*(params)).wake_intvl_us;
    (*(cmd)).wake_intvl_mantis = (*(params)).wake_intvl_mantis;
    (*(cmd)).wake_dura_us = (*(params)).wake_dura_us;
    (*(cmd)).sp_offset_us = (*(params)).sp_offset_us;
    (*(cmd)).min_wake_intvl_us = (*(params)).min_wake_intvl_us;
    (*(cmd)).max_wake_intvl_us = (*(params)).max_wake_intvl_us;
    (*(cmd)).min_wake_dura_us = (*(params)).min_wake_dura_us;
    (*(cmd)).max_wake_dura_us = (*(params)).max_wake_dura_us;
    (*(cmd)).sp_start_tsf_lo = (((((*(params)).wake_time_tsf) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmd)).sp_start_tsf_hi = (((((*(params)).wake_time_tsf) >> (((32 as i32)) as u32))) as u32);
    (*(cmd)).announce_timeout_us = (*(params)).announce_timeout_us;
    (*(cmd)).link_id_bitmap = (*(params)).link_id_bitmap;
    (*(cmd)).r_twt_dl_tid_bitmap = (*(params)).r_twt_dl_tid_bitmap;
    (*(cmd)).r_twt_ul_tid_bitmap = (*(params)).r_twt_ul_tid_bitmap;
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((255 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(params)).twt_cmd) & ((255 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((twt_add_dialog_param::__bf_get_flag_bcast(((params) as *const twt_add_dialog_param))) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((512 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((twt_add_dialog_param::__bf_get_flag_trigger(((params) as *const twt_add_dialog_param))) & ((1 as u32)))) << (((9 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((twt_add_dialog_param::__bf_get_flag_flow_type(((params) as *const twt_add_dialog_param))) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2048 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((twt_add_dialog_param::__bf_get_flag_protection(((params) as *const twt_add_dialog_param))) & ((1 as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    twt_add_dialog_set_bcast_twt_params(params, cmd);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((88u64)) as u32), (((253955 as i32)) as u32), ((b"send_twt_add_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((218 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_TWT_ADD_DIALOG_CMDID\0".as_ptr()) as *const u8), ((b"send_twt_add_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return status;
}

// source line 236
unsafe extern "C" fn twt_del_dialog_set_bcast_twt_params(mut params: *mut twt_del_dialog_param, mut cmd: *mut wmi_twt_del_dialog_cmd_fixed_param) {
}

// source line 243
unsafe extern "C" fn send_twt_del_dialog_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_del_dialog_param) -> u32 {
    let mut cmd: *mut wmi_twt_del_dialog_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_del_dialog_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((28u64)) as u32), ((b"send_twt_del_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((250 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"send_twt_del_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_del_dialog_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47710232 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).dialog_id = (*(params)).dialog_id;
    twt_del_dialog_set_bcast_twt_params(params, cmd);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((28u64)) as u32), (((253956 as i32)) as u32), ((b"send_twt_del_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((270 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_TWT_DEL_DIALOG_CMDID\0".as_ptr()) as *const u8), ((b"send_twt_del_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return status;
}

// source line 280
unsafe extern "C" fn send_twt_pause_dialog_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_pause_dialog_cmd_param) -> u32 {
    let mut cmd: *mut wmi_twt_pause_dialog_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_pause_dialog_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((20u64)) as u32), ((b"send_twt_pause_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((287 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"send_twt_pause_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_pause_dialog_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47775760 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).dialog_id = (*(params)).dialog_id;
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((20u64)) as u32), (((253957 as i32)) as u32), ((b"send_twt_pause_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((305 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_TWT_PAUSE_DIALOG_CMDID\0".as_ptr()) as *const u8), ((b"send_twt_pause_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return status;
}

// source line 315
unsafe extern "C" fn send_twt_nudge_dialog_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_nudge_dialog_cmd_param) -> u32 {
    let mut cmd: *mut wmi_twt_nudge_dialog_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_nudge_dialog_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((32u64)) as u32), ((b"send_twt_nudge_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((322 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_nudge_dialog_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (61603868 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).dialog_id = (*(params)).dialog_id;
    (*(cmd)).suspend_duration_ms = { let __a: u32 = (*(params)).suspend_duration; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(cmd)).next_twt_size = (*(params)).next_twt_size;
    (*(cmd)).sp_start_offset = (*(params)).sp_start_offset;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d dialog_id: %d duration(in ms): %u next_twt_size: %d peer_macaddr: %pM sp_start_offset: %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).dialog_id, (*(cmd)).suspend_duration_ms, (*(cmd)).next_twt_size, (((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8), (*(cmd)).sp_start_offset);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((32u64)) as u32), (((253961 as i32)) as u32), ((b"send_twt_nudge_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((348 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 355
unsafe extern "C" fn send_twt_resume_dialog_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut twt_resume_dialog_cmd_param) -> u32 {
    let mut cmd: *mut wmi_twt_resume_dialog_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_resume_dialog_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((28u64)) as u32), ((b"send_twt_resume_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((362 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"send_twt_resume_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_twt_resume_dialog_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (47841304 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).dialog_id = (*(params)).dialog_id;
    (*(cmd)).sp_offset_us = (*(params)).sp_offset_us;
    (*(cmd)).next_twt_size = (*(params)).next_twt_size;
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((28u64)) as u32), (((253958 as i32)) as u32), ((b"send_twt_resume_dialog_cmd_tlv\0".as_ptr()) as *const u8), (((382 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_TWT_RESUME_DIALOG_CMDID\0".as_ptr()) as *const u8), ((b"send_twt_resume_dialog_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return status;
}

// source line 469
unsafe extern "C" fn wmi_twt_enable_status_to_host_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 485
unsafe extern "C" fn extract_twt_enable_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_enable_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_ENABLE_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_ENABLE_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_enable_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_enable_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_ENABLE_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_enable_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_target_to_host).unwrap_unchecked())(wmi_handle, (*(ev)).pdev_id);
    (*(params)).status = wmi_twt_enable_status_to_host_twt_status((*(ev)).status);
    return (0 as u32);
}

// source line 509
unsafe extern "C" fn wmi_twt_disable_status_to_host_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 525
unsafe extern "C" fn extract_twt_disable_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_disable_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_DISABLE_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_DISABLE_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_disable_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_disable_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_DISABLE_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_disable_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_target_to_host).unwrap_unchecked())(wmi_handle, (*(ev)).pdev_id);
    (*(params)).status = wmi_twt_disable_status_to_host_twt_status((*(ev)).status);
    return (0 as u32);
}

// source line 549
unsafe extern "C" fn wmi_get_converted_twt_add_dialog_status(mut tgt_status: u32) -> u32 {
    match ((tgt_status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        18 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        19 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 598
unsafe extern "C" fn extract_twt_add_dialog_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_add_dialog_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_ADD_DIALOG_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_ADD_DIALOG_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_add_dialog_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_add_dialog_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_ADD_DIALOG_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_add_dialog_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (*(ev)).vdev_id;
    {
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(params)).status = wmi_get_converted_twt_add_dialog_status((*(ev)).status);
    (*(params)).dialog_id = (*(ev)).dialog_id;
    (*(params)).num_additional_twt_params = (*(param_buf)).num_twt_params;
    return (0 as u32);
}

// source line 635
unsafe extern "C" fn extract_twt_add_dialog_comp_additional_parameters(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut evt_buf_len: u32, mut idx: u32, mut additional_params: *mut twt_add_dialog_additional_params) -> u32 {
    let mut param_buf: *mut WMI_TWT_ADD_DIALOG_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_ADD_DIALOG_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_add_dialog_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_add_dialog_complete_event_fixed_param);
    let mut flags: u32 = (0 as u32);
    let mut expected_len: u32 = 0 as u32;
    param_buf = ((evt_buf) as *mut WMI_TWT_ADD_DIALOG_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_add_dialog_comp_additional_parameters\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    if ((idx) >= ((*(param_buf)).num_twt_params)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid idx %d while num_twt_params = %d\0".as_ptr()) as *const u8), ((b"extract_twt_add_dialog_comp_additional_parameters\0".as_ptr()) as *const u8), idx, (*(param_buf)).num_twt_params);
        return (((4 as i32)) as u32);
    }
    if (!(!((*(param_buf)).twt_params).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract additional twt parameters\0".as_ptr()) as *const u8), ((b"extract_twt_add_dialog_comp_additional_parameters\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    expected_len = (((((28 as u64)).wrapping_add((((((*(param_buf)).num_twt_params) as u64)).wrapping_mul((28u64)))))) as u32);
    if ((evt_buf_len) != (expected_len)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Got invalid len data from FW %d expected %d\0".as_ptr()) as *const u8), ((b"extract_twt_add_dialog_comp_additional_parameters\0".as_ptr()) as *const u8), evt_buf_len, expected_len);
        return (((4 as i32)) as u32);
    }
    flags = ((*((*(param_buf)).twt_params).wrapping_offset((idx) as isize))).flags;
    twt_add_dialog_additional_params::__bf_set_twt_cmd(((additional_params) as *mut twt_add_dialog_additional_params), ((flags) & ((255 as u32))));
    twt_add_dialog_additional_params::__bf_set_bcast(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((8 as i32)) as u32))) & ((1 as u32))));
    twt_add_dialog_additional_params::__bf_set_trig_en(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((9 as i32)) as u32))) & ((1 as u32))));
    twt_add_dialog_additional_params::__bf_set_announce(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((10 as i32)) as u32))) & ((1 as u32))));
    twt_add_dialog_additional_params::__bf_set_protection(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((11 as i32)) as u32))) & ((1 as u32))));
    twt_add_dialog_additional_params::__bf_set_b_twt_id0(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((12 as i32)) as u32))) & ((1 as u32))));
    twt_add_dialog_additional_params::__bf_set_info_frame_disabled(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((13 as i32)) as u32))) & ((1 as u32))));
    if wmi_service_enabled(wmi_handle, (((328 as i32)) as u32)) {
        twt_add_dialog_additional_params::__bf_set_implicit(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((16 as i32)) as u32))) & ((1 as u32))));
        twt_add_dialog_additional_params::__bf_set_renegotiate(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((17 as i32)) as u32))) & ((1 as u32))));
    }
    (*(additional_params)).wake_dur_us = ((*((*(param_buf)).twt_params).wrapping_offset((idx) as isize))).wake_dur_us;
    (*(additional_params)).wake_intvl_us = ((*((*(param_buf)).twt_params).wrapping_offset((idx) as isize))).wake_intvl_us;
    (*(additional_params)).sp_offset_us = ((*((*(param_buf)).twt_params).wrapping_offset((idx) as isize))).sp_offset_us;
    (*(additional_params)).sp_tsf_us_lo = ((*((*(param_buf)).twt_params).wrapping_offset((idx) as isize))).sp_tsf_us_lo;
    (*(additional_params)).sp_tsf_us_hi = ((*((*(param_buf)).twt_params).wrapping_offset((idx) as isize))).sp_tsf_us_hi;
    twt_add_dialog_additional_params::__bf_set_pm_responder_bit_valid(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((14 as i32)) as u32))) & ((1 as u32))));
    twt_add_dialog_additional_params::__bf_set_pm_responder_bit(((additional_params) as *mut twt_add_dialog_additional_params), ((((flags) >> (((15 as i32)) as u32))) & ((1 as u32))));
    return (0 as u32);
}

// source line 710
unsafe extern "C" fn wmi_get_converted_twt_del_dialog_status(mut tgt_status: u32) -> u32 {
    match ((tgt_status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 742
unsafe extern "C" fn extract_twt_del_dialog_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_del_dialog_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_DEL_DIALOG_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_DEL_DIALOG_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_del_dialog_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_del_dialog_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_DEL_DIALOG_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_del_dialog_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (*(ev)).vdev_id;
    {
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(params)).dialog_id = (*(ev)).dialog_id;
    (*(params)).status = wmi_get_converted_twt_del_dialog_status((*(ev)).status);
    return (0 as u32);
}

// source line 768
unsafe extern "C" fn wmi_twt_pause_status_to_host_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 796
unsafe extern "C" fn extract_twt_pause_dialog_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_pause_dialog_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_PAUSE_DIALOG_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_PAUSE_DIALOG_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_pause_dialog_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_pause_dialog_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_PAUSE_DIALOG_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_pause_dialog_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (*(ev)).vdev_id;
    {
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(params)).status = wmi_twt_pause_status_to_host_twt_status((*(ev)).status);
    (*(params)).dialog_id = (*(ev)).dialog_id;
    return (0 as u32);
}

// source line 822
unsafe extern "C" fn wmi_twt_nudge_status_to_host_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 850
unsafe extern "C" fn extract_twt_nudge_dialog_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_NUDGE_DIALOG_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_NUDGE_DIALOG_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_nudge_dialog_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_nudge_dialog_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_NUDGE_DIALOG_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_nudge_dialog_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (*(ev)).vdev_id;
    {
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(params)).status = wmi_twt_nudge_status_to_host_twt_status((*(ev)).status);
    (*(params)).dialog_id = (*(ev)).dialog_id;
    (*(params)).next_twt_tsf_us_lo = (*(ev)).sp_tsf_us_lo;
    (*(params)).next_twt_tsf_us_hi = (*(ev)).sp_tsf_us_hi;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d dialog_id: %d tsf hi : %x tsf lo: %x\0".as_ptr()) as *const u8), (*(params)).vdev_id, (*(params)).dialog_id, (*(params)).next_twt_tsf_us_hi, (*(params)).next_twt_tsf_us_lo);
    return (0 as u32);
}

// source line 882
unsafe extern "C" fn wmi_get_converted_twt_resume_dialog_status(mut tgt_status: u32) -> u32 {
    match ((tgt_status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 910
unsafe extern "C" fn extract_twt_resume_dialog_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_resume_dialog_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_RESUME_DIALOG_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_RESUME_DIALOG_COMPLETE_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_resume_dialog_complete_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_resume_dialog_complete_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_RESUME_DIALOG_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_resume_dialog_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (*(ev)).vdev_id;
    {
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(params)).status = wmi_get_converted_twt_resume_dialog_status((*(ev)).status);
    (*(params)).dialog_id = (*(ev)).dialog_id;
    return (0 as u32);
}

// source line 937
unsafe extern "C" fn wmi_get_converted_twt_notify_status(mut tgt_status: u32) -> u32 {
    match ((tgt_status) as i128) {
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 949
unsafe extern "C" fn extract_twt_notify_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_notify_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_NOTIFY_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_NOTIFY_EVENTID_param_tlvs);
    let mut ev: *mut wmi_twt_notify_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_notify_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_NOTIFY_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_notify_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    if (((*(ev)).event_id) > ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Incorrect TWT notify event vdev_id: %d, status: %d\0".as_ptr()) as *const u8), (*(ev)).vdev_id, (*(ev)).event_id);
        return (((4 as i32)) as u32);
    }
    (*(params)).vdev_id = (*(ev)).vdev_id;
    (*(params)).status = wmi_get_converted_twt_notify_status((*(ev)).event_id);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Extract notify event vdev_id: %d, status: %d\0".as_ptr()) as *const u8), (*(params)).vdev_id, (*(params)).status);
    return (0 as u32);
}

// source line 1054
unsafe extern "C" fn wmi_twt_attach_bcast_twt_tlv(mut ops: *mut wmi_ops) {
}

// source line 1060
unsafe extern "C" fn extract_twt_session_stats_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_session_stats_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_SESSION_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_SESSION_STATS_EVENTID_param_tlvs);
    let mut ev: *mut wmi_pdev_twt_session_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_twt_session_stats_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_SESSION_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_session_stats_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_target_to_host).unwrap_unchecked())(wmi_handle, (*(ev)).pdev_id);
    (*(params)).num_sessions = (*(param_buf)).num_twt_sessions;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"pdev_id=%d, num of TWT sessions=%d\0".as_ptr()) as *const u8), (*(params)).pdev_id, (*(params)).num_sessions);
    return (0 as u32);
}

// source line 1088
unsafe extern "C" fn extract_twt_session_stats_event_data(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut params: *mut twt_session_stats_event_param, mut session: *mut twt_session_stats_info, mut idx: u32) -> u32 {
    let mut param_buf: *mut WMI_TWT_SESSION_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_SESSION_STATS_EVENTID_param_tlvs);
    let mut twt_session: *mut wmi_twt_session_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_session_stats_info);
    let mut flags: u32 = 0 as u32;
    let mut m1: *mut _wmi_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_mac_addr);
    let mut m2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    param_buf = ((evt_buf) as *mut WMI_TWT_SESSION_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_session_stats_event_data\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((idx) > ((*(param_buf)).num_twt_sessions)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wrong idx, idx=%d, num_sessions=%d\0".as_ptr()) as *const u8), ((b"extract_twt_session_stats_event_data\0".as_ptr()) as *const u8), idx, (*(param_buf)).num_twt_sessions);
        return (((4 as i32)) as u32);
    }
    twt_session = (((((*(param_buf)).twt_sessions).wrapping_offset((idx) as isize))) as *mut wmi_twt_session_stats_info);
    if (!(!(twt_session).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt_session stats not present for idx %d\0".as_ptr()) as *const u8), ((b"extract_twt_session_stats_event_data\0".as_ptr()) as *const u8), idx);
        return (((4 as i32)) as u32);
    }
    (*(session)).vdev_id = (*(twt_session)).vdev_id;
    m1 = (((&raw mut (*(twt_session)).peer_mac)) as *mut _wmi_mac_addr);
    m2 = (((&raw mut ((*(session)).peer_mac).bytes)) as *mut u8);
    {
        (*(m2).wrapping_offset(((0 as i32)) as isize)) = (((((*(m1)).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*(m2).wrapping_offset(((1 as i32)) as isize)) = (((((((*(m1)).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(m2).wrapping_offset(((2 as i32)) as isize)) = (((((((*(m1)).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(m2).wrapping_offset(((3 as i32)) as isize)) = (((((((*(m1)).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(m2).wrapping_offset(((4 as i32)) as isize)) = (((((*(m1)).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*(m2).wrapping_offset(((5 as i32)) as isize)) = (((((((*(m1)).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(session)).event_type = (*(twt_session)).event_type;
    flags = (*(twt_session)).flow_id_flags;
    twt_session_stats_info::__bf_set_flow_id(((session) as *mut twt_session_stats_info), ((flags) & ((65535 as u32))));
    twt_session_stats_info::__bf_set_bcast(((session) as *mut twt_session_stats_info), ((((flags) >> (((16 as i32)) as u32))) & ((1 as u32))));
    twt_session_stats_info::__bf_set_trig(((session) as *mut twt_session_stats_info), ((((flags) >> (((17 as i32)) as u32))) & ((1 as u32))));
    twt_session_stats_info::__bf_set_announ(((session) as *mut twt_session_stats_info), ((((flags) >> (((18 as i32)) as u32))) & ((1 as u32))));
    twt_session_stats_info::__bf_set_protection(((session) as *mut twt_session_stats_info), ((((flags) >> (((19 as i32)) as u32))) & ((1 as u32))));
    twt_session_stats_info::__bf_set_info_frame_disabled(((session) as *mut twt_session_stats_info), ((((flags) >> (((20 as i32)) as u32))) & ((1 as u32))));
    twt_session_stats_info::__bf_set_pm_responder_bit(((session) as *mut twt_session_stats_info), ((((flags) >> (((22 as i32)) as u32))) & ((1 as u32))));
    twt_session_stats_info::__bf_set_pm_responder_bit_valid(((session) as *mut twt_session_stats_info), ((((flags) >> (((21 as i32)) as u32))) & ((1 as u32))));
    (*(session)).dialog_id = (*(twt_session)).dialog_id;
    (*(session)).wake_dura_us = (*(twt_session)).wake_dura_us;
    (*(session)).wake_intvl_us = (*(twt_session)).wake_intvl_us;
    (*(session)).sp_offset_us = (*(twt_session)).sp_offset_us;
    (*(session)).sp_tsf_us_lo = (*(twt_session)).sp_tsf_us_lo;
    (*(session)).sp_tsf_us_hi = (*(twt_session)).sp_tsf_us_hi;
    (*(session)).curr_tsf_us_lo = (*(twt_session)).curr_tsf_us_lo;
    (*(session)).curr_tsf_us_hi = (*(twt_session)).curr_tsf_us_hi;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"type=%d id=%d bcast=%d trig=%d announ=%d diagid=%d wake_dur=%ul wake_int=%ul offset=%ul sp_tsf_us_lo=%ul sp_tsf_us_hi=%ul curr_tsf_us_lo=%ul curr_tsf_us_hi=%ul\0".as_ptr()) as *const u8), (*(session)).event_type, ((twt_session_stats_info::__bf_get_flow_id(((session) as *const twt_session_stats_info))) as i32), ((twt_session_stats_info::__bf_get_bcast(((session) as *const twt_session_stats_info))) as i32), ((twt_session_stats_info::__bf_get_trig(((session) as *const twt_session_stats_info))) as i32), ((twt_session_stats_info::__bf_get_announ(((session) as *const twt_session_stats_info))) as i32), (*(session)).dialog_id, (*(session)).wake_dura_us, (*(session)).wake_intvl_us, (*(session)).sp_offset_us, (*(session)).sp_tsf_us_lo, (*(session)).sp_tsf_us_hi, (*(session)).curr_tsf_us_lo, (*(session)).curr_tsf_us_hi);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"resp_pm_valid=%d resp_pm=%d\0".as_ptr()) as *const u8), ((twt_session_stats_info::__bf_get_pm_responder_bit_valid(((session) as *const twt_session_stats_info))) as i32), ((twt_session_stats_info::__bf_get_pm_responder_bit(((session) as *const twt_session_stats_info))) as i32));
    return (0 as u32);
}

// source line 1163
unsafe extern "C" fn extract_twt_cap_service_ready_ext2_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut var: *mut wmi_twt_cap_bitmap_params) -> u32 {
    let mut param_buf: *mut WMI_SERVICE_READY_EXT2_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SERVICE_READY_EXT2_EVENTID_param_tlvs);
    let mut twt_caps: *mut wmi_twt_caps_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_caps_params);
    param_buf = ((event) as *mut WMI_SERVICE_READY_EXT2_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    twt_caps = (*(param_buf)).twt_caps;
    if (!(!(twt_caps).is_null())) {
        return (((4 as i32)) as u32);
    }
    wmi_twt_cap_bitmap_params::__bf_set_twt_ack_support_cap(((var) as *mut wmi_twt_cap_bitmap_params), (((*(twt_caps)).twt_capability_bitmap) & ((1 as u32))));
    if wmi_service_enabled(wmi_handle, (((328 as i32)) as u32)) {
        (*(var)).max_wake_dur = (((((*(twt_caps)).min_max_wake_dur_us) & ((65535 as u32)))) as u16);
        (*(var)).min_wake_dur = (((((((*(twt_caps)).min_max_wake_dur_us) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
        (*(var)).max_wake_intvl = (((((*(twt_caps)).min_max_wake_intvl_us) & ((65535 as u32)))) as u16);
        (*(var)).min_wake_intvl = (((((((*(twt_caps)).min_max_wake_intvl_us) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
        __qdf_trace_noop((((49 as i32)) as u32), ((b"max_wake_dur:%u min_wake_dur:%u max_wake_intvl:%u min_wake_intvl:%u\0".as_ptr()) as *const u8), (((*(var)).max_wake_dur) as i32), (((*(var)).min_wake_dur) as i32), (((*(var)).max_wake_intvl) as i32), (((*(var)).min_wake_intvl) as i32));
    }
    return (0 as u32);
}

// source line 1199
unsafe extern "C" fn wmi_get_converted_twt_command_for_ack_event(mut tgt_cmd: u32) -> u32 {
    match ((tgt_cmd) as i128) {
        253955 => '__kf_sw_1: {
            return (0 as u32);
        },
        253956 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        253957 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        253958 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        253961 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1218
unsafe extern "C" fn extract_twt_ack_comp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut var: *mut twt_ack_complete_event_param) -> u32 {
    let mut param_buf: *mut WMI_TWT_ACK_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TWT_ACK_EVENTID_param_tlvs);
    let mut ack_event: *mut wmi_twt_ack_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_twt_ack_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TWT_ACK_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_twt_ack_comp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ack_event = (*(param_buf)).fixed_param;
    (*(var)).vdev_id = (*(ack_event)).vdev_id;
    {
        (*((((&raw mut ((*(var)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ack_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(var)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ack_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(var)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ack_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(var)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ack_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(var)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ack_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(var)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ack_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(var)).dialog_id = (*(ack_event)).dialog_id;
    (*(var)).twt_cmd_ack = wmi_get_converted_twt_command_for_ack_event((*(ack_event)).twt_cmd);
    match (((*(ack_event)).twt_cmd) as i128) {
        253955 => '__kf_sw_1: {
            (*(var)).status = wmi_get_converted_twt_add_dialog_status((*(ack_event)).status);
            break '__kf_sw_1;
        },
        253956 => '__kf_sw_1: {
            (*(var)).status = wmi_get_converted_twt_del_dialog_status((*(ack_event)).status);
            break '__kf_sw_1;
        },
        253957 => '__kf_sw_1: {
            (*(var)).status = wmi_twt_pause_status_to_host_twt_status((*(ack_event)).status);
            break '__kf_sw_1;
        },
        253958 => '__kf_sw_1: {
            (*(var)).status = wmi_get_converted_twt_resume_dialog_status((*(ack_event)).status);
            break '__kf_sw_1;
        },
        253961 => '__kf_sw_1: {
            (*(var)).status = wmi_twt_nudge_status_to_host_twt_status((*(ack_event)).status);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 2383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_twt_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_twt_enable_cmd = Some(send_twt_enable_cmd_tlv);
    (*(ops)).send_twt_disable_cmd = Some(send_twt_disable_cmd_tlv);
    (*(ops)).send_twt_add_dialog_cmd = Some(send_twt_add_dialog_cmd_tlv);
    (*(ops)).send_twt_del_dialog_cmd = Some(send_twt_del_dialog_cmd_tlv);
    (*(ops)).send_twt_pause_dialog_cmd = Some(send_twt_pause_dialog_cmd_tlv);
    (*(ops)).send_twt_nudge_dialog_cmd = Some(send_twt_nudge_dialog_cmd_tlv);
    (*(ops)).send_twt_resume_dialog_cmd = Some(send_twt_resume_dialog_cmd_tlv);
    (*(ops)).extract_twt_enable_comp_event = Some(extract_twt_enable_comp_event_tlv);
    (*(ops)).extract_twt_disable_comp_event = Some(extract_twt_disable_comp_event_tlv);
    (*(ops)).extract_twt_add_dialog_comp_event = Some(extract_twt_add_dialog_comp_event_tlv);
    (*(ops)).extract_twt_add_dialog_comp_additional_params = Some(extract_twt_add_dialog_comp_additional_parameters);
    (*(ops)).extract_twt_del_dialog_comp_event = Some(extract_twt_del_dialog_comp_event_tlv);
    (*(ops)).extract_twt_pause_dialog_comp_event = Some(extract_twt_pause_dialog_comp_event_tlv);
    (*(ops)).extract_twt_nudge_dialog_comp_event = Some(extract_twt_nudge_dialog_comp_event_tlv);
    (*(ops)).extract_twt_resume_dialog_comp_event = Some(extract_twt_resume_dialog_comp_event_tlv);
    (*(ops)).extract_twt_session_stats_event = Some(extract_twt_session_stats_event_tlv);
    (*(ops)).extract_twt_session_stats_data = Some(extract_twt_session_stats_event_data);
    (*(ops)).extract_twt_notify_event = Some(extract_twt_notify_event_tlv);
    { { let __lp = ((&raw mut (*(ops)).extract_twt_cap_service_ready_ext2)) as *mut Option<unsafe extern "C" fn(*mut wmi_unified, *mut u8, *mut wmi_twt_cap_bitmap_params) -> u32>; let __v: Option<unsafe extern "C" fn(*mut wmi_unified, *mut u8, *mut wmi_twt_cap_bitmap_params) -> u32> = Some(extract_twt_cap_service_ready_ext2_tlv); *__lp = __v; __v }; { let __lp = ((&raw mut (*(ops)).extract_twt_ack_comp_event)) as *mut Option<unsafe extern "C" fn(*mut wmi_unified, *mut u8, *mut twt_ack_complete_event_param) -> u32>; let __v: Option<unsafe extern "C" fn(*mut wmi_unified, *mut u8, *mut twt_ack_complete_event_param) -> u32> = Some(extract_twt_ack_comp_event_tlv); *__lp = __v; __v } };
    wmi_twt_attach_bcast_twt_tlv(ops);
}

