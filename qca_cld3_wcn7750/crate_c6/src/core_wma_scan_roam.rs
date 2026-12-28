// ===========================================================================
// LAYER 1: Module Core Logic — wma_scan_roam
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_scan_roam.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 106
#[inline(always)]
unsafe extern "C" fn wma_map_phy_ch_bw_to_wmi_channel_width(mut ch_width: u32) -> u32 {
    match ((ch_width) as i128) {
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
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 134
unsafe extern "C" fn wma_update_ch_list_11be_params(mut ch: *mut ch_params) {
    (*(ch)).ch_width = (((7 as i32)) as u32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_channel_list(mut handle: *mut core::ffi::c_void, mut chan_list: *mut sSirUpdateChan) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut qdf_status: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut scan_ch_param: *mut scan_chan_list_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_chan_list_params);
    let mut chan_p: *mut channel_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_param);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    len = (((((((36u64)).wrapping_mul((((*(chan_list)).numChan) as u64)))).wrapping_add((8 as u64)))) as i32);
    scan_ch_param = ((__qdf_mem_malloc(((len) as u64), ((b"wma_update_channel_list\0".as_ptr()) as *const u8), (((166 as i32)) as u32))) as *mut scan_chan_list_params);
    if (!(!(scan_ch_param).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((scan_ch_param) as *mut core::ffi::c_void), ((len) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"no of channels = %d\0".as_ptr()) as *const u8), (((*(chan_list)).numChan) as i32));
    chan_p = (((((((&raw mut (*(scan_ch_param)).ch_param)) as *mut channel_param)).wrapping_offset(((0 as i32)) as isize))) as *mut channel_param);
    (*(scan_ch_param)).nallchans = (((*(chan_list)).numChan) as u16);
    (*(scan_ch_param)).max_bw_support_present = ((1 as i32)) != 0;
    ((*(wma_handle)).saved_chan).num_channels = (*(chan_list)).numChan;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ht %d, vht %d, vht_24 %d\0".as_ptr()) as *const u8), (((*(chan_list)).ht_en) as i32), (((*(chan_list)).vht_en) as i32), (((*(chan_list)).vht_24_en) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((((*(chan_list)).numChan) as i32)))) { break '__kf_loop_1; }
            (*(chan_p)).mhz = ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).freq;
            (*(chan_p)).cfreq1 = (*(chan_p)).mhz;
            (*(chan_p)).cfreq2 = (0 as u32);
            (*((((&raw mut ((*(wma_handle)).saved_chan).ch_freq_list)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).freq;
            if ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).dfsSet {
                channel_param::__bf_set_is_chan_passive(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
                channel_param::__bf_set_dfs_set(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            }
            if ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).nan_disabled {
                channel_param::__bf_set_nan_disabled(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            }
            if (((*(chan_p)).mhz) < ((((3000 as i32)) as u32))) {
                (*(chan_p)).phy_mode = (((1 as i32)) as u32);
                if ((((((*(chan_list)).vht_en) as i32)) != 0) && (((((*(chan_list)).vht_24_en) as i32)) != 0)) {
                    channel_param::__bf_set_allow_vht(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
                }
            } else {
                (*(chan_p)).phy_mode = (0 as u32);
                if ((((((*(chan_list)).vht_en) as i32)) != 0) && ((!(wlan_reg_is_6ghz_chan_freq((((*(chan_p)).mhz) as u16)))))) {
                    channel_param::__bf_set_allow_vht(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
                }
            }
            if ((((((*(chan_list)).ht_en) as i32)) != 0) && ((!(wlan_reg_is_6ghz_chan_freq((((*(chan_p)).mhz) as u16)))))) {
                channel_param::__bf_set_allow_ht(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            }
            if (*(chan_list)).he_en {
                channel_param::__bf_set_allow_he(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            }
            if (*(chan_list)).eht_en {
                channel_param::__bf_set_allow_eht(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            }
            if ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).half_rate {
                channel_param::__bf_set_half_rate(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            } else {
                if ((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).quarter_rate {
                    channel_param::__bf_set_quarter_rate(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
                }
            }
            if (((((wlan_reg_is_6ghz_chan_freq((((*(chan_p)).mhz) as u16))) as i32)) != 0) && ((((wlan_reg_is_6ghz_psc_chan_freq((((*(chan_p)).mhz) as u16))) as i32)) != 0)) {
                channel_param::__bf_set_psc_channel(((chan_p) as *mut channel_param), (((1 as i32)) as u32));
            }
            (*(chan_p)).maxregpower = ((((*((((&raw mut (*(chan_list)).chanParam)) as *mut sSirUpdateChanParam)).wrapping_offset((i) as isize))).pwr) as i8);
            qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
            wma_update_ch_list_11be_params((((&raw mut (ch_params))) as *mut ch_params));
            wlan_reg_set_channel_params_for_pwrmode((*(wma_handle)).pdev, (*(chan_p)).mhz, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
            (*(chan_p)).max_bw_supported = wma_map_phy_ch_bw_to_wmi_channel_width((ch_params).ch_width);
            { let __old = chan_p; let __nv = (__old).wrapping_offset(1); chan_p = __nv; __old };
        }
    }
    qdf_status = wmi_unified_scan_chan_list_cmd_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), scan_ch_param);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_SCAN_CHAN_LIST_CMDID\0".as_ptr()) as *const u8), ((b"wma_update_channel_list\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((scan_ch_param) as *mut core::ffi::c_void));
    return qdf_status;
}

// source line 260
unsafe extern "C" fn wma_handle_disconnect_reason(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32, mut reason: u32) {
    let mut del_sta_ctx: *mut tDeleteStaContext = ((__qdf_mem_malloc((20u64), ((b"wma_handle_disconnect_reason\0".as_ptr()) as *const u8), (((265 as i32)) as u32))) as *mut tDeleteStaContext);
    if (!(!(del_sta_ctx).is_null())) {
        return;
    }
    (*(del_sta_ctx)).vdev_id = ((vdev_id) as u8);
    (*(del_sta_ctx)).reasonCode = ((reason) as u16);
    wma_send_msg(wma_handle, (((5057 as i32)) as u16), ((del_sta_ctx) as *mut core::ffi::c_void), (0 as u32));
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_auth_offload(mut auth_event: *mut auth_offload_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_handle_auth_offload\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"cm_handle_auth_offload\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (((!(!(mac_ctx).is_null()))) || ((!(!(wma).is_null())))) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    cds_host_diag_log_work((((&raw mut (*(wma)).roam_preauth_wl)) as *mut qdf_wake_lock), (((2000 as i32)) as u32), (((12 as i32)) as u32));
    qdf_wake_lock_timeout_acquire((((&raw mut (*(wma)).roam_ho_wl)) as *mut qdf_wake_lock), (((500 as i32)) as u32));
    lim_sae_auth_cleanup_retry(mac_ctx, (*(auth_event)).vdev_id);
    wlan_cm_set_sae_auth_ta((*(mac_ctx)).pdev, (*(auth_event)).vdev_id, (*(auth_event)).ta);
    wlan_cm_store_mlo_roam_peer_address((*(mac_ctx)).pdev, auth_event);
    status = wlan_cm_update_offload_ssid_from_candidate((*(mac_ctx)).pdev, (*(auth_event)).vdev_id, (((&raw mut (*(auth_event)).ap_bssid)) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set offload ssid failed %d\0".as_ptr()) as *const u8), ((b"cm_handle_auth_offload\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    status = (((*(wma)).csr_roam_auth_event_handle_cb).unwrap_unchecked())(mac_ctx, (*(auth_event)).vdev_id, (*(auth_event)).ap_bssid, (*(auth_event)).akm);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Trigger pre-auth failed\0".as_ptr()) as *const u8), ((b"cm_handle_auth_offload\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_disconnect_reason(mut data: *mut vdev_disconnect_event_data) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_handle_disconnect_reason\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    match (((*(data)).reason) as i128) {
        1 => '__kf_sw_1: {
            wma_handle_disconnect_reason(wma, (((*(data)).vdev_id) as u32), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wma_handle_disconnect_reason(wma, (((*(data)).vdev_id) as u32), (((5 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_scan_ch_list_data(mut data: *mut cm_roam_scan_ch_resp) -> u32 {
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (sme_msg).r#type = (((5280 as i32)) as u16);
    (sme_msg).bodyptr = ((data) as *mut core::ffi::c_void);
    if (scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (358 as i32), ((b"cm_handle_scan_ch_list_data\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post msg to SME\0".as_ptr()) as *const u8), ((b"cm_handle_scan_ch_list_data\0".as_ptr()) as *const u8));
        __qdf_mem_free((sme_msg).bodyptr);
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    return (0 as u32);
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_set_pdev_ie_req(mut wma: *mut t_wma_handle, mut ie_params: *mut set_ie_param) {
    if (((((*(ie_params)).ie_type) as i32)) == ((1 as i32))) {
        wma_process_set_pdev_ht_ie_req(wma, ie_params);
    }
    if (((((*(ie_params)).ie_type) as i32)) == ((2 as i32))) {
        wma_process_set_pdev_vht_ie_req(wma, ie_params);
    }
    __qdf_mem_free((((*(ie_params)).ie_ptr) as *mut core::ffi::c_void));
}

// source line 399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_set_pdev_ht_ie_req(mut wma: *mut t_wma_handle, mut ie_params: *mut set_ie_param) {
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_pdev_set_ht_ie_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_ht_ie_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = 0 as u16;
    let mut ie_len_pad: u16 = 0 as u16;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    len = (((24 as u64)) as u16);
    ie_len_pad = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(ie_params)).ie_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    { let __old = len; let __nv = __old.wrapping_add(((((ie_len_pad) as i32)) as u16)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl((((*(wma)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_process_set_pdev_ht_ie_req\0".as_ptr()) as *const u8), (((413 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return;
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_ht_ie_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (10944528 as u32);
    (*(cmd)).reserved0 = (0 as u32);
    (*(cmd)).ie_len = (((*(ie_params)).ie_len) as u32);
    (*(cmd)).tx_streams = (((*(ie_params)).nss) as u32);
    (*(cmd)).rx_streams = (((*(ie_params)).nss) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting pdev HT ie with Nss = %u\0".as_ptr()) as *const u8), (((*(ie_params)).nss) as i32));
    buf_ptr = (((cmd) as *mut u8)).wrapping_offset(((20u64)) as isize);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((((ie_len_pad) as i32)) & ((65535 as i32)))))) as u32);
    if ((*(ie_params)).ie_len) != 0 {
        qdf_mem_copy((((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut core::ffi::c_void), (((*(ie_params)).ie_ptr) as *const core::ffi::c_void), (((*(ie_params)).ie_len) as u32));
    }
    status = wmi_unified_cmd_send_fl((((*(wma)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((16391 as i32)) as u32), ((b"wma_process_set_pdev_ht_ie_req\0".as_ptr()) as *const u8), (((436 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_set_pdev_vht_ie_req(mut wma: *mut t_wma_handle, mut ie_params: *mut set_ie_param) {
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_pdev_set_vht_ie_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_vht_ie_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = 0 as u16;
    let mut ie_len_pad: u16 = 0 as u16;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    len = (((24 as u64)) as u16);
    ie_len_pad = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(ie_params)).ie_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    { let __old = len; let __nv = __old.wrapping_add(((((ie_len_pad) as i32)) as u16)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl((((*(wma)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_process_set_pdev_vht_ie_req\0".as_ptr()) as *const u8), (((465 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return;
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_vht_ie_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11010064 as u32);
    (*(cmd)).reserved0 = (0 as u32);
    (*(cmd)).ie_len = (((*(ie_params)).ie_len) as u32);
    (*(cmd)).tx_streams = (((*(ie_params)).nss) as u32);
    (*(cmd)).rx_streams = (((*(ie_params)).nss) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting pdev VHT ie with Nss = %u\0".as_ptr()) as *const u8), (((*(ie_params)).nss) as i32));
    buf_ptr = (((cmd) as *mut u8)).wrapping_offset(((20u64)) as isize);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((((ie_len_pad) as i32)) & ((65535 as i32)))))) as u32);
    if ((*(ie_params)).ie_len) != 0 {
        qdf_mem_copy((((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut core::ffi::c_void), (((*(ie_params)).ie_ptr) as *const core::ffi::c_void), (((*(ie_params)).ie_len) as u32));
    }
    status = wmi_unified_cmd_send_fl((((*(wma)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((16392 as i32)) as u32), ((b"wma_process_set_pdev_vht_ie_req\0".as_ptr()) as *const u8), (((487 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_roam_scan_bmiss_cnt(mut wma_handle: *mut t_wma_handle, mut first_bcnt: i32, mut final_bcnt: u32, mut vdev_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        status = (0 as u32);
        setparam = core::mem::zeroed::<[dev_set_param; 2]>();
        index = (0 as u8);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"first_bcnt: %d, final_bcnt: %d\0".as_ptr()) as *const u8), first_bcnt, final_bcnt);
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((18 as i32)) as u32), ((first_bcnt) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_bmiss_first_bcnt\0".as_ptr()) as *const u8), ((b"wma_roam_scan_bmiss_cnt\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((19 as i32)) as u32), final_bcnt, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_bmiss_final_bcnt\0".as_ptr()) as *const u8), ((b"wma_roam_scan_bmiss_cnt\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), ((vdev_id) as u8), (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set BMISS FIRST and FINAL vdev set params\0".as_ptr()) as *const u8), ((b"wma_roam_scan_bmiss_cnt\0".as_ptr()) as *const u8));
        }
    } // label: error
    return status;
    0 as u32
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_roam_preauth_status(mut wma_handle: *mut t_wma_handle, mut params: *mut wmi_roam_auth_status_params) {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_send_roam_preauth_status\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_send_roam_preauth_status\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    status = wmi_unified_send_roam_preauth_status(wmi_handle, params);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send disconnect roam preauth status\0".as_ptr()) as *const u8), ((b"wma_send_roam_preauth_status\0".as_ptr()) as *const u8));
    }
}

// source line 576
unsafe extern "C" fn wma_delete_bss_peer(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut del_sta_params: *mut tDeleteStaParams = ((__qdf_mem_malloc((20u64), ((b"wma_delete_bss_peer\0".as_ptr()) as *const u8), (((581 as i32)) as u32))) as *mut tDeleteStaParams);
    if (!(!(del_sta_params).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(del_sta_params)).smesessionId = vdev_id;
    wma_delete_sta(wma, del_sta_params);
    wma_delete_bss(wma, vdev_id);
    return (0 as u32);
}

// source line 605
unsafe extern "C" fn wma_delete_all_peers(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut link_vdev_id: u8 = 0 as u8;
    let mut del_sta_params: *mut tDeleteStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaParams);
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    '__lbl_end: {
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wma_delete_all_peers\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((29 as i32)) as u32);
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        if (!(!(mlo_dev_ctx).is_null())) {
            mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
            if qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Non-ML STA vdev_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                status = wma_delete_bss_peer(wma, vdev_id);
                break '__lbl_end;
            }
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_dev_ctx object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wma_delete_all_peers\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((29 as i32)) as u32);
            break '__lbl_end;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                if (((0 as u32)) != (wlan_vdev_get_bss_peer_mac((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((&raw mut (bssid))) as *mut qdf_mac_addr)))) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"bss peer is not present on vdev id %d, no need to cleanup\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32));
                    continue '__kf_loop_1;
                }
                del_sta_params = ((__qdf_mem_malloc((20u64), ((b"wma_delete_all_peers\0".as_ptr()) as *const u8), (((653 as i32)) as u32))) as *mut tDeleteStaParams);
                if (!(!(del_sta_params).is_null())) {
                    status = (((2 as i32)) as u32);
                    break '__lbl_end;
                }
                lim_mlo_roam_peer_disconn_del((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                qdf_mem_zero(((del_sta_params) as *mut core::ffi::c_void), (((20u64)) as u32));
                link_vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                if ((((link_vdev_id) as i32)) == ((255 as i32))) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev id\0".as_ptr()) as *const u8), ((b"wma_delete_all_peers\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_end;
                }
                (*(del_sta_params)).smesessionId = link_vdev_id;
                wma_delete_sta(wma, del_sta_params);
                wma_delete_bss(wma, link_vdev_id);
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
    0 as u32
}

// source line 695
unsafe extern "C" fn wma_roam_update_vdev(mut wma: *mut t_wma_handle, mut roam_synch_ind_ptr: *mut roam_offload_synch_ind, mut roamed_vdev_id: u8) -> u32 {
    let mut add_sta_params: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    let mut vdev_id: u8 = 0 as u8;
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut uc_cipher: i32 = 0 as i32;
    let mut cipher_cap: i32 = 0 as i32;
    let mut is_assoc_peer: bool = false;
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        is_assoc_peer = ((0 as i32)) != 0;
        status = (0 as u32);
        vdev_id = roamed_vdev_id;
        ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).nss = (*(roam_synch_ind_ptr)).nss;
        ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).chan_width = (*(roam_synch_ind_ptr)).chan_width;
        if is_multi_link_roam(roam_synch_ind_ptr) {
            ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq = mlo_roam_get_chan_freq(vdev_id, roam_synch_ind_ptr);
        } else {
            ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq = (*(roam_synch_ind_ptr)).chan_freq;
        }
        add_sta_params = ((__qdf_mem_malloc((824u64), ((b"wma_roam_update_vdev\0".as_ptr()) as *const u8), (((719 as i32)) as u32))) as *mut tAddStaParams);
        if (!(!(add_sta_params).is_null())) {
            return (((4 as i32)) as u32);
        }
        if is_multi_link_roam(roam_synch_ind_ptr) {
            mlo_get_sta_link_mac_addr(vdev_id, roam_synch_ind_ptr, (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
        } else {
            mac_addr = (*(roam_synch_ind_ptr)).bssid;
        }
        qdf_mem_zero(((add_sta_params) as *mut core::ffi::c_void), (((824u64)) as u32));
        if (((((!(is_multi_link_roam(roam_synch_ind_ptr)))) || ((((wlan_vdev_mlme_get_is_mlo_link((*(wma)).psoc, vdev_id)) as i32)) != 0))) || ((((mlo_get_single_link_ml_roaming((*(wma)).psoc, vdev_id)) as i32)) != 0)) {
            status = wma_delete_all_peers(wma, vdev_id);
            if (((0 as u32)) != (status)) {
                break '__lbl_end;
            }
        }
        (*(add_sta_params)).staType = (0 as u8);
        (*(add_sta_params)).smesessionId = vdev_id;
        qdf_mem_copy((((((&raw mut (*(add_sta_params)).bssId)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(add_sta_params)).assocId = (*(roam_synch_ind_ptr)).aid;
        bssid = wma_get_vdev_bssid(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
        if (!(!(bssid).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_roam_update_vdev\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        is_assoc_peer = wlan_vdev_mlme_get_is_mlo_vdev((*(wma)).psoc, vdev_id);
        if is_multi_link_roam(roam_synch_ind_ptr) {
            status = wma_create_peer(wma, (((&raw mut (mac_addr).bytes)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (0 as u32), vdev_id, (((&raw mut ((*(roam_synch_ind_ptr)).bssid).bytes)) as *mut u8), is_assoc_peer);
        } else {
            status = wma_create_peer(wma, (((&raw mut (mac_addr).bytes)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (0 as u32), vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), is_assoc_peer);
        }
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create peer %pM\0".as_ptr()) as *const u8), ((b"wma_roam_update_vdev\0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
            break '__lbl_end;
        }
        if is_multi_link_roam(roam_synch_ind_ptr) {
            status = lim_roam_mlo_create_peer((*(wma)).mac_context, roam_synch_ind_ptr, vdev_id, (((&raw mut (mac_addr).bytes)) as *mut u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach MLO peer %pM\0".as_ptr()) as *const u8), ((b"wma_roam_update_vdev\0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
                break '__lbl_end;
            }
        }
        if ((wlan_vdev_mlme_get_opmode(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev)) == ((0 as u32))) {
            wlan_cdp_set_peer_freq((*(wma)).psoc, (((&raw mut (mac_addr).bytes)) as *mut u8), ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq, vdev_id);
        }
        uc_cipher = wlan_crypto_get_param(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, (((1 as i32)) as u32));
        cipher_cap = wlan_crypto_get_param(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, (((4 as i32)) as u32));
        wma_set_peer_ucast_cipher((((&raw mut (mac_addr).bytes)) as *mut u8), uc_cipher, cipher_cap);
        wma_add_bss_lfr3(wma, (((*(roam_synch_ind_ptr)).add_bss_params) as *mut bss_params));
        wma_add_sta(wma, add_sta_params);
        qdf_mem_copy(((bssid) as *mut core::ffi::c_void), (((((&raw mut (mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        lim_fill_roamed_peer_twt_caps((*(wma)).mac_context, vdev_id, roam_synch_ind_ptr);
    } // label: end
    __qdf_mem_free(((add_sta_params) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 810
unsafe extern "C" fn wma_update_phymode_on_roam(mut wma: *mut t_wma_handle, mut bssid: *mut qdf_mac_addr, mut chan: *mut wmi_channel, mut iface: *mut wma_txrx_node) {
    let mut bss_phymode: u32 = 0 as u32;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut channel: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut sec_ch_2g_freq: u32 = (0 as u32);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    pdev = wlan_vdev_get_pdev((*(vdev_mlme)).vdev);
    channel = wlan_reg_freq_to_chan(pdev, (*(iface)).ch_freq);
    if !(chan).is_null() {
        bss_phymode = wma_fw_to_host_phymode((((*(chan)).info) & ((((63 as i32)) as u32))));
    } else {
        wma_get_phy_mode_cb((*(iface)).ch_freq, (*(iface)).chan_width, (((&raw mut (bss_phymode))) as *mut u32));
    }
    des_chan = wlan_vdev_mlme_get_des_chan((*(iface)).vdev);
    bss_chan = wlan_vdev_mlme_get_bss_chan((*(iface)).vdev);
    (*(des_chan)).ch_phymode = bss_phymode;
    (*(des_chan)).ch_width = (*(iface)).chan_width;
    if !(chan).is_null() {
        (*(des_chan)).ch_freq = (((*(chan)).mhz) as u16);
        (ch_params).ch_width = (*(des_chan)).ch_width;
        if (((((((wlan_reg_is_24ghz_ch_freq((((*(des_chan)).ch_freq) as u32))) as i32)) != 0) && ((((*(des_chan)).ch_width) == ((((1 as i32)) as u32)))))) && (((*(chan)).band_center_freq1) != 0)) {
            if (((((*(des_chan)).ch_freq) as u32)) < ((*(chan)).band_center_freq1)) {
                sec_ch_2g_freq = (((((((*(des_chan)).ch_freq) as i32)).wrapping_add((20 as i32)))) as u32);
            } else {
                sec_ch_2g_freq = (((((((*(des_chan)).ch_freq) as i32)).wrapping_sub((20 as i32)))) as u32);
            }
        }
        wlan_reg_set_channel_params_for_pwrmode(pdev, (((*(des_chan)).ch_freq) as u32), sec_ch_2g_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
        if (((((((ch_params).ch_width) != ((*(des_chan)).ch_width))) || ((((ch_params).mhz_freq_seg0) != ((*(chan)).band_center_freq1))))) || ((((ch_params).mhz_freq_seg1) != ((*(chan)).band_center_freq2)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch mismatch host & fw bw (%d %d) seg0 (%d, %d) seg1 (%d, %d)\0".as_ptr()) as *const u8), ((b"wma_update_phymode_on_roam\0".as_ptr()) as *const u8), (ch_params).ch_width, (*(des_chan)).ch_width, (ch_params).mhz_freq_seg0, (*(chan)).band_center_freq1, (ch_params).mhz_freq_seg1, (*(chan)).band_center_freq2);
        }
        (*(des_chan)).ch_cfreq1 = (ch_params).mhz_freq_seg0;
        (*(des_chan)).ch_cfreq2 = (ch_params).mhz_freq_seg1;
        (*(des_chan)).ch_width = (ch_params).ch_width;
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: invalid chan\0".as_ptr()) as *const u8), ((b"wma_update_phymode_on_roam\0".as_ptr()) as *const u8));
    }
    qdf_mem_copy(((bss_chan) as *mut core::ffi::c_void), ((des_chan) as *const core::ffi::c_void), (((40u64)) as u32));
    (((*(vdev_mlme)).mgmt).generic).phy_mode = wmi_host_to_fw_phymode(bss_phymode);
    wma_objmgr_set_peer_mlme_phymode(wma, (((&raw mut (*(bssid)).bytes)) as *mut u8), bss_phymode);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: new phymode %d freq %d (bw %d, %d %d)\0".as_ptr()) as *const u8), bss_phymode, (((*(des_chan)).ch_freq) as i32), (*(des_chan)).ch_width, (*(des_chan)).ch_cfreq1, (*(des_chan)).ch_cfreq2);
}

// source line 896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_ric_req(mut wma: *mut t_wma_handle, mut msg: *mut core::ffi::c_void, mut is_add_ts: u8) {
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is NULL\0".as_ptr()) as *const u8), ((b"wma_set_ric_req\0".as_ptr()) as *const u8));
        return;
    }
    wmi_unified_set_ric_req_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), msg, is_add_ts);
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_rssi_monitoring(mut wma: *mut t_wma_handle, mut req: *mut rssi_monitor_param) -> u32 {
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is NULL\0".as_ptr()) as *const u8), ((b"wma_set_rssi_monitoring\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_set_rssi_monitoring_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), req);
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rssi_breached_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_RSSI_BREACH_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_RSSI_BREACH_EVENTID_param_tlvs);
    let mut event: *mut wmi_rssi_breach_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rssi_breach_event_fixed_param);
    let mut rssi: rssi_breach_event = core::mem::zeroed::<rssi_breach_event>();
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_rssi_breached_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_rssi_breached_event_handler\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (((!(!(mac).is_null()))) || ((!(!(wma).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac/wma context\0".as_ptr()) as *const u8), ((b"wma_rssi_breached_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(mac)).sme).rssi_threshold_breached_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback not registered\0".as_ptr()) as *const u8), ((b"wma_rssi_breached_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((cmd_param_info) as *mut WMI_RSSI_BREACH_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rssi breached event\0".as_ptr()) as *const u8), ((b"wma_rssi_breached_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    (rssi).request_id = (*(event)).request_id;
    (rssi).session_id = (*(event)).vdev_id;
    if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((171 as i32)) as u32)) {
        (rssi).curr_rssi = (((*(event)).rssi) as i8);
    } else {
        (rssi).curr_rssi = (((((*(event)).rssi).wrapping_add(((((96 as i32)).wrapping_neg()) as u32)))) as i8);
    }
    {
        (*((((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(event)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"req_id: %u vdev_id: %d curr_rssi: %d\0".as_ptr()) as *const u8), (rssi).request_id, (rssi).session_id, (((rssi).curr_rssi) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"curr_bssid: %pM\0".as_ptr()) as *const u8), (((&raw mut ((rssi).curr_bssid).bytes)) as *mut u8));
    ((((*(mac)).sme).rssi_threshold_breached_cb).unwrap_unchecked())((*(mac)).hdd_handle, (((&raw mut (rssi))) as *mut rssi_breach_event));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Invoke HDD rssi breached callback\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pre_chan_switch_setup(mut vdev_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pre_chan_switch_setup\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut beacon_interval_ori: u16 = 0 as u16;
    let mut restart: bool = false;
    let mut reduced_beacon_interval: u16 = 0 as u16;
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma is NULL\0".as_ptr()) as *const u8), ((b"wma_pre_chan_switch_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    intr = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!(intr).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma txrx node is NULL\0".as_ptr()) as *const u8), ((b"wma_pre_chan_switch_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = (*(intr)).vdev;
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wma_pre_chan_switch_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    restart = wma_get_channel_switch_in_progress(intr);
    if (((((restart) as i32)) != 0) && (((((*(intr)).beacon_filter_enabled) as i32)) != 0)) {
        wma_remove_beacon_filter(((wma) as *mut core::ffi::c_void), (((&raw mut (*(intr)).beacon_filter)) as *mut beacon_filter_param));
    }
    reduced_beacon_interval = (((*((*(wma)).mac_context)).sap).SapDfsInfo).reduced_beacon_interval;
    if (((((wma_is_vdev_in_ap_mode(wma, vdev_id)) as i32)) != 0) && ((((reduced_beacon_interval) as i32)) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Changing beacon interval to %d\0".as_ptr()) as *const u8), ((reduced_beacon_interval) as i32));
        beacon_interval_ori = (((*(mlme_obj)).proto).generic).beacon_interval;
        (((*(mlme_obj)).proto).generic).beacon_interval = reduced_beacon_interval;
        if (wma_fill_beacon_interval_reset_req(wma, vdev_id, beacon_interval_ori, (((200 as i32)) as u32))) != 0 {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to fill beacon interval reset req\0".as_ptr()) as *const u8));
        }
    }
    status = wma_vdev_pre_start(vdev_id, restart);
    return status;
}

// source line 1038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_post_chan_switch_setup(mut vdev_id: u8) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_post_chan_switch_setup\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_post_chan_switch_setup\0".as_ptr()) as *const u8));
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma is NULL\0".as_ptr()) as *const u8), ((b"wma_post_chan_switch_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    intr = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!(intr).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma txrx node is NULL\0".as_ptr()) as *const u8), ((b"wma_post_chan_switch_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(intr)).r#type) == ((((4 as i32)) as u32))) {
        des_chan = ((*((*(intr)).vdev)).vdev_mlme).des_chan;
        (val).cdp_vdev_param_monitor_chan = (((*(des_chan)).ch_ieee) as i32);
        cdp_txrx_set_vdev_param(((soc) as *mut cdp_soc_t), vdev_id, (((31 as i32)) as u32), val);
        (val).cdp_vdev_param_mon_freq = (((*(des_chan)).ch_freq) as u32);
        cdp_txrx_set_vdev_param(((soc) as *mut cdp_soc_t), vdev_id, (((32 as i32)) as u32), val);
    }
    return (0 as u32);
}

// source line 1081
unsafe extern "C" fn wma_plm_start(mut wma: *mut t_wma_handle, mut params: *mut plm_req_params) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"PLM Start\0".as_ptr()) as *const u8));
    status = wmi_unified_plm_start_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), ((params) as *const plm_req_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    ((*((*(wma)).interfaces).wrapping_offset(((*(params)).vdev_id) as isize))).plm_in_progress = ((1 as i32)) != 0;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Plm start request sent successfully for vdev %d\0".as_ptr()) as *const u8), (((*(params)).vdev_id) as i32));
    return status;
}

// source line 1109
unsafe extern "C" fn wma_plm_stop(mut wma: *mut t_wma_handle, mut params: *mut plm_req_params) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(((*((*(wma)).interfaces).wrapping_offset(((*(params)).vdev_id) as isize))).plm_in_progress)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No active plm req found, skip plm stop req\0".as_ptr()) as *const u8), ((b"wma_plm_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"PLM Stop\0".as_ptr()) as *const u8));
    status = wmi_unified_plm_stop_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), ((params) as *const plm_req_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    ((*((*(wma)).interfaces).wrapping_offset(((*(params)).vdev_id) as isize))).plm_in_progress = ((0 as i32)) != 0;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Plm stop request sent successfully for vdev %d\0".as_ptr()) as *const u8), (((*(params)).vdev_id) as i32));
    return status;
}

// source line 1140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_config_plm(mut wma: *mut t_wma_handle, mut params: *mut plm_req_params) {
    let mut ret: u32 = 0 as u32;
    if (((!(!(params).is_null()))) || ((!(!(wma).is_null())))) {
        return;
    }
    if (*(params)).enable {
        ret = wma_plm_start(wma, params);
    } else {
        ret = wma_plm_stop(wma, params);
    }
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PLM %s failed %d\0".as_ptr()) as *const u8), ((b"wma_config_plm\0".as_ptr()) as *const u8), (if ((((*(params)).enable) as i32)) != 0 { ((b"start\0".as_ptr()) as *mut u8) } else { ((b"stop\0".as_ptr()) as *mut u8) }), ret);
    }
}

// source line 2607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_scan_probe_setoui(mut wma: *mut t_wma_handle, mut set_oui: *mut scan_mac_oui) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_scan_probe_setoui\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_scan_probe_setoui\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(wma_is_vdev_valid((*(set_oui)).vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is not active\0".as_ptr()) as *const u8), ((b"wma_scan_probe_setoui\0".as_ptr()) as *const u8), (*(set_oui)).vdev_id);
        return (((4 as i32)) as u32);
    }
    return wmi_unified_scan_probe_setoui_cmd(wmi_handle, set_oui);
}

// source line 2638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_roam_better_ap_handler(mut wma: *mut t_wma_handle, mut vdev_id: u32) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    let mut ind: *mut cm_host_roam_start_ind = ((__qdf_mem_malloc((16u64), ((b"wma_roam_better_ap_handler\0".as_ptr()) as *const u8), (((2644 as i32)) as u32))) as *mut cm_host_roam_start_ind);
    if (!(!(ind).is_null())) {
        return;
    }
    (*(ind)).pdev = (*(wma)).pdev;
    (*(ind)).vdev_id = ((vdev_id) as u8);
    (msg).bodyptr = ((ind) as *mut core::ffi::c_void);
    (msg).callback = Some(wlan_cm_host_roam_start);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Posting ROam start ind to connection manager, vdev %d\0".as_ptr()) as *const u8), vdev_id);
    status = scheduler_post_message_debug((((54 as i32)) as u32), (((72 as i32)) as u32), (((21 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2656 as i32), ((b"wma_roam_better_ap_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free((msg).bodyptr);
    }
}

// source line 2673
unsafe extern "C" fn wma_invalid_roam_reason_handler(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32, mut notif: u32) {
    let mut roam_synch_data: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut op_code: u32 = 0 as u32;
    if ((notif) == ((((1 as i32)) as u32))) {
        op_code = (((3 as i32)) as u32);
    } else {
        if ((notif) == ((((2 as i32)) as u32))) {
            op_code = (((4 as i32)) as u32);
            lim_sae_auth_cleanup_retry((*(wma_handle)).mac_context, ((vdev_id) as u8));
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid notif %d\0".as_ptr()) as *const u8), notif);
            return;
        }
    }
    roam_synch_data = ((__qdf_mem_malloc((2816u64), ((b"wma_invalid_roam_reason_handler\0".as_ptr()) as *const u8), (((2689 as i32)) as u32))) as *mut roam_offload_synch_ind);
    if (!(!(roam_synch_data).is_null())) {
        return;
    }
    (*(roam_synch_data)).roamed_vdev_id = ((vdev_id) as u8);
    if ((notif) != ((((1 as i32)) as u32))) {
        (((*(wma_handle)).pe_roam_synch_cb).unwrap_unchecked())((*(wma_handle)).mac_context, (*(roam_synch_data)).roamed_vdev_id, roam_synch_data, (0 as u16), op_code);
    }
    if ((notif) == ((((1 as i32)) as u32))) {
        cm_fw_roam_start_req((*(wma_handle)).psoc, ((vdev_id) as u8));
    } else {
        cm_fw_roam_abort_req((*(wma_handle)).psoc, ((vdev_id) as u8));
    }
    __qdf_mem_free(((roam_synch_data) as *mut core::ffi::c_void));
}

// source line 2707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_invalid_roam_reason_handler(mut vdev_id: u32, mut notif: u32, mut reason: u32) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_invalid_roam_reason_handler\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    wma_invalid_roam_reason_handler(wma_handle, vdev_id, notif);
    if ((((notif) == ((((8 as i32)) as u32)))) || (((notif) == ((((12 as i32)) as u32))))) {
        cm_report_roam_rt_stats((*(wma_handle)).psoc, ((vdev_id) as u8), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_stats_event), notif, (0 as u8), reason);
    }
}

// source line 2727
unsafe extern "C" fn wma_handle_roam_reason_invoke_roam_fail(mut wma_handle: *mut t_wma_handle, mut vdev_id: u8, mut notif_params: u32) {
    let mut roam_synch_data: *mut roam_offload_synch_ind = ((__qdf_mem_malloc((2816u64), ((b"wma_handle_roam_reason_invoke_roam_fail\0".as_ptr()) as *const u8), (((2732 as i32)) as u32))) as *mut roam_offload_synch_ind);
    if (!(!(roam_synch_data).is_null())) {
        return;
    }
    lim_sae_auth_cleanup_retry((*(wma_handle)).mac_context, vdev_id);
    (*(roam_synch_data)).roamed_vdev_id = vdev_id;
    cm_fw_roam_invoke_fail((*(wma_handle)).psoc, vdev_id);
    wlan_cm_update_roam_states((*(wma_handle)).psoc, vdev_id, notif_params, (((1 as i32)) as u32));
    __qdf_mem_free(((roam_synch_data) as *mut core::ffi::c_void));
}

// source line 2745
unsafe extern "C" fn wma_handle_roam_reason_btm(mut vdev_id: u8) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_handle_roam_reason_btm\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Kickout due to btm request\0".as_ptr()) as *const u8));
    wma_sta_kickout_event((((4 as i32)) as u32), vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    wma_handle_disconnect_reason(wma_handle, ((vdev_id) as u32), (((5 as i32)) as u32));
}

// source line 2764
unsafe extern "C" fn wma_handle_roam_reason_bmiss(mut vdev_id: u8, mut rssi: u32) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_handle_roam_reason_bmiss\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Beacon Miss for vdevid %x\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    mlme_set_hb_ap_rssi(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, rssi);
    wma_beacon_miss_handler(wma_handle, ((vdev_id) as u32), ((rssi) as i32));
    wma_sta_kickout_event((0 as u32), vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 2782
unsafe extern "C" fn wma_handle_roam_reason_better_ap(mut vdev_id: u8, mut rssi: u32) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_handle_roam_reason_better_ap\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Better AP found for vdevid %x, rssi %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), rssi);
    mlme_set_roam_reason_better_ap(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, ((0 as i32)) != 0);
    wma_roam_better_ap_handler(wma_handle, ((vdev_id) as u32));
}

// source line 2800
unsafe extern "C" fn wma_handle_roam_reason_suitable_ap(mut vdev_id: u8, mut rssi: u32) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_handle_roam_reason_suitable_ap\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    mlme_set_roam_reason_better_ap(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, ((1 as i32)) != 0);
    mlme_set_hb_ap_rssi(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, rssi);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Bmiss scan AP found for vdevid %x, rssi %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), rssi);
    wma_roam_better_ap_handler(wma_handle, ((vdev_id) as u32));
}

// source line 2820
unsafe extern "C" fn wma_update_pdev_hw_mode_trans_ind(mut wma: *mut t_wma_handle, mut trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut i: u32 = 0 as u32;
    if (((!(!(trans_ind).is_null()))) || ((((*(trans_ind)).num_vdev_mac_entries) > ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Inval trans_ind param\0".as_ptr()) as *const u8), ((b"wma_update_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(trans_ind)).num_vdev_mac_entries))) { break '__kf_loop_1; }
            wma_update_intf_hw_mode_params(((*((((&raw mut (*(trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).vdev_id, ((*((((&raw mut (*(trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).mac_id, (*(trans_ind)).new_hw_mode_index);
        }
    }
    (*(wma)).old_hw_mode_index = (*(trans_ind)).old_hw_mode_index;
    (*(wma)).new_hw_mode_index = (*(trans_ind)).new_hw_mode_index;
    policy_mgr_update_new_hw_mode_index((*(wma)).psoc, (*(trans_ind)).new_hw_mode_index);
    policy_mgr_update_old_hw_mode_index((*(wma)).psoc, (*(trans_ind)).old_hw_mode_index);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Updated: old_hw_mode_index:%d new_hw_mode_index:%d\0".as_ptr()) as *const u8), (*(wma)).old_hw_mode_index, (*(wma)).new_hw_mode_index);
}

// source line 2850
unsafe extern "C" fn wma_handle_hw_mode_trans_ind(mut wma_handle: *mut t_wma_handle, mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    if !(hw_mode_trans_ind).is_null() {
        wma_update_pdev_hw_mode_trans_ind(wma_handle, hw_mode_trans_ind);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Update HW mode\0".as_ptr()) as *const u8));
        (sme_msg).r#type = (((5227 as i32)) as u16);
        (sme_msg).bodyptr = ((hw_mode_trans_ind) as *mut core::ffi::c_void);
        status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (2865 as i32), ((b"wma_handle_hw_mode_trans_ind\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((hw_mode_trans_ind) as *mut core::ffi::c_void));
        }
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"hw_mode transition fixed param is NULL\0".as_ptr()) as *const u8));
    }
}

// source line 2873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_rso_cmd_status_event_handler(mut vdev_id: u8, mut notif: u32) -> i32 {
    return wma_rso_cmd_status_event_handler(vdev_id, notif);
}

// source line 2879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_invoke_roam_fail(mut vdev_id: u8, mut notif_params: u32, mut trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_handle_roam_reason_invoke_roam_fail\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    wma_handle_hw_mode_trans_ind(wma_handle, trans_ind);
    wma_handle_roam_reason_invoke_roam_fail(wma_handle, vdev_id, notif_params);
    cm_report_roam_rt_stats((*(wma_handle)).psoc, vdev_id, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_stats_event), notif_params, (0 as u8), (0 as u32));
}

// source line 2897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_sync_update_hw_mode(mut trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_handle_roam_sync_update_hw_mode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut trans_ind_data: *mut cm_hw_mode_trans_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_hw_mode_trans_ind);
    if (!(!(wma_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid wma handle\0".as_ptr()) as *const u8), ((b"cm_handle_roam_sync_update_hw_mode\0".as_ptr()) as *const u8));
        return;
    }
    trans_ind_data = ((__qdf_mem_malloc((84u64), ((b"cm_handle_roam_sync_update_hw_mode\0".as_ptr()) as *const u8), (((2906 as i32)) as u32))) as *mut cm_hw_mode_trans_ind);
    if (!(!(trans_ind_data).is_null())) {
        return;
    }
    qdf_mem_copy(((trans_ind_data) as *mut core::ffi::c_void), ((trans_ind) as *const core::ffi::c_void), (((84u64)) as u32));
    wma_handle_hw_mode_trans_ind(wma_handle, trans_ind_data);
}

// source line 2914
unsafe extern "C" fn wma_handle_roam_reason_deauth(mut vdev_id: u8, mut notif_params: u32, mut notif_params1: u32, mut deauth_disassoc_frame: *mut u8) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_handle_roam_reason_deauth\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut roam_synch_data: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Received disconnect roam event reason:%d\0".as_ptr()) as *const u8), notif_params);
    (((*(wma_handle)).pe_disconnect_cb).unwrap_unchecked())((*(wma_handle)).mac_context, vdev_id, deauth_disassoc_frame, ((notif_params1) as u16), ((notif_params) as u16));
    roam_synch_data = ((__qdf_mem_malloc((2816u64), ((b"wma_handle_roam_reason_deauth\0".as_ptr()) as *const u8), (((2930 as i32)) as u32))) as *mut roam_offload_synch_ind);
    if (!(!(roam_synch_data).is_null())) {
        return;
    }
    (*(roam_synch_data)).roamed_vdev_id = vdev_id;
    __qdf_mem_free(((roam_synch_data) as *mut core::ffi::c_void));
}

// source line 2938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_deauth(mut vdev_id: u8, mut notif_params: u32, mut deauth_disassoc_frame: *mut u8, mut frame_len: u32) {
    wma_handle_roam_reason_deauth(vdev_id, notif_params, frame_len, deauth_disassoc_frame);
}

// source line 2946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_btm(mut vdev_id: u8) {
    wma_handle_roam_reason_btm(vdev_id);
}

// source line 2951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_bmiss(mut vdev_id: u8, mut rssi: u32) {
    wma_handle_roam_reason_bmiss(vdev_id, rssi);
}

// source line 2956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_better_ap(mut vdev_id: u8, mut rssi: u32) {
    wma_handle_roam_reason_better_ap(vdev_id, rssi);
}

// source line 2961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_suitable_ap(mut vdev_id: u8, mut rssi: u32) {
    wma_handle_roam_reason_suitable_ap(vdev_id, rssi);
}

// source line 2968
unsafe extern "C" fn wma_handle_roam_reason_ho_failed(mut vdev_id: u8, mut bssid: qdf_mac_addr, mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_handle_roam_reason_ho_failed\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        {
            {
            }
        }
        return;
    }
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3:Hand-Off Failed for vdevid %x\0".as_ptr()) as *const u8), ((b"wma_handle_roam_reason_ho_failed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"mac addr to avoid %pM\0".as_ptr()) as *const u8), (((&raw mut (bssid).bytes)) as *mut u8));
    wma_handle_hw_mode_trans_ind(wma_handle, hw_mode_trans_ind);
    cm_fw_ho_fail_req((*(wma_handle)).psoc, vdev_id, bssid);
    lim_sae_auth_cleanup_retry((*(wma_handle)).mac_context, vdev_id);
}

// source line 2990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_roam_reason_ho_failed(mut vdev_id: u8, mut bssid: qdf_mac_addr, mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind) {
    wma_handle_roam_reason_ho_failed(vdev_id, bssid, hw_mode_trans_ind);
}

// source line 2998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_gateway_params(mut wma: *mut t_wma_handle, mut req: *mut gateway_update_req_param) -> u32 {
    if (__wma_validate_handle(wma, ((b"wma_set_gateway_params\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    return wmi_unified_set_gateway_params_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), req);
}

// source line 3015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_ht40_stop_obss_scan(mut wma: *mut t_wma_handle, mut vdev_id: i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_obss_scan_disable_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_obss_scan_disable_cmd_fixed_param);
    let mut len: i32 = (((8u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_ht40_stop_obss_scan\0".as_ptr()) as *const u8), (((3022 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"cmd %x vdev_id %d\0".as_ptr()) as *const u8), (172034 as i32), vdev_id);
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_obss_scan_disable_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (17694724 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    status = wmi_unified_cmd_send_fl((((*(wma)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((172034 as i32)) as u32), ((b"wma_ht40_stop_obss_scan\0".as_ptr()) as *const u8), (((3036 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 3050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_ht40_obss_scanind(mut wma: *mut t_wma_handle, mut req: *mut obss_ht40_scanind) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_obss_scan_enable_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_obss_scan_enable_cmd_fixed_param);
    let mut len: i32 = (0 as i32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = 0 as u8;
    let mut channel_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chan_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    { let __old = len; let __nv = __old.wrapping_add((((56u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((1u64)).wrapping_mul((((*(req)).channel_count) as u64)))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((1 as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((4u64)).wrapping_mul((((*(req)).channel_count) as u64)))) as i32)); len = __nv; __nv };
    __qdf_trace_noop((((54 as i32)) as u32), ((b"cmdlen %d vdev_id %d channel count %d iefield_len %d\0".as_ptr()) as *const u8), len, (((*(req)).bss_id) as i32), (((*(req)).channel_count) as i32), (((*(req)).iefield_len) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"scantype %d active_time %d passive %d Obss interval %d\0".as_ptr()) as *const u8), (*(req)).scan_type, (((*(req)).obss_active_dwelltime) as i32), (((*(req)).obss_passive_dwelltime) as i32), (((*(req)).obss_width_trigger_interval) as i32));
    buf = wmi_buf_alloc_fl((((*(wma)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_send_ht40_obss_scanind\0".as_ptr()) as *const u8), (((3082 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_obss_scan_enable_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (17629236 as u32);
    buf_ptr = ((cmd) as *mut u8);
    (*(cmd)).vdev_id = (((*(req)).bss_id) as u32);
    (*(cmd)).scan_type = (*(req)).scan_type;
    (*(cmd)).obss_scan_active_dwell = (((*(req)).obss_active_dwelltime) as u32);
    (*(cmd)).obss_scan_passive_dwell = (((*(req)).obss_passive_dwelltime) as u32);
    (*(cmd)).bss_channel_width_trigger_scan_interval = (((*(req)).obss_width_trigger_interval) as u32);
    (*(cmd)).bss_width_channel_transition_delay_factor = (((*(req)).bsswidth_ch_trans_delay) as u32);
    (*(cmd)).obss_scan_active_total_per_channel = (((*(req)).obss_active_total_per_channel) as u32);
    (*(cmd)).obss_scan_passive_total_per_channel = (((*(req)).obss_passive_total_per_channel) as u32);
    (*(cmd)).obss_scan_activity_threshold = (((*(req)).obss_activity_threshold) as u32);
    (*(cmd)).channel_len = (((*(req)).channel_count) as u32);
    (*(cmd)).forty_mhz_intolerant = (((*(req)).fortymhz_intolerent) as u32);
    (*(cmd)).current_operating_class = (((*(req)).current_operatingclass) as u32);
    (*(cmd)).ie_len = (((*(req)).iefield_len) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((56u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | ((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(req)).channel_count) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    channel_list = buf_ptr;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(req)).channel_count) as i32)))) { break '__kf_loop_1; }
            (*(channel_list).wrapping_offset((i) as isize)) = wlan_reg_freq_to_chan((*(wma)).pdev, (*((((&raw mut (*(req)).chan_freq_list)) as *mut u32)).wrapping_offset((i) as isize)));
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Ch[%d]: %d \0".as_ptr()) as *const u8), ((i) as i32), (((*(channel_list).wrapping_offset((i) as isize))) as i32));
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((1u64)).wrapping_mul((((*(req)).channel_count) as u64)))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | ((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((1 as i32)) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((1 as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul((((*(req)).channel_count) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    chan_freq_list = ((buf_ptr) as *mut u32);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(req)).channel_count) as i32)))) { break '__kf_loop_2; }
            (*(chan_freq_list).wrapping_offset((i) as isize)) = (*((((&raw mut (*(req)).chan_freq_list)) as *mut u32)).wrapping_offset((i) as isize));
            __qdf_trace_noop((((54 as i32)) as u32), ((b"freq[%u]: %u \0".as_ptr()) as *const u8), ((i) as i32), (*(chan_freq_list).wrapping_offset((i) as isize)));
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4u64)).wrapping_mul((((*(req)).channel_count) as u64)))) as isize); buf_ptr = __nv; __nv };
    status = wmi_unified_cmd_send_fl((((*(wma)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((172033 as i32)) as u32), ((b"wma_send_ht40_obss_scanind\0".as_ptr()) as *const u8), (((3149 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 3157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_update_vdev(mut vdev: *mut wlan_objmgr_vdev, mut sync_ind: *mut roam_offload_synch_ind) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut self_mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_update_deflink: {
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_roam_update_vdev\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma).is_null())) {
            return (((4 as i32)) as u32);
        }
        vdev_id = wlan_vdev_get_id(vdev);
        status = wma_roam_update_vdev(wma, sync_ind, vdev_id);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"VDEV update failed for roam on %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return status;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            self_mac_addr = ((wlan_vdev_mlme_get_macaddr(vdev)) as *mut qdf_mac_addr);
            break '__lbl_update_deflink;
        }
        if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)) {
            return (0 as u32);
        }
        self_mac_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    } // label: update_deflink
    wlan_dp_update_def_link((*(wma)).psoc, self_mac_addr, vdev);
    return (0 as u32);
    0 as u32
}

// source line 3196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_pe_sync_callback(mut sync_ind: *mut roam_offload_synch_ind, mut vdev_id: u8, mut ie_len: u16) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_roam_pe_sync_callback\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut new_link_session: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    pe_session = pe_find_session_by_vdev_id((*(wma)).mac_context, vdev_id);
    if (!(!(pe_session).is_null())) {
        new_link_session = ((1 as i32)) != 0;
        status = lim_create_and_fill_link_session((*(wma)).mac_context, vdev_id, sync_ind, ie_len);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO ROAM: pe session creation failed vdev id %d\0".as_ptr()) as *const u8), ((b"cm_roam_pe_sync_callback\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return status;
        }
    }
    status = (((*(wma)).pe_roam_synch_cb).unwrap_unchecked())((*(wma)).mac_context, vdev_id, sync_ind, ie_len, (((1 as i32)) as u32));
    if (((((new_link_session) as i32)) != 0) && ((((0 as u32)) != (status)))) {
        pe_session = pe_find_session_by_vdev_id((*(wma)).mac_context, vdev_id);
        if !(pe_session).is_null() {
            pe_delete_session((*(wma)).mac_context, pe_session);
        }
    }
    return status;
}

// source line 3235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_phymode_on_roam(mut vdev_id: u8, mut sync_ind: *mut roam_offload_synch_ind) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_update_phymode_on_roam\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut link_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut link_chan: wmi_channel = core::mem::zeroed::<wmi_channel>();
    if (!(!(wma).is_null())) {
        return;
    }
    if is_multi_link_roam(sync_ind) {
        mlo_roam_get_bssid_chan_for_link(vdev_id, sync_ind, (((&raw mut (link_bssid))) as *mut qdf_mac_addr), (((&raw mut (link_chan))) as *mut wmi_channel));
        wma_update_phymode_on_roam(wma, (((&raw mut (link_bssid))) as *mut qdf_mac_addr), (((&raw mut (link_chan))) as *mut wmi_channel), (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node));
    } else {
        wma_update_phymode_on_roam(wma, (((&raw mut (*(sync_ind)).bssid)) as *mut qdf_mac_addr), (((&raw mut (*(sync_ind)).chan)) as *mut wmi_channel), (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node));
    }
}

// source line 3260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_fw_to_host_phymode(mut phymode: u32) -> u32 {
    return wma_fw_to_host_phymode(phymode);
}

// source line 3267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_update_peer_phy_mode(mut des_chan: *mut wlan_channel, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return wma_update_bss_peer_phy_mode(des_chan, vdev);
}

