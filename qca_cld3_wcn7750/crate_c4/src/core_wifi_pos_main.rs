// ===========================================================================
// LAYER 1: Module Core Logic — wifi_pos_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_main.c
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
    pub static mut vdev_idx: u32 = 0 as u32;
}
use __globals::vdev_idx;

// source line 82
unsafe extern "C" fn wifi_pos_get_tlv_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((1 as i32)) != 0;
}

// source line 90
unsafe extern "C" fn wifi_pos_prepare_reg_resp(mut rsp_len: *mut u32, mut vdevs_info: *mut app_reg_rsp_vdev_info) -> *mut u8 {
    let mut nl_sign: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut resp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut app_reg_rsp: *mut wifi_app_reg_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_app_reg_rsp);
    (*(rsp_len)) = (((((((((2u64)).wrapping_mul(((vdev_idx) as u64)))).wrapping_add((1u64)))).wrapping_add((((4 as i32)) as u64)))) as u32);
    resp_buf = ((__qdf_mem_malloc((((*(rsp_len))) as u64), ((b"wifi_pos_prepare_reg_resp\0".as_ptr()) as *const u8), (((104 as i32)) as u32))) as *mut u8);
    if (!(!(resp_buf).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    app_reg_rsp = ((resp_buf) as *mut wifi_app_reg_rsp);
    core::ptr::write_unaligned(((&raw mut (*(app_reg_rsp)).num_inf)) as *mut u8, ((vdev_idx) as u8));
    qdf_mem_copy((((((&raw mut (*(app_reg_rsp)).vdevs)) as *mut [app_reg_rsp_vdev_info; 0])) as *mut core::ffi::c_void), ((vdevs_info) as *const core::ffi::c_void), (((((2u64)).wrapping_mul(((vdev_idx) as u64)))) as u32));
    nl_sign = (((((((((&raw mut (*(app_reg_rsp)).vdevs)) as *mut app_reg_rsp_vdev_info)).wrapping_offset((vdev_idx) as isize))) as *mut app_reg_rsp_vdev_info)) as *mut u32);
    { let __lp = (nl_sign) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    return resp_buf;
}

// source line 127
unsafe extern "C" fn wifi_pos_get_host_pdev_id(mut psoc: *mut wlan_objmgr_psoc, mut tgt_pdev_id: u32, mut host_pdev_id: *mut u32) -> u32 {
    if (tgt_pdev_id) != 0 {
        (*(host_pdev_id)) = ((tgt_pdev_id).wrapping_sub((((1 as i32)) as u32)));
    } else {
        (*(host_pdev_id)) = tgt_pdev_id;
    }
    return (0 as u32);
}

// source line 187
unsafe extern "C" fn wifi_pos_process_data_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    let mut idx: u8 = 0 as u8;
    let mut sub_type: u32 = (0 as u32);
    let mut channel_mhz: u32 = (0 as u32);
    let mut host_pdev_id: u32 = (0 as u32);
    let mut tgt_pdev_id: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    let mut data_req: oem_data_req = core::mem::zeroed::<oem_data_req>();
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_tx_ops);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    let mut status: u32 = 0 as u32;
    let mut err: u8 = 0 as u8;
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_data_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Received data req pid(%d), len(%d)\0".as_ptr()) as *const u8), (*(req)).pid, (*(req)).buf_len);
    if !((*(req)).field_info_buf).is_null() {
        {
            idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as u32)) < ((*((*(req)).field_info_buf)).count))) { break '__kf_loop_1; }
                offset = ((*((((&raw mut (*((*(req)).field_info_buf)).fields)) as *mut wifi_pos_field)).wrapping_offset((idx) as isize))).offset;
                if (((((((*(req)).buf_len) as u64)) < ((4u64)))) || (((((offset) as u64)) > ((((((*(req)).buf_len) as u64)).wrapping_sub((4u64))))))) {
                    qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: field offset out of bounds: %u\0".as_ptr()) as *const u8), ((b"wifi_pos_process_data_req\0".as_ptr()) as *const u8), offset);
                    return (((4 as i32)) as u32);
                }
                if ((((*((((&raw mut (*((*(req)).field_info_buf)).fields)) as *mut wifi_pos_field)).wrapping_offset((idx) as isize))).id) == ((0 as u32))) {
                    sub_type = (*((((((((*(req)).buf).wrapping_offset((offset) as isize))) as *mut u8)) as *mut u32)));
                    continue '__kf_loop_1;
                }
                if ((((*((((&raw mut (*((*(req)).field_info_buf)).fields)) as *mut wifi_pos_field)).wrapping_offset((idx) as isize))).id) == ((((1 as i32)) as u32))) {
                    channel_mhz = (*((((((((*(req)).buf).wrapping_offset((offset) as isize))) as *mut u8)) as *mut u32)));
                    continue '__kf_loop_1;
                }
                if ((((*((((&raw mut (*((*(req)).field_info_buf)).fields)) as *mut wifi_pos_field)).wrapping_offset((idx) as isize))).id) == ((((2 as i32)) as u32))) {
                    tgt_pdev_id = (*((((((((*(req)).buf).wrapping_offset((offset) as isize))) as *mut u8)) as *mut u32)));
                    status = wifi_pos_get_host_pdev_id(psoc, tgt_pdev_id, (((&raw mut (host_pdev_id))) as *mut u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get host pdev_id, tgt_pdev_id = %d\0".as_ptr()) as *const u8), ((b"wifi_pos_process_data_req\0".as_ptr()) as *const u8), tgt_pdev_id);
                        return (((4 as i32)) as u32);
                    }
                    continue '__kf_loop_1;
                }
            }
        }
    }
    match ((sub_type) as i128) {
        1 => '__kf_sw_2: {
            break '__kf_sw_2;
        },
        9 => '__kf_sw_2: {
            break '__kf_sw_2;
        },
        10 => '__kf_sw_2: {
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            break '__kf_sw_2;
        },
        129 => '__kf_sw_2: {
            __qdf_trace_noop((((37 as i32)) as u32), ((b"FTMRR request\0".as_ptr()) as *const u8));
            if ((*(wifi_pos_obj)).wifi_pos_send_action).is_some() {
                (((*(wifi_pos_obj)).wifi_pos_send_action).unwrap_unchecked())(psoc, sub_type, (*(req)).buf, (*(req)).buf_len);
            }
            break '__kf_sw_2;
        },
        128 => '__kf_sw_2: {
            __qdf_trace_noop((((37 as i32)) as u32), ((b"WRU request\0".as_ptr()) as *const u8));
            if ((*(wifi_pos_obj)).wifi_pos_send_action).is_some() {
                (((*(wifi_pos_obj)).wifi_pos_send_action).unwrap_unchecked())(psoc, sub_type, (*(req)).buf, (*(req)).buf_len);
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop((((37 as i32)) as u32), ((b"invalid sub type or not passed\0".as_ptr()) as *const u8));
            tx_ops = wifi_pos_get_tx_ops(psoc);
            if (!(!(tx_ops).is_null())) {
                qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx ops null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_data_req\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            pdev = wlan_objmgr_get_pdev_by_id(psoc, ((host_pdev_id) as u8), (((13 as i32)) as u32));
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_data_req\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            status = ucfg_wifi_pos_measurement_request_notification(pdev, req);
            if (((0 as u32)) != (status)) {
                err = (((7 as i32)) as u8);
                (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, wifi_pos_get_app_pid(psoc), (((6 as i32)) as u32), (((1u64)) as u32), (((&raw mut (err))) as *mut u8));
                wlan_objmgr_pdev_release_ref(pdev, (((13 as i32)) as u32));
                return (((4 as i32)) as u32);
            }
            (data_req).data_len = (*(req)).buf_len;
            (data_req).data = (*(req)).buf;
            (((*(tx_ops)).data_req_tx).unwrap_unchecked())(pdev, (((&raw mut (data_req))) as *mut oem_data_req));
            wlan_objmgr_pdev_release_ref(pdev, (((13 as i32)) as u32));
            break '__kf_sw_2;
        },
    }
    return (0 as u32);
}

// source line 319
unsafe extern "C" fn wifi_pos_process_set_cap_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    let mut error_code: i32 = 0 as i32;
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    let mut caps: *mut wifi_pos_user_defined_caps = (((*(req)).buf) as *mut wifi_pos_user_defined_caps);
    if !(tmp_psoc).is_null() {
        wifi_pos_obj = wifi_pos_get_psoc_priv_obj(tmp_psoc);
    }
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_set_cap_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Received set cap req pid(%d), len(%d)\0".as_ptr()) as *const u8), (*(req)).pid, (*(req)).buf_len);
    wifi_pos_psoc_priv_obj::__bf_set_ftm_rr(((wifi_pos_obj) as *mut wifi_pos_psoc_priv_obj), wifi_pos_user_defined_caps::__bf_get_ftm_rr(((caps) as *const wifi_pos_user_defined_caps)));
    wifi_pos_psoc_priv_obj::__bf_set_lci_capability(((wifi_pos_obj) as *mut wifi_pos_psoc_priv_obj), wifi_pos_user_defined_caps::__bf_get_lci_capability(((caps) as *const wifi_pos_user_defined_caps)));
    error_code = qdf_status_to_os_return((0 as u32));
    (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, (*(wifi_pos_obj)).app_pid, (((2 as i32)) as u32), (((4u64)) as u32), (((((&raw mut (error_code))) as *mut i32)) as *mut u8));
    return (0 as u32);
}

// source line 350
unsafe extern "C" fn wifi_pos_process_get_cap_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    let mut cap_rsp: wifi_pos_oem_get_cap_rsp = { let mut __init: wifi_pos_oem_get_cap_rsp = core::mem::zeroed();
__init.driver_cap.oem_target_signature[0] = (0 as u8);
__init };
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    if !(tmp_psoc).is_null() {
        wifi_pos_obj = wifi_pos_get_psoc_priv_obj(tmp_psoc);
    }
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_get_cap_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Received get cap req pid(%d), len(%d)\0".as_ptr()) as *const u8), (*(req)).pid, (*(req)).buf_len);
    wifi_pos_populate_caps(psoc, (((&raw mut (cap_rsp).driver_cap)) as *mut wifi_pos_driver_caps));
    wifi_pos_user_defined_caps::__bf_set_ftm_rr(((wifi_pos_oem_get_cap_rsp::__fld_ptr_user_defined_cap((((&raw mut (cap_rsp))) as *mut wifi_pos_oem_get_cap_rsp))) as *mut wifi_pos_user_defined_caps), wifi_pos_psoc_priv_obj::__bf_get_ftm_rr(((wifi_pos_obj) as *const wifi_pos_psoc_priv_obj)));
    wifi_pos_user_defined_caps::__bf_set_lci_capability(((wifi_pos_oem_get_cap_rsp::__fld_ptr_user_defined_cap((((&raw mut (cap_rsp))) as *mut wifi_pos_oem_get_cap_rsp))) as *mut wifi_pos_user_defined_caps), wifi_pos_psoc_priv_obj::__bf_get_lci_capability(((wifi_pos_obj) as *const wifi_pos_psoc_priv_obj)));
    (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, (*(wifi_pos_obj)).app_pid, (((3 as i32)) as u32), (((168u64)) as u32), (((((&raw mut (cap_rsp))) as *mut wifi_pos_oem_get_cap_rsp)) as *mut u8));
    return (0 as u32);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_send_report_resp(mut psoc: *mut wlan_objmgr_psoc, mut req_id: i32, mut dest_mac: *mut u8, mut err_code: i32) -> u32 {
    let mut err_report: wifi_pos_err_msg_report = { let mut __init: wifi_pos_err_msg_report = core::mem::zeroed();
__init.msg_tag_len = (0 as u32);
__init };
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    if !(tmp_psoc).is_null() {
        wifi_pos_obj = wifi_pos_get_psoc_priv_obj(tmp_psoc);
    }
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_send_report_resp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    core::ptr::write_unaligned(((&raw mut (err_report).msg_tag_len)) as *mut u32, (((2162688 as i32)) as u32));
    { let __up = ((&raw mut (err_report).msg_tag_len)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((24 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    core::ptr::write_unaligned(((&raw mut (err_report).msg_subtype)) as *mut u32, (((5 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (err_report).req_id)) as *mut u32, ((((req_id) & ((65535 as i32)))) as u32));
    { let __up = ((&raw mut (err_report).req_id)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((((err_code) & ((255 as i32)))) << (((16 as i32)) as u32))) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    { let __up = ((&raw mut (err_report).req_id)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16777216 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    core::ptr::write_unaligned(((&raw mut (err_report).time_left)) as *mut u32, (4294967295 as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (err_report).err_rpt)) as *mut wifi_pos_err_rpt)).tag_len)) as *mut u32, (((2686976 as i32)) as u32));
    { let __up = ((&raw mut (*(((&raw mut (err_report).err_rpt)) as *mut wifi_pos_err_rpt)).tag_len)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((20 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    memcpy((((((&raw mut (*(((&raw mut (err_report).err_rpt)) as *mut wifi_pos_err_rpt)).dest_mac)) as *mut [u8; 8])) as *mut core::ffi::c_void), ((dest_mac) as *const core::ffi::c_void), (((6 as i32)) as u64));
    (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, (*(wifi_pos_obj)).app_pid, (((5 as i32)) as u32), (((44u64)) as u32), (((((&raw mut (err_report))) as *mut wifi_pos_err_msg_report)) as *mut u8));
    return (0 as u32);
}

// source line 417
unsafe extern "C" fn wifi_pos_get_vht_ch_width(mut psoc: *mut wlan_objmgr_psoc, mut ch_width: *mut u32) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = wifi_pos_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx ops null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_vht_ch_width\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(tx_ops)).wifi_pos_get_vht_ch_width).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi pos get vht ch width is null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_vht_ch_width\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).wifi_pos_get_vht_ch_width).unwrap_unchecked())(psoc, ch_width);
}

// source line 437
unsafe extern "C" fn wifi_update_channel_bw_info(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut chan: *mut wifi_pos_channel_power) {
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut sec_ch_2g: u16 = (0 as u16);
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    let mut phy_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_update_channel_bw_info\0".as_ptr()) as *const u8));
        return;
    }
    status = wifi_pos_get_vht_ch_width(psoc, (((&raw mut (ch_params).ch_width)) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can not get vht ch width\0".as_ptr()) as *const u8), ((b"wifi_update_channel_bw_info\0".as_ptr()) as *const u8));
        return;
    }
    wlan_reg_set_channel_params_for_pwrmode(pdev, ((freq) as u32), ((sec_ch_2g) as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    (*(chan)).band_center_freq1 = (ch_params).mhz_freq_seg0;
    if ((*(wifi_pos_psoc)).wifi_pos_get_fw_phy_mode_for_freq).is_some() {
        (((*(wifi_pos_psoc)).wifi_pos_get_fw_phy_mode_for_freq).unwrap_unchecked())(((freq) as u32), (ch_params).ch_width, (((&raw mut (phy_mode))) as *mut u32));
        (*(chan)).phy_mode = phy_mode;
    }
}

// source line 482
unsafe extern "C" fn wifi_pos_get_valid_channels(mut chan_freqs: *mut u32, mut num_ch: u32, mut valid_channel_list: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut num_valid_channels: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_ch))) { break '__kf_loop_1; }
            let mut ch_enum: u32 = wlan_reg_get_chan_enum_for_freq((*(chan_freqs).wrapping_offset((i) as isize)));
            if reg_is_chan_enum_invalid(ch_enum) {
                continue '__kf_loop_1;
            }
            (*(valid_channel_list).wrapping_offset(({ let __old = num_valid_channels; let __nv = (__old).wrapping_add(1); num_valid_channels = __nv; __old }) as isize)) = (*(chan_freqs).wrapping_offset((i) as isize));
        }
    }
    return num_valid_channels;
}

// source line 499
unsafe extern "C" fn wifi_pos_pdev_iterator(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut status: u32 = 0 as u32;
    let mut num_channels: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = ((obj) as *mut wlan_objmgr_pdev);
    let mut chan_list: *mut wifi_pos_channel_list = ((arg) as *mut wifi_pos_channel_list);
    let mut ch_info: *mut channel_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_power);
    let mut wifi_pos_ch: *mut wifi_pos_channel_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_channel_power);
    let mut i: i32 = 0 as i32;
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(chan_list).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv arg is null\0".as_ptr()) as *const u8), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8));
        return;
    }
    wifi_pos_ch = (((((((&raw mut (*(chan_list)).chan_info)) as *mut wifi_pos_channel_power)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(chan_list)).num_channels)) as *const u16)) as isize))) as *mut wifi_pos_channel_power);
    ch_info = ((__qdf_mem_malloc((1224 as u64), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8), (((525 as i32)) as u32))) as *mut channel_power);
    if (!(!(ch_info).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch_info is null\0".as_ptr()) as *const u8), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_reg_get_channel_list_with_power_for_freq(pdev, ch_info, (((&raw mut (num_channels))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get valid channel list\0".as_ptr()) as *const u8), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ch_info) as *mut core::ffi::c_void));
        return;
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (*(chan_list)).num_channels)) as *const u16)) as i32)).wrapping_add(((num_channels) as i32)))) > ((102 as i32))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of channels\0".as_ptr()) as *const u8), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ch_info) as *mut core::ffi::c_void));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_channels) as i32)))) { break '__kf_loop_1; }
            (((*(wifi_pos_ch).wrapping_offset((i) as isize))).ch_power).center_freq = ((*(ch_info).wrapping_offset((i) as isize))).center_freq;
            (((*(wifi_pos_ch).wrapping_offset((i) as isize))).ch_power).chan_num = ((*(ch_info).wrapping_offset((i) as isize))).chan_num;
            (((*(wifi_pos_ch).wrapping_offset((i) as isize))).ch_power).tx_power = ((*(ch_info).wrapping_offset((i) as isize))).tx_power;
            ((*(wifi_pos_ch).wrapping_offset((i) as isize))).is_dfs_chan = wlan_reg_is_dfs_for_freq(pdev, ((*(ch_info).wrapping_offset((i) as isize))).center_freq);
            wifi_update_channel_bw_info(psoc, pdev, ((((*(ch_info).wrapping_offset((i) as isize))).center_freq) as u16), ((((wifi_pos_ch).wrapping_offset((i) as isize))) as *mut wifi_pos_channel_power));
        }
    }
    if ((*(wifi_pos_psoc)).wifi_pos_get_max_fw_phymode_for_channels).is_some() {
        status = (((*(wifi_pos_psoc)).wifi_pos_get_max_fw_phymode_for_channels).unwrap_unchecked())(pdev, wifi_pos_ch, ((num_channels) as u16));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get phymode\0".as_ptr()) as *const u8), ((b"wifi_pos_pdev_iterator\0".as_ptr()) as *const u8));
            __qdf_mem_free(((ch_info) as *mut core::ffi::c_void));
            return;
        }
    }
    { let __up = ((&raw mut (*(chan_list)).num_channels)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(((((num_channels) as i32)) as u16)); core::ptr::write_unaligned(__up, __nv); __nv };
    __qdf_mem_free(((ch_info) as *mut core::ffi::c_void));
}

// source line 573
unsafe extern "C" fn wifi_pos_is_resp_version_valid(mut rsp_version: u32) -> bool {
    return ((if ((rsp_version) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 578
unsafe extern "C" fn wifi_pos_get_ch_info(mut psoc: *mut wlan_objmgr_psoc, mut chan_list: *mut wifi_pos_channel_list) {
    wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(wifi_pos_pdev_iterator), ((chan_list) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((13 as i32)) as u32));
    __qdf_trace_noop((((37 as i32)) as u32), ((b"num channels: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(chan_list)).num_channels)) as *const u16)) as i32));
}

// source line 614
unsafe extern "C" fn wifi_pos_is_duplicate_freq(mut ch_info: *mut wifi_pos_ch_info_rsp, mut num_chans: i32, mut freq: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 634
unsafe extern "C" fn wifi_pos_process_ch_info_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    let mut idx: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut chan_freqs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut oem_6g_support_disable: bool = false;
    let mut channels: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut num_ch: u32 = 0 as u32;
    let mut valid_channel_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut num_valid_channels: u32 = 0 as u32;
    let mut ch_info: *mut wifi_pos_ch_info_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_ch_info_rsp);
    let mut ch_list: *mut wifi_pos_channel_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_channel_list);
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut ret_val: u32 = 0 as u32;
    let mut ch: *mut wifi_pos_channel_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_channel_power);
    let mut dup_freq: bool = false;
    let mut tmp_psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_cleanup: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        chan_freqs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        channels = (*(req)).buf;
        num_ch = (*(req)).buf_len;
        num_valid_channels = (0 as u32);
        ch_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_channel_list);
        wifi_pos_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
        dup_freq = ((0 as i32)) != 0;
        tmp_psoc = wifi_pos_get_psoc();
        if !(tmp_psoc).is_null() {
            wifi_pos_obj = wifi_pos_get_psoc_priv_obj(tmp_psoc);
        }
        if (!(!(wifi_pos_obj).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        __qdf_trace_noop((((37 as i32)) as u32), ((b"Received ch info req pid(%d), len(%d)\0".as_ptr()) as *const u8), (*(req)).pid, (*(req)).buf_len);
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((13 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev get API failed\0".as_ptr()) as *const u8), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if ((num_ch) > ((((102 as i32)) as u32))) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of channels\0".as_ptr()) as *const u8), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8));
            ret_val = (((4 as i32)) as u32);
            break '__lbl_cleanup;
        }
        chan_freqs = ((__qdf_mem_malloc((408 as u64), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8), (((679 as i32)) as u32))) as *mut u32);
        if (!(!(chan_freqs).is_null())) {
            ret_val = (((2 as i32)) as u32);
            break '__lbl_cleanup;
        }
        ch_list = ((__qdf_mem_malloc((2450u64), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8), (((685 as i32)) as u32))) as *mut wifi_pos_channel_list);
        if (!(!(ch_list).is_null())) {
            ret_val = (((2 as i32)) as u32);
            break '__lbl_cleanup;
        }
        ch = (((&raw mut (*(ch_list)).chan_info)) as *mut wifi_pos_channel_power);
        if ((((num_ch) == ((0 as u32)))) && ((((wifi_pos_is_resp_version_valid((*(req)).rsp_version)) as i32)) != 0)) {
            wifi_pos_get_ch_info(psoc, ch_list);
            qdf_spin_lock_bh((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8));
            oem_6g_support_disable = (*(wifi_pos_obj)).oem_6g_support_disable;
            qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock));
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((core::ptr::read_unaligned(((&raw mut (*(ch_list)).num_channels)) as *const u16)) as u32)))) { break '__kf_loop_1; }
                    freq = (((*(ch).wrapping_offset((i) as isize))).ch_power).center_freq;
                    if (((((oem_6g_support_disable) as i32)) != 0) && ((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0)) {
                        continue '__kf_loop_1;
                    }
                    { let __old = num_valid_channels; let __nv = (__old).wrapping_add(1); num_valid_channels = __nv; __old };
                }
            }
        } else {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
                    (*(chan_freqs).wrapping_offset((i) as isize)) = wlan_reg_chan_band_to_freq(pdev, (*(channels).wrapping_offset((i) as isize)), (((3 as u64)) as u8));
                }
            }
            num_valid_channels = wifi_pos_get_valid_channels(chan_freqs, num_ch, (((&raw mut (valid_channel_list))) as *mut u32));
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_valid_channels))) { break '__kf_loop_3; }
                    (((*(ch).wrapping_offset((i) as isize))).ch_power).center_freq = (*((((&raw mut (valid_channel_list))) as *mut u32)).wrapping_offset((i) as isize));
                    (((*(ch).wrapping_offset((i) as isize))).ch_power).chan_num = wlan_reg_freq_to_chan(pdev, (((*(ch).wrapping_offset((i) as isize))).ch_power).center_freq);
                    (((*(ch).wrapping_offset((i) as isize))).ch_power).tx_power = ((wlan_reg_get_channel_reg_power_for_freq(pdev, (((*(ch).wrapping_offset((i) as isize))).ch_power).center_freq)) as u32);
                    ((*(ch).wrapping_offset((i) as isize))).is_dfs_chan = wlan_reg_is_dfs_for_freq(pdev, (((*(ch).wrapping_offset((i) as isize))).ch_power).center_freq);
                    wifi_update_channel_bw_info(psoc, pdev, (((((*(ch).wrapping_offset((i) as isize))).ch_power).center_freq) as u16), ((((ch).wrapping_offset((i) as isize))) as *mut wifi_pos_channel_power));
                }
            }
        }
        len = (((((1u64)).wrapping_add((((32u64)).wrapping_mul(((num_valid_channels) as u64)))))) as u32);
        buf = ((__qdf_mem_malloc(((len) as u64), ((b"wifi_pos_process_ch_info_req\0".as_ptr()) as *const u8), (((738 as i32)) as u32))) as *mut u8);
        if (!(!(buf).is_null())) {
            ret_val = (((2 as i32)) as u32);
            break '__lbl_cleanup;
        }
        ch_info = ((((((buf).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut wifi_pos_ch_info_rsp);
        {
            { { let __v: u8 = (0 as u8); idx = __v; __v }; { let __v: u32 = (0 as u32); i = __v; __v } };
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as u32)) < (num_valid_channels))) { break '__kf_loop_4; }
                dup_freq = wifi_pos_is_duplicate_freq(ch_info, ((i) as i32), (((*(ch).wrapping_offset((idx) as isize))).ch_power).center_freq);
                if dup_freq {
                    continue '__kf_loop_4;
                }
                core::ptr::write_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reserved0)) as *mut u32, (0 as u32));
                core::ptr::write_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).chan_id)) as *mut u32, (((((*(ch).wrapping_offset((idx) as isize))).ch_power).chan_num) as u32));
                core::ptr::write_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).mhz)) as *mut u32, (((*(ch).wrapping_offset((idx) as isize))).ch_power).center_freq);
                core::ptr::write_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).band_center_freq1)) as *mut u32, ((*(ch).wrapping_offset((idx) as isize))).band_center_freq1);
                core::ptr::write_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).band_center_freq2)) as *mut u32, (0 as u32));
                core::ptr::write_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).info)) as *mut u32, (0 as u32));
                {
                    { let __up = ((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reg_info_1)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((4278255615 as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
                    { let __up = ((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reg_info_1)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((((*(ch).wrapping_offset((idx) as isize))).ch_power).tx_power) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
                }
                {
                    { let __up = ((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reg_info_2)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((4294902015 as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
                    { let __up = ((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reg_info_2)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((((*(ch).wrapping_offset((idx) as isize))).ch_power).tx_power) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
                }
                if ((*(ch).wrapping_offset((idx) as isize))).is_dfs_chan {
                    { let __up = ((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1024 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
                }
                if (((*(ch).wrapping_offset((idx) as isize))).phy_mode) != 0 {
                    { let __up = ((&raw mut (*(((((ch_info).wrapping_offset((i) as isize))) as *mut wifi_pos_ch_info_rsp))).info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((4294967232 as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
                    { let __up = ((&raw mut (*(((((ch_info).wrapping_offset((i) as isize))) as *mut wifi_pos_ch_info_rsp))).info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((*(ch).wrapping_offset((idx) as isize))).phy_mode)); core::ptr::write_unaligned(__up, __nv); __nv };
                }
                __qdf_trace_noop((((37 as i32)) as u32), ((b"i:%d chan_id:%d freq:%d cfreq1:%d reg_info_1:%x reg_info_2:%x is_dfs_chan:%d phymode:%d\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).chan_id)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).mhz)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).band_center_freq1)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reg_info_1)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*(ch_info).wrapping_offset((i) as isize))).reg_info_2)) as *const u32), ((((*(ch).wrapping_offset((idx) as isize))).is_dfs_chan) as i32), ((*(ch).wrapping_offset((idx) as isize))).phy_mode);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
        }
        (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((i) as u8);
        (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, (*(wifi_pos_obj)).app_pid, (((4 as i32)) as u32), len, buf);
        ret_val = (0 as u32);
    } // label: cleanup
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    __qdf_mem_free(((ch_list) as *mut core::ffi::c_void));
    __qdf_mem_free(((chan_freqs) as *mut core::ffi::c_void));
    wlan_objmgr_pdev_release_ref(pdev, (((13 as i32)) as u32));
    return ret_val;
    0 as u32
}

// source line 793
unsafe extern "C" fn wifi_pos_vdev_iterator(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev_info: *mut app_reg_rsp_vdev_info = ((arg) as *mut app_reg_rsp_vdev_info);
    core::ptr::write_unaligned(((&raw mut ((*(vdev_info).wrapping_offset((vdev_idx) as isize))).dev_mode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(((vdev) as *mut wlan_objmgr_vdev))) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(vdev_info).wrapping_offset((vdev_idx) as isize))).vdev_id)) as *mut u8, wlan_vdev_get_id(((vdev) as *mut wlan_objmgr_vdev)));
    { let __old = vdev_idx; let __nv = (__old).wrapping_add(1); vdev_idx = __nv; __old };
}

// source line 804
unsafe extern "C" fn wifi_pos_get_vdev_list(mut psoc: *mut wlan_objmgr_psoc, mut vdevs_info: *mut app_reg_rsp_vdev_info) {
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(wifi_pos_vdev_iterator), ((vdevs_info) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((13 as i32)) as u32));
}

// source line 812
unsafe extern "C" fn wifi_pos_get_vdev_count(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ((((*(psoc)).soc_objmgr).max_vdev_count) as u32);
}

// source line 855
unsafe extern "C" fn wifi_pos_process_app_reg_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut err: u8 = 0 as u8;
    let mut app_reg_rsp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsp_len: u32 = 0 as u32;
    let mut vdev_count: u32 = 0 as u32;
    let mut sign_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdevs_info: *mut app_reg_rsp_vdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut app_reg_rsp_vdev_info);
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_app_reg_failed: {
        ret = (0 as u32);
        err = (0 as u8);
        sign_str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        vdevs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut app_reg_rsp_vdev_info);
        wifi_pos_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
        tmp_psoc = wifi_pos_get_psoc();
        if !(tmp_psoc).is_null() {
            wifi_pos_obj = wifi_pos_get_psoc_priv_obj(tmp_psoc);
        }
        if (!(!(wifi_pos_obj).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_process_app_reg_req\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        __qdf_trace_noop((((37 as i32)) as u32), ((b"Received App Req Req pid(%d), len(%d)\0".as_ptr()) as *const u8), (*(req)).pid, (*(req)).buf_len);
        sign_str = (*(req)).buf;
        if (((((16 as u64)) != ((((*(req)).buf_len) as u64)))) || ((strncmp(((sign_str) as *const u8), ((b"QUALCOMM-OEM-APP\0".as_ptr()) as *const u8), (16 as u64))) != 0)) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid signature pid(%d)\0".as_ptr()) as *const u8), ((b"wifi_pos_process_app_reg_req\0".as_ptr()) as *const u8), (*(req)).pid);
            ret = (((12 as i32)) as u32);
            err = (((3 as i32)) as u8);
            break '__lbl_app_reg_failed;
        }
        __qdf_trace_noop((((37 as i32)) as u32), ((b"Valid App Req Req from pid(%d)\0".as_ptr()) as *const u8), (*(req)).pid);
        qdf_spin_lock_bh((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_process_app_reg_req\0".as_ptr()) as *const u8));
        (*(wifi_pos_obj)).is_app_registered = ((1 as i32)) != 0;
        (*(wifi_pos_obj)).app_pid = (*(req)).pid;
        qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock));
        vdev_idx = (0 as u32);
        vdev_count = wifi_pos_get_vdev_count(psoc);
        if (((!((vdev_count) != 0))) || (((vdev_count) > ((((30 as i32)) as u32))))) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: App Reg failed as Vdev count is %d (zero or greater than max)\0".as_ptr()) as *const u8), ((b"wifi_pos_process_app_reg_req\0".as_ptr()) as *const u8), vdev_count);
            ret = (((4 as i32)) as u32);
            err = (((1 as i32)) as u8);
            break '__lbl_app_reg_failed;
        }
        vdevs_info = ((__qdf_mem_malloc((((2u64)).wrapping_mul(((vdev_count) as u64))), ((b"wifi_pos_process_app_reg_req\0".as_ptr()) as *const u8), (((909 as i32)) as u32))) as *mut app_reg_rsp_vdev_info);
        if (!(!(vdevs_info).is_null())) {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: App Reg failed as Vdevs info allocation failed\0".as_ptr()) as *const u8), ((b"wifi_pos_process_app_reg_req\0".as_ptr()) as *const u8));
            ret = (((2 as i32)) as u32);
            err = (((1 as i32)) as u8);
            break '__lbl_app_reg_failed;
        }
        wifi_pos_get_vdev_list(psoc, vdevs_info);
        app_reg_rsp = wifi_pos_prepare_reg_resp((((&raw mut (rsp_len))) as *mut u32), vdevs_info);
        if (!(!(app_reg_rsp).is_null())) {
            ret = (((2 as i32)) as u32);
            err = (((1 as i32)) as u8);
            __qdf_mem_free(((vdevs_info) as *mut core::ffi::c_void));
            break '__lbl_app_reg_failed;
        }
        if (!((vdev_idx) != 0)) {
            __qdf_trace_noop((((37 as i32)) as u32), ((b"no active vdev\0".as_ptr()) as *const u8));
        }
        vdev_idx = (0 as u32);
        (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, (*(req)).pid, (((1 as i32)) as u32), rsp_len, app_reg_rsp);
        __qdf_mem_free(((app_reg_rsp) as *mut core::ffi::c_void));
        __qdf_mem_free(((vdevs_info) as *mut core::ffi::c_void));
        return ret;
    } // label: app_reg_failed
    (((*(wifi_pos_obj)).wifi_pos_send_rsp).unwrap_unchecked())(psoc, (*(req)).pid, (((6 as i32)) as u32), (((1u64)) as u32), (((&raw mut (err))) as *mut u8));
    return ret;
    0 as u32
}

// source line 953
unsafe extern "C" fn wifi_pos_tlv_callback(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    __qdf_trace_noop((((37 as i32)) as u32), ((b"enter: msg_type: %d\0".as_ptr()) as *const u8), (*(req)).msg_type);
    match (((*(req)).msg_type) as i128) {
        1 => '__kf_sw_1: {
            return wifi_pos_process_app_reg_req(psoc, req);
        },
        5 => '__kf_sw_1: {
            return wifi_pos_process_data_req(psoc, req);
        },
        4 => '__kf_sw_1: {
            return wifi_pos_process_ch_info_req(psoc, req);
        },
        2 => '__kf_sw_1: {
            return wifi_pos_process_set_cap_req(psoc, req);
        },
        3 => '__kf_sw_1: {
            return wifi_pos_process_get_cap_req(psoc, req);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid request type\0".as_ptr()) as *const u8), ((b"wifi_pos_tlv_callback\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 983
unsafe extern "C" fn wifi_pos_non_tlv_callback(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg) -> u32 {
    return (0 as u32);
}

// source line 989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_convert_host_pdev_id_to_target(mut psoc: *mut wlan_objmgr_psoc, mut host_pdev_id: u32, mut target_pdev_id: *mut u32) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = wifi_pos_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"wifi_pos_convert_host_pdev_id_to_target\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(tx_ops)).wifi_pos_convert_pdev_id_host_to_target).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos_convert_pdev_id_host_to_target is null\0".as_ptr()) as *const u8), ((b"wifi_pos_convert_host_pdev_id_to_target\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).wifi_pos_convert_pdev_id_host_to_target).unwrap_unchecked())(psoc, host_pdev_id, target_pdev_id);
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_psoc_obj_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    if !(wifi_pos_get_psoc()).is_null() {
        __qdf_trace_noop((((37 as i32)) as u32), ((b"global psoc obj already set. do not allocate another psoc private object\0".as_ptr()) as *const u8));
        return (0 as u32);
    } else {
        __qdf_trace_noop((((37 as i32)) as u32), ((b"setting global pos object\0".as_ptr()) as *const u8));
        wifi_pos_set_psoc(psoc);
    }
    wifi_pos_obj = ((__qdf_mem_malloc((192u64), ((b"wifi_pos_psoc_obj_created_notification\0".as_ptr()) as *const u8), (((1030 as i32)) as u32))) as *mut wifi_pos_psoc_priv_obj);
    if (!(!(wifi_pos_obj).is_null())) {
        wifi_pos_clear_psoc();
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_psoc_obj_created_notification\0".as_ptr()) as *const u8), (1036 as i32));
    if wifi_pos_get_tlv_support(psoc) {
        (*(wifi_pos_obj)).wifi_pos_req_handler = Some(wifi_pos_tlv_callback);
    } else {
        (*(wifi_pos_obj)).wifi_pos_req_handler = Some(wifi_pos_non_tlv_callback);
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((9 as i32)) as u32), ((wifi_pos_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obj attach with psoc failed with status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_obj_created_notification\0".as_ptr()) as *const u8), status);
        qdf_spinlock_destroy((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((wifi_pos_obj) as *mut core::ffi::c_void));
        wifi_pos_clear_psoc();
    }
    return status;
}

// source line 1067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_psoc_obj_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    if ((wifi_pos_get_psoc()) == (psoc)) {
        __qdf_trace_noop((((37 as i32)) as u32), ((b"deregistering wifi_pos_psoc object\0".as_ptr()) as *const u8));
        wifi_pos_clear_psoc();
    } else {
        qdf_trace_msg((((37 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: un-related PSOC closed. do nothing\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    wifi_pos_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos_obj is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    target_if_wifi_pos_deinit_dma_rings(psoc);
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((9 as i32)) as u32), ((wifi_pos_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos_obj detach failed\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"wifi_pos_obj deleted with status %d\0".as_ptr()) as *const u8), status);
    qdf_spinlock_destroy((((&raw mut (*(wifi_pos_obj)).wifi_pos_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((wifi_pos_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 1104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_init_11az_context(mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj) {
    let mut pasn_context: *mut wifi_pos_11az_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_11az_context);
    let mut i: u8 = 0 as u8;
    pasn_context = (((&raw mut (*(vdev_pos_obj)).pasn_context)) as *mut wifi_pos_11az_context);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            qdf_set_macaddr_broadcast((((&raw mut ((*((((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request)).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
            qdf_set_macaddr_broadcast((((&raw mut ((*((((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request)).wrapping_offset((i) as isize))).self_mac)) as *mut qdf_mac_addr));
            ((*((((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request)).wrapping_offset((i) as isize))).force_self_mac_usage = ((0 as i32)) != 0;
            ((*((((&raw mut (*(pasn_context)).secure_peer_list)) as *mut wlan_pasn_request)).wrapping_offset((i) as isize))).control_flags = (0 as u16);
            qdf_set_macaddr_broadcast((((&raw mut ((*((((&raw mut (*(pasn_context)).unsecure_peer_list)) as *mut wlan_pasn_request)).wrapping_offset((i) as isize))).peer_mac)) as *mut qdf_mac_addr));
            qdf_set_macaddr_broadcast((((((((&raw mut (*(pasn_context)).failed_peer_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr));
        }
    }
    (*(pasn_context)).num_secure_peers = (0 as u8);
    (*(pasn_context)).num_unsecure_peers = (0 as u8);
    (*(pasn_context)).num_failed_peers = (0 as u8);
}

// source line 1129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_vdev_created_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    vdev_pos_obj = ((__qdf_mem_malloc((876u64), ((b"wifi_pos_vdev_created_notification\0".as_ptr()) as *const u8), (((1135 as i32)) as u32))) as *mut wifi_pos_vdev_priv_obj);
    if (!(!(vdev_pos_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((9 as i32)) as u32), ((vdev_pos_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((vdev_pos_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev attach failed\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_created_notification\0".as_ptr()) as *const u8));
        return status;
    }
    wifi_pos_init_11az_context(vdev_pos_obj);
    return status;
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_vdev_destroyed_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut vdev_pos_obj: *mut wifi_pos_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_vdev_priv_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    vdev_pos_obj = wifi_pos_get_vdev_priv_obj(vdev);
    if (!(!(vdev_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wifi pos vdev priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((9 as i32)) as u32), ((vdev_pos_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Detach vdev private obj failed\0".as_ptr()) as *const u8), ((b"wifi_pos_vdev_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((vdev_pos_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_peer_object_created_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut wlan_wifi_pos_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wifi_pos_peer_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_peer_object_created_notification\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_priv = ((__qdf_mem_malloc((1u64), ((b"wifi_pos_peer_object_created_notification\0".as_ptr()) as *const u8), (((1190 as i32)) as u32))) as *mut wlan_wifi_pos_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_attach(peer, (((9 as i32)) as u32), ((peer_priv) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to attach peer_priv obj to peer obj\0".as_ptr()) as *const u8), ((b"wifi_pos_peer_object_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((peer_priv) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 1207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_peer_object_destroyed_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut peer_priv: *mut wlan_wifi_pos_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wifi_pos_peer_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_peer_object_destroyed_notification\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((9 as i32)) as u32))) as *mut wlan_wifi_pos_peer_priv_obj);
    if (!(!(peer_priv).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer MLME component object is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_peer_object_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_detach(peer, (((9 as i32)) as u32), ((peer_priv) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to detach peer_priv obj to peer obj\0".as_ptr()) as *const u8), ((b"wifi_pos_peer_object_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((peer_priv) as *mut core::ffi::c_void));
    return status;
}

// source line 1236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_oem_rsp_handler(mut psoc: *mut wlan_objmgr_psoc, mut oem_rsp: *mut oem_data_rsp) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut app_pid: u32 = 0 as u32;
    let mut r#priv: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut wifi_pos_send_rsp: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32, *mut u8)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32, *mut u8)>::None);
    r#priv = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(r#priv).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: private object is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_oem_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_spin_lock_bh((((&raw mut (*(r#priv)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_oem_rsp_handler\0".as_ptr()) as *const u8));
    app_pid = (*(r#priv)).app_pid;
    wifi_pos_send_rsp = (*(r#priv)).wifi_pos_send_rsp;
    qdf_spin_unlock_bh((((&raw mut (*(r#priv)).wifi_pos_lock)) as *mut qdf_spinlock));
    len = (((((*(oem_rsp)).rsp_len_1).wrapping_add((*(oem_rsp)).rsp_len_2))).wrapping_add((*(oem_rsp)).dma_len));
    if (((((*(oem_rsp)).rsp_len_1) > ((((1724 as i32)) as u32)))) || ((((*(oem_rsp)).rsp_len_2) > ((((1724 as i32)) as u32))))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid length of Oem Data response\0".as_ptr()) as *const u8), ((b"wifi_pos_oem_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((wifi_pos_send_rsp).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid response handler\0".as_ptr()) as *const u8), ((b"wifi_pos_oem_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((37 as i32)) as u32), ((b"oem data rsp, len: %d to pid: %d\0".as_ptr()) as *const u8), len, app_pid);
    if ((((*(oem_rsp)).rsp_len_2).wrapping_add((*(oem_rsp)).dma_len))) != 0 {
        data = ((__qdf_mem_malloc(((len) as u64), ((b"wifi_pos_oem_rsp_handler\0".as_ptr()) as *const u8), (((1272 as i32)) as u32))) as *mut u8);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_mem_copy(((data) as *mut core::ffi::c_void), (((*(oem_rsp)).data_1) as *const core::ffi::c_void), (*(oem_rsp)).rsp_len_1);
        qdf_mem_copy(((((((data).wrapping_offset(((*(oem_rsp)).rsp_len_1) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(oem_rsp)).vaddr) as *const core::ffi::c_void), (*(oem_rsp)).dma_len);
        qdf_mem_copy(((((((data).wrapping_offset(((((*(oem_rsp)).rsp_len_1).wrapping_add((*(oem_rsp)).dma_len))) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(oem_rsp)).data_2) as *const core::ffi::c_void), (*(oem_rsp)).rsp_len_2);
        ((wifi_pos_send_rsp).unwrap_unchecked())(psoc, app_pid, (((5 as i32)) as u32), len, data);
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
    } else {
        ((wifi_pos_send_rsp).unwrap_unchecked())(psoc, app_pid, (((5 as i32)) as u32), (*(oem_rsp)).rsp_len_1, (*(oem_rsp)).data_1);
    }
    return (0 as i32);
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut wifi_pos_rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (((&raw mut (*(rx_ops)).wifi_pos_rx_ops)) as *mut wlan_lmac_if_wifi_pos_rx_ops);
    (*(wifi_pos_rx_ops)).oem_rsp_event_rx = Some(wifi_pos_oem_rsp_handler);
    (*(wifi_pos_rx_ops)).wifi_pos_vdev_delete_all_ranging_peers_cb = Some(wifi_pos_vdev_delete_all_ranging_peers);
}

// source line 1303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_populate_caps(mut psoc: *mut wlan_objmgr_psoc, mut caps: *mut wifi_pos_driver_caps) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut count: u16 = (0 as u16);
    let mut freq: u32 = 0 as u32;
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut ch_list: *mut wifi_pos_channel_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_channel_list);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    __qdf_trace_noop((((37 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if !(tmp_psoc).is_null() {
        wifi_pos_obj = wifi_pos_get_psoc_priv_obj(tmp_psoc);
    }
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos_obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_populate_caps\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ch_list = ((__qdf_mem_malloc((2450u64), ((b"wifi_pos_populate_caps\0".as_ptr()) as *const u8), (((1322 as i32)) as u32))) as *mut wifi_pos_channel_list);
    if (!(!(ch_list).is_null())) {
        return (((2 as i32)) as u32);
    }
    sized_strscpy((((&raw mut (*(caps)).oem_target_signature)) as *mut u8), ((b"QUALCOMM\0".as_ptr()) as *const u8), (((8 as i32)) as u64));
    core::ptr::write_unaligned(((&raw mut (*(caps)).oem_target_type)) as *mut u32, (*(wifi_pos_obj)).oem_target_type);
    core::ptr::write_unaligned(((&raw mut (*(caps)).oem_fw_version)) as *mut u32, (*(wifi_pos_obj)).oem_fw_version);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(caps)).driver_version)) as *mut wifi_pos_driver_version)).major)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((*(wifi_pos_obj)).driver_version).major)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(caps)).driver_version)) as *mut wifi_pos_driver_version)).minor)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((*(wifi_pos_obj)).driver_version).minor)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(caps)).driver_version)) as *mut wifi_pos_driver_version)).patch)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((*(wifi_pos_obj)).driver_version).patch)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(caps)).driver_version)) as *mut wifi_pos_driver_version)).build)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((*(wifi_pos_obj)).driver_version).build)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (*(caps)).allowed_dwell_time_min)) as *mut u16, (*(wifi_pos_obj)).allowed_dwell_time_min);
    core::ptr::write_unaligned(((&raw mut (*(caps)).allowed_dwell_time_max)) as *mut u16, (*(wifi_pos_obj)).allowed_dwell_time_max);
    core::ptr::write_unaligned(((&raw mut (*(caps)).curr_dwell_time_min)) as *mut u16, (*(wifi_pos_obj)).current_dwell_time_min);
    core::ptr::write_unaligned(((&raw mut (*(caps)).curr_dwell_time_max)) as *mut u16, (*(wifi_pos_obj)).current_dwell_time_max);
    core::ptr::write_unaligned(((&raw mut (*(caps)).supported_bands)) as *mut u16, ((wlan_objmgr_psoc_get_band_capability(psoc)) as u16));
    wifi_pos_get_ch_info(psoc, ch_list);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((core::ptr::read_unaligned(((&raw mut (*(ch_list)).num_channels)) as *const u16)) as i32)))) { break '__kf_loop_1; }
            freq = (((*((((&raw mut (*(ch_list)).chan_info)) as *mut wifi_pos_channel_power)).wrapping_offset((i) as isize))).ch_power).center_freq;
            if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(caps)).channel_list)) as *mut u8)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((*((((&raw mut (*(ch_list)).chan_info)) as *mut wifi_pos_channel_power)).wrapping_offset((i) as isize))).ch_power).chan_num;
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(caps)).num_channels)) as *mut u16, count);
    __qdf_mem_free(((ch_list) as *mut core::ffi::c_void));
    return (0 as u32);
}

