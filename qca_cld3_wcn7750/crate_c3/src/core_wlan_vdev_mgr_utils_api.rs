// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mgr_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/src/wlan_vdev_mgr_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_vdev_mlme_set_ratemask_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_vdev_mlme_set_ratemask_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_vdev_mlme_set_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_vdev_mlme_set_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_vdev_mlme_get_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_vdev_mlme_get_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_vdev_get_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_vdev_get_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_util_vdev_peer_set_param_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_util_vdev_peer_set_param_send ; .previous");

// source line 41
unsafe extern "C" fn vdev_mgr_config_ratemask_update(mut vdev_id: u8, mut rate_params: *mut vdev_ratemask_params, mut param: *mut config_ratemask_params, mut index: u8) -> u32 {
    (*(param)).vdev_id = vdev_id;
    (*(param)).r#type = index;
    (*(param)).lower32 = (*(rate_params)).lower32;
    (*(param)).lower32_2 = (*(rate_params)).lower32_2;
    (*(param)).higher32 = (*(rate_params)).higher32;
    (*(param)).higher32_2 = (*(rate_params)).higher32_2;
    return (0 as u32);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_get_cdp_txrx_subtype(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut qdf_opmode: u32 = 0 as u32;
    let mut cdp_txrx_subtype: u32 = 0 as u32;
    qdf_opmode = wlan_vdev_mlme_get_opmode(vdev);
    match ((qdf_opmode) as i128) {
        7 => '__kf_sw_1: {
            cdp_txrx_subtype = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cdp_txrx_subtype = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            cdp_txrx_subtype = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cdp_txrx_subtype = (0 as u32);
        },
    }
    return cdp_txrx_subtype;
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_get_cdp_txrx_opmode(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut qdf_opmode: u32 = 0 as u32;
    let mut cdp_txrx_opmode: u32 = 0 as u32;
    qdf_opmode = wlan_vdev_mlme_get_opmode(vdev);
    match ((qdf_opmode) as i128) {
        0 => '__kf_sw_1: {
            cdp_txrx_opmode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cdp_txrx_opmode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            cdp_txrx_opmode = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            cdp_txrx_opmode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cdp_txrx_opmode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            cdp_txrx_opmode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            cdp_txrx_opmode = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            cdp_txrx_opmode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            cdp_txrx_opmode = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            cdp_txrx_opmode = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cdp_txrx_opmode = (0 as u32);
        },
    }
    return cdp_txrx_opmode;
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mlme_set_ratemask_config(mut vdev_mlme: *mut vdev_mlme_obj, mut index: u8) -> u32 {
    let mut rm_param: config_ratemask_params = { let mut __init: config_ratemask_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut vdev_id: u8 = 0 as u8;
    let mut rate_info: *mut vdev_mlme_rate_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_rate_info);
    let mut rate_params: *mut vdev_ratemask_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_ratemask_params);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV MLME is NULL\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mlme_set_ratemask_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    rate_info = (((&raw mut ((*(vdev_mlme)).mgmt).rate_info)) as *mut vdev_mlme_rate_info);
    rate_params = (((((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))) as *mut vdev_ratemask_params);
    vdev_mgr_config_ratemask_update(vdev_id, rate_params, (((&raw mut (rm_param))) as *mut config_ratemask_params), index);
    return tgt_vdev_mgr_config_ratemask_cmd_send(vdev_mlme, (((&raw mut (rm_param))) as *mut config_ratemask_params));
}

// source line 160
unsafe extern "C" fn tgt_vdev_mgr_vdev_set_param_wrapper(mut vdev_mlme: *mut vdev_mlme_obj, mut param_id: u32, mut mlme_cfg: wlan_vdev_mgr_cfg) -> u32 {
    let mut id: u8 = 0 as u8;
    let mut count: u8 = (0 as u8);
    let mut is_mbss_enabled: bool = false;
    let mut is_cmn_param: bool = ((0 as i32)) != 0;
    let mut vdev_bmap: u64 = (0 as u64);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mbss: *mut vdev_mlme_mbss_11ax = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mbss_11ax);
    let mut param1: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut param2: multiple_vdev_set_param = { let mut __init: multiple_vdev_set_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    let mut status: u32 = (0 as u32);
    mbss = (((&raw mut ((*(vdev_mlme)).mgmt).mbss_11ax)) as *mut vdev_mlme_mbss_11ax);
    is_mbss_enabled = ((if ((((*(mbss)).mbssid_flags) & ((((1 as i32)) as u32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    if is_mbss_enabled {
        vdev_bmap = (*(mbss)).vdev_bmap;
        is_cmn_param = (*(mbss)).is_cmn_param;
    }
    if (((!(is_mbss_enabled))) || ((!(is_cmn_param)))) {
        (param1).param_id = param_id;
        (param1).vdev_id = ((wlan_vdev_get_id((*(vdev_mlme)).vdev)) as u32);
        (param1).param_value = (mlme_cfg).value;
        return tgt_vdev_mgr_set_param_send(vdev_mlme, (((&raw mut (param1))) as *mut vdev_set_params));
    }
    if (((((is_cmn_param) as i32)) != 0) && ((vdev_bmap) != 0)) {
        pdev = wlan_vdev_get_pdev((*(vdev_mlme)).vdev);
        (param2).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
        (param2).param_id = param_id;
        (param2).param_value = (mlme_cfg).value;
        {
            id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
                if __qdf_test_bit(((id) as u32), (((&raw mut (vdev_bmap))) as *mut u64)) {
                    (*((((&raw mut (param2).vdev_ids)) as *mut u32)).wrapping_offset((count) as isize)) = ((id) as u32);
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
        (param2).num_vdevs = ((count) as u32);
        status = tgt_vdev_mgr_multiple_vdev_set_param(pdev, (((&raw mut (param2))) as *mut multiple_vdev_set_param));
        (*(mbss)).vdev_bmap = (0 as u64);
    }
    (*(mbss)).is_cmn_param = ((0 as i32)) != 0;
    return status;
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mlme_set_param(mut vdev_mlme: *mut vdev_mlme_obj, mut param_id: u32, mut mlme_cfg: wlan_vdev_mgr_cfg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_proto: *mut vdev_mlme_proto = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_proto);
    let mut mlme_mgmt: *mut vdev_mlme_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mgmt);
    let mut inactivity_params: *mut vdev_mlme_inactivity_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_inactivity_params);
    let mut is_wmi_cmd: bool = ((0 as i32)) != 0;
    let mut ret: i32 = (0 as i32);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV MLME is NULL\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mlme_set_param\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = (*(vdev_mlme)).vdev;
    mlme_proto = (((&raw mut (*(vdev_mlme)).proto)) as *mut vdev_mlme_proto);
    mlme_mgmt = (((&raw mut (*(vdev_mlme)).mgmt)) as *mut vdev_mlme_mgmt);
    inactivity_params = (((&raw mut (*(mlme_mgmt)).inactivity_params)) as *mut vdev_mlme_inactivity_params);
    match ((param_id) as i128) {
        0 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).dtim_period = (((mlme_cfg).value) as u8);
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).slot_time = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).protection_mode = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).beacon_interval = (((mlme_cfg).value) as u16);
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).ldpc = (((mlme_cfg).value) as u8);
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).nss = (((mlme_cfg).value) as u8);
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ((*(mlme_proto)).generic).tsfadjust = wlan_vdev_mgr_cfg::__fld_get_tsf((((&raw mut (mlme_cfg))) as *const wlan_vdev_mgr_cfg));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ((*(mlme_proto)).sta).assoc_id = (((mlme_cfg).value) as u16);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).caps = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).subfer = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).mubfer = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).subfee = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).mubfee = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).implicit_bf = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).sounding_dimension = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            ((*(mlme_proto)).vht_info).bfee_sts_cap = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            ((*(mlme_proto)).ht_info).ht_caps = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            ((*(mlme_proto)).he_ops_info).he_ops = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        76 => '__kf_sw_1: {
            ((*(mlme_proto)).eht_ops_info).eht_ops = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).rts_threshold = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).frag_threshold = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).probe_delay = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).repeat_probe_time = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).drop_unencry = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).tx_pwrlimit = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).tx_power = (((mlme_cfg).value) as u8);
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).ampdu = (((mlme_cfg).value) as u16);
            (mlme_cfg).value = (((((mlme_cfg).value) << (((8 as i32)) as u32))).wrapping_add((((255 as i32)) as u32)));
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).ampdu = (((mlme_cfg).value) as u16);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).amsdu = (((mlme_cfg).value) as u8);
            (mlme_cfg).value = (((((mlme_cfg).value) << (((8 as i32)) as u32))).wrapping_add((((255 as i32)) as u32)));
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).amsdu = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            (*(inactivity_params)).bmiss_first_bcnt = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            (*(inactivity_params)).bmiss_final_bcnt = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            (*(inactivity_params)).keepalive_min_idle_inactive_time_secs = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            (*(inactivity_params)).keepalive_max_idle_inactive_time_secs = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            (*(inactivity_params)).keepalive_max_unresponsive_time_secs = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            ((*(mlme_mgmt)).rate_info).rate_flags = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            ((*(mlme_mgmt)).rate_info).per_band_tx_mgmt_rate = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            ((*(mlme_mgmt)).rate_info).max_rate = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        41 => '__kf_sw_1: {
            ((*(mlme_mgmt)).rate_info).tx_mgmt_rate = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            ((*(mlme_mgmt)).rate_info).rtscts_tx_rate = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            ((*(mlme_mgmt)).chainmask_info).tx_chainmask = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        45 => '__kf_sw_1: {
            ((*(mlme_mgmt)).chainmask_info).rx_chainmask = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            ((*(mlme_mgmt)).powersave_info).packet_powersave = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            ((*(mlme_mgmt)).powersave_info).max_li_of_moddtim = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            ((*(mlme_mgmt)).powersave_info).dyndtim_cnt = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            ((*(mlme_mgmt)).powersave_info).listen_interval = (mlme_cfg).value;
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            ((*(mlme_mgmt)).powersave_info).moddtim_cnt = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        53 => '__kf_sw_1: {
            ((*(mlme_mgmt)).mbss_11ax).profile_idx = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        54 => '__kf_sw_1: {
            ((*(mlme_mgmt)).mbss_11ax).profile_num = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        55 => '__kf_sw_1: {
            ((*(mlme_mgmt)).mbss_11ax).mbssid_flags = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        56 => '__kf_sw_1: {
            ((*(mlme_mgmt)).mbss_11ax).vdevid_trans = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ssid_cfg((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut wlan_ssid)).length)) as *const u8)) as i32)) <= ((32 as i32))) {
                qdf_mem_copy((((((&raw mut ((*(mlme_mgmt)).generic).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ssid_cfg((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut wlan_ssid)).ssid)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ssid_cfg((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut wlan_ssid)).length)) as *const u8)) as u32));
                ((*(mlme_mgmt)).generic).ssid_len = core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ssid_cfg((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut wlan_ssid)).length)) as *const u8);
            } else {
                ((*(mlme_mgmt)).generic).ssid_len = (0 as u8);
            }
            break '__kf_sw_1;
        },
        57 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut ((*(mlme_mgmt)).mbss_11ax).trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), ((((wlan_vdev_mgr_cfg::__fld_ptr_trans_bssid((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        58 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).r#type = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        59 => '__kf_sw_1: {
            ((*(mlme_mgmt)).generic).subtype = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            ((*(mlme_proto)).sta).uapsd_cfg = (((mlme_cfg).value) as u16);
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            ((*(mlme_mgmt)).generic).tx_encap_type = (((mlme_cfg).value) as u8);
            tgt_vdev_mgr_set_tx_rx_decap_type(vdev_mlme, (((61 as i32)) as u32), (mlme_cfg).value);
            break '__kf_sw_1;
        },
        62 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            ((*(mlme_mgmt)).generic).rx_decap_type = (((mlme_cfg).value) as u8);
            tgt_vdev_mgr_set_tx_rx_decap_type(vdev_mlme, (((62 as i32)) as u32), (mlme_cfg).value);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).index)) as *const u8)) as i32)) < ((5 as i32))) {
                ((*((((&raw mut ((*(mlme_mgmt)).rate_info).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).index)) as *const u8)) as isize))).lower32 = core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).value)) as *const u32);
            }
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).index)) as *const u8)) as i32)) < ((5 as i32))) {
                ((*((((&raw mut ((*(mlme_mgmt)).rate_info).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).index)) as *const u8)) as isize))).higher32 = core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).value)) as *const u32);
            }
            break '__kf_sw_1;
        },
        66 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).index)) as *const u8)) as i32)) < ((5 as i32))) {
                ((*((((&raw mut ((*(mlme_mgmt)).rate_info).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).index)) as *const u8)) as isize))).lower32_2 = core::ptr::read_unaligned(((&raw mut (*((wlan_vdev_mgr_cfg::__fld_ptr_ratemask((((&raw mut (mlme_cfg))) as *mut wlan_vdev_mgr_cfg))) as *mut ratemask_cfg)).value)) as *const u32);
            }
            break '__kf_sw_1;
        },
        67 => '__kf_sw_1: {
            ((*(mlme_mgmt)).rate_info).bcn_tx_rate = (mlme_cfg).value;
            break '__kf_sw_1;
        },
        68 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        70 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        71 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        72 => '__kf_sw_1: {
            ((*(mlme_mgmt)).chainmask_info).num_tx_chain = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        73 => '__kf_sw_1: {
            ((*(mlme_mgmt)).chainmask_info).num_rx_chain = (((mlme_cfg).value) as u8);
            break '__kf_sw_1;
        },
        74 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        75 => '__kf_sw_1: {
            is_wmi_cmd = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if is_wmi_cmd {
        ret = ((tgt_vdev_mgr_vdev_set_param_wrapper(vdev_mlme, param_id, mlme_cfg)) as i32);
    }
    return ((ret) as u32);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mlme_get_param(mut vdev_mlme: *mut vdev_mlme_obj, mut param_id: u32, mut value: *mut u32) {
    let mut mlme_proto: *mut vdev_mlme_proto = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_proto);
    let mut mlme_mgmt: *mut vdev_mlme_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_mgmt);
    let mut inactivity_params: *mut vdev_mlme_inactivity_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_inactivity_params);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV MLME is NULL\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mlme_get_param\0".as_ptr()) as *const u8));
        return;
    }
    mlme_proto = (((&raw mut (*(vdev_mlme)).proto)) as *mut vdev_mlme_proto);
    mlme_mgmt = (((&raw mut (*(vdev_mlme)).mgmt)) as *mut vdev_mlme_mgmt);
    inactivity_params = (((&raw mut (*(mlme_mgmt)).inactivity_params)) as *mut vdev_mlme_inactivity_params);
    match ((param_id) as i128) {
        0 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).generic).dtim_period) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_proto)).generic).slot_time;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_proto)).generic).protection_mode;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).generic).beacon_interval) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).generic).ldpc) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).generic).nss) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).sta).assoc_id) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_proto)).vht_info).caps;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).subfer) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).mubfer) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).subfee) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).mubfee) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).implicit_bf) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).sounding_dimension) as u32);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_proto)).vht_info).bfee_sts_cap) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_proto)).ht_info).ht_caps;
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_proto)).he_ops_info).he_ops;
            break '__kf_sw_1;
        },
        76 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_proto)).eht_ops_info).eht_ops;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).generic).rts_threshold;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).generic).frag_threshold;
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).generic).probe_delay;
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).generic).repeat_probe_time;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).generic).drop_unencry;
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).generic).tx_pwrlimit;
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).generic).tx_power) as u32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).generic).ampdu) as u32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).generic).amsdu) as u32);
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).generic).ssid_len) as u32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            (*(value)) = (*(inactivity_params)).bmiss_first_bcnt;
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            (*(value)) = (*(inactivity_params)).bmiss_final_bcnt;
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            (*(value)) = (*(inactivity_params)).keepalive_min_idle_inactive_time_secs;
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            (*(value)) = (*(inactivity_params)).keepalive_max_idle_inactive_time_secs;
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            (*(value)) = (*(inactivity_params)).keepalive_max_unresponsive_time_secs;
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).rate_info).rate_flags;
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).rate_info).per_band_tx_mgmt_rate;
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).rate_info).max_rate;
            break '__kf_sw_1;
        },
        41 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).rate_info).tx_mgmt_rate;
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).rate_info).rtscts_tx_rate;
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).chainmask_info).tx_chainmask) as u32);
            break '__kf_sw_1;
        },
        45 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).chainmask_info).rx_chainmask) as u32);
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).powersave_info).packet_powersave;
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).powersave_info).max_li_of_moddtim;
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).powersave_info).dyndtim_cnt;
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).powersave_info).listen_interval;
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).powersave_info).moddtim_cnt;
            break '__kf_sw_1;
        },
        53 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).mbss_11ax).profile_idx;
            break '__kf_sw_1;
        },
        54 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).mbss_11ax).profile_num;
            break '__kf_sw_1;
        },
        55 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).mbss_11ax).mbssid_flags;
            break '__kf_sw_1;
        },
        56 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).mbss_11ax).vdevid_trans) as u32);
            break '__kf_sw_1;
        },
        67 => '__kf_sw_1: {
            (*(value)) = ((*(mlme_mgmt)).rate_info).bcn_tx_rate;
            break '__kf_sw_1;
        },
        72 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).chainmask_info).num_tx_chain) as u32);
            break '__kf_sw_1;
        },
        73 => '__kf_sw_1: {
            (*(value)) = ((((*(mlme_mgmt)).chainmask_info).num_rx_chain) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_get_param(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut value: *mut u32) {
    ucfg_wlan_vdev_mgr_get_param(vdev, param_id, value);
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_get_cac_timeout_for_vdev(mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mlme is null\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_get_cac_timeout_for_vdev\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    return (((((*(vdev_mlme)).mgmt).ap).cac_duration_ms) as i32);
}

// source line 752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_set_cac_timeout_for_vdev(mut vdev: *mut wlan_objmgr_vdev, mut new_chan_cac_ms: u32) {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mlme is null\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_set_cac_timeout_for_vdev\0".as_ptr()) as *const u8));
        return;
    }
    (((*(vdev_mlme)).mgmt).ap).cac_duration_ms = new_chan_cac_ms;
}

// source line 767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_set_acs_mode_for_vdev(mut vdev: *mut wlan_objmgr_vdev, mut is_acs_mode: bool) {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mlme is null\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_set_acs_mode_for_vdev\0".as_ptr()) as *const u8));
        return;
    }
    (((*(vdev_mlme)).mgmt).ap).is_acs_mode = is_acs_mode;
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_get_acs_mode_for_vdev(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mlme is null\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_get_acs_mode_for_vdev\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(vdev_mlme)).mgmt).ap).is_acs_mode;
}

// source line 798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_get_csa_channel_switch_time(mut vdev: *mut wlan_objmgr_vdev, mut chan_switch_time: *mut u32) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    (*(chan_switch_time)) = (0 as u32);
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mlme is null\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_get_csa_channel_switch_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(chan_switch_time)) = (((((*(vdev_mlme)).proto).generic).beacon_interval) as u32);
    { let __lp = (chan_switch_time) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((550 as i32)) as u32)); *__lp = __nv; __nv };
    { let __lp = (chan_switch_time) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((((*(vdev_mlme)).proto).generic).beacon_interval) as u32)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_compute_max_channel_switch_time(mut vdev: *mut wlan_objmgr_vdev, mut max_chan_switch_time: *mut u32) -> u32 {
    let mut status: u32 = wlan_util_vdev_mgr_get_csa_channel_switch_time(vdev, max_chan_switch_time);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get the CSA channel switch time\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_compute_max_channel_switch_time\0".as_ptr()) as *const u8));
        return status;
    }
    { let __lp = (max_chan_switch_time) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((wlan_util_vdev_mgr_get_cac_timeout_for_vdev(vdev)) as u32)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_utils_get_vdev_remaining_channel_switch_time(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut remaining_chan_switch_time: i32 = 0 as i32;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (0 as u32);
    }
    if (!(((((*(vdev_mlme)).mgmt).ap).last_bcn_ts_ms) != 0)) {
        return (0 as u32);
    }
    remaining_chan_switch_time = (((((((((*(vdev_mlme)).mgmt).ap).last_bcn_ts_ms).wrapping_add((((((*(vdev_mlme)).mgmt).ap).max_chan_switch_time) as u64)))).wrapping_sub(qdf_mc_timer_get_system_time()))) as i32);
    return (((if ((remaining_chan_switch_time) > ((0 as i32))) { remaining_chan_switch_time } else { (0 as i32) })) as u32);
}

// source line 872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_mgr_quiet_offload(mut psoc: *mut wlan_objmgr_psoc, mut quiet_event: *mut vdev_sta_quiet_event) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut connected: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((((qdf_is_macaddr_zero((((((&raw mut (*(quiet_event)).mld_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && ((((qdf_is_macaddr_zero((((((&raw mut (*(quiet_event)).link_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mld_mac and link mac are invalid\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_quiet_offload\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(qdf_is_macaddr_zero((((((&raw mut (*(quiet_event)).mld_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        connected = wlan_get_connected_vdev_by_mld_addr(psoc, (((&raw mut ((*(quiet_event)).mld_mac).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
        if (!(connected)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find vdev with mld %pM\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_quiet_offload\0".as_ptr()) as *const u8), (((&raw mut ((*(quiet_event)).mld_mac).bytes)) as *mut u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_quiet_offload\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            mlo_sta_save_quiet_status((*(vdev)).mlo_dev_ctx, (*(quiet_event)).link_id, (*(quiet_event)).quiet_status);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    } else {
        if (!(qdf_is_macaddr_zero((((((&raw mut (*(quiet_event)).link_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
            connected = wlan_get_connected_vdev_from_psoc_by_bssid(psoc, (((&raw mut ((*(quiet_event)).link_mac).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
            if (!(connected)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find vdev with BSSID%pM\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_quiet_offload\0".as_ptr()) as *const u8), (((&raw mut ((*(quiet_event)).link_mac).bytes)) as *mut u8));
                return (((4 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev\0".as_ptr()) as *const u8), ((b"wlan_util_vdev_mgr_quiet_offload\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            if wlan_vdev_mlme_is_mlo_vdev(vdev) {
                mlo_sta_save_quiet_status((*(vdev)).mlo_dev_ctx, wlan_vdev_get_link_id(vdev), (*(quiet_event)).quiet_status);
            }
            wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        }
    }
    return (0 as u32);
}

// source line 930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_util_vdev_peer_set_param_send(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac_addr: *mut u8, mut param_id: u32, mut param_value: u32) -> u32 {
    return tgt_vdev_peer_set_param_send(vdev, peer_mac_addr, param_id, param_value);
}

