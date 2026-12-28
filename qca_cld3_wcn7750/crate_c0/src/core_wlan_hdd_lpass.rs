// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_lpass
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
unsafe extern "C" fn wlan_hdd_get_channel_info(mut hdd_ctx: *mut hdd_context, mut chan_info: *mut svc_channel_info, mut chan_freq: u32) {
    let mut reg_info_1: u32 = 0 as u32;
    let mut reg_info_2: u32 = 0 as u32;
    let mut status: u32 = (((16 as i32)) as u32);
    status = sme_get_reg_info((*(hdd_ctx)).mac_handle, chan_freq, (((&raw mut (reg_info_1))) as *mut u32), (((&raw mut (reg_info_2))) as *mut u32));
    if ((status) != ((0 as u32))) {
        return;
    }
    (*(chan_info)).mhz = chan_freq;
    (*(chan_info)).band_center_freq1 = (*(chan_info)).mhz;
    (*(chan_info)).band_center_freq2 = (0 as u32);
    (*(chan_info)).info = (0 as u32);
    if (((((2 as i32)) as u32)) == (wlan_reg_get_channel_state_for_pwrmode((*(hdd_ctx)).pdev, chan_freq, (0 as i32)))) {
        { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((1024 as u32))); *__lp = __nv; __nv };
    }
    hdd_update_channel_bw_info(hdd_ctx, chan_freq, ((chan_info) as *mut core::ffi::c_void));
    (*(chan_info)).reg_info_1 = reg_info_1;
    (*(chan_info)).reg_info_2 = reg_info_2;
}

// source line 83
unsafe extern "C" fn wlan_hdd_gen_wlan_status_pack(mut data: *mut wlan_status_data, mut link_info: *mut wlan_hdd_link_info, mut sta_ctx: *mut hdd_station_ctx, mut is_on: u8, mut is_connected: u8) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut i: i32 = 0 as i32;
    let mut chan_id: u32 = 0 as u32;
    let mut chan_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut chan_freq_len: u32 = 0 as u32;
    let mut chan_info: *mut svc_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut svc_channel_info);
    let mut lpass_support: bool = false;
    let mut wls_6ghz_capable: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    if (!(!(data).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data pointer\0".as_ptr()) as *const u8), ((b"wlan_hdd_gen_wlan_status_pack\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(link_info).is_null())) {
        if (is_on) != 0 {
            (*(data)).lpss_support = (0 as u8);
            (*(data)).is_on = is_on;
            return (0 as i32);
        }
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter pointer\0".as_ptr()) as *const u8), ((b"wlan_hdd_gen_wlan_status_pack\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"wlan_hdd_gen_wlan_status_pack\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    adapter = (*(link_info)).adapter;
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = ucfg_mlme_get_lpass_support((*(hdd_ctx)).psoc, (((&raw mut (lpass_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get LPASS support config\0".as_ptr()) as *const u8), ((b"wlan_hdd_gen_wlan_status_pack\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    ucfg_mlme_get_wls_6ghz_cap((*(hdd_ctx)).psoc, (((&raw mut (wls_6ghz_capable))) as *mut bool));
    if ((((((*(hdd_ctx)).lpss_support) as i32)) != 0) && ((((lpass_support) as i32)) != 0)) {
        (*(data)).lpss_support = (((1 as i32)) as u8);
    } else {
        (*(data)).lpss_support = (0 as u8);
    }
    chan_freq_list = ((__qdf_mem_malloc((512 as u64), ((b"wlan_hdd_gen_wlan_status_pack\0".as_ptr()) as *const u8), (((130 as i32)) as u32))) as *mut u32);
    if (!(!(chan_freq_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    chan_freq_len = (((128 as i32)) as u32);
    sme_get_cfg_valid_channels(chan_freq_list, (((&raw mut (chan_freq_len))) as *mut u32));
    (*(data)).numChannels = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (chan_freq_len))) { break '__kf_loop_1; }
            if (((!(wls_6ghz_capable))) && ((((wlan_reg_is_6ghz_chan_freq((((*(chan_freq_list).wrapping_offset((i) as isize))) as u16))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            chan_id = ((wlan_reg_freq_to_chan((*(hdd_ctx)).pdev, (*(chan_freq_list).wrapping_offset((i) as isize)))) as u32);
            if (!((chan_id) != 0)) {
                continue '__kf_loop_1;
            }
            chan_info = (((((((&raw mut (*(data)).channel_info)) as *mut svc_channel_info)).wrapping_offset(((*(data)).numChannels) as isize))) as *mut svc_channel_info);
            (*((((&raw mut (*(data)).channel_list)) as *mut u8)).wrapping_offset(((*(data)).numChannels) as isize)) = ((chan_id) as u8);
            (*(chan_info)).chan_id = chan_id;
            wlan_hdd_get_channel_info(hdd_ctx, chan_info, (*(chan_freq_list).wrapping_offset((i) as isize)));
            { let __lp = ((&raw mut (*(data)).numChannels)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    __qdf_mem_free(((chan_freq_list) as *mut core::ffi::c_void));
    wlan_reg_get_cc_and_src((*(hdd_ctx)).psoc, (((&raw mut (*(data)).country_code)) as *mut u8));
    (*(data)).is_on = is_on;
    (*(data)).vdev_id = (*(link_info)).vdev_id;
    (*(data)).vdev_mode = (*(adapter)).device_mode;
    if !(sta_ctx).is_null() {
        (*(data)).is_connected = is_connected;
        (*(data)).rssi = (*(link_info)).rssi;
        (*(data)).freq = ((*(sta_ctx)).conn_info).chan_freq;
        if (((32 as i32)) >= (((core::ptr::read_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).length)) as *const u8)) as i32))) {
            (*(data)).ssid_len = core::ptr::read_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).length)) as *const u8);
            memcpy((((((&raw mut (*(data)).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).length)) as *const u8)) as u64));
        }
        memcpy((((((&raw mut (*(data)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
    }
    return (0 as i32);
}

// source line 194
unsafe extern "C" fn wlan_hdd_gen_wlan_version_pack(mut data: *mut wlan_version_data, mut fw_version: u32, mut chip_id: u32, mut chip_name: *const u8) -> i32 {
    if (!(!(data).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data pointer\0".as_ptr()) as *const u8), ((b"wlan_hdd_gen_wlan_version_pack\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(data)).chip_id = chip_id;
    sized_strscpy((((&raw mut (*(data)).chip_name)) as *mut u8), chip_name, (((16 as i32)) as u64));
    if (strncmp(chip_name, ((b"Unknown\0".as_ptr()) as *const u8), (((7 as i32)) as u64))) != 0 {
        sized_strscpy((((&raw mut (*(data)).chip_from)) as *mut u8), ((b"Qualcomm\0".as_ptr()) as *const u8), (((16 as i32)) as u64));
    } else {
        sized_strscpy((((&raw mut (*(data)).chip_from)) as *mut u8), ((b"Unknown\0".as_ptr()) as *const u8), (((16 as i32)) as u64));
    }
    sized_strscpy((((&raw mut (*(data)).host_version)) as *mut u8), ((b"5.2.1.127I\0".as_ptr()) as *const u8), (((16 as i32)) as u64));
    scnprintf((((&raw mut (*(data)).fw_version)) as *mut u8), (((16 as i32)) as u64), ((b"%d.%d.%d.%d\0".as_ptr()) as *const u8), ((((fw_version) & ((4026531840 as u32)))) >> (((28 as i32)) as u32)), ((((fw_version) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)), ((((fw_version) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32)), ((fw_version) & ((((32767 as i32)) as u32))));
    return (0 as i32);
}

// source line 230
unsafe extern "C" fn wlan_hdd_send_status_pkg(mut link_info: *mut wlan_hdd_link_info, mut sta_ctx: *mut hdd_station_ctx, mut is_on: u8, mut is_connected: u8) {
    let mut ret: i32 = (0 as i32);
    let mut data: *mut wlan_status_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_status_data);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_send_status_pkg\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        return;
    }
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4288u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4288u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlan_status_data);
    if (!(!(data).is_null())) {
        return;
    }
    if (is_on) != 0 {
        ret = wlan_hdd_gen_wlan_status_pack(data, link_info, sta_ctx, is_on, is_connected);
    }
    if (!((ret) != 0)) {
        wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (262 as i32), ((data) as *mut core::ffi::c_void), (((4288u64)) as i32));
    }
    kfree(((data) as *const core::ffi::c_void));
}

// source line 271
unsafe extern "C" fn wlan_hdd_send_version_pkg(mut fw_version: u32, mut chip_id: u32, mut chip_name: *const u8) {
    let mut ret: i32 = (0 as i32);
    let mut data: wlan_version_data = core::mem::zeroed::<wlan_version_data>();
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_send_version_pkg\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        return;
    }
    memset((((((&raw mut (data))) as *mut wlan_version_data)) as *mut core::ffi::c_void), (0 as i32), (68u64));
    ret = wlan_hdd_gen_wlan_version_pack((((&raw mut (data))) as *mut wlan_version_data), fw_version, chip_id, chip_name);
    if (!((ret) != 0)) {
        wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (263 as i32), (((((&raw mut (data))) as *mut wlan_version_data)) as *mut core::ffi::c_void), (((68u64)) as i32));
    }
}

// source line 303
#[inline(always)]
unsafe extern "C" fn wlan_hdd_send_scan_intf_info(mut link_info: *mut wlan_hdd_link_info) {
    wlan_hdd_send_status_pkg(link_info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx), (((1 as i32)) as u8), (0 as u8));
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_target_config(mut hdd_ctx: *mut hdd_context, mut target_config: *mut wma_tgt_cfg) {
    (*(hdd_ctx)).lpss_support = (*(target_config)).lpss_support;
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_populate_cds_config(mut cds_config: *mut cds_config_info, mut hdd_ctx: *mut hdd_context) {
    let mut lpass_support: bool = ((0 as i32)) != 0;
    let mut status: u32 = ucfg_mlme_get_lpass_support((*(hdd_ctx)).psoc, (((&raw mut (lpass_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get LPASS support config\0".as_ptr()) as *const u8), ((b"hdd_lpass_populate_cds_config\0".as_ptr()) as *const u8));
    }
    (*(cds_config)).is_lpass_enabled = lpass_support;
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_populate_pmo_config(mut pmo_config: *mut pmo_psoc_cfg, mut hdd_ctx: *mut hdd_context) {
    let mut lpass_support: bool = ((0 as i32)) != 0;
    let mut status: u32 = ucfg_mlme_get_lpass_support((*(hdd_ctx)).psoc, (((&raw mut (lpass_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get LPASS support config\0".as_ptr()) as *const u8), ((b"hdd_lpass_populate_pmo_config\0".as_ptr()) as *const u8));
    }
    (*(pmo_config)).lpass_enable = lpass_support;
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_notify_connect(mut link_info: *mut wlan_hdd_link_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    if (*(link_info)).rssi_send {
        return;
    }
    if cds_is_driver_unloading() {
        return;
    }
    (*(link_info)).rssi_send = ((1 as i32)) != 0;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    wlan_hdd_send_status_pkg(link_info, sta_ctx, (((1 as i32)) as u8), (((1 as i32)) as u8));
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_notify_disconnect(mut link_info: *mut wlan_hdd_link_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    (*(link_info)).rssi_send = ((0 as i32)) != 0;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    wlan_hdd_send_status_pkg(link_info, sta_ctx, (((1 as i32)) as u8), (0 as u8));
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_notify_mode_change(mut link_info: *mut wlan_hdd_link_info) {
    if (((*((*(link_info)).adapter)).device_mode) != ((0 as u32))) {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending Lpass mode change notification\0".as_ptr()) as *const u8));
    wlan_hdd_send_scan_intf_info(link_info);
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_notify_wlan_version(mut hdd_ctx: *mut hdd_context) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    wlan_hdd_send_version_pkg((*(hdd_ctx)).target_fw_version, (*(hdd_ctx)).target_hw_version, (((((&raw mut (*(hdd_ctx)).target_hw_name)) as *mut u8)) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_notify_start(mut link_info: *mut wlan_hdd_link_info) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*((*(link_info)).adapter)).device_mode) != ((0 as u32))) {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending Start Lpass notification\0".as_ptr()) as *const u8));
    wlan_hdd_send_scan_intf_info(link_info);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_notify_stop(mut hdd_ctx: *mut hdd_context) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending Lpass stop notification\0".as_ptr()) as *const u8));
    wlan_hdd_send_status_pkg((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx), (0 as u8), (0 as u8));
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lpass_is_supported(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut lpass_support: bool = ((0 as i32)) != 0;
    let mut status: u32 = ucfg_mlme_get_lpass_support((*(hdd_ctx)).psoc, (((&raw mut (lpass_support))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get LPASS support config\0".as_ptr()) as *const u8), ((b"hdd_lpass_is_supported\0".as_ptr()) as *const u8));
    }
    return lpass_support;
}

