// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_connect_info
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_connect_info.c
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
    pub static mut dev_attr_connect_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"connect_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_connect_info);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::dev_attr_connect_info;

// source line 41
unsafe extern "C" fn wlan_hdd_version_info(mut hdd_ctx: *mut hdd_context, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut ret_val: i32 = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nVERSION DETAILS\n\0".as_ptr()) as *const u8));
    if ((ret_val) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret_val) as i64)); length = __nv; __nv };
    if ((length) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_version_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    ret_val = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"Host Driver Version: %s\nFirmware Version: %d.%d.%d.%d.%d.%d\nHardware Version: %s\n\0".as_ptr()) as *const u8), ((b"5.2.1.127I\0".as_ptr()) as *mut u8), ((*(hdd_ctx)).fw_version_info).major_spid, ((*(hdd_ctx)).fw_version_info).minor_spid, ((*(hdd_ctx)).fw_version_info).siid, ((*(hdd_ctx)).fw_version_info).rel_id, ((*(hdd_ctx)).fw_version_info).crmid, ((*(hdd_ctx)).fw_version_info).sub_id, (((&raw mut (*(hdd_ctx)).target_hw_name)) as *mut u8));
    if ((ret_val) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret_val) as i64)); length = __nv; __nv };
    return length;
}

// source line 87
unsafe extern "C" fn wlan_hdd_add_nss_info(mut conn_info: *mut hdd_connection_info, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut ret_val: i32 = 0 as i32;
    if (((!((hdd_conn_flag::__bf_get_ht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) != 0))) && ((!((hdd_conn_flag::__bf_get_vht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) != 0)))) {
        return length;
    }
    ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"nss = %u\n\0".as_ptr()) as *const u8), ((((*(conn_info)).txrate).nss) as i32));
    if ((ret_val) <= ((0 as i32))) {
        return length;
    }
    length = ((ret_val) as i64);
    return length;
}

// source line 116
unsafe extern "C" fn wlan_hdd_add_ht_cap_info(mut conn_info: *mut hdd_connection_info, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut ht_caps: *mut ieee80211_ht_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_ht_cap);
    let mut length: i64 = (0 as i64);
    let mut ret: i32 = 0 as i32;
    if (!((hdd_conn_flag::__bf_get_ht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) != 0)) {
        return length;
    }
    ht_caps = (((&raw mut (*(conn_info)).ht_caps)) as *mut ieee80211_ht_cap);
    ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"ht_cap_info = %x\nampdu_params_info = %x\nextended_ht_cap_info = %x\ntx_BF_cap_info = %x\nantenna_selection_info = %x\nht_rx_higest = %x\nht_tx_params = %x\n\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ht_caps)).cap_info)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ht_caps)).ampdu_params_info)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ht_caps)).extended_ht_cap_info)) as *const u16)) as i32), core::ptr::read_unaligned(((&raw mut (*(ht_caps)).tx_BF_cap_info)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(ht_caps)).antenna_selection_info)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ht_caps)).mcs)) as *mut ieee80211_mcs_info)).rx_highest)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ht_caps)).mcs)) as *mut ieee80211_mcs_info)).tx_params)) as *const u8)) as i32));
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    length = ((ret) as i64);
    return length;
}

// source line 158
unsafe extern "C" fn wlan_hdd_add_vht_cap_info(mut conn_info: *mut hdd_connection_info, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut vht_caps: *mut ieee80211_vht_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_vht_cap);
    let mut length: i64 = (0 as i64);
    let mut ret: i32 = 0 as i32;
    if (!((hdd_conn_flag::__bf_get_vht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) != 0)) {
        return length;
    }
    vht_caps = (((&raw mut (*(conn_info)).vht_caps)) as *mut ieee80211_vht_cap);
    ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"vht_cap_info = %x\nrx_mcs_map = %x\nrx_highest = %x\ntx_mcs_map = %x\ntx_highest = %x\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(vht_caps)).vht_cap_info)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(vht_caps)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).rx_mcs_map)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(vht_caps)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).rx_highest)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(vht_caps)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).tx_mcs_map)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(vht_caps)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).tx_highest)) as *const u16)) as i32));
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    length = ((ret) as i64);
    return length;
}

// source line 194
unsafe extern "C" fn hdd_auth_type_str(mut auth_type: u32) -> *mut u8 {
    match ((auth_type) as i128) {
        1 => '__kf_sw_1: {
            return ((b"OPEN SYSTEM\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"SHARED KEY\0".as_ptr()) as *mut u8);
        },
        29 => '__kf_sw_1: {
            return ((b"SAE EXT\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"SAE\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"AUTO SWITCH\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WPA\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"WPA PSK\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"WPA NONE\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"RSN\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"RSN PSK\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"FT RSN\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"FT RSN PSK\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WAPI WAI CERTIFICATE\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"WAPI WAI PSK\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"CCKM WPA\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"CCKM RSN\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"RSN PSK SHA256\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"RSN 8021X SHA256\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"FILS SHA256\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"FILS SHA384\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"FT FILS SHA256\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"FT FILS SHA384\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"DPP RSN\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"OWE\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"SUITEB EAP SHA256\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"SUITEB EAP SHA384\0".as_ptr()) as *mut u8);
        },
        26 => '__kf_sw_1: {
            return ((b"OSEN\0".as_ptr()) as *mut u8);
        },
        30 => '__kf_sw_1: {
            return ((b"FT SAE EXT\0".as_ptr()) as *mut u8);
        },
        27 => '__kf_sw_1: {
            return ((b"FT SAE\0".as_ptr()) as *mut u8);
        },
        28 => '__kf_sw_1: {
            return ((b"FT Suite B SHA384\0".as_ptr()) as *mut u8);
        },
        31 => '__kf_sw_1: {
            return ((b"NUM OF SUPPORT AUTH TYPE\0".as_ptr()) as *mut u8);
        },
        255 => '__kf_sw_1: {
            return ((b"FAILED\0".as_ptr()) as *mut u8);
        },
        0 => '__kf_sw_1: {
            return ((b"NONE\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 278
unsafe extern "C" fn hdd_dot11_mode_str(mut dot11mode: u32) -> *mut u8 {
    match ((dot11mode) as i128) {
        1 => '__kf_sw_1: {
            return ((b"DOT11 MODE 11A\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"DOT11 MODE 11B\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"DOT11 MODE 11G\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"DOT11 MODE 11N\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"DOT11 MODE 11AC\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"DOT11 MODE AUTO\0".as_ptr()) as *mut u8);
        },
        0 => '__kf_sw_1: {
            return ((b"DOT11 MODE 11ABG\0".as_ptr()) as *mut u8);
        },
        10 | 11 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11AX\0".as_ptr()) as *mut u8);
        },
        12 | 13 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11BE\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 308
unsafe extern "C" fn hdd_curr_hw_mode_str(mut curr_hw_mode: u8) -> *mut u8 {
    match ((((curr_hw_mode) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"HW MODE SINGLE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"HW MODE DBS\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"HW MODE SBS PASSIVE\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"HW MODE SBS\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HW MODE DBS SBS\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"HW MODE DBS OR SBS\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"HW MODE DBS 2g/5g\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"HW MODE 2g phyB\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"HW MODE EMLSR\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"HW MODE EMLSR AUX SINGLE\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"HW MODE EMLSR AUX SPLIT\0".as_ptr()) as *mut u8);
        },
        255 => '__kf_sw_1: {
            return ((b"HW MODE INVALID\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 348
unsafe extern "C" fn wlan_hdd_connect_info(mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut len: u32 = (0 as u32);
    let mut length: i64 = (0 as i64);
    let mut conn_info: *mut hdd_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_connection_info);
    let mut tx_bit_rate: u32 = 0 as u32;
    let mut rx_bit_rate: u32 = 0 as u32;
    let mut is_legacy: bool = ((0 as i32)) != 0;
    let mut is_standby: bool = ((0 as i32)) != 0;
    let mut curr_hw_mode: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        len = ((scnprintf(buf, ((buf_avail_len) as u64), ((b"STA is not connected\n\0".as_ptr()) as *const u8))) as u32);
        if ((len) >= ((0 as u32))) {
            return length;
        }
    }
    hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (((((*(adapter)).deflink) == ((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)))) && (((((*(hdd_sta_ctx)).conn_info).ieee_link_id) == ((255 as i32))))) {
        len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"CONNECTION DETAILS: Non-ML connection\n\0".as_ptr()) as *const u8))) as u32);
        is_legacy = ((1 as i32)) != 0;
    } else {
        len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"CONNECTION DETAILS: ML connection\n\0".as_ptr()) as *const u8))) as u32);
    }
    if ((len) <= ((0 as u32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((len) as i64)); length = __nv; __nv };
    if ((length) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_connect_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((88 as i32)) as u32), ((b"wlan_hdd_connect_info\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return length;
    }
    curr_hw_mode = ((ucfg_policy_mgr_find_current_hw_mode(wlan_vdev_get_psoc(vdev))) as u8);
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"wlan_hdd_connect_info\0".as_ptr()) as *const u8));
    len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"ssid: %s\nbssid: %pM\nconnect_time: %s\nauth_time: %s\nlast_auth_type: %s\ndot11mode: %s\ncurrent HW mode: %s\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(hdd_sta_ctx)).conn_info).last_ssid).SSID).ssId)) as *mut u8), (((&raw mut (((*(hdd_sta_ctx)).conn_info).bssid).bytes)) as *mut u8), (((&raw mut ((*(hdd_sta_ctx)).conn_info).connect_time)) as *mut u8), (((&raw mut ((*(hdd_sta_ctx)).conn_info).auth_time)) as *mut u8), hdd_auth_type_str(((*(hdd_sta_ctx)).conn_info).last_auth_type), hdd_dot11_mode_str(((*(hdd_sta_ctx)).conn_info).dot11mode), hdd_curr_hw_mode_str(curr_hw_mode))) as u32);
    if ((len) <= ((0 as u32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((len) as i64)); length = __nv; __nv };
    if ((length) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_connect_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
            hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            conn_info = (((&raw mut (*(hdd_sta_ctx)).conn_info)) as *mut hdd_connection_info);
            if (((!(is_legacy))) && ((((*(conn_info)).ieee_link_id) == ((255 as i32))))) {
                continue '__kf_loop_1;
            }
            if (!(is_legacy)) {
                len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"\nlink_id: %d\n\0".as_ptr()) as *const u8), (*(conn_info)).ieee_link_id)) as u32);
                if ((len) <= ((0 as u32))) {
                    return length;
                }
                { let __old = length; let __nv = __old.wrapping_add(((len) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"No sufficient buf_avail_len\0".as_ptr()) as *const u8));
                    return buf_avail_len;
                }
                if (((((((*(link_info)).vdev_id) as i32)) == ((255 as i32)))) && ((((*(conn_info)).ieee_link_id) != ((255 as i32))))) {
                    is_standby = ((1 as i32)) != 0;
                } else {
                    is_standby = ((0 as i32)) != 0;
                }
                len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"stand-by link: %d\n\0".as_ptr()) as *const u8), ((is_standby) as i32))) as u32);
                if ((len) <= ((0 as u32))) {
                    return length;
                }
                { let __old = length; let __nv = __old.wrapping_add(((len) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"No sufficient buf_avail_len\0".as_ptr()) as *const u8));
                    return buf_avail_len;
                }
            }
            if (((!(is_standby))) && ((((hdd_cm_is_vdev_roaming(link_info)) as i32)) != 0)) {
                len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"Roaming is in progress\0".as_ptr()) as *const u8))) as u32);
                if ((len) <= ((0 as u32))) {
                    return length;
                }
                { let __old = length; let __nv = __old.wrapping_add(((len) as i64)); length = __nv; __nv };
            }
            tx_bit_rate = cfg80211_calculate_bitrate((((&raw mut (*(conn_info)).txrate)) as *mut rate_info));
            rx_bit_rate = cfg80211_calculate_bitrate((((&raw mut (*(conn_info)).rxrate)) as *mut rate_info));
            len = ((scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"freq: %u\nch_width: %s\nsignal: %ddBm\ntx_bit_rate: %u\nrx_bit_rate: %u\nlast_auth_type: %s\ndot11mode: %s\n\0".as_ptr()) as *const u8), (*(conn_info)).chan_freq, hdd_ch_width_str((*(conn_info)).ch_width), (((*(conn_info)).signal) as i32), tx_bit_rate, rx_bit_rate, hdd_auth_type_str((*(conn_info)).last_auth_type), hdd_dot11_mode_str((*(conn_info)).dot11mode))) as u32);
            if ((len) <= ((0 as u32))) {
                return length;
            }
            { let __old = length; let __nv = __old.wrapping_add(((len) as i64)); length = __nv; __nv };
            if ((length) >= (buf_avail_len)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"No sufficient buf_avail_len\0".as_ptr()) as *const u8));
                return buf_avail_len;
            }
            { let __old = length; let __nv = __old.wrapping_add(wlan_hdd_add_nss_info(conn_info, (buf).wrapping_offset((length) as isize), ((buf_avail_len).wrapping_sub(length)))); length = __nv; __nv };
            if ((length) >= (buf_avail_len)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"No sufficient buf_avail_len\0".as_ptr()) as *const u8));
                return buf_avail_len;
            }
            { let __old = length; let __nv = __old.wrapping_add(wlan_hdd_add_ht_cap_info(conn_info, (buf).wrapping_offset((length) as isize), ((buf_avail_len).wrapping_sub(length)))); length = __nv; __nv };
            if ((length) >= (buf_avail_len)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"No sufficient buf_avail_len\0".as_ptr()) as *const u8));
                return buf_avail_len;
            }
            { let __old = length; let __nv = __old.wrapping_add(wlan_hdd_add_vht_cap_info(conn_info, (buf).wrapping_offset((length) as isize), ((buf_avail_len).wrapping_sub(length)))); length = __nv; __nv };
            if is_legacy {
                return length;
            }
        }
    }
    return length;
}

// source line 622
unsafe extern "C" fn wlan_hdd_current_time_info(mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = 0 as i64;
    let mut time_buffer: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut ret_val: i32 = 0 as i32;
    qdf_get_time_of_the_day_in_hr_min_sec_usec((((&raw mut (time_buffer))) as *mut u8), (((24u64)) as i32));
    ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nTime at which this file generated = %s\n\0".as_ptr()) as *const u8), (((&raw mut (time_buffer))) as *mut u8));
    if ((ret_val) < ((0 as i32))) {
        return (0 as i64);
    }
    length = ((ret_val) as i64);
    return length;
}

// source line 640
unsafe extern "C" fn __show_connect_info(mut net_dev: *mut net_device, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut len: i64 = 0 as i64;
    let mut ret_val: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        len = wlan_hdd_current_time_info(buf, buf_avail_len);
        if ((len) >= (buf_avail_len)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"__show_connect_info\0".as_ptr()) as *const u8));
            len = buf_avail_len;
            break '__lbl_exit;
        }
        ret_val = __hdd_validate_adapter(adapter, ((b"__show_connect_info\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret_val)) {
            return len;
        }
        if (((*(adapter)).device_mode) != ((0 as u32))) {
            ret_val = scnprintf((buf).wrapping_offset((len) as isize), ((((buf_avail_len).wrapping_sub(len))) as u64), ((b"Interface is not operating STA Mode\n\0".as_ptr()) as *const u8));
            if ((ret_val) <= ((0 as i32))) {
                break '__lbl_exit;
            }
            { let __old = len; let __nv = __old.wrapping_add(((ret_val) as i64)); len = __nv; __nv };
            break '__lbl_exit;
        }
        if ((len) >= (buf_avail_len)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"__show_connect_info\0".as_ptr()) as *const u8));
            len = buf_avail_len;
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__show_connect_info\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret_val)) {
            break '__lbl_exit;
        }
        { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_version_info(hdd_ctx, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
        if ((len) >= (buf_avail_len)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"__show_connect_info\0".as_ptr()) as *const u8));
            len = buf_avail_len;
            break '__lbl_exit;
        }
        { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_connect_info(adapter, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return len;
    0 as i64
}

// source line 696
unsafe extern "C" fn show_connect_info(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = 0 as i64;
    let mut buf_avail_len: i64 = (((4096 as i32)) as i64);
    err_size = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"show_connect_info\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __show_connect_info(net_dev, buf, buf_avail_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"show_connect_info\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_connect_info_interface_create(mut adapter: *mut hdd_adapter) {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_connect_info))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create connect_info sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_connect_info_interface_create\0".as_ptr()) as *const u8));
    }
}

// source line 727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_connect_info_interface_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_connect_info))) as *mut device_attribute)) as *const device_attribute));
}

