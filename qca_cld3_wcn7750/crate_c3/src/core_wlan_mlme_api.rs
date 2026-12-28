// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlme_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/src/wlan_mlme_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_cfg_str(mut dst: *mut u8, mut cfg_str: *mut mlme_cfg_str, mut len: *mut u64) -> u32 {
    if (((*(len))) < ((*(cfg_str)).len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len %zd\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_cfg_str\0".as_ptr()) as *const u8), (*(len)));
        return (((4 as i32)) as u32);
    }
    (*(len)) = (*(cfg_str)).len;
    qdf_mem_copy(((dst) as *mut core::ffi::c_void), (((((&raw mut (*(cfg_str)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(len))) as u32));
    return (0 as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_cfg_str(mut src: *mut u8, mut dst_cfg_str: *mut mlme_cfg_str, mut len: u64) -> u32 {
    if ((len) > ((*(dst_cfg_str)).max_len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len %zd (>%zd)\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_cfg_str\0".as_ptr()) as *const u8), len, (*(dst_cfg_str)).max_len);
        return (((4 as i32)) as u32);
    }
    (*(dst_cfg_str)).len = len;
    qdf_mem_copy((((((&raw mut (*(dst_cfg_str)).data)) as *mut u8)) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((len) as u32));
    return (0 as u32);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_tx_power(mut psoc: *mut wlan_objmgr_psoc, mut band: u32) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_tx_power\0".as_ptr()) as *const u8), (((82 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    match ((band) as i128) {
        1 => '__kf_sw_1: {
            return (((*(mlme_obj)).cfg).power).tx_power_2g;
        },
        2 => '__kf_sw_1: {
            return (((*(mlme_obj)).cfg).power).tx_power_5g;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u8);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_power_usage(mut psoc: *mut wlan_objmgr_psoc) -> *mut u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_power_usage\0".as_ptr()) as *const u8), (((101 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (((&raw mut ((((*(mlme_obj)).cfg).power).power_usage).data)) as *mut u8);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_enable_deauth_to_disassoc_map(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_enable_deauth_to_disassoc_map\0".as_ptr()) as *const u8), (((114 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).enable_deauth_to_disassoc_map;
    return (0 as u32);
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ht_cap_info(mut psoc: *mut wlan_objmgr_psoc, mut ht_cap_info: *mut mlme_ht_capabilities_info) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ht_cap_info\0".as_ptr()) as *const u8), (((128 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(ht_cap_info)) = (((*(mlme_obj)).cfg).ht_caps).ht_cap_info;
    return (0 as u32);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ht_cap_info(mut psoc: *mut wlan_objmgr_psoc, mut ht_cap_info: mlme_ht_capabilities_info) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_ht_cap_info\0".as_ptr()) as *const u8), (((143 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).ht_caps).ht_cap_info = ht_cap_info;
    return (0 as u32);
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_max_amsdu_num(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_max_amsdu_num\0".as_ptr()) as *const u8), (((157 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ht_caps).max_num_amsdu;
    return (0 as u32);
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_max_amsdu_num(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_max_amsdu_num\0".as_ptr()) as *const u8), (((171 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(((((((value) as i32)) >= ((0 as i32)))) && (((((value) as i32)) <= ((15 as i32))))))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in setting Max AMSDU Num\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_max_amsdu_num\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).ht_caps).max_num_amsdu = value;
    return (0 as u32);
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ht_mpdu_density(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ht_mpdu_density\0".as_ptr()) as *const u8), (((190 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = mlme_ht_param_info::__bf_get_mpdu_density((((&raw mut (((*(mlme_obj)).cfg).ht_caps).ampdu_params)) as *const mlme_ht_param_info));
    return (0 as u32);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ht_mpdu_density(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_ht_mpdu_density\0".as_ptr()) as *const u8), (((204 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(((((((value) as i32)) >= ((0 as i32)))) && (((((value) as i32)) <= ((7 as i32))))))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ht_mpdu_density\0".as_ptr()) as *const u8), ((value) as i32));
        return (((4 as i32)) as u32);
    }
    mlme_ht_param_info::__bf_set_mpdu_density((((&raw mut (((*(mlme_obj)).cfg).ht_caps).ampdu_params)) as *mut mlme_ht_param_info), value);
    return (0 as u32);
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wlm_multi_client_ll_caps(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((16 as i32)) as u32))) != 0;
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_coex_unsafe_chan_nb_user_prefer(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_coex_unsafe_chan_nb_user_prefer\0".as_ptr()) as *const u8), (((232 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_coex_unsafe_chan_nb_user_prefer\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (((*(mlme_obj)).cfg).reg).coex_unsafe_chan_nb_user_prefer;
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (!((!((((wlan_mlme_get_coex_unsafe_chan_nb_user_prefer(psoc)) & ((((1 as i32)) as u32)))) != 0))));
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_coex_unsafe_chan_nb_user_prefer_for_p2p_go(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (!((!((((wlan_mlme_get_coex_unsafe_chan_nb_user_prefer(psoc)) & ((((2 as i32)) as u32)))) != 0))));
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_band_capability(mut psoc: *mut wlan_objmgr_psoc, mut band_capability: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_band_capability\0".as_ptr()) as *const u8), (((261 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(band_capability)) = (((*(mlme_obj)).cfg).gen).band_capability;
    return (0 as u32);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_peer_config_vlan(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: peer_vlan_config_param = core::mem::zeroed::<peer_vlan_config_param>();
    wmi_handle = get_wmi_unified_hdl_from_pdev(wlan_vdev_get_pdev(vdev));
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get wmi_handle\0".as_ptr()) as *const u8), ((b"wlan_mlme_peer_config_vlan\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_set((((((&raw mut (param))) as *mut peer_vlan_config_param)) as *mut core::ffi::c_void), (((8u64)) as u32), (0 as u32));
    peer_vlan_config_param::__bf_set_rx_cmd((((&raw mut (param))) as *mut peer_vlan_config_param), (((1 as i32)) as u16));
    peer_vlan_config_param::__bf_set_rx_insert_c_tag((((&raw mut (param))) as *mut peer_vlan_config_param), (((1 as i32)) as u16));
    (param).vdev_id = wlan_vdev_get_id(vdev);
    status = wmi_send_peer_vlan_config(wmi_handle, mac_addr, param);
    if (((0 as u32)) != (status)) {
        return status;
    }
    return (0 as u32);
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_band_capability(mut psoc: *mut wlan_objmgr_psoc, mut band_capability: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_band_capability\0".as_ptr()) as *const u8), (((306 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).band_capability = band_capability;
    return (0 as u32);
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vendor_handoff_control_caps(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((32 as i32)) as u32))) != 0;
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_dual_sta_policy(mut psoc: *mut wlan_objmgr_psoc, mut dual_sta_config: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_dual_sta_policy\0".as_ptr()) as *const u8), (((329 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).gen).dual_sta_policy).concurrent_sta_policy = dual_sta_config;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set dual_sta_config to :%d\0".as_ptr()) as *const u8), ((dual_sta_config) as i32));
    return (0 as u32);
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_dual_sta_policy(mut psoc: *mut wlan_objmgr_psoc, mut dual_sta_config: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_dual_sta_policy\0".as_ptr()) as *const u8), (((346 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(dual_sta_config)) = ((((*(mlme_obj)).cfg).gen).dual_sta_policy).concurrent_sta_policy;
    return (0 as u32);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_convert_ap_policy_config(mut ap_config: u32) -> u32 {
    match ((ap_config) as i128) {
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
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_ll_lt_sap_send_oce_flags_fw(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut updated_fw_value: u8 = (0 as u8);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_ll_lt_sap_send_oce_flags_fw\0".as_ptr()) as *const u8), (((385 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    updated_fw_value = (((*(mlme_obj)).cfg).oce).feature_bitmap;
    vdev_id = wlan_vdev_get_id(vdev);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Vdev %d Disable FILS discovery\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    { let __old = updated_fw_value; let __nv = (__old & ((((!((16 as i32)))) as u8))); updated_fw_value = __nv; __nv };
    if (wma_cli_set_command(((vdev_id) as i32), (120 as i32), ((updated_fw_value) as u32), (1 as i32))) != 0 {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d failed to send OCE update\0".as_ptr()) as *const u8), ((b"wlan_mlme_ll_lt_sap_send_oce_flags_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ap_policy(mut vdev: *mut wlan_objmgr_vdev, mut ap_cfg_policy: u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ap_policy\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).mlme_ap).ap_policy = ap_cfg_policy;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set ap_cfg_policy to :%d\0".as_ptr()) as *const u8), ((*(mlme_priv)).mlme_ap).ap_policy);
    return (0 as u32);
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ap_policy(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_ap_policy\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    __qdf_trace_noop_ret((((104 as i32)) as u32), ((b"AP policy %d\0".as_ptr()) as *const u8), ((*(mlme_priv)).mlme_ap).ap_policy);
    return ((*(mlme_priv)).mlme_ap).ap_policy;
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_prevent_link_down(mut psoc: *mut wlan_objmgr_psoc, mut prevent_link_down: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_prevent_link_down\0".as_ptr()) as *const u8), (((439 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(prevent_link_down)) = (((*(mlme_obj)).cfg).gen).prevent_link_down;
    return (0 as u32);
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_select_5ghz_margin(mut psoc: *mut wlan_objmgr_psoc, mut select_5ghz_margin: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_select_5ghz_margin\0".as_ptr()) as *const u8), (((453 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(select_5ghz_margin)) = (((*(mlme_obj)).cfg).gen).select_5ghz_margin;
    return (0 as u32);
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_rtt_mac_randomization(mut psoc: *mut wlan_objmgr_psoc, mut rtt_mac_randomization: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_rtt_mac_randomization\0".as_ptr()) as *const u8), (((467 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(rtt_mac_randomization)) = (((*(mlme_obj)).cfg).gen).rtt_mac_randomization;
    return (0 as u32);
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_crash_inject(mut psoc: *mut wlan_objmgr_psoc, mut crash_inject: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_crash_inject\0".as_ptr()) as *const u8), (((481 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(crash_inject)) = (((*(mlme_obj)).cfg).gen).crash_inject;
    return (0 as u32);
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_lpass_support(mut psoc: *mut wlan_objmgr_psoc, mut lpass_support: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_lpass_support\0".as_ptr()) as *const u8), (((495 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(lpass_support)) = (((*(mlme_obj)).cfg).gen).lpass_support;
    return (0 as u32);
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wls_6ghz_cap(mut psoc: *mut wlan_objmgr_psoc, mut wls_6ghz_capable: *mut bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wls_6ghz_cap\0".as_ptr()) as *const u8), (((509 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(wls_6ghz_capable)) = ((0 as i32)) != 0;
        return;
    }
    (*(wls_6ghz_capable)) = (((*(mlme_obj)).cfg).gen).wls_6ghz_capable;
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_self_recovery(mut psoc: *mut wlan_objmgr_psoc, mut self_recovery: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_self_recovery\0".as_ptr()) as *const u8), (((522 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(self_recovery)) = (((*(mlme_obj)).cfg).gen).self_recovery;
    return (0 as u32);
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sub_20_chan_width(mut psoc: *mut wlan_objmgr_psoc, mut sub_20_chan_width: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sub_20_chan_width\0".as_ptr()) as *const u8), (((536 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(sub_20_chan_width)) = (((*(mlme_obj)).cfg).gen).sub_20_chan_width;
    return (0 as u32);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sub_20_chan_width(mut psoc: *mut wlan_objmgr_psoc, mut sub_20_chan_width: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sub_20_chan_width\0".as_ptr()) as *const u8), (((550 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(((((((sub_20_chan_width) as i32)) >= ((0 as i32)))) && (((((sub_20_chan_width) as i32)) <= ((2 as i32))))))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Failed to set CFG_SUB_20_CHANNEL_WIDTH with %d\0".as_ptr()) as *const u8), ((sub_20_chan_width) as i32));
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).sub_20_chan_width = sub_20_chan_width;
    return (0 as u32);
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_fw_timeout_crash(mut psoc: *mut wlan_objmgr_psoc, mut fw_timeout_crash: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_fw_timeout_crash\0".as_ptr()) as *const u8), (((569 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(fw_timeout_crash)) = (((*(mlme_obj)).cfg).gen).fw_timeout_crash;
    return (0 as u32);
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ito_repeat_count(mut psoc: *mut wlan_objmgr_psoc, mut ito_repeat_count: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ito_repeat_count\0".as_ptr()) as *const u8), (((583 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(ito_repeat_count)) = (((*(mlme_obj)).cfg).gen).ito_repeat_count;
    return (0 as u32);
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_inactivity_override(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_inactivity_override\0".as_ptr()) as *const u8), (((597 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (*(val)) = (((*(mlme_obj)).cfg).qos_mlme_params).sap_max_inactivity_override;
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_with_more_param(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_with_more_param\0".as_ptr()) as *const u8), (((607 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).is_acs_with_more_param;
    return (0 as u32);
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_auto_channel_weight(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_auto_channel_weight\0".as_ptr()) as *const u8), (((619 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((16448250 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).auto_channel_select_weight;
    return (0 as u32);
}

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vendor_acs_support(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vendor_acs_support\0".as_ptr()) as *const u8), (((633 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).is_vendor_acs_support;
    return (0 as u32);
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_support_for_dfs_ltecoex(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_support_for_dfs_ltecoex\0".as_ptr()) as *const u8), (((646 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).is_acs_support_for_dfs_ltecoex;
    return (0 as u32);
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_external_acs_policy(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_external_acs_policy\0".as_ptr()) as *const u8), (((659 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).is_external_acs_policy;
    return (0 as u32);
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_linear_bss_status(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_linear_bss_status\0".as_ptr()) as *const u8), (((672 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).lin_bss_score_en;
    return (0 as u32);
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_linear_rssi_status(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_linear_rssi_status\0".as_ptr()) as *const u8), (((685 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).lin_rssi_score_en;
    return (0 as u32);
}

// source line 695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_wifi_non_wifi_load_status(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_wifi_non_wifi_load_status\0".as_ptr()) as *const u8), (((698 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).load_score_en;
    return (0 as u32);
}

// source line 708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_same_chan_weight_rand_status(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_same_chan_weight_rand_status\0".as_ptr()) as *const u8), (((711 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).same_weight_chan_rand_en;
    return (0 as u32);
}

// source line 721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_early_terminate_status(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_early_terminate_status\0".as_ptr()) as *const u8), (((724 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).termi_on_1st_clean_chan_en;
    return (0 as u32);
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_acs_rssi_threshold_score(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_acs_rssi_threshold_score\0".as_ptr()) as *const u8), (((737 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).rssi_score_thrs;
    return (0 as u32);
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_tx_chainmask_cck(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_tx_chainmask_cck\0".as_ptr()) as *const u8), (((749 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_cck;
    return (0 as u32);
}

// source line 758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_tx_chainmask_1ss(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_tx_chainmask_1ss\0".as_ptr()) as *const u8), (((761 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_1ss;
    return (0 as u32);
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_data_stall_recovery_fw_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_data_stall_recovery_fw_supported\0".as_ptr()) as *const u8), (((775 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLME obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_is_data_stall_recovery_fw_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).gen).data_stall_recovery_fw_support;
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_cfg_with_tgt_caps(mut psoc: *mut wlan_objmgr_psoc, mut tgt_caps: *mut mlme_tgt_caps) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_update_cfg_with_tgt_caps\0".as_ptr()) as *const u8), (((790 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).gen).data_stall_recovery_fw_support = (*(tgt_caps)).data_stall_recovery_fw_support;
    (((*(mlme_obj)).cfg).gen).bigtk_support = (*(tgt_caps)).bigtk_support;
    (((*(mlme_obj)).cfg).gen).stop_all_host_scan_support = (*(tgt_caps)).stop_all_host_scan_support;
    (((*(mlme_obj)).cfg).gen).dual_sta_roam_fw_support = (*(tgt_caps)).dual_sta_roam_fw_support;
    (((*(mlme_obj)).cfg).gen).ocv_support = (*(tgt_caps)).ocv_support;
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_aux_dev_caps(mut psoc: *mut wlan_objmgr_psoc, mut wlan_mlme_aux_dev_caps: *mut wlan_mlme_aux_dev_caps) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_update_aux_dev_caps\0".as_ptr()) as *const u8), (((814 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    qdf_mem_copy((((((((((&raw mut (((*(mlme_obj)).cfg).gen).wlan_mlme_aux0_dev_caps)) as *mut wlan_mlme_aux_dev_caps)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_mlme_aux_dev_caps)) as *mut core::ffi::c_void), ((((((wlan_mlme_aux_dev_caps).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_mlme_aux_dev_caps)) as *const core::ffi::c_void), (((132u64)) as u32));
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_aux_supported_modes(mut psoc: *mut wlan_objmgr_psoc, mut aux_index: u32, mut hw_mode_id: u32, mut supported_modes_bitmap: *mut u32) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut wlan_mlme_aux0_dev_caps: *mut wlan_mlme_aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_aux_dev_caps);
    if ((aux_index) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: current only support aux0\0".as_ptr()) as *const u8), ((b"wlan_mlme_cfg_get_aux_supported_modes\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((hw_mode_id) >= ((((11 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hw mode id %d.\0".as_ptr()) as *const u8), ((b"wlan_mlme_cfg_get_aux_supported_modes\0".as_ptr()) as *const u8), hw_mode_id);
        return ((0 as i32)) != 0;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_aux_supported_modes\0".as_ptr()) as *const u8), (((842 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLME obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_cfg_get_aux_supported_modes\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wlan_mlme_aux0_dev_caps = (((&raw mut (((*(mlme_obj)).cfg).gen).wlan_mlme_aux0_dev_caps)) as *mut wlan_mlme_aux_dev_caps);
    (*(supported_modes_bitmap)) = ((*(wlan_mlme_aux0_dev_caps).wrapping_offset((hw_mode_id) as isize))).supported_modes_bitmap;
    return ((1 as i32)) != 0;
}

// source line 862
unsafe extern "C" fn wlan_mlme_is_aux_cap_support(mut psoc: *mut wlan_objmgr_psoc, mut bit: u32, mut hw_mode_id: u32) -> bool {
    let mut supported_modes_bitmap: u32 = (0 as u32);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut wlan_mlme_aux0_dev_caps: *mut wlan_mlme_aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_aux_dev_caps);
    let mut idx: i32 = 0 as i32;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_aux_cap_support\0".as_ptr()) as *const u8), (((871 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLME obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_is_aux_cap_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wlan_mlme_aux0_dev_caps = (((&raw mut (((*(mlme_obj)).cfg).gen).wlan_mlme_aux0_dev_caps)) as *mut wlan_mlme_aux_dev_caps);
    if ((hw_mode_id) >= ((((11 as i32)) as u32))) {
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((11 as i32)))) { break '__kf_loop_1; }
                { let __old = supported_modes_bitmap; let __nv = (__old | (((*(wlan_mlme_aux0_dev_caps).wrapping_offset((idx) as isize))).supported_modes_bitmap)); supported_modes_bitmap = __nv; __nv };
            }
        }
    } else {
        supported_modes_bitmap = ((*(wlan_mlme_aux0_dev_caps).wrapping_offset((hw_mode_id) as isize))).supported_modes_bitmap;
    }
    return ((if (((supported_modes_bitmap) & ((((((1 as i32)) << ((bit) as u32))) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_aux_scan_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_is_aux_cap_support(psoc, (0 as u32), (((11 as i32)) as u32));
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_aux_listen_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_is_aux_cap_support(psoc, (((1 as i32)) as u32), (((11 as i32)) as u32));
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_aux_emlsr_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_is_aux_cap_support(psoc, (((2 as i32)) as u32), (((11 as i32)) as u32));
}

// source line 912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_aux_emlsr_support_by_hwmode(mut psoc: *mut wlan_objmgr_psoc, mut hw_mode_id: u32) -> bool {
    return wlan_mlme_is_aux_cap_support(psoc, (((2 as i32)) as u32), hw_mode_id);
}

// source line 920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_he_ul_mumimo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_he_ul_mumimo\0".as_ptr()) as *const u8), (((925 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = sDot11fIEhe_cap::__bf_get_ul_mu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap));
    return (0 as u32);
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cfg_get_he_caps(mut psoc: *mut wlan_objmgr_psoc, mut he_cap: *mut sDot11fIEhe_cap) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_cfg_get_he_caps\0".as_ptr()) as *const u8), (((939 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(he_cap)) = (((*(mlme_obj)).cfg).he_caps).he_cap_orig;
    return (0 as u32);
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_he_ul_mumimo(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_he_ul_mumimo\0".as_ptr()) as *const u8), (((953 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(((((value) >= ((0 as u32)))) && (((value) <= ((((3 as i32)) as u32))))))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Failed to set CFG_HE_UL_MUMIMO with %d\0".as_ptr()) as *const u8), value);
        return (((16 as i32)) as u32);
    }
    sDot11fIEhe_cap::__bf_set_ul_mu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), value);
    return (0 as u32);
}

// source line 968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_enable_ul_mimo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_enable_ul_mimo\0".as_ptr()) as *const u8), (((973 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).he_caps).enable_ul_mimo;
    return (0 as u32);
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_enable_ul_ofdm(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_enable_ul_ofdm\0".as_ptr()) as *const u8), (((987 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).he_caps).enable_ul_ofdm;
    return (0 as u32);
}

// source line 1007
unsafe extern "C" fn mlme_get_min_rate_cap(mut val1: u16, mut val2: u16) -> u16 {
    let mut ret: u16 = (0 as u16);
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((((((val1) as i32)) >> (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((3 as i32)))) == ((3 as i32)))) || (((((((((val2) as i32)) >> (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((3 as i32)))) == ((3 as i32))))) {
                { let __old = ret; let __nv = (__old | ((((((3 as i32)) << (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) as u16))); ret = __nv; __nv };
                continue '__kf_loop_1;
            }
            { let __old = ret; let __nv = (__old | ((((((if ((((((((val1) as i32)) >> (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((3 as i32)))) < (((((((val2) as i32)) >> (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((3 as i32))))) { ((((((val1) as i32)) >> (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((3 as i32))) } else { ((((((val2) as i32)) >> (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((3 as i32))) })) << (((((2 as i32)).wrapping_mul(((i) as i32)))) as u32))) as u16))); ret = __nv; __nv };
        }
    }
    return ret;
}

// source line 1023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_update_tgt_he_caps_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut wma_cfg: *mut wma_tgt_cfg) -> u32 {
    let mut chan_width: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    let mut he_cap: *mut sDot11fIEhe_cap = (((&raw mut (*(wma_cfg)).he_cap)) as *mut sDot11fIEhe_cap);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_update_tgt_he_caps_in_cfg\0".as_ptr()) as *const u8), (((1029 as i32)) as u32));
    let mut value: u8 = 0 as u8;
    let mut twt_req: u8 = 0 as u8;
    let mut twt_resp: u8 = 0 as u8;
    let mut tx_mcs_map: u16 = (0 as u16);
    let mut rx_mcs_map: u16 = (0 as u16);
    let mut nss: u8 = 0 as u8;
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).present = (((1 as i32)) as u8);
    sDot11fIEhe_cap::__bf_set_htc_he((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_htc_he(((he_cap) as *const sDot11fIEhe_cap)));
    twt_req = (((if ((((sDot11fIEhe_cap::__bf_get_twt_request(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_twt_request((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_twt_request(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_twt_request((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) })) as u8);
    sDot11fIEhe_cap::__bf_set_twt_request((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((twt_req) as u32));
    twt_resp = (((if ((((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_twt_responder((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_twt_responder((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) })) as u8);
    sDot11fIEhe_cap::__bf_set_twt_responder((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((twt_resp) as u32));
    value = (((if ((((sDot11fIEhe_cap::__bf_get_fragmentation(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < ((((((*(mlme_obj)).cfg).he_caps).he_dynamic_fragmentation) as i32))) { ((sDot11fIEhe_cap::__bf_get_fragmentation(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { (((((*(mlme_obj)).cfg).he_caps).he_dynamic_fragmentation) as i32) })) as u8);
    if ((((((value) as i32)) >= ((0 as i32)))) && (((((value) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_fragmentation((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((value) as u32));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_max_num_frag_msdu_amsdu_exp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_min_frag_size((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((2 as i32))))) {
        sDot11fIEhe_cap::__bf_set_trigger_frm_mac_pad((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_multi_tid_aggr_rx_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_tx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_tx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_multi_tid_aggr_tx_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_multi_tid_aggr_tx_supp(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_he_link_adaptation((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_link_adaptation(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_all_ack((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_all_ack(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_trigd_rsp_sched((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_a_bsr((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_a_bsr(((he_cap) as *const sDot11fIEhe_cap)));
    value = (((if ((((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_broadcast_twt((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_broadcast_twt((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) })) as u8);
    sDot11fIEhe_cap::__bf_set_broadcast_twt((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((value) as u32));
    value = (((if ((((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < ((((((((twt_req) as i32)) != 0) || ((((twt_resp) as i32)) != 0))) as i32))) { ((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { (((((((twt_req) as i32)) != 0) || ((((twt_resp) as i32)) != 0))) as i32) })) as u8);
    value = (((if ((((value) as i32)) < (((sDot11fIEhe_cap::__bf_get_flex_twt_sched((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32))) { ((value) as i32) } else { ((sDot11fIEhe_cap::__bf_get_flex_twt_sched((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) })) as u8);
    sDot11fIEhe_cap::__bf_set_flex_twt_sched((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), ((value) as u32));
    sDot11fIEhe_cap::__bf_set_ba_32bit_bitmap((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_mu_cascade((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_mu_cascade(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ack_enabled_multitid((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_omi_a_ctrl((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ofdma_ra((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ofdma_ra(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_max_ampdu_len_exp_ext((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_amsdu_frag((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_amsdu_frag(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_rx_ctrl_frame((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_bsrp_ampdu_aggr((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_qtp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_qtp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_a_bqr((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_a_bqr(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_spatial_reuse_param_rspder((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ndp_feedback_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ops_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ops_supp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_amsdu_in_ampdu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_he_sub_ch_sel_tx_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_sub_ch_sel_tx_supp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ul_2x996_tone_ru_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ul_2x996_tone_ru_supp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_om_ctrl_ul_mu_data_dis_rx((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_om_ctrl_ul_mu_data_dis_rx(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_he_dynamic_smps((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_dynamic_smps(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_punctured_sounding_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_punctured_sounding_supp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ht_vht_trg_frm_rx_supp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ht_vht_trg_frm_rx_supp(((he_cap) as *const sDot11fIEhe_cap)));
    chan_width = ((((((((((((((((((sDot11fIEhe_cap::__bf_get_chan_width_0(((he_cap) as *const sDot11fIEhe_cap))) as u8)) as i32)) | (((((sDot11fIEhe_cap::__bf_get_chan_width_1(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((1 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_2(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((2 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_3(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((3 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_4(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((4 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_5(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((5 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_6(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((6 as i32)) as u32))))) as u8);
    if ((((((chan_width) as i32)) >= ((0 as i32)))) && (((((chan_width) as i32)) <= ((63 as i32))))) {
        sDot11fIEhe_cap::__bf_set_chan_width_0((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_0(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_chan_width_1((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_1(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_chan_width_2((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_2(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_chan_width_3((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_3(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_chan_width_4((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_4(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_chan_width_5((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_5(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_chan_width_6((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_chan_width_6(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((15 as i32))))) {
        sDot11fIEhe_cap::__bf_set_rx_pream_puncturing((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_device_class((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_device_class(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ldpc_coding((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ldpc_coding(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_he_1x_ltf_800_gi_ppdu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_midamble_tx_rx_max_nsts((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_he_4x_ltf_3200_gi_ndp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_stbc {
        sDot11fIEhe_cap::__bf_set_rx_stbc_lt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_rx_stbc_gt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_stbc_gt_80mhz(((he_cap) as *const sDot11fIEhe_cap)));
    } else {
        sDot11fIEhe_cap::__bf_set_rx_stbc_lt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_rx_stbc_gt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    }
    if ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_stbc {
        sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_lt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap)));
        sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_gt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_gt_80mhz(((he_cap) as *const sDot11fIEhe_cap)));
    } else {
        sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_lt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_gt_80mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_doppler((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_dcm_enc_tx((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap)));
    }
    if ((((((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_dcm_enc_rx((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_ul_he_mu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ul_he_mu(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).su_bformer {
        sDot11fIEhe_cap::__bf_set_su_beamformer((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_su_beamformer(((he_cap) as *const sDot11fIEhe_cap)));
        if ((((((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEhe_cap::__bf_set_num_sounding_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap)));
        }
        if ((((((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEhe_cap::__bf_set_num_sounding_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap)));
        }
        sDot11fIEhe_cap::__bf_set_mu_beamformer((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_mu_beamformer(((he_cap) as *const sDot11fIEhe_cap)));
    } else {
        sDot11fIEhe_cap::__bf_set_su_beamformer((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_num_sounding_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_num_sounding_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_mu_beamformer((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    }
    if ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).su_bformee {
        sDot11fIEhe_cap::__bf_set_su_beamformee((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_su_beamformee(((he_cap) as *const sDot11fIEhe_cap)));
        if ((((((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap)));
        }
        if ((((((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap)));
        }
        if ((((((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) > ((3 as i32)))) && ((!((*(wma_cfg)).tx_bfee_8ss_enabled)))) {
            sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) < ((3 as i32))) { ((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) } else { (3 as i32) })) as u32));
        }
        if ((((((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) > ((3 as i32)))) && ((!((*(wma_cfg)).tx_bfee_8ss_enabled)))) {
            sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) < ((3 as i32))) { ((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32) } else { (3 as i32) })) as u32));
        }
    } else {
        sDot11fIEhe_cap::__bf_set_su_beamformee((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    }
    if (!(((((*(mlme_obj)).cfg).he_caps).enable_ul_mimo) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"UL MIMO feature is disabled via ini, fw caps :%d\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32));
        sDot11fIEhe_cap::__bf_set_ul_mu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), (0 as u32));
    } else {
        sDot11fIEhe_cap::__bf_set_ul_mu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_su_feedback_tone16((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_mu_feedback_tone16((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_codebook_su((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_codebook_su(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_codebook_mu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_codebook_mu(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_beamforming_feedback((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_he_er_su_ppdu((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_dl_mu_mimo_part_bw((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_ppet_present((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_srp((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_srp(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_power_boost((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_power_boost(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_he_ltf_800_gi_4x((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((((sDot11fIEhe_cap::__bf_get_max_nc(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_max_nc(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((7 as i32))))) {
        sDot11fIEhe_cap::__bf_set_max_nc((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_max_nc(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_er_he_ltf_800_gi_4x((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_40Mhz_2G((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_160_80p80Mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_he_ppdu_80_in_160_80p80Mhz((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_er_1x_he_ltf_gi((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_1x_he_ltf((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((he_cap) as *const sDot11fIEhe_cap)));
    if ((((((sDot11fIEhe_cap::__bf_get_dcm_max_bw(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEhe_cap::__bf_get_dcm_max_bw(((he_cap) as *const sDot11fIEhe_cap))) as i32)) <= ((3 as i32))))) {
        sDot11fIEhe_cap::__bf_set_dcm_max_bw((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_dcm_max_bw(((he_cap) as *const sDot11fIEhe_cap)));
    }
    sDot11fIEhe_cap::__bf_set_longer_than_16_he_sigb_ofdm_sym((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_longer_than_16_he_sigb_ofdm_sym(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_tx_1024_qam_lt_242_tone_ru((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_tx_1024_qam_lt_242_tone_ru(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_rx_1024_qam_lt_242_tone_ru((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_1024_qam_lt_242_tone_ru(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_non_trig_cqi_feedback((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_non_trig_cqi_feedback(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_rx_full_bw_su_he_mu_compress_sigb((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_full_bw_su_he_mu_compress_sigb(((he_cap) as *const sDot11fIEhe_cap)));
    sDot11fIEhe_cap::__bf_set_rx_full_bw_su_he_mu_non_cmpr_sigb((((&raw mut (((*(mlme_obj)).cfg).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap), sDot11fIEhe_cap::__bf_get_rx_full_bw_su_he_mu_non_cmpr_sigb(((he_cap) as *const sDot11fIEhe_cap)));
    tx_mcs_map = mlme_get_min_rate_cap(((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).tx_he_mcs_map_lt_80, (*(he_cap)).tx_he_mcs_map_lt_80);
    rx_mcs_map = mlme_get_min_rate_cap(((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).rx_he_mcs_map_lt_80, (*(he_cap)).rx_he_mcs_map_lt_80);
    if (!(((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable2x2)) {
        nss = (((2 as i32)) as u8);
        tx_mcs_map = ((((((((tx_mcs_map) as i32)) & ((!((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))))) | ((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))) as u16);
        rx_mcs_map = ((((((((rx_mcs_map) as i32)) & ((!((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))))) | ((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))) as u16);
    }
    if ((((((rx_mcs_map) as i32)) >= ((0 as i32)))) && (((((rx_mcs_map) as i32)) <= ((65535 as i32))))) {
        ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).rx_he_mcs_map_lt_80 = rx_mcs_map;
    }
    if ((((((tx_mcs_map) as i32)) >= ((0 as i32)))) && (((((tx_mcs_map) as i32)) <= ((65535 as i32))))) {
        ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).tx_he_mcs_map_lt_80 = tx_mcs_map;
    }
    tx_mcs_map = mlme_get_min_rate_cap((*((((((&raw mut ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (*(he_cap)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))));
    rx_mcs_map = mlme_get_min_rate_cap((*((((((&raw mut ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (*(he_cap)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))));
    if (!(((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable2x2)) {
        nss = (((2 as i32)) as u8);
        tx_mcs_map = ((((((((tx_mcs_map) as i32)) & ((!((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))))) | ((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))) as u16);
        rx_mcs_map = ((((((((rx_mcs_map) as i32)) & ((!((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))))) | ((((3 as i32)) << ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((1 as i32)) as u32))) as u32))))) as u16);
    }
    if ((((((rx_mcs_map) as i32)) >= ((0 as i32)))) && (((((rx_mcs_map) as i32)) <= ((65535 as i32))))) {
        qdf_mem_copy((((((&raw mut ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (rx_mcs_map))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if ((((((tx_mcs_map) as i32)) >= ((0 as i32)))) && (((((tx_mcs_map) as i32)) <= ((65535 as i32))))) {
        qdf_mem_copy((((((&raw mut ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (tx_mcs_map))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((((((*((((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)))) as i32)) >= ((0 as i32)))) && ((((((*((((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)))) as i32)) <= ((65535 as i32))))) {
        qdf_mem_copy((((((&raw mut ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((((((*((((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)))) as i32)) >= ((0 as i32)))) && ((((((*((((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)))) as i32)) <= ((65535 as i32))))) {
        qdf_mem_copy((((((&raw mut ((((*(mlme_obj)).cfg).he_caps).dot11_he_cap).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    qdf_mem_copy((((((&raw mut (((*(mlme_obj)).cfg).he_caps).he_ppet_2g)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wma_cfg)).ppet_2g)) as *mut u8)) as *const core::ffi::c_void), (((25 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (((*(mlme_obj)).cfg).he_caps).he_ppet_5g)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wma_cfg)).ppet_5g)) as *mut u8)) as *const core::ffi::c_void), (((25 as i32)) as u32));
    (((*(mlme_obj)).cfg).he_caps).he_cap_orig = (((*(mlme_obj)).cfg).he_caps).dot11_he_cap;
    { let __lp = ((&raw mut (((*(mlme_obj)).cfg).he_caps).he_mcs_12_13_supp_2g)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((((*(wma_cfg)).he_mcs_12_13_supp_2g) as i32)) as u16))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(mlme_obj)).cfg).he_caps).he_mcs_12_13_supp_5g)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((((*(wma_cfg)).he_mcs_12_13_supp_5g) as i32)) as u16))); *__lp = __nv; __nv };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"mcs_12_13 2G: %x 5G: %x FW_cap: 2G: %x 5G: %x\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).he_caps).he_mcs_12_13_supp_2g) as i32), (((((*(mlme_obj)).cfg).he_caps).he_mcs_12_13_supp_5g) as i32), (((*(wma_cfg)).he_mcs_12_13_supp_2g) as i32), (((*(wma_cfg)).he_mcs_12_13_supp_5g) as i32));
    return status;
}

// source line 1387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sr_enable_modes(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sr_enable_modes\0".as_ptr()) as *const u8), (((1389 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((1 as i32)) as u8);
        return;
    }
    (*(val)) = (((((*(mlme_obj)).cfg).gen).sr_enable_modes) as u8);
}

// source line 1401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_update_tgt_eht_caps_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut wma_cfg: *mut wma_tgt_cfg) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_update_tgt_eht_caps_in_cfg\0".as_ptr()) as *const u8), (((1404 as i32)) as u32));
    let mut eht_cap: *mut sDot11fIEeht_cap = (((&raw mut (*(wma_cfg)).eht_cap)) as *mut sDot11fIEeht_cap);
    let mut mlme_eht_cap: *mut sDot11fIEeht_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEeht_cap);
    let mut eht_capab: bool = false;
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"mlme_update_tgt_eht_caps_in_cfg\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
    if (!(eht_capab)) {
        return (0 as u32);
    }
    ((((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap).present = (((1 as i32)) as u8);
    qdf_mem_copy((((((&raw mut (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), ((eht_cap) as *const core::ffi::c_void), (((92u64)) as u32));
    mlme_eht_cap = (((&raw mut (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap)) as *mut sDot11fIEeht_cap);
    if ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).su_bformer {
        sDot11fIEeht_cap::__bf_set_su_beamformer(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_su_beamformer(((eht_cap) as *const sDot11fIEeht_cap)));
        if ((((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEeht_cap::__bf_set_num_sounding_dim_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_num_sounding_dim_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEeht_cap::__bf_set_num_sounding_dim_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_num_sounding_dim_160mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) >= ((0 as i32)))) && (((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEeht_cap::__bf_set_num_sounding_dim_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_num_sounding_dim_320mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        }
        sDot11fIEeht_cap::__bf_set_mu_bformer_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_mu_bformer_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        sDot11fIEeht_cap::__bf_set_mu_bformer_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_mu_bformer_160mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        sDot11fIEeht_cap::__bf_set_mu_bformer_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_mu_bformer_320mhz(((eht_cap) as *const sDot11fIEeht_cap)));
    } else {
        sDot11fIEeht_cap::__bf_set_su_beamformer(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_num_sounding_dim_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_num_sounding_dim_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_num_sounding_dim_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_mu_bformer_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_mu_bformer_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_mu_bformer_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformer((((&raw mut (*(mac_ctx)).eht_cap_2g)) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformer((((&raw mut (*(mac_ctx)).eht_cap_5g)) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformer((((&raw mut (*(mac_ctx)).eht_cap_2g_orig)) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformer((((&raw mut (*(mac_ctx)).eht_cap_5g_orig)) as *mut sDot11fIEeht_cap), (0 as u32));
    }
    if ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).su_bformee {
        sDot11fIEeht_cap::__bf_set_su_beamformee(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_su_beamformee(((eht_cap) as *const sDot11fIEeht_cap)));
        if ((((((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) >= ((3 as i32)))) && (((((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) >= ((3 as i32)))) && (((((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEeht_cap::__bf_set_bfee_ss_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) >= ((3 as i32)))) && (((((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32)) <= ((7 as i32))))) {
            sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((eht_cap) as *const sDot11fIEeht_cap)));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32)) > ((3 as i32)))) && ((!((*(wma_cfg)).tx_bfee_8ss_enabled)))) {
            sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (((if ((((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32)) < ((3 as i32))) { ((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32) } else { (3 as i32) })) as u32));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32)) > ((3 as i32)))) && ((!((*(wma_cfg)).tx_bfee_8ss_enabled)))) {
            sDot11fIEeht_cap::__bf_set_bfee_ss_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (((if ((((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32)) < ((3 as i32))) { ((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32) } else { (3 as i32) })) as u32));
        }
        if ((((((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32)) > ((3 as i32)))) && ((!((*(wma_cfg)).tx_bfee_8ss_enabled)))) {
            sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (((if ((((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32)) < ((3 as i32))) { ((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((mlme_eht_cap) as *const sDot11fIEeht_cap))) as i32) } else { (3 as i32) })) as u32));
        }
    } else {
        sDot11fIEeht_cap::__bf_set_su_beamformee(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_bfee_ss_160mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz(((mlme_eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformee((((&raw mut (*(mac_ctx)).eht_cap_2g)) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformee((((&raw mut (*(mac_ctx)).eht_cap_5g)) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformee((((&raw mut (*(mac_ctx)).eht_cap_2g_orig)) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_su_beamformee((((&raw mut (*(mac_ctx)).eht_cap_5g_orig)) as *mut sDot11fIEeht_cap), (0 as u32));
    }
    (((*(mlme_obj)).cfg).eht_caps).eht_cap_orig = (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap;
    return (0 as u32);
}

// source line 1505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_update_tgt_mlo_caps_in_cfg(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut status: u32 = 0 as u32;
    let mut mlo_sta_value: u16 = 0 as u16;
    let mut mlo_sap_value: u16 = 0 as u16;
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"target psoc info is NULL\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlo_sta_value = target_if_res_cfg_get_num_max_mlo_link(tgt_hdl);
    status = wlan_mlme_set_sta_mlo_conn_max_num(psoc, ((mlo_sta_value) as u8));
    mlo_sap_value = (((if ((target_psoc_get_mlo_sap_support_link(tgt_hdl)) < (((wlan_mlme_get_mlo_sap_support_link(psoc)) as u32))) { target_psoc_get_mlo_sap_support_link(tgt_hdl) } else { ((wlan_mlme_get_mlo_sap_support_link(psoc)) as u32) })) as u16);
    status = wlan_mlme_set_mlo_sap_support_link(psoc, ((mlo_sap_value) as u8));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Max ML link supported: %u(ML-STA)  %u(ML-SAP)\0".as_ptr()) as *const u8), ((mlo_sta_value) as i32), ((mlo_sap_value) as i32));
    return status;
}

// source line 1530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_convert_phy_ch_width_to_eht_op_bw(mut ch_width: u32) -> u8 {
    match ((ch_width) as i128) {
        7 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u8);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_convert_eht_op_bw_to_phy_ch_width(mut channel_width: u8) -> u32 {
    let mut phy_bw: u32 = (0 as u32);
    if ((((channel_width) as i32)) == ((4 as i32))) {
        phy_bw = (((7 as i32)) as u32);
    } else {
        if ((((channel_width) as i32)) == ((3 as i32))) {
            phy_bw = (((3 as i32)) as u32);
        } else {
            if ((((channel_width) as i32)) == ((2 as i32))) {
                phy_bw = (((2 as i32)) as u32);
            } else {
                if ((((channel_width) as i32)) == ((1 as i32))) {
                    phy_bw = (((1 as i32)) as u32);
                }
            }
        }
    }
    return phy_bw;
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_epcs_capability(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_epcs_capability\0".as_ptr()) as *const u8), (((1565 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sta).epcs_capability;
}

// source line 1573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_epcs_capability(mut psoc: *mut wlan_objmgr_psoc, mut flag: bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_epcs_capability\0".as_ptr()) as *const u8), (((1575 as i32)) as u32));
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wlan_mlme_set_epcs_capability\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (((!(!(mlme_obj).is_null()))) || ((!(!(mac_ctx).is_null())))) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"set mlme epcs capability from %d to %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).sta).epcs_capability) as i32), ((flag) as i32));
    (((*(mlme_obj)).cfg).sta).epcs_capability = flag;
    if flag {
        sDot11fIEeht_cap::__bf_set_epcs_pri_access((((&raw mut (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u16));
        sDot11fIEeht_cap::__bf_set_epcs_pri_access((((&raw mut (*(mac_ctx)).eht_cap_2g)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u16));
        sDot11fIEeht_cap::__bf_set_epcs_pri_access((((&raw mut (*(mac_ctx)).eht_cap_5g)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u16));
    } else {
        sDot11fIEeht_cap::__bf_set_epcs_pri_access((((&raw mut (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (0 as u16));
        sDot11fIEeht_cap::__bf_set_epcs_pri_access((((&raw mut (*(mac_ctx)).eht_cap_2g)) as *mut sDot11fIEeht_cap), (0 as u16));
        sDot11fIEeht_cap::__bf_set_epcs_pri_access((((&raw mut (*(mac_ctx)).eht_cap_5g)) as *mut sDot11fIEeht_cap), (0 as u16));
    }
}

// source line 1595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_eht_disable_punct_in_us_lpi(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_eht_disable_punct_in_us_lpi\0".as_ptr()) as *const u8), (((1597 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sta).eht_disable_punct_in_us_lpi;
}

// source line 1605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_eht_disable_punct_in_us_lpi(mut psoc: *mut wlan_objmgr_psoc, mut flag: bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_eht_disable_punct_in_us_lpi\0".as_ptr()) as *const u8), (((1607 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"set mlme epcs capability to %d\0".as_ptr()) as *const u8), ((flag) as i32));
    (((*(mlme_obj)).cfg).sta).eht_disable_punct_in_us_lpi = flag;
}

// source line 1616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_usr_disable_sta_eht(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_usr_disable_sta_eht\0".as_ptr()) as *const u8), (((1618 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sta).usr_disable_eht;
}

// source line 1626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_usr_disable_sta_eht(mut psoc: *mut wlan_objmgr_psoc, mut disable: bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_usr_disable_sta_eht\0".as_ptr()) as *const u8), (((1629 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"set usr_disable_eht from %d to %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).sta).usr_disable_eht) as i32), ((disable) as i32));
    (((*(mlme_obj)).cfg).sta).usr_disable_eht = disable;
}

// source line 1639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_max_bw() -> u32 {
    let mut max_bw: u32 = wma_get_eht_ch_width();
    if ((max_bw) == ((((4 as i32)) as u32))) {
        return (((7 as i32)) as u32);
    } else {
        if ((max_bw) == ((((2 as i32)) as u32))) {
            return (((3 as i32)) as u32);
        } else {
            if ((max_bw) == ((((3 as i32)) as u32))) {
                return (((4 as i32)) as u32);
            } else {
                if ((max_bw) == ((((1 as i32)) as u32))) {
                    return (((2 as i32)) as u32);
                } else {
                    return (((1 as i32)) as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 1671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_max_curr_bw(mut pdev: *mut wlan_objmgr_pdev, mut curr_op_freq: u32, mut chan_bw: u32) -> u32 {
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    (ch_params).ch_width = chan_bw;
    wlan_reg_set_channel_params_for_pwrmode(pdev, curr_op_freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"reg bw %d chan bw %d\0".as_ptr()) as *const u8), (ch_params).ch_width, chan_bw);
    return (ch_params).ch_width;
}

// source line 1688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_ch_width(mut vdev: *mut wlan_objmgr_vdev, mut ch_width: *mut u32, mut phy_mode: *mut u32) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut phymode: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    peer = wlan_vdev_get_bsspeer(vdev);
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((!(ch_width).is_null()) && (!(peer).is_null()))) && (((((op_mode) == ((0 as u32)))) || (((op_mode) == ((((2 as i32)) as u32))))))) {
        wlan_peer_obj_lock(peer);
        phymode = wlan_peer_get_phymode(peer);
        wlan_peer_obj_unlock(peer);
        (*(ch_width)) = wlan_mlme_get_ch_width_from_phymode(phymode);
        if !(phy_mode).is_null() {
            (*(phy_mode)) = phymode;
        }
        status = (0 as u32);
    }
    return status;
}

// source line 1716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_bt_profile_con(mut psoc: *mut wlan_objmgr_psoc, mut bt_profile_con: bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_bt_profile_con\0".as_ptr()) as *const u8), (((1721 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).gen).bt_profile_con = bt_profile_con;
}

// source line 1729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bt_profile_con(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bt_profile_con\0".as_ptr()) as *const u8), (((1733 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).gen).bt_profile_con;
}

// source line 1741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_mlo_simultaneous_links(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sta_mlo_simultaneous_links\0".as_ptr()) as *const u8), (((1745 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).sta).mlo_max_simultaneous_links;
}

// source line 1753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sta_mlo_simultaneous_links(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sta_mlo_simultaneous_links\0".as_ptr()) as *const u8), (((1758 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sta).mlo_max_simultaneous_links = value;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo_max_simultaneous_links %d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

// source line 1768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_mlo_conn_max_num(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sta_mlo_conn_max_num\0".as_ptr()) as *const u8), (((1772 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).sta).mlo_support_link_num;
}

// source line 1779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sta_mlo_conn_max_num(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sta_mlo_conn_max_num\0".as_ptr()) as *const u8), (((1785 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_sta_mlo_conn_max_num\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((value) != 0)) {
        (((*(mlme_obj)).cfg).sta).mlo_support_link_num = ((target_if_res_cfg_get_num_max_mlo_link(tgt_hdl)) as u8);
    } else {
        (((*(mlme_obj)).cfg).sta).mlo_support_link_num = value;
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo_support_link_num user input %d intersected value :%d\0".as_ptr()) as *const u8), ((value) as i32), (((((*(mlme_obj)).cfg).sta).mlo_support_link_num) as i32));
    return (0 as u32);
}

// source line 1807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_user_set_link_num(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_user_set_link_num\0".as_ptr()) as *const u8), (((1812 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sta).user_set_link_num = value;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"user_set_link_num %d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

// source line 1822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ml_link_control_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut value: u8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_release_ref: {
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_ml_link_control_mode\0".as_ptr()) as *const u8), (((1828 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"not mlo vdev\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        if (((!(!((*(vdev)).mlo_dev_ctx).is_null()))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).sta_ctx).is_null())))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo dev/sta ctx is null\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).ml_link_control_mode = value;
        __qdf_trace_noop((((31 as i32)) as u32), ((b"set ml_link_control_mode %d\0".as_ptr()) as *const u8), ((value) as i32));
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return;
}

// source line 1855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ml_link_control_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut value: u8 = 0 as u8;
    '__lbl_release_ref: {
        value = (0 as u8);
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ml_link_control_mode\0".as_ptr()) as *const u8), (((1862 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return (0 as u8);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (0 as u8);
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"not mlo vdev\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        if (((!(!((*(vdev)).mlo_dev_ctx).is_null()))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).sta_ctx).is_null())))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo dev/sta ctx is null\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        value = (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).ml_link_control_mode;
        __qdf_trace_noop((((31 as i32)) as u32), ((b"get ml_link_control_mode %d\0".as_ptr()) as *const u8), ((value) as i32));
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return value;
    0 as u8
}

// source line 1888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_restore_user_set_link_num(mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_restore_user_set_link_num\0".as_ptr()) as *const u8), (((1892 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    if (!(((((*(mlme_obj)).cfg).sta).user_set_link_num) != 0)) {
        return;
    }
    (((*(mlme_obj)).cfg).sta).mlo_support_link_num = (((*(mlme_obj)).cfg).sta).user_set_link_num;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"restore mlo_support_link_num %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).sta).user_set_link_num) as i32));
}

// source line 1905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_clear_user_set_link_num(mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_clear_user_set_link_num\0".as_ptr()) as *const u8), (((1909 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).sta).user_set_link_num = (0 as u8);
}

// source line 1916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_mlo_conn_band_bmp(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sta_mlo_conn_band_bmp\0".as_ptr()) as *const u8), (((1920 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).sta).mlo_support_link_band;
}

// source line 1927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sta_mlo_conn_band_bmp(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sta_mlo_conn_band_bmp\0".as_ptr()) as *const u8), (((1932 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sta).mlo_support_link_band = value;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo_support_link_conn band %d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

// source line 1942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_5gl_5gh_mlsr_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_5gl_5gh_mlsr_supported\0".as_ptr()) as *const u8), (((1946 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sta).mlo_5gl_5gh_mlsr;
}

// source line 1953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mlo_prefer_percentage(mut psoc: *mut wlan_objmgr_psoc, mut mlo_prefer_percentage: *mut i8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mlo_prefer_percentage\0".as_ptr()) as *const u8), (((1958 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo object\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_mlo_prefer_percentage\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlo_prefer_percentage)) = (((*(mlme_obj)).cfg).sta).mlo_prefer_percentage;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"mlo_prefer_percentage %d\0".as_ptr()) as *const u8), (((*(mlo_prefer_percentage))) as i32));
}

// source line 1968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_same_link_mld_addr(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sta_same_link_mld_addr\0".as_ptr()) as *const u8), (((1972 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sta).mlo_same_link_mld_address;
}

// source line 1980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_num_11b_tx_chains(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_num_11b_tx_chains\0".as_ptr()) as *const u8), (((1983 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).chainmask_cfg).num_11b_tx_chains;
    return (0 as u32);
}

// source line 1992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bt_chain_separation_flag(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bt_chain_separation_flag\0".as_ptr()) as *const u8), (((1995 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).chainmask_cfg).enable_bt_chain_separation;
    return (0 as u32);
}

// source line 2004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_num_11ag_tx_chains(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_num_11ag_tx_chains\0".as_ptr()) as *const u8), (((2007 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).chainmask_cfg).num_11ag_tx_chains;
    return (0 as u32);
}

// source line 2018
unsafe extern "C" fn wlan_mlme_configure_chain_mask_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut non_dbs_phy_cap: wma_caps_per_phy = { let mut __init: wma_caps_per_phy = core::mem::zeroed();
__init.ht_2g = (0 as u32);
__init };
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_configure_chain_mask_supported\0".as_ptr()) as *const u8), (((2021 as i32)) as u32));
    let mut status: u32 = 0 as u32;
    let mut as_enabled: bool = false;
    let mut enable_bt_chain_sep: bool = false;
    let mut enable2x2: bool = false;
    let mut dual_mac_feature: u8 = 0 as u8;
    let mut hw_dbs_2x2_cap: bool = false;
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    status = wma_get_caps_for_phyidx_hwmode((((&raw mut (non_dbs_phy_cap))) as *mut wma_caps_per_phy), (0 as u32), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't get phy caps. skip chain mask programming\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((((non_dbs_phy_cap).tx_chain_mask_2G) < ((((3 as i32)) as u32)))) || ((((non_dbs_phy_cap).rx_chain_mask_2G) < ((((3 as i32)) as u32)))))) || ((((non_dbs_phy_cap).tx_chain_mask_5G) < ((((3 as i32)) as u32)))))) || ((((non_dbs_phy_cap).rx_chain_mask_5G) < ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"firmware not capable. skip chain mask programming\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    enable_bt_chain_sep = (((*(mlme_obj)).cfg).chainmask_cfg).enable_bt_chain_separation;
    as_enabled = (((*(mlme_obj)).cfg).gen).as_enabled;
    ucfg_policy_mgr_get_dual_mac_feature(psoc, (((&raw mut (dual_mac_feature))) as *mut u8));
    hw_dbs_2x2_cap = policy_mgr_is_hw_dbs_2x2_capable(psoc);
    enable2x2 = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable2x2;
    if (((((((((enable2x2) as i32)) != 0) && ((!(enable_bt_chain_sep))))) || ((((as_enabled) as i32)) != 0))) || ((((((!(hw_dbs_2x2_cap))) && (((((dual_mac_feature) as i32)) != ((1 as i32)))))) && ((((enable2x2) as i32)) != 0)))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Cannot configure chainmask enable_bt_chain_sep %d as_enabled %d enable2x2 %d hw_dbs_2x2_cap %d dual_mac_feature %d\0".as_ptr()) as *const u8), ((enable_bt_chain_sep) as i32), ((as_enabled) as i32), ((enable2x2) as i32), ((hw_dbs_2x2_cap) as i32), ((dual_mac_feature) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_chain_mask_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_chain_mask_supported\0".as_ptr()) as *const u8), (((2069 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(wlan_mlme_configure_chain_mask_supported(psoc))) {
        return ((0 as i32)) != 0;
    }
    if (((((((((*(mlme_obj)).cfg).chainmask_cfg).txchainmask1x1) as i32)) != ((3 as i32)))) || ((((((((*(mlme_obj)).cfg).chainmask_cfg).rxchainmask1x1) as i32)) != ((3 as i32))))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"txchainmask1x1 %d rxchainmask1x1 %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).chainmask_cfg).txchainmask1x1) as i32), (((((*(mlme_obj)).cfg).chainmask_cfg).rxchainmask1x1) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_configure_chain_mask(mut psoc: *mut wlan_objmgr_psoc, mut session_id: u8) -> u32 {
    let mut ret_val: u32 = 0 as u32;
    let mut ch_msk_val: u8 = 0 as u8;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut mrc_disabled_2g_rx: bool = false;
    let mut mrc_disabled_2g_tx: bool = false;
    let mut mrc_disabled_5g_rx: bool = false;
    let mut mrc_disabled_5g_tx: bool = false;
    let mut setparam: [dev_set_param; 6] = core::mem::zeroed::<[dev_set_param; 6]>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        '__lbl_sendparam: {
            ret_val = (((16 as i32)) as u32);
            mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8), (((2104 as i32)) as u32));
            index = (0 as u8);
            if (!(!(mlme_obj).is_null())) {
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((31 as i32)) as u32), ((b"txchainmask1x1: %d rxchainmask1x1: %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).chainmask_cfg).txchainmask1x1) as i32), (((((*(mlme_obj)).cfg).chainmask_cfg).rxchainmask1x1) as i32));
            __qdf_trace_noop((((31 as i32)) as u32), ((b"tx_chain_mask_2g: %d, rx_chain_mask_2g: %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_2g) as i32), (((((*(mlme_obj)).cfg).chainmask_cfg).rx_chain_mask_2g) as i32));
            __qdf_trace_noop((((31 as i32)) as u32), ((b"tx_chain_mask_5g: %d, rx_chain_mask_5g: %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_5g) as i32), (((((*(mlme_obj)).cfg).chainmask_cfg).rx_chain_mask_5g) as i32));
            mrc_disabled_2g_rx = (*((((&raw mut (((*(mlme_obj)).cfg).nss_chains_ini_cfg).disable_rx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
            mrc_disabled_2g_tx = (*((((&raw mut (((*(mlme_obj)).cfg).nss_chains_ini_cfg).disable_tx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
            mrc_disabled_5g_rx = (*((((&raw mut (((*(mlme_obj)).cfg).nss_chains_ini_cfg).disable_rx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
            mrc_disabled_5g_tx = (*((((&raw mut (((*(mlme_obj)).cfg).nss_chains_ini_cfg).disable_tx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
            __qdf_trace_noop((((31 as i32)) as u32), ((b"MRC values TX:- 2g %d 5g %d RX:- 2g %d 5g %d\0".as_ptr()) as *const u8), ((mrc_disabled_2g_tx) as i32), ((mrc_disabled_5g_tx) as i32), ((mrc_disabled_2g_rx) as i32), ((mrc_disabled_5g_rx) as i32));
            if (!(wlan_mlme_configure_chain_mask_supported(psoc))) {
                return (((16 as i32)) as u32);
            }
            if ((((*(mlme_obj)).cfg).chainmask_cfg).txchainmask1x1) != 0 {
                ch_msk_val = (((*(mlme_obj)).cfg).chainmask_cfg).txchainmask1x1;
                if (wma_validate_txrx_chain_mask((((1 as i32)) as u32), ((ch_msk_val) as u32))) != 0 {
                    break '__lbl_error;
                }
                ret_val = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((1 as i32)) as u32), ((ch_msk_val) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((6 as i32)) as u8));
                if (((0 as u32)) != (ret_val)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at  wmi_pdev_param_tx_chain_mask\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            if ((((*(mlme_obj)).cfg).chainmask_cfg).rxchainmask1x1) != 0 {
                ch_msk_val = (((*(mlme_obj)).cfg).chainmask_cfg).rxchainmask1x1;
                if (wma_validate_txrx_chain_mask((((2 as i32)) as u32), ((ch_msk_val) as u32))) != 0 {
                    break '__lbl_error;
                }
                ret_val = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((2 as i32)) as u32), ((ch_msk_val) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((6 as i32)) as u8));
                if (((0 as u32)) != (ret_val)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_pdev_param_rx_chain_mask\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            if ((((((((*(mlme_obj)).cfg).chainmask_cfg).txchainmask1x1) as i32)) != 0) || (((((((*(mlme_obj)).cfg).chainmask_cfg).rxchainmask1x1) as i32)) != 0)) {
                __qdf_trace_noop((((31 as i32)) as u32), ((b"band agnostic tx/rx chain mask set. skip per band chain mask\0".as_ptr()) as *const u8));
                break '__lbl_sendparam;
            }
            if ((((((((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_2g) as i32)) != 0) && ((((mrc_disabled_2g_tx) as i32)) != 0)) {
                ch_msk_val = (((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_2g;
                ret_val = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((72 as i32)) as u32), ((ch_msk_val) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((6 as i32)) as u8));
                if (((0 as u32)) != (ret_val)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at  wmi_pdev_param_tx_chain_mask_2g\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            if ((((((((*(mlme_obj)).cfg).chainmask_cfg).rx_chain_mask_2g) as i32)) != 0) && ((((mrc_disabled_2g_rx) as i32)) != 0)) {
                ch_msk_val = (((*(mlme_obj)).cfg).chainmask_cfg).rx_chain_mask_2g;
                ret_val = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((73 as i32)) as u32), ((ch_msk_val) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((6 as i32)) as u8));
                if (((0 as u32)) != (ret_val)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_pdev_param_rx_chain_mask_2g\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            if ((((((((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_5g) as i32)) != 0) && ((((mrc_disabled_5g_tx) as i32)) != 0)) {
                ch_msk_val = (((*(mlme_obj)).cfg).chainmask_cfg).tx_chain_mask_5g;
                ret_val = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((74 as i32)) as u32), ((ch_msk_val) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((6 as i32)) as u8));
                if (((0 as u32)) != (ret_val)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at  wmi_pdev_param_tx_chain_mask_5g\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            if ((((((((*(mlme_obj)).cfg).chainmask_cfg).rx_chain_mask_5g) as i32)) != 0) && ((((mrc_disabled_5g_rx) as i32)) != 0)) {
                ch_msk_val = (((*(mlme_obj)).cfg).chainmask_cfg).rx_chain_mask_5g;
                ret_val = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((75 as i32)) as u32), ((ch_msk_val) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((6 as i32)) as u8));
                if (((0 as u32)) != (ret_val)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_pdev_param_rx_chain_mask_5g\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
        } // label: sendparam
        ret_val = wma_send_multi_pdev_vdev_set_params((0 as u32), (0 as u8), (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (ret_val)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send chainmask params\0".as_ptr()) as *const u8), ((b"wlan_mlme_configure_chain_mask\0".as_ptr()) as *const u8));
        }
    } // label: error
    return ret_val;
    0 as u32
}

// source line 2245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_manufacturer_name(mut psoc: *mut wlan_objmgr_psoc, mut pbuf: *mut u8, mut plen: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_manufacturer_name\0".as_ptr()) as *const u8), (((2250 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(plen)) = ((qdf_str_lcopy(pbuf, (((((&raw mut (((*(mlme_obj)).cfg).product_details).manufacturer_name)) as *mut u8)) as *const u8), (*(plen)))) as u32);
    return (0 as u32);
}

// source line 2261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_model_number(mut psoc: *mut wlan_objmgr_psoc, mut pbuf: *mut u8, mut plen: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_model_number\0".as_ptr()) as *const u8), (((2266 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(plen)) = ((qdf_str_lcopy(pbuf, (((((&raw mut (((*(mlme_obj)).cfg).product_details).model_number)) as *mut u8)) as *const u8), (*(plen)))) as u32);
    return (0 as u32);
}

// source line 2278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_model_name(mut psoc: *mut wlan_objmgr_psoc, mut pbuf: *mut u8, mut plen: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_model_name\0".as_ptr()) as *const u8), (((2283 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(plen)) = ((qdf_str_lcopy(pbuf, (((((&raw mut (((*(mlme_obj)).cfg).product_details).model_name)) as *mut u8)) as *const u8), (*(plen)))) as u32);
    return (0 as u32);
}

// source line 2294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_manufacture_product_version(mut psoc: *mut wlan_objmgr_psoc, mut pbuf: *mut u8, mut plen: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_manufacture_product_version\0".as_ptr()) as *const u8), (((2299 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(plen)) = ((qdf_str_lcopy(pbuf, (((((&raw mut (((*(mlme_obj)).cfg).product_details).manufacture_product_version)) as *mut u8)) as *const u8), (*(plen)))) as u32);
    return (0 as u32);
}

// source line 2310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_manufacture_product_name(mut psoc: *mut wlan_objmgr_psoc, mut pbuf: *mut u8, mut plen: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_manufacture_product_name\0".as_ptr()) as *const u8), (((2315 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(plen)) = ((qdf_str_lcopy(pbuf, (((((&raw mut (((*(mlme_obj)).cfg).product_details).manufacture_product_name)) as *mut u8)) as *const u8), (*(plen)))) as u32);
    return (0 as u32);
}

// source line 2326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_tl_delayed_trgr_frm_int(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_tl_delayed_trgr_frm_int\0".as_ptr()) as *const u8), (((2331 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((3000 as i32)) as u32);
        return;
    }
    (*(value)) = (((*(mlme_obj)).cfg).wmm_params).delayed_trigger_frm_int;
}

// source line 2341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_dir_ac_vo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_dir_ac_vo\0".as_ptr()) as *const u8), (((2346 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).dir_ac_vo;
    return (0 as u32);
}

// source line 2356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_nom_msdu_size_ac_vo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_nom_msdu_size_ac_vo\0".as_ptr()) as *const u8), (((2361 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).nom_msdu_size_ac_vo;
    return (0 as u32);
}

// source line 2370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_mean_data_rate_ac_vo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_mean_data_rate_ac_vo\0".as_ptr()) as *const u8), (((2375 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).mean_data_rate_ac_vo;
    return (0 as u32);
}

// source line 2384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_min_phy_rate_ac_vo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_min_phy_rate_ac_vo\0".as_ptr()) as *const u8), (((2389 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).min_phy_rate_ac_vo;
    return (0 as u32);
}

// source line 2398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_sba_ac_vo(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_sba_ac_vo\0".as_ptr()) as *const u8), (((2402 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).sba_ac_vo;
    return (0 as u32);
}

// source line 2412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_vo_srv_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_vo_srv_intv\0".as_ptr()) as *const u8), (((2417 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).uapsd_vo_srv_intv;
    return (0 as u32);
}

// source line 2426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_vo_sus_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_vo_sus_intv\0".as_ptr()) as *const u8), (((2431 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vo).uapsd_vo_sus_intv;
    return (0 as u32);
}

// source line 2440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_ampdu_len_exp(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_ampdu_len_exp\0".as_ptr()) as *const u8), (((2445 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).ampdu_len_exponent;
    return (0 as u32);
}

// source line 2454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_max_mpdu_len(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_max_mpdu_len\0".as_ptr()) as *const u8), (((2459 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).ampdu_len;
    return (0 as u32);
}

// source line 2468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_ht_smps(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_ht_smps\0".as_ptr()) as *const u8), (((2473 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ht_caps).smps;
    return (0 as u32);
}

// source line 2483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_dir_ac_vi(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_dir_ac_vi\0".as_ptr()) as *const u8), (((2487 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).dir_ac_vi;
    return (0 as u32);
}

// source line 2496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_nom_msdu_size_ac_vi(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_nom_msdu_size_ac_vi\0".as_ptr()) as *const u8), (((2501 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).nom_msdu_size_ac_vi;
    return (0 as u32);
}

// source line 2512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_mean_data_rate_ac_vi(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_mean_data_rate_ac_vi\0".as_ptr()) as *const u8), (((2517 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).mean_data_rate_ac_vi;
    return (0 as u32);
}

// source line 2526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_min_phy_rate_ac_vi(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_min_phy_rate_ac_vi\0".as_ptr()) as *const u8), (((2531 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).min_phy_rate_ac_vi;
    return (0 as u32);
}

// source line 2540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_sba_ac_vi(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_sba_ac_vi\0".as_ptr()) as *const u8), (((2545 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).sba_ac_vi;
    return (0 as u32);
}

// source line 2555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_vi_srv_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_vi_srv_intv\0".as_ptr()) as *const u8), (((2560 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).uapsd_vi_srv_intv;
    return (0 as u32);
}

// source line 2569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_vi_sus_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_vi_sus_intv\0".as_ptr()) as *const u8), (((2574 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_vi).uapsd_vi_sus_intv;
    return (0 as u32);
}

// source line 2584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_dir_ac_be(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_dir_ac_be\0".as_ptr()) as *const u8), (((2588 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).dir_ac_be;
    return (0 as u32);
}

// source line 2597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_nom_msdu_size_ac_be(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_nom_msdu_size_ac_be\0".as_ptr()) as *const u8), (((2602 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).nom_msdu_size_ac_be;
    return (0 as u32);
}

// source line 2612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_mean_data_rate_ac_be(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_mean_data_rate_ac_be\0".as_ptr()) as *const u8), (((2617 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).mean_data_rate_ac_be;
    return (0 as u32);
}

// source line 2626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_min_phy_rate_ac_be(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_min_phy_rate_ac_be\0".as_ptr()) as *const u8), (((2631 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).min_phy_rate_ac_be;
    return (0 as u32);
}

// source line 2641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_sba_ac_be(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_sba_ac_be\0".as_ptr()) as *const u8), (((2645 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).sba_ac_be;
    return (0 as u32);
}

// source line 2654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_be_srv_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_be_srv_intv\0".as_ptr()) as *const u8), (((2659 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).uapsd_be_srv_intv;
    return (0 as u32);
}

// source line 2668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_be_sus_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_be_sus_intv\0".as_ptr()) as *const u8), (((2673 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_be).uapsd_be_sus_intv;
    return (0 as u32);
}

// source line 2683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_dir_ac_bk(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_dir_ac_bk\0".as_ptr()) as *const u8), (((2687 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).dir_ac_bk;
    return (0 as u32);
}

// source line 2696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_nom_msdu_size_ac_bk(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_nom_msdu_size_ac_bk\0".as_ptr()) as *const u8), (((2701 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).nom_msdu_size_ac_bk;
    return (0 as u32);
}

// source line 2711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_mean_data_rate_ac_bk(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_mean_data_rate_ac_bk\0".as_ptr()) as *const u8), (((2716 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).mean_data_rate_ac_bk;
    return (0 as u32);
}

// source line 2725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_min_phy_rate_ac_bk(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_min_phy_rate_ac_bk\0".as_ptr()) as *const u8), (((2730 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).min_phy_rate_ac_bk;
    return (0 as u32);
}

// source line 2740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_sba_ac_bk(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_sba_ac_bk\0".as_ptr()) as *const u8), (((2744 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).sba_ac_bk;
    return (0 as u32);
}

// source line 2754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_bk_srv_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_bk_srv_intv\0".as_ptr()) as *const u8), (((2759 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).uapsd_bk_srv_intv;
    return (0 as u32);
}

// source line 2769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_bk_sus_intv(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_bk_sus_intv\0".as_ptr()) as *const u8), (((2774 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).ac_bk).uapsd_bk_sus_intv;
    return (0 as u32);
}

// source line 2784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_mode\0".as_ptr()) as *const u8), (((2788 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_config).wmm_mode;
    return (0 as u32);
}

// source line 2798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_80211e_is_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_80211e_is_enabled\0".as_ptr()) as *const u8), (((2802 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_config).b80211e_is_enabled;
    return (0 as u32);
}

// source line 2812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wmm_uapsd_mask(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_wmm_uapsd_mask\0".as_ptr()) as *const u8), (((2816 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_config).uapsd_mask;
    return (0 as u32);
}

// source line 2826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_inactivity_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_inactivity_interval\0".as_ptr()) as *const u8), (((2831 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (0 as u32);
        return;
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_tspec_element).inactivity_intv;
}

// source line 2841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_is_ts_burst_size_enable(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_is_ts_burst_size_enable\0".as_ptr()) as *const u8), (((2846 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        return;
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_tspec_element).burst_size_def;
}

// source line 2855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ts_info_ack_policy(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ts_info_ack_policy\0".as_ptr()) as *const u8), (((2860 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (0 as u32);
        return;
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_tspec_element).ts_ack_policy;
}

// source line 2871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ts_acm_value_for_ac(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ts_acm_value_for_ac\0".as_ptr()) as *const u8), (((2875 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).wmm_params).wmm_tspec_element).ts_acm_is_off;
    return (0 as u32);
}

// source line 2917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_listen_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_listen_interval\0".as_ptr()) as *const u8), (((2922 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).listen_interval) as i32);
    return (0 as u32);
}

// source line 2931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_listen_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sap_listen_interval\0".as_ptr()) as *const u8), (((2936 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((value) >= ((0 as i32)))) && (((value) <= ((65535 as i32))))) {
        (((*(mlme_obj)).cfg).sap_cfg).listen_interval = ((value) as u16);
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_assoc_sta_limit(mut psoc: *mut wlan_objmgr_psoc, mut value: i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_assoc_sta_limit\0".as_ptr()) as *const u8), (((2953 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((((value) >= ((1 as i32)))) && (((value) <= ((64 as i32)))))) && (((value) <= ((((((*(mlme_obj)).cfg).sap_cfg).sap_max_no_peers) as i32))))) {
        (((*(mlme_obj)).cfg).sap_cfg).assoc_sta_limit = ((value) as u8);
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_assoc_sta_limit(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_assoc_sta_limit\0".as_ptr()) as *const u8), (((2971 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).assoc_sta_limit) as i32);
    return (0 as u32);
}

// source line 2980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_get_peer_info(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_get_peer_info\0".as_ptr()) as *const u8), (((2985 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_get_peer_info;
    return (0 as u32);
}

// source line 2994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_get_peer_info(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sap_get_peer_info\0".as_ptr()) as *const u8), (((2999 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sap_cfg).sap_get_peer_info = value;
    return (0 as u32);
}

// source line 3009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_bcast_deauth_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_bcast_deauth_enabled\0".as_ptr()) as *const u8), (((3014 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).is_sap_bcast_deauth_enabled;
    return (0 as u32);
}

// source line 3024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_6g_sap_fd_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_6g_sap_fd_enabled\0".as_ptr()) as *const u8), (((3029 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).is_6g_sap_fd_enabled;
    return (0 as u32);
}

// source line 3038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_allow_all_channels(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_allow_all_channels\0".as_ptr()) as *const u8), (((3043 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_allow_all_chan_param_name;
    return (0 as u32);
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_max_peers(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_max_peers\0".as_ptr()) as *const u8), (((3057 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).sap_max_no_peers) as i32);
    return (0 as u32);
}

// source line 3066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_max_peers(mut psoc: *mut wlan_objmgr_psoc, mut value: i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sap_max_peers\0".as_ptr()) as *const u8), (((3071 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((value) >= ((1 as i32)))) && (((value) <= ((64 as i32))))) {
        (((*(mlme_obj)).cfg).sap_cfg).sap_max_no_peers = ((value) as u8);
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_max_offload_peers(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_max_offload_peers\0".as_ptr()) as *const u8), (((3088 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).sap_max_offload_peers) as i32);
    return (0 as u32);
}

// source line 3097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_max_offload_reorder_buffs(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_max_offload_reorder_buffs\0".as_ptr()) as *const u8), (((3102 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).sap_max_offload_reorder_buffs) as i32);
    return (0 as u32);
}

// source line 3111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_chn_switch_bcn_count(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_chn_switch_bcn_count\0".as_ptr()) as *const u8), (((3116 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).sap_ch_switch_beacon_cnt) as i32);
    return (0 as u32);
}

// source line 3125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_chn_switch_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_chn_switch_mode\0".as_ptr()) as *const u8), (((3130 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_ch_switch_mode;
    return (0 as u32);
}

// source line 3139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_internal_restart(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_internal_restart\0".as_ptr()) as *const u8), (((3144 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_internal_restart;
    return (0 as u32);
}

// source line 3153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_max_modulated_dtim(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_max_modulated_dtim\0".as_ptr()) as *const u8), (((3158 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).max_li_modulated_dtim_time;
    return (0 as u32);
}

// source line 3167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_chan_pref_location(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_chan_pref_location\0".as_ptr()) as *const u8), (((3172 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_pref_chan_location;
    return (0 as u32);
}

// source line 3181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_country_priority(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_country_priority\0".as_ptr()) as *const u8), (((3186 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).country_code_priority;
    return (0 as u32);
}

// source line 3195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_reduced_beacon_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_reduced_beacon_interval\0".as_ptr()) as *const u8), (((3200 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (0 as i32);
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).sap_cfg).reduced_beacon_interval) as i32);
    return (0 as u32);
}

// source line 3211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_chan_switch_rate_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_chan_switch_rate_enabled\0".as_ptr()) as *const u8), (((3216 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).chan_switch_hostapd_rate_enabled_name;
    return (0 as u32);
}

// source line 3225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_force_11n_for_11ac(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_force_11n_for_11ac\0".as_ptr()) as *const u8), (((3230 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_force_11n_for_11ac;
    return (0 as u32);
}

// source line 3239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_go_force_11n_for_11ac(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_go_force_11n_for_11ac\0".as_ptr()) as *const u8), (((3244 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).go_force_11n_for_11ac;
    return (0 as u32);
}

// source line 3253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_sap_11ac_override(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_sap_11ac_override\0".as_ptr()) as *const u8), (((3258 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_11ac_override;
    return (0 as u32);
}

// source line 3268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_go_11ac_override(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_go_11ac_override\0".as_ptr()) as *const u8), (((3273 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).go_11ac_override;
    return (0 as u32);
}

// source line 3283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_11ac_override(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sap_11ac_override\0".as_ptr()) as *const u8), (((3288 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sap_cfg).sap_11ac_override = value;
    return (0 as u32);
}

// source line 3296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_go_11ac_override(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_go_11ac_override\0".as_ptr()) as *const u8), (((3301 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sap_cfg).go_11ac_override = value;
    return (0 as u32);
}

// source line 3309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bigtk_support(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bigtk_support\0".as_ptr()) as *const u8), (((3312 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).bigtk_support;
    return (0 as u32);
}

// source line 3322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ocv_support(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ocv_support\0".as_ptr()) as *const u8), (((3325 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).ocv_support;
    return (0 as u32);
}

// source line 3335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_host_scan_abort_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_host_scan_abort_support\0".as_ptr()) as *const u8), (((3337 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).gen).stop_all_host_scan_support;
}

// source line 3345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_dual_sta_roam_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_dual_sta_roam_support\0".as_ptr()) as *const u8), (((3347 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).gen).dual_sta_roam_fw_support;
}

// source line 3355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_oce_sta_enabled_info(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_oce_sta_enabled_info\0".as_ptr()) as *const u8), (((3358 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).oce).oce_sta_enabled;
    return (0 as u32);
}

// source line 3367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_oce_sap_enabled_info(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_oce_sap_enabled_info\0".as_ptr()) as *const u8), (((3370 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).oce).oce_sap_enabled;
    return (0 as u32);
}

// source line 3387
unsafe extern "C" fn wlan_mlme_send_oce_flags_fw(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut updated_fw_value: *mut u8 = ((arg) as *mut u8);
    let mut dynamic_fw_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev_id: u8 = 0 as u8;
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        dynamic_fw_value = mlme_get_dynamic_oce_flags(vdev);
        if (!(!(dynamic_fw_value).is_null())) {
            return;
        }
        if (((((*(updated_fw_value))) as i32)) == ((((*(dynamic_fw_value))) as i32))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"Current FW flags matches with updated value.\0".as_ptr()) as *const u8));
            return;
        }
        (*(dynamic_fw_value)) = (*(updated_fw_value));
        vdev_id = wlan_vdev_get_id(vdev);
        if (wma_cli_set_command(((vdev_id) as i32), (120 as i32), (((*(updated_fw_value))) as u32), (1 as i32))) != 0 {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send OCE update to FW\0".as_ptr()) as *const u8), ((b"wlan_mlme_send_oce_flags_fw\0".as_ptr()) as *const u8));
        }
    }
}

// source line 3412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_oce_flags(mut pdev: *mut wlan_objmgr_pdev) {
    let mut sap_connected_peer: u16 = 0 as u16;
    let mut go_connected_peer: u16 = 0 as u16;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut updated_fw_value: u8 = (0 as u8);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    sap_connected_peer = wlan_util_get_peer_count_for_mode(pdev, (((1 as i32)) as u32));
    go_connected_peer = wlan_util_get_peer_count_for_mode(pdev, (((3 as i32)) as u32));
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_update_oce_flags\0".as_ptr()) as *const u8), (((3427 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    if (((((sap_connected_peer) as i32)) != 0) || ((((go_connected_peer) as i32)) != 0)) {
        updated_fw_value = (((*(mlme_obj)).cfg).oce).feature_bitmap;
        { let __old = updated_fw_value; let __nv = (__old & ((((!((1 as i32)))) as u8))); updated_fw_value = __nv; __nv };
        { let __old = updated_fw_value; let __nv = (__old & ((((!((8 as i32)))) as u8))); updated_fw_value = __nv; __nv };
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Disable STA OCE probe req rate and defferal updated_fw_value :%d\0".as_ptr()) as *const u8), ((updated_fw_value) as i32));
    } else {
        updated_fw_value = (((*(mlme_obj)).cfg).oce).feature_bitmap;
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Update the STA OCE flags to default INI updated_fw_value :%d\0".as_ptr()) as *const u8), ((updated_fw_value) as i32));
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_mlme_send_oce_flags_fw), (((((&raw mut (updated_fw_value))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), (((2 as i32)) as u32));
}

// source line 3451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_ap_prot_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_ap_prot_enabled\0".as_ptr()) as *const u8), (((3455 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sap_protection_cfg).is_ap_prot_enabled;
}

// source line 3462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ap_protection_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ap_protection_mode\0".as_ptr()) as *const u8), (((3467 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_protection_cfg).ap_protection_mode;
    return (0 as u32);
}

// source line 3476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_ap_obss_prot_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_ap_obss_prot_enabled\0".as_ptr()) as *const u8), (((3481 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_protection_cfg).enable_ap_obss_protection;
    return (0 as u32);
}

// source line 3490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_rts_threshold(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_rts_threshold\0".as_ptr()) as *const u8), (((3495 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).threshold).rts_threshold;
    return (0 as u32);
}

// source line 3504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_rts_threshold(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wlan_mlme_set_rts_threshold\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_rts_threshold\0".as_ptr()) as *const u8), (((3515 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).threshold).rts_threshold = value;
    wma_update_rts_params(wma_handle, value);
    return (0 as u32);
}

// source line 3526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_frag_threshold(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_frag_threshold\0".as_ptr()) as *const u8), (((3531 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).threshold).frag_threshold;
    return (0 as u32);
}

// source line 3540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_frag_threshold(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wlan_mlme_set_frag_threshold\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_frag_threshold\0".as_ptr()) as *const u8), (((3551 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).threshold).frag_threshold = value;
    wma_update_frag_params(wma_handle, value);
    return (0 as u32);
}

// source line 3563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_fils_enabled_info(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_fils_enabled_info\0".as_ptr()) as *const u8), (((3566 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (*(cfg_psoc_get_values(psoc))).__CFG_IS_FILS_ENABLED_internal;
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).oce).fils_enabled;
    return (0 as u32);
}

// source line 3578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_fils_enabled_info(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_fils_enabled_info\0".as_ptr()) as *const u8), (((3581 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).oce).fils_enabled = value;
    return (0 as u32);
}

// source line 3590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_primary_interface(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_primary_interface\0".as_ptr()) as *const u8), (((3593 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).gen).dual_sta_policy).primary_vdev_id = value;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set primary iface to :%d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

// source line 3604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_primary_interface_configured(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_cm_same_band_sta_allowed(psoc);
}

// source line 3609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_peer_get_assoc_rsp_ies(mut peer: *mut wlan_objmgr_peer, mut ie_buf: *mut *const u8, mut ie_len: *mut u64) -> u32 {
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    if (((((!(!(peer).is_null()))) || ((!(!(ie_buf).is_null()))))) || ((!(!(ie_len).is_null())))) {
        return (((4 as i32)) as u32);
    }
    (*(ie_buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    (*(ie_len)) = (0 as u64);
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (((!(!(peer_priv).is_null()))) || (((((*(peer_priv)).assoc_rsp).len) == ((0 as u32))))) {
        return (0 as u32);
    }
    (*(ie_buf)) = ((((*(peer_priv)).assoc_rsp).ptr) as *const u8);
    (*(ie_len)) = ((((*(peer_priv)).assoc_rsp).len) as u64);
    return (0 as u32);
}

// source line 3633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mcc_duty_cycle_percentage(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut i: u32 = 0 as u32;
    let mut operating_channel: u32 = 0 as u32;
    let mut quota_value: u32 = (((70 as i32)) as u32);
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    let mut count: u32 = 0 as u32;
    let mut primary_sta_freq: u32 = (0 as u32);
    let mut secondary_sta_freq: u32 = (0 as u32);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mcc_duty_cycle_percentage\0".as_ptr()) as *const u8), (((3647 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
    if (((((((*(dual_sta_policy)).primary_vdev_id) as i32)) == ((255 as i32)))) || ((((((*(dual_sta_policy)).concurrent_sta_policy) as i32)) == ((1 as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid primary vdev id or policy is unbaised :%d\0".as_ptr()) as *const u8), (((*(dual_sta_policy)).concurrent_sta_policy) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    count = policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (op_ch_freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
    if ((count) != ((((2 as i32)) as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"STA+STA concurrency is not present\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((((*(dual_sta_policy)).primary_vdev_id) as i32))) {
                primary_sta_freq = (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((104 as i32)) as u32), ((b"primary sta vdev:%d at index:%d, freq:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32), i, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)));
            } else {
                secondary_sta_freq = (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((104 as i32)) as u32), ((b"secondary sta vdev:%d at index:%d, freq:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32), i, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
    }
    if (((!((primary_sta_freq) != 0))) || ((!((secondary_sta_freq) != 0)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid primary or secondary sta freq\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    operating_channel = ((wlan_reg_freq_to_chan(pdev, primary_sta_freq)) as u32);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"First connection channel No.:%d and quota:%dms\0".as_ptr()) as *const u8), operating_channel, quota_value);
    quota_value = ((quota_value) << (((8 as i32)) as u32));
    { let __old = quota_value; let __nv = (__old | (operating_channel)); quota_value = __nv; __nv };
    operating_channel = ((wlan_reg_freq_to_chan(pdev, secondary_sta_freq)) as u32);
    if (!((operating_channel) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Secondary adapter op channel is invalid\0".as_ptr()) as *const u8));
    }
    quota_value = ((quota_value) << (((8 as i32)) as u32));
    { let __old = quota_value; let __nv = (__old | (operating_channel)); quota_value = __nv; __nv };
    { let __old = quota_value; let __nv = (__old | (((((wlan_reg_freq_to_band(primary_sta_freq)) << (((24 as i32)) as u32))) & ((((50331648 as i32)) as u32))))); quota_value = __nv; __nv };
    { let __old = quota_value; let __nv = (__old | (((((wlan_reg_freq_to_band(secondary_sta_freq)) << (((26 as i32)) as u32))) & ((((201326592 as i32)) as u32))))); quota_value = __nv; __nv };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"quota value: 0x%x\0".as_ptr()) as *const u8), quota_value);
    return ((quota_value) as i32);
}

// source line 3736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_enable_bcast_probe_rsp(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_enable_bcast_probe_rsp\0".as_ptr()) as *const u8), (((3739 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).oce).enable_bcast_probe_rsp = value;
    return (0 as u32);
}

// source line 3749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_miracast_mcc_rest_time(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sta_miracast_mcc_rest_time\0".as_ptr()) as *const u8), (((3754 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sta).sta_miracast_mcc_rest_time;
    return (0 as u32);
}

// source line 3764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_max_modulated_dtim_ms(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_max_modulated_dtim_ms\0".as_ptr()) as *const u8), (((3769 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sta).max_li_modulated_dtim_time_ms;
    return (0 as u32);
}

// source line 3779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_scan_probe_unicast_ra(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_scan_probe_unicast_ra\0".as_ptr()) as *const u8), (((3784 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sta).usr_scan_probe_unicast_ra;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"scan_probe_unicast_ra %d\0".as_ptr()) as *const u8), (((*(value))) as i32));
    return (0 as u32);
}

// source line 3796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_scan_probe_unicast_ra(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_scan_probe_unicast_ra\0".as_ptr()) as *const u8), (((3801 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"scan_probe_unicast_ra %d\0".as_ptr()) as *const u8), ((value) as i32));
    (((*(mlme_obj)).cfg).sta).usr_scan_probe_unicast_ra = value;
    return (0 as u32);
}

// source line 3812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_mcc_chnl_avoid(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_mcc_chnl_avoid\0".as_ptr()) as *const u8), (((3817 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).sap_mcc_chnl_avoid;
    return (0 as u32);
}

// source line 3827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mcc_bcast_prob_resp(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mcc_bcast_prob_resp\0".as_ptr()) as *const u8), (((3832 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).feature_flags).mcc_bcast_prob_rsp;
    return (0 as u32);
}

// source line 3842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mcc_rts_cts_prot(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mcc_rts_cts_prot\0".as_ptr()) as *const u8), (((3847 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).feature_flags).mcc_rts_cts_prot;
    return (0 as u32);
}

// source line 3857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mcc_feature(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mcc_feature\0".as_ptr()) as *const u8), (((3862 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).feature_flags).enable_mcc) as u8);
    return (0 as u32);
}

// source line 3871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_edca_params(mut edca_params: *mut wlan_mlme_edca_params, mut data: *mut u8, mut edca_ac: u32) -> u32 {
    let mut len: u64 = 0 as u64;
    match ((edca_ac) as i128) {
        0 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acbe_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acbe_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acbk_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acbk_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acvi_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acvi_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acvo_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acvo_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acbk_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acbk_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acbe_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acbe_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acvi_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acvi_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            len = ((*(edca_params)).ani_acvo_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).ani_acvo_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acbe_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acbe_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acbk_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acbk_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acvi_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acvi_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acvo_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acvo_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acbe_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acbe_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acbk_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acbk_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acvi_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acvi_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            len = ((*(edca_params)).wme_acvo_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).wme_acvo_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acbe_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acbe_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acbk_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acbk_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acvi_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acvi_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acvo_l).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acvo_l)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acbe_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acbe_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acbk_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acbk_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acvi_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acvi_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            len = ((*(edca_params)).etsi_acvo_b).len;
            wlan_mlme_get_cfg_str(data, (((&raw mut (*(edca_params)).etsi_acvo_b)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid edca access category\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_edca_params\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 4003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_wep_key(mut vdev: *mut wlan_objmgr_vdev, mut wep_params: *mut wlan_mlme_wep_cfg, mut wep_keyid: u32, mut default_key: *mut u8, mut key_len: *mut u64) -> u32 {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    if ((wep_keyid) >= ((((4 as i32)) as u32))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect wep key index %d\0".as_ptr()) as *const u8), ((b"mlme_get_wep_key\0".as_ptr()) as *const u8), wep_keyid);
        return (((4 as i32)) as u32);
    }
    crypto_key = wlan_crypto_get_key(vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((wep_keyid) as u8));
    if (!(!(crypto_key).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Crypto KEY not present\0".as_ptr()) as *const u8), ((b"mlme_get_wep_key\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(crypto_key)).keylen) as i32)) > ((13 as i32))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key too large to hold\0".as_ptr()) as *const u8), ((b"mlme_get_wep_key\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(key_len)) = (((*(crypto_key)).keylen) as u64);
    qdf_mem_copy(((default_key) as *mut core::ffi::c_void), (((((&raw mut (*(crypto_key)).keyval)) as *mut [u8; 48])) as *const core::ffi::c_void), (((*(crypto_key)).keylen) as u32));
    return (0 as u32);
}

// source line 4031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_11h_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_11h_enabled\0".as_ptr()) as *const u8), (((4035 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).enabled_11h;
    return (0 as u32);
}

// source line 4045
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_11h_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_11h_enabled\0".as_ptr()) as *const u8), (((4049 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).enabled_11h = value;
    return (0 as u32);
}

// source line 4059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_11d_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_11d_enabled\0".as_ptr()) as *const u8), (((4063 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).enabled_11d;
    return (0 as u32);
}

// source line 4073
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_11d_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_11d_enabled\0".as_ptr()) as *const u8), (((4077 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).enabled_11d = value;
    return (0 as u32);
}

// source line 4087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_rf_test_mode_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_rf_test_mode_enabled\0".as_ptr()) as *const u8), (((4091 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).enabled_rf_test_mode;
    return (0 as u32);
}

// source line 4103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_rf_test_mode_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_rf_test_mode_enabled\0".as_ptr()) as *const u8), (((4107 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).enabled_rf_test_mode = value;
    return (0 as u32);
}

// source line 4119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_rf_mode_force_pwr_type(mut psoc: *mut wlan_objmgr_psoc, mut value: i8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_rf_mode_force_pwr_type\0".as_ptr()) as *const u8), (((4124 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((((((value) as i32)) > (((1 as i32)).wrapping_neg()))) && (((((value) as i32)) <= ((2 as i32)))))) && (((((((*(mlme_obj)).cfg).gen).enabled_rf_test_mode) as i32)) != 0)) {
        (((*(mlme_obj)).cfg).gen).rf_mode_force_pwr_type = value;
    } else {
        (((*(mlme_obj)).cfg).gen).rf_mode_force_pwr_type = ((((1 as i32)).wrapping_neg()) as i8);
    }
    return (0 as u32);
}

// source line 4140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_rf_mode_force_pwr_type(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut i8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_rf_mode_force_pwr_type\0".as_ptr()) as *const u8), (((4145 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).rf_mode_force_pwr_type;
    return (0 as u32);
}

// source line 4156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_standard_6ghz_conn_policy_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_standard_6ghz_conn_policy_enabled\0".as_ptr()) as *const u8), (((4161 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).std_6ghz_conn_policy;
    return (0 as u32);
}

// source line 4171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_relaxed_lpi_conn_policy_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_relaxed_lpi_conn_policy_enabled\0".as_ptr()) as *const u8), (((4176 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).relaxed_lpi_conn_policy;
    return (0 as u32);
}

// source line 4188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_eht_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_eht_mode\0".as_ptr()) as *const u8), (((4192 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).eht_mode;
    return (0 as u32);
}

// source line 4202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_emlsr_mode_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_emlsr_mode_enabled\0".as_ptr()) as *const u8), (((4206 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).enable_emlsr_mode;
    return (0 as u32);
}

// source line 4216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_emlsr_mode_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut emlsr_cap: bool = false;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_emlsr_mode_enabled\0".as_ptr()) as *const u8), (((4221 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    emlsr_cap = wma_get_mlo_sap_emlsr(get_wmi_unified_hdl_from_psoc(psoc));
    (*(value)) = (((((emlsr_cap) as i32)) & ((((((*(mlme_obj)).cfg).gen).enable_sap_emlsr_mode) as i32)))) != 0;
    __qdf_trace_noop((((31 as i32)) as u32), ((b"emlsr %d from fw cap, ini %d return %d\0".as_ptr()) as *const u8), ((emlsr_cap) as i32), (((((*(mlme_obj)).cfg).gen).enable_sap_emlsr_mode) as i32), (((*(value))) as i32));
    return (0 as u32);
}

// source line 4234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_eht_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_eht_mode\0".as_ptr()) as *const u8), (((4238 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).eht_mode = value;
    return (0 as u32);
}

// source line 4248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_emlsr_mode_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_emlsr_mode_enabled\0".as_ptr()) as *const u8), (((4252 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).enable_emlsr_mode = value;
    return (0 as u32);
}

// source line 4262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_eml_params(mut psoc: *mut wlan_objmgr_psoc, mut cap: *mut wlan_psoc_host_mac_phy_caps_ext2) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    if (!((wlan_mlo_eml_cap::__bf_get_emlsr_supp((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap))) != 0)) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"EMLSR supp: %d\0".as_ptr()) as *const u8), ((wlan_mlo_eml_cap::__bf_get_emlsr_supp((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap))) as i32));
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_eml_params\0".as_ptr()) as *const u8), (((4272 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No psoc object\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_eml_params\0".as_ptr()) as *const u8));
        return;
    }
    wlan_mlme_eml_cap::__bf_set_emlsr_supp((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *mut wlan_mlme_eml_cap), wlan_mlo_eml_cap::__bf_get_emlsr_supp((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap)));
    wlan_mlme_eml_cap::__bf_set_emlsr_pad_delay((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *mut wlan_mlme_eml_cap), wlan_mlo_eml_cap::__bf_get_emlsr_pad_delay((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap)));
    wlan_mlme_eml_cap::__bf_set_emlsr_trans_delay((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *mut wlan_mlme_eml_cap), wlan_mlo_eml_cap::__bf_get_emlsr_trans_delay((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap)));
    wlan_mlme_eml_cap::__bf_set_emlmr_supp((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *mut wlan_mlme_eml_cap), wlan_mlo_eml_cap::__bf_get_emlmr_supp((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap)));
    wlan_mlme_eml_cap::__bf_set_trans_timeout((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *mut wlan_mlme_eml_cap), wlan_mlo_eml_cap::__bf_get_trans_timeout((((&raw mut (*(cap)).emlcap)) as *const wlan_mlo_eml_cap)));
}

// source line 4285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_eml_params(mut psoc: *mut wlan_objmgr_psoc, mut cap: *mut wlan_mlo_eml_cap) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_eml_params\0".as_ptr()) as *const u8), (((4290 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No psoc object\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_eml_params\0".as_ptr()) as *const u8));
        return;
    }
    wlan_mlo_eml_cap::__bf_set_emlsr_supp(((cap) as *mut wlan_mlo_eml_cap), wlan_mlme_eml_cap::__bf_get_emlsr_supp((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *const wlan_mlme_eml_cap)));
    wlan_mlo_eml_cap::__bf_set_emlsr_pad_delay(((cap) as *mut wlan_mlo_eml_cap), wlan_mlme_eml_cap::__bf_get_emlsr_pad_delay((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *const wlan_mlme_eml_cap)));
    wlan_mlo_eml_cap::__bf_set_emlsr_trans_delay(((cap) as *mut wlan_mlo_eml_cap), wlan_mlme_eml_cap::__bf_get_emlsr_trans_delay((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *const wlan_mlme_eml_cap)));
    wlan_mlo_eml_cap::__bf_set_emlmr_supp(((cap) as *mut wlan_mlo_eml_cap), wlan_mlme_eml_cap::__bf_get_emlmr_supp((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *const wlan_mlme_eml_cap)));
    wlan_mlo_eml_cap::__bf_set_trans_timeout(((cap) as *mut wlan_mlo_eml_cap), wlan_mlme_eml_cap::__bf_get_trans_timeout((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *const wlan_mlme_eml_cap)));
}

// source line 4303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_emlsr_pad_delay(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_emlsr_pad_delay\0".as_ptr()) as *const u8), (((4307 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No psoc object\0".as_ptr()) as *const u8), ((b"wlan_mlme_cfg_set_emlsr_pad_delay\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((val) as i32)) > (((wlan_mlme_eml_cap::__bf_get_emlsr_pad_delay((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *const wlan_mlme_eml_cap))) as i32)))) && (((((val) as i32)) <= ((4 as i32))))) {
        wlan_mlme_eml_cap::__bf_set_emlsr_pad_delay((((&raw mut ((*(mlme_obj)).cfg).eml_cap)) as *mut wlan_mlme_eml_cap), ((val) as u16));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"EMLSR padding delay configured to %d\0".as_ptr()) as *const u8), ((val) as i32));
    }
}

// source line 4321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_t2lm_negotiation_supported(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_t2lm_negotiation_supported\0".as_ptr()) as *const u8), (((4325 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u32);
    }
    return (((*(mlme_obj)).cfg).gen).t2lm_negotiation_support;
}

// source line 4333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_t2lm_negotiation_supported(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_t2lm_negotiation_supported\0".as_ptr()) as *const u8), (((4338 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((value) as i32)) > ((3 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_t2lm_negotiation_supported\0".as_ptr()) as *const u8), ((value) as i32));
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).t2lm_negotiation_support = ((value) as u32);
    return (0 as u32);
}

// source line 4353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_eht_mld_id(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_eht_mld_id\0".as_ptr()) as *const u8), (((4357 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).gen).mld_id;
}

// source line 4365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_eht_mld_id(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_eht_mld_id\0".as_ptr()) as *const u8), (((4370 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).gen).mld_id = value;
    return (0 as u32);
}

// source line 4381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_btm_abridge_flag(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_btm_abridge_flag\0".as_ptr()) as *const u8), (((4386 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).btm).abridge_flag = value;
    return (0 as u32);
}

// source line 4396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_btm_abridge_flag(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_btm_abridge_flag\0".as_ptr()) as *const u8), (((4400 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).btm).abridge_flag;
}

// source line 4408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_chan_width(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_chan_width\0".as_ptr()) as *const u8), (((4412 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).supp_chan_width = value;
    if ((((((value) as i32)) == ((2 as i32)))) || (((((value) as i32)) == ((1 as i32))))) {
        ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).vht_extended_nss_bw_cap = (((1 as i32)) as u8);
        ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).extended_nss_bw_supp = (0 as u8);
    }
    return (0 as u32);
}

// source line 4427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_chan_width(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_chan_width\0".as_ptr()) as *const u8), (((4431 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).supp_chan_width;
    return (0 as u32);
}

// source line 4440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_ldpc_coding_cap(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_ldpc_coding_cap\0".as_ptr()) as *const u8), (((4445 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).ldpc_coding_cap = value;
    return (0 as u32);
}

// source line 4455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_short_gi_160_mhz(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_short_gi_160_mhz\0".as_ptr()) as *const u8), (((4460 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).short_gi_160mhz = value;
    return (0 as u32);
}

// source line 4470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_short_gi_160_mhz(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_short_gi_160_mhz\0".as_ptr()) as *const u8), (((4474 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).short_gi_160mhz;
    return (0 as u32);
}

// source line 4484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_tx_stbc(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_tx_stbc\0".as_ptr()) as *const u8), (((4488 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_stbc;
    return (0 as u32);
}

// source line 4498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_rx_stbc(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_rx_stbc\0".as_ptr()) as *const u8), (((4502 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_stbc;
    return (0 as u32);
}

// source line 4512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_tx_bfee_ant_supp(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_tx_bfee_ant_supp\0".as_ptr()) as *const u8), (((4517 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_bfee_ant_supp = value;
    return (0 as u32);
}

// source line 4527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_tx_bfee_ant_supp(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_tx_bfee_ant_supp\0".as_ptr()) as *const u8), (((4532 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_bfee_ant_supp;
    return (0 as u32);
}

// source line 4541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_rx_mcs_map(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_rx_mcs_map\0".as_ptr()) as *const u8), (((4546 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_mcs_map;
    return (0 as u32);
}

// source line 4555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_rx_mcs_map(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_rx_mcs_map\0".as_ptr()) as *const u8), (((4560 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_mcs_map = value;
    return (0 as u32);
}

// source line 4569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_tx_mcs_map(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_tx_mcs_map\0".as_ptr()) as *const u8), (((4574 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_mcs_map;
    return (0 as u32);
}

// source line 4583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_tx_mcs_map(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_tx_mcs_map\0".as_ptr()) as *const u8), (((4588 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_mcs_map = value;
    return (0 as u32);
}

// source line 4598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_rx_supp_data_rate(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_rx_supp_data_rate\0".as_ptr()) as *const u8), (((4603 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_supp_data_rate = value;
    return (0 as u32);
}

// source line 4613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_tx_supp_data_rate(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_tx_supp_data_rate\0".as_ptr()) as *const u8), (((4618 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_supp_data_rate = value;
    return (0 as u32);
}

// source line 4628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_vht_basic_mcs_set(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_vht_basic_mcs_set\0".as_ptr()) as *const u8), (((4633 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).basic_mcs_set;
    return (0 as u32);
}

// source line 4643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_vht_basic_mcs_set(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_vht_basic_mcs_set\0".as_ptr()) as *const u8), (((4648 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).basic_mcs_set = value;
    return (0 as u32);
}

// source line 4658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_enable_tx_bf(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_enable_tx_bf\0".as_ptr()) as *const u8), (((4662 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).su_bformee;
    return (0 as u32);
}

// source line 4672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_tx_su_beamformer(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_tx_su_beamformer\0".as_ptr()) as *const u8), (((4676 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).su_bformer;
    return (0 as u32);
}

// source line 4686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_channel_width(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_channel_width\0".as_ptr()) as *const u8), (((4690 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).channel_width;
    return (0 as u32);
}

// source line 4701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_rx_mcs_8_9(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_rx_mcs_8_9\0".as_ptr()) as *const u8), (((4705 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_mcs) as u8);
    return (0 as u32);
}

// source line 4715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_tx_mcs_8_9(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_tx_mcs_8_9\0".as_ptr()) as *const u8), (((4719 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_mcs) as u8);
    return (0 as u32);
}

// source line 4729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_rx_mcs_2x2(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_rx_mcs_2x2\0".as_ptr()) as *const u8), (((4733 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).rx_mcs2x2;
    return (0 as u32);
}

// source line 4743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_tx_mcs_2x2(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_tx_mcs_2x2\0".as_ptr()) as *const u8), (((4747 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_mcs2x2;
    return (0 as u32);
}

// source line 4757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht20_mcs9(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht20_mcs9\0".as_ptr()) as *const u8), (((4761 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable_vht20_mcs9;
    return (0 as u32);
}

// source line 4771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_indoor_support_for_nan(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_indoor_support_for_nan\0".as_ptr()) as *const u8), (((4776 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_indoor_support_for_nan\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).enable_nan_on_indoor_channels;
    return (0 as u32);
}

// source line 4789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_srd_master_mode_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_opmode: u32, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_srd_master_mode_for_vdev\0".as_ptr()) as *const u8), (((4795 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_srd_master_mode_for_vdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"opmode %d, INI 0x%x\0".as_ptr()) as *const u8), vdev_opmode, (((((*(mlme_obj)).cfg).reg).etsi_srd_chan_in_master_mode) as i32));
    match ((vdev_opmode) as i128) {
        1 => '__kf_sw_1: {
            (*(value)) = ((((((((*(mlme_obj)).cfg).reg).etsi_srd_chan_in_master_mode) as i32)) & ((1 as i32)))) != 0;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(value)) = ((((((((*(mlme_obj)).cfg).reg).etsi_srd_chan_in_master_mode) as i32)) & ((2 as i32)))) != 0;
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(value)) = ((((((((*(mlme_obj)).cfg).reg).etsi_srd_chan_in_master_mode) as i32)) & ((4 as i32)))) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected opmode %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_srd_master_mode_for_vdev\0".as_ptr()) as *const u8), vdev_opmode);
            (*(value)) = ((0 as i32)) != 0;
        },
    }
    return (0 as u32);
}

// source line 4826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_enable_dynamic_nss_chains_cfg(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_enable_dynamic_nss_chains_cfg\0".as_ptr()) as *const u8), (((4831 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).nss_chains_ini_cfg).enable_dynamic_nss_chains_cfg;
    return (0 as u32);
}

// source line 4841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_restart_sap_on_dynamic_nss_chains_cfg(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_restart_sap_on_dynamic_nss_chains_cfg\0".as_ptr()) as *const u8), (((4847 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).nss_chains_ini_cfg).restart_sap_on_dyn_nss_chains_cfg;
    return (0 as u32);
}

// source line 4858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_get_dynamic_nss_chains_support(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_get_dynamic_nss_chains_support\0".as_ptr()) as *const u8), (((4863 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((*(mlme_obj)).cfg).dynamic_nss_chains_support;
    return (0 as u32);
}

// source line 4873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_cfg_set_dynamic_nss_chains_support(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_cfg_set_dynamic_nss_chains_support\0".as_ptr()) as *const u8), (((4878 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((*(mlme_obj)).cfg).dynamic_nss_chains_support = value;
    return (0 as u32);
}

// source line 4888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_enable2x2(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_enable2x2\0".as_ptr()) as *const u8), (((4892 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable2x2;
    return (0 as u32);
}

// source line 4902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_force_sap_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_force_sap_enabled\0".as_ptr()) as *const u8), (((4906 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).acs).force_sap_start;
    return (0 as u32);
}

// source line 4916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_vht_enable2x2(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_vht_enable2x2\0".as_ptr()) as *const u8), (((4920 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable2x2 = value;
    return (0 as u32);
}

// source line 4930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_enable_paid(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_enable_paid\0".as_ptr()) as *const u8), (((4934 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable_paid;
    return (0 as u32);
}

// source line 4944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_enable_gid(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_enable_gid\0".as_ptr()) as *const u8), (((4948 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable_gid;
    return (0 as u32);
}

// source line 4958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vht_for_24ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vht_for_24ghz\0".as_ptr()) as *const u8), (((4962 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).b24ghz_band;
    return (0 as u32);
}

// source line 4972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_vht_for_24ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_vht_for_24ghz\0".as_ptr()) as *const u8), (((4976 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).b24ghz_band = value;
    return (0 as u32);
}

// source line 4986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_vendor_vht_for_24ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_vendor_vht_for_24ghz\0".as_ptr()) as *const u8), (((4990 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).vendor_24ghz_band;
    return (0 as u32);
}

// source line 5000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_update_vht_cap(mut psoc: *mut wlan_objmgr_psoc, mut cfg: *mut wma_tgt_vht_cap) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    let mut value: u32 = (0 as u32);
    let mut hw_rx_ldpc_enabled: bool = false;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_update_vht_cap\0".as_ptr()) as *const u8), (((5007 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    vht_cap_info = (((&raw mut (((*(mlme_obj)).cfg).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    if (((((*(vht_cap_info)).ampdu_len) as u32)) > ((*(cfg)).vht_max_mpdu)) {
        (*(vht_cap_info)).ampdu_len = (((*(cfg)).vht_max_mpdu) as u8);
    }
    if (((((*(vht_cap_info)).ampdu_len) as i32)) >= ((1 as i32))) {
        mlme_ht_capabilities_info::__bf_set_maximal_amsdu_size((((&raw mut (((*(mlme_obj)).cfg).ht_caps).ht_cap_info)) as *mut mlme_ht_capabilities_info), (((1 as i32)) as u16));
    }
    value = (((((65532 as i32)) as u32)) | ((*(vht_cap_info)).basic_mcs_set));
    if (*(vht_cap_info)).enable2x2 {
        value = ((((value) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).rx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    }
    (*(vht_cap_info)).basic_mcs_set = value;
    value = (((((65532 as i32)) as u32)) | ((*(vht_cap_info)).rx_mcs));
    if (*(vht_cap_info)).enable2x2 {
        value = ((((value) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).rx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    }
    (*(vht_cap_info)).rx_mcs_map = value;
    value = (((((65532 as i32)) as u32)) | ((*(vht_cap_info)).tx_mcs));
    if (*(vht_cap_info)).enable2x2 {
        value = ((((value) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).tx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    }
    (*(vht_cap_info)).tx_mcs_map = value;
    hw_rx_ldpc_enabled = (!((!(((*(cfg)).vht_rx_ldpc) != 0))));
    if ((((((*(vht_cap_info)).ldpc_coding_cap) as i32)) != 0) && ((!(hw_rx_ldpc_enabled)))) {
        (*(vht_cap_info)).ldpc_coding_cap = hw_rx_ldpc_enabled;
    }
    if ((((((*(vht_cap_info)).short_gi_80mhz) as i32)) != 0) && ((!(((*(cfg)).vht_short_gi_80) != 0)))) {
        (*(vht_cap_info)).short_gi_80mhz = ((*(cfg)).vht_short_gi_80) != 0;
    }
    if (*(vht_cap_info)).enable2x2 {
        if ((((((*(vht_cap_info)).tx_stbc) as i32)) != 0) && ((!(((*(cfg)).vht_tx_stbc) != 0)))) {
            (*(vht_cap_info)).tx_stbc = ((*(cfg)).vht_tx_stbc) != 0;
        }
        if ((((((*(vht_cap_info)).rx_stbc) as i32)) != 0) && ((!(((*(cfg)).vht_rx_stbc) != 0)))) {
            (*(vht_cap_info)).rx_stbc = ((*(cfg)).vht_rx_stbc) != 0;
        }
    } else {
        (*(vht_cap_info)).tx_stbc = ((0 as i32)) != 0;
        (*(vht_cap_info)).rx_stbc = ((0 as i32)) != 0;
    }
    if ((((((*(vht_cap_info)).su_bformer) as i32)) != 0) && ((!(((*(cfg)).vht_su_bformer) != 0)))) {
        (*(vht_cap_info)).su_bformer = ((*(cfg)).vht_su_bformer) != 0;
    }
    if ((((((*(vht_cap_info)).su_bformee) as i32)) != 0) && ((!(((*(cfg)).vht_su_bformee) != 0)))) {
        (*(vht_cap_info)).su_bformee = ((*(cfg)).vht_su_bformee) != 0;
    }
    if ((((((*(vht_cap_info)).mu_bformer) as i32)) != 0) && ((!(((*(cfg)).vht_mu_bformer) != 0)))) {
        (*(vht_cap_info)).mu_bformer = ((*(cfg)).vht_mu_bformer) != 0;
    }
    if ((((((*(vht_cap_info)).enable_mu_bformee) as i32)) != 0) && ((!(((*(cfg)).vht_mu_bformee) != 0)))) {
        (*(vht_cap_info)).enable_mu_bformee = ((*(cfg)).vht_mu_bformee) != 0;
    }
    if (((((*(vht_cap_info)).ampdu_len_exponent) as u32)) > ((*(cfg)).vht_max_ampdu_len_exp)) {
        (*(vht_cap_info)).ampdu_len_exponent = (((*(cfg)).vht_max_ampdu_len_exp) as u8);
    }
    if ((((((*(vht_cap_info)).txop_ps) as i32)) != 0) && ((!(((*(cfg)).vht_txop_ps) != 0)))) {
        (*(vht_cap_info)).txop_ps = ((*(cfg)).vht_txop_ps) != 0;
    }
    if ((((((*(vht_cap_info)).short_gi_160mhz) as i32)) != 0) && ((!(((*(cfg)).vht_short_gi_160) != 0)))) {
        (*(vht_cap_info)).short_gi_160mhz = ((*(cfg)).vht_short_gi_160) != 0;
    }
    if (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_VHT_MCS_10_11_internal {
        (*(vht_cap_info)).vht_mcs_10_11_supp = ((*(cfg)).vht_mcs_10_11_supp) != 0;
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vht_mcs_10_11_supp %d\0".as_ptr()) as *const u8), (((*(vht_cap_info)).vht_mcs_10_11_supp) as i32));
    return (0 as u32);
}

// source line 5105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_update_nss_vht_cap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    let mut temp: u32 = (0 as u32);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_update_nss_vht_cap\0".as_ptr()) as *const u8), (((5111 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    vht_cap_info = (((&raw mut (((*(mlme_obj)).cfg).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    temp = (*(vht_cap_info)).basic_mcs_set;
    temp = ((((temp) & ((((65532 as i32)) as u32)))) | ((*(vht_cap_info)).rx_mcs));
    if (*(vht_cap_info)).enable2x2 {
        temp = ((((temp) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).rx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    } else {
        { let __old = temp; let __nv = (__old | ((((12 as i32)) as u32))); temp = __nv; __nv };
    }
    (*(vht_cap_info)).basic_mcs_set = temp;
    temp = (*(vht_cap_info)).rx_mcs_map;
    temp = ((((temp) & ((((65532 as i32)) as u32)))) | ((*(vht_cap_info)).rx_mcs));
    if (*(vht_cap_info)).enable2x2 {
        temp = ((((temp) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).rx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    } else {
        { let __old = temp; let __nv = (__old | ((((12 as i32)) as u32))); temp = __nv; __nv };
    }
    (*(vht_cap_info)).rx_mcs_map = temp;
    temp = (*(vht_cap_info)).tx_mcs_map;
    temp = ((((temp) & ((((65532 as i32)) as u32)))) | ((*(vht_cap_info)).tx_mcs));
    if (*(vht_cap_info)).enable2x2 {
        temp = ((((temp) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).tx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    } else {
        { let __old = temp; let __nv = (__old | ((((12 as i32)) as u32))); temp = __nv; __nv };
    }
    (*(vht_cap_info)).tx_mcs_map = temp;
    return (0 as u32);
}

// source line 5148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_bss_11be_allowed(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut qdf_mac_addr, mut ie_data: *mut u8, mut ie_length: u32) -> bool {
    let mut search_attr: action_oui_search_attr = core::mem::zeroed::<action_oui_search_attr>();
    if wlan_action_oui_is_empty(psoc, (((9 as i32)) as u32)) {
        return ((1 as i32)) != 0;
    }
    qdf_mem_zero((((((&raw mut (search_attr))) as *mut action_oui_search_attr)) as *mut core::ffi::c_void), (((32u64)) as u32));
    (search_attr).ie_data = ie_data;
    (search_attr).ie_length = ie_length;
    if wlan_action_oui_search(psoc, (((&raw mut (search_attr))) as *mut action_oui_search_attr), (((9 as i32)) as u32)) {
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"AP not in 11be oui allow list %pM\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8));
    return ((0 as i32)) != 0;
}

// source line 5171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_oem_eht_mlo_config(mut psoc: *mut wlan_objmgr_psoc, mut oem_eht_cfg: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_oem_eht_mlo_config\0".as_ptr()) as *const u8), (((5176 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(oem_eht_cfg)) = (((*(mlme_obj)).cfg).gen).oem_eht_mlo_crypto_bitmap;
    return (0 as u32);
}

// source line 5186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_sap_uapsd_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_sap_uapsd_enabled\0".as_ptr()) as *const u8), (((5191 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).qos_mlme_params).sap_uapsd_enabled;
    return (0 as u32);
}

// source line 5200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_dtim_selection_diversity(mut psoc: *mut wlan_objmgr_psoc, mut dtim_selection_div: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_dtim_selection_diversity\0".as_ptr()) as *const u8), (((5205 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(dtim_selection_div)) = (((5 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(dtim_selection_div)) = (((*(mlme_obj)).cfg).ps_params).dtim_selection_diversity;
    return (0 as u32);
}

// source line 5216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bmps_min_listen_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bmps_min_listen_interval\0".as_ptr()) as *const u8), (((5221 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((1 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ps_params).bmps_min_listen_interval;
    return (0 as u32);
}

// source line 5232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bmps_max_listen_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bmps_max_listen_interval\0".as_ptr()) as *const u8), (((5237 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((1 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ps_params).bmps_max_listen_interval;
    return (0 as u32);
}

// source line 5248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_uapsd_flag(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sap_uapsd_flag\0".as_ptr()) as *const u8), (((5253 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (((*(mlme_obj)).cfg).qos_mlme_params).sap_uapsd_enabled)) as *mut bool; let __old = *__lp; let __nv = (__old & ((((value) as i32)) != 0)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 5262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_rrm_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_rrm_enabled\0".as_ptr()) as *const u8), (((5267 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).rrm_config).rrm_enabled;
    return (0 as u32);
}

// source line 5275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_auto_bmps_timer_value(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_auto_bmps_timer_value\0".as_ptr()) as *const u8), (((5280 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((600 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ps_params).auto_bmps_timer_val;
    return (0 as u32);
}

// source line 5291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_bmps_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_bmps_enabled\0".as_ptr()) as *const u8), (((5296 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((1 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ps_params).is_bmps_enabled;
    return (0 as u32);
}

// source line 5307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_imps_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_imps_enabled\0".as_ptr()) as *const u8), (((5312 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((1 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).ps_params).is_imps_enabled;
    return (0 as u32);
}

// source line 5323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_override_bmps_imps(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_override_bmps_imps\0".as_ptr()) as *const u8), (((5327 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).ps_params).is_imps_enabled = ((0 as i32)) != 0;
    (((*(mlme_obj)).cfg).ps_params).is_bmps_enabled = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 5337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_wps_uuid(mut wps_params: *mut wlan_mlme_wps_params, mut data: *mut u8) {
    let mut len: u64 = ((*(wps_params)).wps_uuid).len;
    wlan_mlme_get_cfg_str(data, (((&raw mut (*(wps_params)).wps_uuid)) as *mut mlme_cfg_str), (((&raw mut (len))) as *mut u64));
}

// source line 5346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_self_gen_frm_pwr(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_self_gen_frm_pwr\0".as_ptr()) as *const u8), (((5351 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (0 as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_self_gen_frm_pwr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).self_gen_frm_pwr;
    return (0 as u32);
}

// source line 5364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_4way_hs_offload(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_4way_hs_offload\0".as_ptr()) as *const u8), (((5368 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((2 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_4way_hs_offload\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).disable_4way_hs_offload;
    return (0 as u32);
}

// source line 5381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bmiss_skip_full_scan_value(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bmiss_skip_full_scan_value\0".as_ptr()) as *const u8), (((5386 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_bmiss_skip_full_scan_value\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).bmiss_skip_full_scan;
    return (0 as u32);
}

// source line 5398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_peer_phymode(mut psoc: *mut wlan_objmgr_psoc, mut mac: *mut u8, mut peer_phymode: *mut u32) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_get_peer_by_mac(psoc, mac, (((2 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((29 as i32)) as u32);
    }
    (*(peer_phymode)) = wlan_peer_get_phymode(peer);
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 5413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_tgt_wpa3_roam_cap(mut psoc: *mut wlan_objmgr_psoc, mut akm_bitmap: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_set_tgt_wpa3_roam_cap\0".as_ptr()) as *const u8), (((5418 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (((*(mlme_obj)).cfg).lfr).fw_akm_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | (akm_bitmap)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 5428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ignore_fw_reg_offload_ind(mut psoc: *mut wlan_objmgr_psoc, mut disabled: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_ignore_fw_reg_offload_ind\0".as_ptr()) as *const u8), (((5433 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(disabled)) = (((*(mlme_obj)).cfg).reg).ignore_fw_reg_offload_ind;
    return (0 as u32);
}

// source line 5442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_status_str(mut roam_status: u32) -> *mut u8 {
    match ((roam_status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SUCCESS\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"FAILED\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"NO ROAM\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 5456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_trigger_str(mut roam_scan_trigger: u32) -> *mut u8 {
    match ((roam_scan_trigger) as i128) {
        1 => '__kf_sw_1: {
            return ((b"PER\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"BEACON MISS\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"LOW RSSI\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HIGH RSSI\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"PERIODIC SCAN\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"MAWC\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"DENSE ENVIRONMENT\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"BACKGROUND SCAN\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"FORCED SCAN\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"BTM TRIGGER\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"TEST COMMAND\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"HIGH BSS LOAD\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"DEAUTH RECEIVED\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"IDLE STATE SCAN\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"STA KICKOUT\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"ESS RSSI\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"WTC BTM\0".as_ptr()) as *mut u8);
        },
        0 => '__kf_sw_1: {
            return ((b"NONE\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"PMK Expired\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"BTC TRIGGER\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 5504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_converted_timestamp(mut timestamp: u32, mut time: *mut u8) {
    let mut hr: u32 = 0 as u32;
    let mut mins: u32 = 0 as u32;
    let mut secs: u32 = 0 as u32;
    secs = { let __a: u32 = timestamp; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    mins = { let __a: u32 = secs; let __b: u32 = (((60 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    hr = { let __a: u32 = mins; let __b: u32 = (((60 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    snprintf(time, (((24 as i32)) as u64), ((b"[%02d:%02d:%02d.%06u]\0".as_ptr()) as *const u8), { let __a: u32 = hr; let __b: u32 = (((24 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, { let __a: u32 = mins; let __b: u32 = (((60 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, { let __a: u32 = secs; let __b: u32 = (((60 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, (({ let __a: u32 = timestamp; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((1000 as i32)) as u32))));
}

// source line 5517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sae_single_pmk_bss_cap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut val: bool) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_sae_single_pmk_bss_cap\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_sae_single_pmk_bss_cap\0".as_ptr()) as *const u8));
        return;
    }
    (((*(mlme_priv)).mlme_roam).sae_single_pmk).sae_single_pmk_ap = val;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 5543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_sae_single_pmk(mut vdev: *mut wlan_objmgr_vdev, mut sae_single_pmk: *mut mlme_pmk_info) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut keymgmt: i32 = 0 as i32;
    let mut is_sae_connection: bool = ((0 as i32)) != 0;
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_sae_single_pmk\0".as_ptr()) as *const u8));
        return;
    }
    keymgmt = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if ((keymgmt) < ((0 as i32))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt cipher\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_sae_single_pmk\0".as_ptr()) as *const u8));
        return;
    }
    if (((((keymgmt) & ((1024 as i32)))) != 0) || ((((keymgmt) & ((134217728 as i32)))) != 0)) {
        is_sae_connection = ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"SAE_SPMK: single_pmk_ap:%d, is_sae_connection:%d, pmk_len:%d\0".as_ptr()) as *const u8), (((((*(mlme_priv)).mlme_roam).sae_single_pmk).sae_single_pmk_ap) as i32), ((is_sae_connection) as i32), (((*(sae_single_pmk)).pmk_len) as i32));
    if ((((((((*(mlme_priv)).mlme_roam).sae_single_pmk).sae_single_pmk_ap) as i32)) != 0) && ((((is_sae_connection) as i32)) != 0)) {
        (((*(mlme_priv)).mlme_roam).sae_single_pmk).pmk_info = (*(sae_single_pmk));
    }
}

// source line 5575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_sae_single_pmk_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_sae_single_pmk_enabled\0".as_ptr()) as *const u8), (((5579 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).sae_single_pmk_feature_enabled;
}

// source line 5586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sae_single_pmk_info(mut vdev: *mut wlan_objmgr_vdev, mut pmksa: *mut wlan_mlme_sae_single_pmk) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut pmk_info: *mut mlme_pmk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_pmk_info);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_sae_single_pmk_info\0".as_ptr()) as *const u8));
        return;
    }
    pmk_info = (((&raw mut (((*(mlme_priv)).mlme_roam).sae_single_pmk).pmk_info)) as *mut mlme_pmk_info);
    (*(pmksa)).sae_single_pmk_ap = (((*(mlme_priv)).mlme_roam).sae_single_pmk).sae_single_pmk_ap;
    ((*(pmksa)).pmk_info).spmk_timeout_period = (*(pmk_info)).spmk_timeout_period;
    ((*(pmksa)).pmk_info).spmk_timestamp = (*(pmk_info)).spmk_timestamp;
    if ((*(pmk_info)).pmk_len) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pmksa)).pmk_info).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(pmk_info)).pmk_len) as u32));
        ((*(pmksa)).pmk_info).pmk_len = (*(pmk_info)).pmk_len;
        return;
    }
    qdf_mem_zero((((((&raw mut ((*(pmksa)).pmk_info).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as u32));
    ((*(pmksa)).pmk_info).pmk_len = (0 as u8);
}

// source line 5616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_clear_sae_single_pmk_info(mut vdev: *mut wlan_objmgr_vdev, mut pmk_recv: *mut mlme_pmk_info) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut sae_single_pmk: *mut wlan_mlme_sae_single_pmk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_sae_single_pmk);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_clear_sae_single_pmk_info\0".as_ptr()) as *const u8));
        return;
    }
    sae_single_pmk = (((&raw mut ((*(mlme_priv)).mlme_roam).sae_single_pmk)) as *mut wlan_mlme_sae_single_pmk);
    if (!(!(pmk_recv).is_null())) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"Flush sae_single_pmk info\0".as_ptr()) as *const u8));
        qdf_mem_zero((((((&raw mut (*(sae_single_pmk)).pmk_info)) as *mut mlme_pmk_info)) as *mut core::ffi::c_void), (((80u64)) as u32));
    } else {
        if (((((*(pmk_recv)).pmk_len) as i32)) != (((((*(sae_single_pmk)).pmk_info).pmk_len) as i32))) {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"Invalid pmk len\0".as_ptr()) as *const u8));
            return;
        } else {
            if (!((qdf_mem_cmp((((((&raw mut ((*(sae_single_pmk)).pmk_info).pmk)) as *mut [u8; 64])) as *const core::ffi::c_void), (((((&raw mut (*(pmk_recv)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(pmk_recv)).pmk_len) as u64))) != 0)) {
                __qdf_trace_noop((((31 as i32)) as u32), ((b"Clear sae_single_pmk info\0".as_ptr()) as *const u8));
                qdf_mem_zero((((((&raw mut (*(sae_single_pmk)).pmk_info)) as *mut mlme_pmk_info)) as *mut core::ffi::c_void), (((80u64)) as u32));
            }
        }
    }
}

// source line 5648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_roam_fail_reason_str(mut result: u32) -> *mut u8 {
    match ((result) as i128) {
        1 => '__kf_sw_1: {
            return ((b"SCAN NOT STARTED\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"NO AP FOUND\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"NO CANDIDATE FOUND\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HOST ABORTED\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"Send AUTH Failed\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"Received AUTH with FAILURE Status\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"No Auth response from AP\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"Send Re-assoc request failed\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"Received Re-Assoc resp with Failure status\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"No Re-assoc response from AP\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"EAPOL M1 timed out\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"MLME error\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"Fw aborted roam\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"Unable to start roam scan\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"No ACK for Auth req\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"Auth req dropped internally\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"No ACK for Re-assoc req\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"Re-assoc dropped internally\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"Unable to send M2 frame\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"M2 Frame dropped internally\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"No ACK for M2 frame\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"EAPOL M3 timed out\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"Unable to send M4 frame\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"M4 frame dropped internally\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"No ACK for M4 frame\0".as_ptr()) as *mut u8);
        },
        26 => '__kf_sw_1: {
            return ((b"No scan on final BMISS\0".as_ptr()) as *mut u8);
        },
        27 => '__kf_sw_1: {
            return ((b"Disconnect received during handoff\0".as_ptr()) as *mut u8);
        },
        28 => '__kf_sw_1: {
            return ((b"Previous roam sync pending\0".as_ptr()) as *mut u8);
        },
        29 => '__kf_sw_1: {
            return ((b"Reason assoc reject - invalid PMKID\0".as_ptr()) as *mut u8);
        },
        30 => '__kf_sw_1: {
            return ((b"SAE preauth timed out\0".as_ptr()) as *mut u8);
        },
        31 => '__kf_sw_1: {
            return ((b"SAE preauth failed\0".as_ptr()) as *mut u8);
        },
        32 => '__kf_sw_1: {
            return ((b"Start handoff failed- internal error\0".as_ptr()) as *mut u8);
        },
        33 => '__kf_sw_1: {
            return ((b"No AP found on final BMISS\0".as_ptr()) as *mut u8);
        },
        34 => '__kf_sw_1: {
            return ((b"No Candidate AP found on final BMISS\0".as_ptr()) as *mut u8);
        },
        35 => '__kf_sw_1: {
            return ((b"CURRENT AP STILL OK\0".as_ptr()) as *mut u8);
        },
        36 => '__kf_sw_1: {
            return ((b"SCAN CANCEL\0".as_ptr()) as *mut u8);
        },
        37 => '__kf_sw_1: {
            return ((b"SCREEN ACTIVITY\0".as_ptr()) as *mut u8);
        },
        38 => '__kf_sw_1: {
            return ((b"OTHER PRIORITY ROAM SCAN\0".as_ptr()) as *mut u8);
        },
        39 => '__kf_sw_1: {
            return ((b"REASSOC TO SAME AP\0".as_ptr()) as *mut u8);
        },
        40 => '__kf_sw_1: {
            return ((b"MLD EXTRA SCAN REQUIRED\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 5736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_sub_reason_str(mut sub_reason: u32) -> *mut u8 {
    match ((sub_reason) as i128) {
        1 => '__kf_sw_1: {
            return ((b"PERIODIC TIMER\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"LOW RSSI PERIODIC TIMER1\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"BTM DISASSOC IMMINENT TIMER\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"FULL SCAN\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"CU PERIODIC Timer1\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"LOW RSSI INACTIVE TIMER\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"CU PERIODIC TIMER2\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"LOW RSSI PERIODIC TIMER2\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"CU INACTIVITY TIMER\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"MLD Additional partial Scan\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"NONE\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 5765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mgmt_max_retry(mut psoc: *mut wlan_objmgr_psoc, mut max_retry: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mgmt_max_retry\0".as_ptr()) as *const u8), (((5770 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(max_retry)) = (((15 as i32)) as u8);
        return (((16 as i32)) as u32);
    }
    (*(max_retry)) = (((*(mlme_obj)).cfg).gen).mgmt_retry_max;
    return (0 as u32);
}

// source line 5782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mgmt_6ghz_rate_support(mut psoc: *mut wlan_objmgr_psoc, mut enable_he_mcs0_for_6ghz_mgmt: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mgmt_6ghz_rate_support\0".as_ptr()) as *const u8), (((5787 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(enable_he_mcs0_for_6ghz_mgmt)) = ((0 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(enable_he_mcs0_for_6ghz_mgmt)) = (((*(mlme_obj)).cfg).gen).enable_he_mcs0_for_6ghz_mgmt;
    return (0 as u32);
}

// source line 5801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_status_ring_buffer(mut psoc: *mut wlan_objmgr_psoc, mut enable_ring_buffer: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_status_ring_buffer\0".as_ptr()) as *const u8), (((5806 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(enable_ring_buffer)) = (((2 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    (*(enable_ring_buffer)) = (((*(mlme_obj)).cfg).gen).enable_ring_buffer;
    return (0 as u32);
}

// source line 5817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_peer_unmap_conf(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_peer_unmap_conf\0".as_ptr()) as *const u8), (((5821 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).gen).enable_peer_unmap_conf_support;
}

// source line 5830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roam_reason_vsie_status(mut psoc: *mut wlan_objmgr_psoc, mut roam_reason_vsie_enable: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roam_reason_vsie_status\0".as_ptr()) as *const u8), (((5835 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(roam_reason_vsie_enable)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    (*(roam_reason_vsie_enable)) = (((((*(mlme_obj)).cfg).lfr).enable_roam_reason_vsie) as u8);
    return (0 as u32);
}

// source line 5847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_roam_reason_vsie_status(mut psoc: *mut wlan_objmgr_psoc, mut roam_reason_vsie_enable: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_roam_reason_vsie_status\0".as_ptr()) as *const u8), (((5852 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).enable_roam_reason_vsie = (roam_reason_vsie_enable) != 0;
    return (0 as u32);
}

// source line 5860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roaming_triggers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roaming_triggers\0".as_ptr()) as *const u8), (((5864 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((524287 as i32)) as u32);
    }
    return (((*(mlme_obj)).cfg).lfr).roam_trigger_bitmap;
}

// source line 5871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_roaming_triggers(mut psoc: *mut wlan_objmgr_psoc, mut trigger_bitmap: u32) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_roaming_triggers\0".as_ptr()) as *const u8), (((5876 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).lfr).roam_trigger_bitmap = trigger_bitmap;
}

// source line 5884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roaming_offload(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roaming_offload\0".as_ptr()) as *const u8), (((5889 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).lfr3_roaming_offload;
    return (0 as u32);
}

// source line 5901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_enable_disconnect_roam_offload(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_enable_disconnect_roam_offload\0".as_ptr()) as *const u8), (((5906 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).enable_disconnect_roam_offload;
    return (0 as u32);
}

// source line 5918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_enable_idle_roam(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_enable_idle_roam\0".as_ptr()) as *const u8), (((5922 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).enable_idle_roam;
    return (0 as u32);
}

// source line 5934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_idle_roam_rssi_delta(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_idle_roam_rssi_delta\0".as_ptr()) as *const u8), (((5938 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((3 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).idle_roam_rssi_delta;
    return (0 as u32);
}

// source line 5950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roam_info_stats_num(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roam_info_stats_num\0".as_ptr()) as *const u8), (((5954 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((5 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_info_stats_num;
    return (0 as u32);
}

// source line 5966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_idle_roam_inactive_time(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_idle_roam_inactive_time\0".as_ptr()) as *const u8), (((5971 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((10000 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).idle_roam_inactive_time;
    return (0 as u32);
}

// source line 5983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_idle_data_packet_count(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_idle_data_packet_count\0".as_ptr()) as *const u8), (((5988 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((10 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).idle_data_packet_count;
    return (0 as u32);
}

// source line 6000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_idle_roam_min_rssi(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_idle_roam_min_rssi\0".as_ptr()) as *const u8), (((6004 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((((65 as i32)).wrapping_neg()) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((((*(mlme_obj)).cfg).lfr).idle_roam_min_rssi) as u32);
    return (0 as u32);
}

// source line 6016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_idle_roam_band(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_idle_roam_band\0".as_ptr()) as *const u8), (((6020 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (0 as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).idle_roam_band;
    return (0 as u32);
}

// source line 6032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_self_bss_roam(mut psoc: *mut wlan_objmgr_psoc, mut enable_self_bss_roam: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_self_bss_roam\0".as_ptr()) as *const u8), (((6037 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(enable_self_bss_roam)) = (((*(cfg_psoc_get_values(psoc))).__CFG_LFR3_ENABLE_SELF_BSS_ROAM_internal) as u8);
        return (((16 as i32)) as u32);
    }
    (*(enable_self_bss_roam)) = (((((*(mlme_obj)).cfg).lfr).enable_self_bss_roam) as u8);
    return (0 as u32);
}

// source line 6052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_peer_indicated_ch_width(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut peer_oper_mode_event) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        status = (0 as u32);
        if (!(!(data).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data params is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_peer_indicated_ch_width\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8), (((2 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer not found for mac: %pM\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_peer_indicated_ch_width\0".as_ptr()) as *const u8), (((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8));
            return (((29 as i32)) as u32);
        }
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
        if (!(!(peer_priv).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer priv not found for mac: %pM\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_peer_indicated_ch_width\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).macaddr)) as *mut u8));
            status = (((29 as i32)) as u32);
            break '__lbl_done;
        }
        if (((*(peer_priv)).peer_ind_bw) == ((((8 as i32)) as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        (*(data)).new_bw = (*(peer_priv)).peer_ind_bw;
    } // label: done
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 6095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_peer_indicated_ch_width(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut peer_oper_mode_event) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        status = (0 as u32);
        if (!(!(data).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data params is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_peer_indicated_ch_width\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8), (((2 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer not found for mac: %pM\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_peer_indicated_ch_width\0".as_ptr()) as *const u8), (((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8));
            return (((29 as i32)) as u32);
        }
        peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
        if (!(!(peer_priv).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer priv not found for mac: %pM\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_peer_indicated_ch_width\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).macaddr)) as *mut u8));
            status = (((29 as i32)) as u32);
            break '__lbl_done;
        }
        (*(peer_priv)).peer_ind_bw = target_if_wmi_chan_width_to_phy_ch_width((*(data)).new_bw);
    } // label: done
    wlan_objmgr_peer_release_ref(peer, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 6134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ft_over_ds(mut psoc: *mut wlan_objmgr_psoc, mut ft_over_ds_enable: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_ft_over_ds\0".as_ptr()) as *const u8), (((6139 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).enable_ft_over_ds = (ft_over_ds_enable) != 0;
    return (0 as u32);
}

// source line 6148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_dfs_chan_ageout_time(mut psoc: *mut wlan_objmgr_psoc, mut dfs_chan_ageout_time: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_dfs_chan_ageout_time\0".as_ptr()) as *const u8), (((6153 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(dfs_chan_ageout_time)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    (*(dfs_chan_ageout_time)) = (((*(mlme_obj)).cfg).gen).dfs_chan_ageout_time;
    return (0 as u32);
}

// source line 6177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sae_assoc_retry_count(mut psoc: *mut wlan_objmgr_psoc, mut retry_count: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sae_assoc_retry_count\0".as_ptr()) as *const u8), (((6182 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(retry_count)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    (*(retry_count)) = (((((((((*(mlme_obj)).cfg).gen).sae_connect_retries) >> (((3 as i32)) as u32))) & ((((7 as i32)) as u32)))) as u8);
    (*(retry_count)) = (((if (((2 as i32)) < ((((*(retry_count))) as i32))) { (2 as i32) } else { (((*(retry_count))) as i32) })) as u8);
    return (0 as u32);
}

// source line 6199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sae_auth_retry_count(mut psoc: *mut wlan_objmgr_psoc, mut retry_count: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sae_auth_retry_count\0".as_ptr()) as *const u8), (((6204 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(retry_count)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    (*(retry_count)) = (((((((*(mlme_obj)).cfg).gen).sae_connect_retries) & ((((7 as i32)) as u32)))) as u8);
    (*(retry_count)) = (((if (((3 as i32)) < ((((*(retry_count))) as i32))) { (3 as i32) } else { (((*(retry_count))) as i32) })) as u8);
    return (0 as u32);
}

// source line 6221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sae_roam_auth_retry_count(mut psoc: *mut wlan_objmgr_psoc, mut retry_count: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sae_roam_auth_retry_count\0".as_ptr()) as *const u8), (((6226 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(retry_count)) = (0 as u8);
        return (((16 as i32)) as u32);
    }
    (*(retry_count)) = (((((((((*(mlme_obj)).cfg).gen).sae_connect_retries) >> (((6 as i32)) as u32))) & ((((7 as i32)) as u32)))) as u8);
    (*(retry_count)) = (((if (((1 as i32)) < ((((*(retry_count))) as i32))) { (1 as i32) } else { (((*(retry_count))) as i32) })) as u8);
    return (0 as u32);
}

// source line 6246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_dual_sta_roaming_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut dual_sta_roaming_enabled: bool = false;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_dual_sta_roaming_enabled\0".as_ptr()) as *const u8), (((6251 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    if (((*(mlme_obj)).cfg).lfr).lfr3_support_single_mac_dual_sta_roaming {
        return ((1 as i32)) != 0;
    }
    dual_sta_roaming_enabled = ((((((((((((*(mlme_obj)).cfg).lfr).lfr3_roaming_offload) as i32)) != 0) && (((((((*(mlme_obj)).cfg).lfr).lfr3_dual_sta_roaming_enabled) as i32)) != 0))) && ((((wlan_mlme_get_dual_sta_roam_support(psoc)) as i32)) != 0))) && ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0));
    return dual_sta_roaming_enabled;
}

// source line 6269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_support_non_dbs_dual_sta_roaming(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut support: bool = ((0 as i32)) != 0;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_support_non_dbs_dual_sta_roaming\0".as_ptr()) as *const u8), (((6274 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme_obj is not ready\0".as_ptr()) as *const u8), ((b"wlan_mlme_support_non_dbs_dual_sta_roaming\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((((*(mlme_obj)).cfg).lfr).lfr3_support_single_mac_dual_sta_roaming) as i32)) != 0) && ((!(policy_mgr_is_hw_dbs_capable(psoc))))) {
        support = ((1 as i32)) != 0;
    }
    return support;
}

// source line 6289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roam_scan_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roam_scan_offload_enabled\0".as_ptr()) as *const u8), (((6294 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled;
    return (0 as u32);
}

// source line 6306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roam_bmiss_final_bcnt(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roam_bmiss_final_bcnt\0".as_ptr()) as *const u8), (((6311 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((20 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_bmiss_final_bcnt;
    return (0 as u32);
}

// source line 6323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bmiss_timeout_on_wakeup(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bmiss_timeout_on_wakeup\0".as_ptr()) as *const u8), (((6328 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((3 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).beaconloss_timeout_onwakeup;
    return (0 as u32);
}

// source line 6340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bmiss_timeout_on_sleep(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bmiss_timeout_on_sleep\0".as_ptr()) as *const u8), (((6345 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((5 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).beaconloss_timeout_onsleep;
    return (0 as u32);
}

// source line 6357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_roam_bmiss_first_bcnt(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_roam_bmiss_first_bcnt\0".as_ptr()) as *const u8), (((6362 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((10 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_bmiss_first_bcnt;
    return (0 as u32);
}

// source line 6374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_adaptive_11r_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_adaptive_11r_enabled\0".as_ptr()) as *const u8), (((6378 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).enable_adaptive_11r;
}

// source line 6387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mawc_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mawc_enabled\0".as_ptr()) as *const u8), (((6391 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_enabled;
    return (0 as u32);
}

// source line 6403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mawc_roam_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mawc_roam_enabled\0".as_ptr()) as *const u8), (((6407 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_roam_enabled;
    return (0 as u32);
}

// source line 6419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mawc_roam_traffic_threshold(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mawc_roam_traffic_threshold\0".as_ptr()) as *const u8), (((6424 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((300 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_roam_traffic_threshold;
    return (0 as u32);
}

// source line 6436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mawc_roam_ap_rssi_threshold(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mawc_roam_ap_rssi_threshold\0".as_ptr()) as *const u8), (((6441 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((((66 as i32)).wrapping_neg()) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_roam_ap_rssi_threshold;
    return (0 as u32);
}

// source line 6453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mawc_roam_rssi_high_adjust(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mawc_roam_rssi_high_adjust\0".as_ptr()) as *const u8), (((6458 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((5 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_roam_rssi_high_adjust;
    return (0 as u32);
}

// source line 6470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mawc_roam_rssi_low_adjust(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mawc_roam_rssi_low_adjust\0".as_ptr()) as *const u8), (((6475 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((5 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_roam_rssi_low_adjust;
    return (0 as u32);
}

// source line 6487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_enabled\0".as_ptr()) as *const u8), (((6491 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((*(mlme_obj)).cfg).lfr).bss_load_trig).enabled;
    return (0 as u32);
}

// source line 6503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_threshold(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_threshold\0".as_ptr()) as *const u8), (((6507 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((70 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((*(mlme_obj)).cfg).lfr).bss_load_trig).threshold;
    return (0 as u32);
}

// source line 6519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_alpha(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_alpha\0".as_ptr()) as *const u8), (((6523 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((70 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((*(mlme_obj)).cfg).lfr).bss_load_trig).bss_load_alpha;
    return (0 as u32);
}

// source line 6535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_sample_time(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_sample_time\0".as_ptr()) as *const u8), (((6540 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((10000 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((*(mlme_obj)).cfg).lfr).bss_load_trig).sample_time;
    return (0 as u32);
}

// source line 6552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_rssi_threshold_6ghz(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_rssi_threshold_6ghz\0".as_ptr()) as *const u8), (((6557 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((70 as i32)).wrapping_neg();
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((((*(mlme_obj)).cfg).lfr).bss_load_trig).rssi_threshold_6ghz) as i32);
    return (0 as u32);
}

// source line 6569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_rssi_threshold_5ghz(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_rssi_threshold_5ghz\0".as_ptr()) as *const u8), (((6574 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((70 as i32)).wrapping_neg();
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((*(mlme_obj)).cfg).lfr).bss_load_trig).rssi_threshold_5ghz;
    return (0 as u32);
}

// source line 6586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bss_load_rssi_threshold_24ghz(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut i32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_bss_load_rssi_threshold_24ghz\0".as_ptr()) as *const u8), (((6591 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((60 as i32)).wrapping_neg();
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((((*(mlme_obj)).cfg).lfr).bss_load_trig).rssi_threshold_24ghz;
    return (0 as u32);
}

// source line 6603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_check_chan_param_has_dfs(mut pdev: *mut wlan_objmgr_pdev, mut ch_params: *mut ch_params, mut chan_freq: u32) -> bool {
    let mut is_dfs: bool = ((0 as i32)) != 0;
    if (((*(ch_params)).ch_width) == ((((3 as i32)) as u32))) {
        wlan_reg_set_create_punc_bitmap(ch_params, ((1 as i32)) != 0);
        if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, chan_freq, ch_params, (0 as i32))) == ((((2 as i32)) as u32))) {
            is_dfs = ((1 as i32)) != 0;
        }
    } else {
        if (((*(ch_params)).ch_width) == ((((4 as i32)) as u32))) {
            if ((((wlan_reg_get_channel_state_for_pwrmode(pdev, chan_freq, (0 as i32))) == ((((2 as i32)) as u32)))) || (((wlan_reg_get_channel_state_for_pwrmode(pdev, (*(ch_params)).mhz_freq_seg1, (0 as i32))) == ((((2 as i32)) as u32))))) {
                is_dfs = ((1 as i32)) != 0;
            }
        } else {
            if wlan_reg_is_dfs_for_freq(pdev, chan_freq) {
                is_dfs = ((1 as i32)) != 0;
            }
        }
    }
    if (((((wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16))) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq(chan_freq)) as i32)) != 0)) {
        is_dfs = ((0 as i32)) != 0;
    }
    return is_dfs;
}

// source line 6643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_usr_disabled_roaming(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_usr_disabled_roaming\0".as_ptr()) as *const u8), (((6647 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sta).usr_disabled_roaming = val;
    return (0 as u32);
}

// source line 6657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_usr_disabled_roaming(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_usr_disabled_roaming\0".as_ptr()) as *const u8), (((6661 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).sta).usr_disabled_roaming;
    return (0 as u32);
}

// source line 6670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_opr_rate(mut vdev: *mut wlan_objmgr_vdev, mut dst: *mut u8, mut len: u64) -> u64 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((((!(!(vdev).is_null()))) || ((!(!(dst).is_null()))))) || ((!((len) != 0)))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_get_opr_rate\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_opr_rate\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    if ((len) < (((*(mlme_priv)).opr_rate_set).len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length %zd (<%zd)\0".as_ptr()) as *const u8), ((b"mlme_get_opr_rate\0".as_ptr()) as *const u8), len, ((*(mlme_priv)).opr_rate_set).len);
        return (0 as u64);
    }
    qdf_mem_copy(((dst) as *mut core::ffi::c_void), (((((&raw mut ((*(mlme_priv)).opr_rate_set).data)) as *mut u8)) as *const core::ffi::c_void), ((((*(mlme_priv)).opr_rate_set).len) as u32));
    return ((*(mlme_priv)).opr_rate_set).len;
}

// source line 6698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_opr_rate(mut vdev: *mut wlan_objmgr_vdev, mut src: *mut u8, mut len: u64) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((!(!(vdev).is_null()))) || ((!(!(src).is_null())))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_set_opr_rate\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_opr_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((len) > (((*(mlme_priv)).opr_rate_set).max_len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len %zd (>%zd)\0".as_ptr()) as *const u8), ((b"mlme_set_opr_rate\0".as_ptr()) as *const u8), len, ((*(mlme_priv)).opr_rate_set).max_len);
        return (((4 as i32)) as u32);
    }
    ((*(mlme_priv)).opr_rate_set).len = len;
    qdf_mem_copy((((((&raw mut ((*(mlme_priv)).opr_rate_set).data)) as *mut u8)) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((len) as u32));
    return (0 as u32);
}

// source line 6726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_ext_opr_rate(mut vdev: *mut wlan_objmgr_vdev, mut dst: *mut u8, mut len: u64) -> u64 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((((!(!(vdev).is_null()))) || ((!(!(dst).is_null()))))) || ((!((len) != 0)))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_get_ext_opr_rate\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_ext_opr_rate\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    if ((len) < (((*(mlme_priv)).ext_opr_rate_set).len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length %zd (<%zd)\0".as_ptr()) as *const u8), ((b"mlme_get_ext_opr_rate\0".as_ptr()) as *const u8), len, ((*(mlme_priv)).ext_opr_rate_set).len);
        return (0 as u64);
    }
    qdf_mem_copy(((dst) as *mut core::ffi::c_void), (((((&raw mut ((*(mlme_priv)).ext_opr_rate_set).data)) as *mut u8)) as *const core::ffi::c_void), ((((*(mlme_priv)).ext_opr_rate_set).len) as u32));
    return ((*(mlme_priv)).ext_opr_rate_set).len;
}

// source line 6754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_ext_opr_rate(mut vdev: *mut wlan_objmgr_vdev, mut src: *mut u8, mut len: u64) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((!(!(vdev).is_null()))) || ((!(!(src).is_null())))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_set_ext_opr_rate\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_ext_opr_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((len) > (((*(mlme_priv)).ext_opr_rate_set).max_len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len %zd (>%zd)\0".as_ptr()) as *const u8), ((b"mlme_set_ext_opr_rate\0".as_ptr()) as *const u8), len, ((*(mlme_priv)).ext_opr_rate_set).max_len);
        return (((4 as i32)) as u32);
    }
    ((*(mlme_priv)).ext_opr_rate_set).len = len;
    qdf_mem_copy((((((&raw mut ((*(mlme_priv)).ext_opr_rate_set).data)) as *mut u8)) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((len) as u32));
    return (0 as u32);
}

// source line 6782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_clear_ext_opr_rate(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_clear_ext_opr_rate\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_ext_opr_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).ext_opr_rate_set).len = (0 as u64);
    qdf_mem_set((((((&raw mut ((*(mlme_priv)).ext_opr_rate_set).data)) as *mut u8)) as *mut core::ffi::c_void), (((17 as i32)) as u32), (0 as u32));
    return (0 as u32);
}

// source line 6803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_mcs_rate(mut vdev: *mut wlan_objmgr_vdev, mut dst: *mut u8, mut len: u64) -> u64 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((((!(!(vdev).is_null()))) || ((!(!(dst).is_null()))))) || ((!((len) != 0)))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_get_mcs_rate\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_get_mcs_rate\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    if ((len) < (((*(mlme_priv)).mcs_rate_set).len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length %zd (<%zd)\0".as_ptr()) as *const u8), ((b"mlme_get_mcs_rate\0".as_ptr()) as *const u8), len, ((*(mlme_priv)).mcs_rate_set).len);
        return (0 as u64);
    }
    qdf_mem_copy(((dst) as *mut core::ffi::c_void), (((((&raw mut ((*(mlme_priv)).mcs_rate_set).data)) as *mut u8)) as *const core::ffi::c_void), ((((*(mlme_priv)).mcs_rate_set).len) as u32));
    return ((*(mlme_priv)).mcs_rate_set).len;
}

// source line 6831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_mcs_rate(mut vdev: *mut wlan_objmgr_vdev, mut src: *mut u8, mut len: u64) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (((!(!(vdev).is_null()))) || ((!(!(src).is_null())))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_set_mcs_rate\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_set_mcs_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((len) > (((*(mlme_priv)).mcs_rate_set).max_len)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len %zd (>%zd)\0".as_ptr()) as *const u8), ((b"mlme_set_mcs_rate\0".as_ptr()) as *const u8), len, ((*(mlme_priv)).mcs_rate_set).max_len);
        return (((4 as i32)) as u32);
    }
    ((*(mlme_priv)).mcs_rate_set).len = len;
    qdf_mem_copy((((((&raw mut ((*(mlme_priv)).mcs_rate_set).data)) as *mut u8)) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((len) as u32));
    return (0 as u32);
}

// source line 6859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_clear_mcs_rate(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params\0".as_ptr()) as *const u8), ((b"mlme_clear_mcs_rate\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_clear_mcs_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).mcs_rate_set).len = (0 as u64);
    qdf_mem_set((((((&raw mut ((*(mlme_priv)).mcs_rate_set).data)) as *mut u8)) as *mut core::ffi::c_void), (((17 as i32)) as u32), (0 as u32));
    return (0 as u32);
}

// source line 6881
unsafe extern "C" fn wlan_mlme_get_monitor_mode_concurrency(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_monitor_mode_concurrency\0".as_ptr()) as *const u8), (((6885 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u32);
    }
    return (((*(mlme_obj)).cfg).gen).monitor_mode_concurrency;
}

// source line 6918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_sta_mon_conc_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if ((wlan_mlme_get_monitor_mode_concurrency(psoc)) == ((((1 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_skip_tpe(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_skip_tpe\0".as_ptr()) as *const u8), (((6931 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).power).skip_tpe;
}

// source line 6939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cfg_get_orig_eht_caps(mut psoc: *mut wlan_objmgr_psoc, mut eht_cap: *mut sDot11fIEeht_cap) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_cfg_get_orig_eht_caps\0".as_ptr()) as *const u8), (((6944 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(eht_cap)) = (((*(mlme_obj)).cfg).eht_caps).eht_cap_orig;
    return (0 as u32);
}

// source line 6953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cfg_get_eht_caps(mut psoc: *mut wlan_objmgr_psoc, mut eht_cap: *mut sDot11fIEeht_cap) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"mlme_cfg_get_eht_caps\0".as_ptr()) as *const u8), (((6958 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(eht_cap)) = (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap;
    return (0 as u32);
}

// source line 6969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ba_2k_jump_iot_ap(mut vdev: *mut wlan_objmgr_vdev, mut found: bool) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ba_2k_jump_iot_ap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).ba_2k_jump_iot_ap = found;
    return (0 as u32);
}

// source line 6984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_ba_2k_jump_iot_ap(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_is_ba_2k_jump_iot_ap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(mlme_priv)).ba_2k_jump_iot_ap;
}

// source line 6998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_last_delba_sent_time(mut vdev: *mut wlan_objmgr_vdev, mut delba_sent_time: u64) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_last_delba_sent_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).last_delba_sent_time = delba_sent_time;
    return (0 as u32);
}

// source line 7015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_last_delba_sent_time(mut vdev: *mut wlan_objmgr_vdev) -> u64 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_last_delba_sent_time\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    return (*(mlme_priv)).last_delba_sent_time;
}

// source line 7028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_set_user_ps(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ps_enable: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut status: u32 = (((16 as i32)) as u32);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return status;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if !(mlme_priv).is_null() {
        (*(mlme_priv)).is_usr_ps_enabled = ps_enable;
        status = (0 as u32);
        __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev:%d user PS:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(mlme_priv)).is_usr_ps_enabled) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
}

// source line 7053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_user_ps(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut usr_ps_enable: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if !(mlme_priv).is_null() {
        usr_ps_enable = (*(mlme_priv)).is_usr_ps_enabled;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return usr_ps_enable;
}

// source line 7073
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_multipass_sap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut info: *mut target_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(info).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"wlan_mlme_is_multipass_sap\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    return target_is_multipass_sap(info);
}

// source line 7086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_phy_max_freq_range(mut psoc: *mut wlan_objmgr_psoc, mut low_2ghz_chan: *mut u32, mut high_2ghz_chan: *mut u32, mut low_5ghz_chan: *mut u32, mut high_5ghz_chan: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut reg_low_2ghz_chan: u32 = 0 as u32;
    let mut reg_high_2ghz_chan: u32 = 0 as u32;
    let mut reg_low_5ghz_chan: u32 = 0 as u32;
    let mut reg_high_5ghz_chan: u32 = 0 as u32;
    let mut info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut reg_cap_ext: *mut wlan_psoc_host_hal_reg_cap_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_cap_ext);
    info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(info).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_phy_max_freq_range\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mac_phy_cap = (((&raw mut ((*(info)).info).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps);
    reg_cap_ext = (((&raw mut (*(mac_phy_cap)).reg_cap_ext)) as *mut wlan_psoc_host_hal_reg_cap_ext);
    reg_low_2ghz_chan = (*(reg_cap_ext)).low_2ghz_chan;
    reg_high_2ghz_chan = (*(reg_cap_ext)).high_2ghz_chan;
    reg_low_5ghz_chan = (*(reg_cap_ext)).low_5ghz_chan;
    reg_high_5ghz_chan = (*(reg_cap_ext)).high_5ghz_chan;
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_1; }
            mac_phy_cap = (((((((&raw mut ((*(info)).info).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
            reg_cap_ext = (((&raw mut (*(mac_phy_cap)).reg_cap_ext)) as *mut wlan_psoc_host_hal_reg_cap_ext);
            if ((*(reg_cap_ext)).low_2ghz_chan) != 0 {
                reg_low_2ghz_chan = (if (reg_low_2ghz_chan) != 0 { (if (((*(reg_cap_ext)).low_2ghz_chan) < (reg_low_2ghz_chan)) { (*(reg_cap_ext)).low_2ghz_chan } else { reg_low_2ghz_chan }) } else { (*(reg_cap_ext)).low_2ghz_chan });
            }
            if ((*(reg_cap_ext)).high_2ghz_chan) != 0 {
                reg_high_2ghz_chan = (if (reg_high_2ghz_chan) != 0 { (if (((*(reg_cap_ext)).high_2ghz_chan) > (reg_high_2ghz_chan)) { (*(reg_cap_ext)).high_2ghz_chan } else { reg_high_2ghz_chan }) } else { (*(reg_cap_ext)).high_2ghz_chan });
            }
            if ((*(reg_cap_ext)).low_5ghz_chan) != 0 {
                reg_low_5ghz_chan = (if (reg_low_5ghz_chan) != 0 { (if (((*(reg_cap_ext)).low_5ghz_chan) < (reg_low_5ghz_chan)) { (*(reg_cap_ext)).low_5ghz_chan } else { reg_low_5ghz_chan }) } else { (*(reg_cap_ext)).low_5ghz_chan });
            }
            if ((*(reg_cap_ext)).high_5ghz_chan) != 0 {
                reg_high_5ghz_chan = (if (reg_high_5ghz_chan) != 0 { (if (((*(reg_cap_ext)).high_5ghz_chan) > (reg_high_5ghz_chan)) { (*(reg_cap_ext)).high_5ghz_chan } else { reg_high_5ghz_chan }) } else { (*(reg_cap_ext)).high_5ghz_chan });
            }
        }
    }
    if (((((((!((reg_low_2ghz_chan) != 0))) && ((!((reg_high_2ghz_chan) != 0))))) && ((!((reg_low_5ghz_chan) != 0))))) && ((!((reg_high_5ghz_chan) != 0)))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"no reg_cap_ext in mac_phy_cap\0".as_ptr()) as *const u8));
        reg_low_2ghz_chan = (((2397 as i32)) as u32);
        reg_high_2ghz_chan = (((2494 as i32)) as u32);
        reg_low_5ghz_chan = (((4990 as i32)) as u32);
        reg_high_5ghz_chan = (((7125 as i32)) as u32);
    }
    if (!(wlan_reg_is_6ghz_supported(psoc))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"disabling 6ghz channels\0".as_ptr()) as *const u8));
        reg_high_5ghz_chan = (((5895 as i32)) as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"%d %d %d %d\0".as_ptr()) as *const u8), reg_low_2ghz_chan, reg_high_2ghz_chan, reg_low_5ghz_chan, reg_high_5ghz_chan);
    (*(low_2ghz_chan)) = reg_low_2ghz_chan;
    (*(high_2ghz_chan)) = reg_high_2ghz_chan;
    (*(low_5ghz_chan)) = reg_low_5ghz_chan;
    (*(high_5ghz_chan)) = reg_high_5ghz_chan;
    return (0 as u32);
}

// source line 7168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_p2p_p2p_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext_cap_get(psoc, (((536870912 as i32)) as u32))) != 0;
}

// source line 7175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_vht_ch_width() -> u32 {
    let mut bandwidth: u32 = (((8 as i32)) as u32);
    let mut fw_ch_wd: u32 = wma_get_vht_ch_width();
    if ((fw_ch_wd) == ((((3 as i32)) as u32))) {
        bandwidth = (((4 as i32)) as u32);
    } else {
        if ((fw_ch_wd) == ((((2 as i32)) as u32))) {
            bandwidth = (((3 as i32)) as u32);
        } else {
            bandwidth = (((2 as i32)) as u32);
        }
    }
    return bandwidth;
}

// source line 7191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_mgmt_hw_tx_retry_count(mut psoc: *mut wlan_objmgr_psoc, mut frm_type: u32) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_mgmt_hw_tx_retry_count\0".as_ptr()) as *const u8), (((7196 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    if ((frm_type) >= ((((3 as i32)) as u32))) {
        return (0 as u8);
    }
    return (*((((&raw mut (((*(mlme_obj)).cfg).gen).mgmt_hw_tx_retry_count)) as *mut u8)).wrapping_offset((frm_type) as isize));
}

// source line 7208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_tx_retry_multiplier(mut psoc: *mut wlan_objmgr_psoc, mut tx_retry_multiplier: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_tx_retry_multiplier\0".as_ptr()) as *const u8), (((7213 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(tx_retry_multiplier)) = (0 as u32);
        return (((16 as i32)) as u32);
    }
    (*(tx_retry_multiplier)) = (((*(mlme_obj)).cfg).gen).tx_retry_multiplier;
    return (0 as u32);
}

// source line 7226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_update_chan_width_allowed(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_update_chan_width_allowed\0".as_ptr()) as *const u8), (((7231 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).feature_flags).update_cw_allowed;
    return (0 as u32);
}

// source line 7243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_channel_bonding_5ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_channel_bonding_5ghz\0".as_ptr()) as *const u8), (((7248 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((1 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).feature_flags).channel_bonding_mode_5ghz;
    return (0 as u32);
}

// source line 7260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_ratemask_params(mut vdev: *mut wlan_objmgr_vdev, mut num_ratemask: u8, mut rate_params: *mut config_ratemask_params) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut rate_info: *mut vdev_mlme_rate_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_rate_info);
    let mut ret: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    let mut index: u8 = 0 as u8;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    rate_info = (((&raw mut ((*(vdev_mlme)).mgmt).rate_info)) as *mut vdev_mlme_rate_info);
    '__kf_loop_1: while ((((i) as i32)) < (((num_ratemask) as i32))) {
        index = ((*(rate_params).wrapping_offset((i) as isize))).r#type;
        if ((((index) as i32)) >= ((5 as i32))) {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ratemask type\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_ratemask_params\0".as_ptr()) as *const u8));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
            continue '__kf_loop_1;
        }
        if ((((((((((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).lower32) != (((*(rate_params).wrapping_offset((i) as isize))).lower32))) || (((((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).lower32_2) != (((*(rate_params).wrapping_offset((i) as isize))).lower32_2))))) || (((((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).higher32) != (((*(rate_params).wrapping_offset((i) as isize))).higher32))))) || (((((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).higher32_2) != (((*(rate_params).wrapping_offset((i) as isize))).higher32_2)))) {
            ((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).lower32 = ((*(rate_params).wrapping_offset((i) as isize))).lower32;
            ((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).higher32 = ((*(rate_params).wrapping_offset((i) as isize))).higher32;
            ((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).lower32_2 = ((*(rate_params).wrapping_offset((i) as isize))).lower32_2;
            ((*((((&raw mut (*(rate_info)).ratemask_params)) as *mut vdev_ratemask_params)).wrapping_offset((index) as isize))).higher32_2 = ((*(rate_params).wrapping_offset((i) as isize))).higher32_2;
            ret = wlan_util_vdev_mlme_set_ratemask_config(vdev_mlme, index);
            if ((ret) != ((0 as u32))) {
                qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ratemask config failed\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_ratemask_params\0".as_ptr()) as *const u8));
            }
        } else {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"Ratemask same as configured mask\0".as_ptr()) as *const u8));
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
    }
    return (0 as u32);
}

// source line 7311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_channel_valid(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq: u32) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_channel_valid\0".as_ptr()) as *const u8), (((7316 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wlan_roam_is_channel_valid((((&raw mut ((*(mlme_obj)).cfg).reg)) as *mut wlan_mlme_reg), chan_freq);
}

// source line 7327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_user_mcc_quota(mut psoc: *mut wlan_objmgr_psoc, mut quota: *mut wlan_user_mcc_quota) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    if (!(!(quota).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_user_mcc_quota\0".as_ptr()) as *const u8), (((7336 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((((*(quota)).quota) as i32)) < ((10 as i32))) {
        (*(quota)).quota = (((10 as i32)) as u8);
    } else {
        if (((((*(quota)).quota) as i32)) > ((90 as i32))) {
            (*(quota)).quota = (((90 as i32)) as u8);
        }
    }
    ((((*(mlme_obj)).cfg).gen).user_mcc_quota).quota = (*(quota)).quota;
    ((((*(mlme_obj)).cfg).gen).user_mcc_quota).op_mode = (*(quota)).op_mode;
    ((((*(mlme_obj)).cfg).gen).user_mcc_quota).vdev_id = (*(quota)).vdev_id;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"quota : %u, op_mode : %d, vdev_id : %u\0".as_ptr()) as *const u8), (((*(quota)).quota) as i32), (*(quota)).op_mode, (((*(quota)).vdev_id) as i32));
    return (0 as u32);
}

// source line 7355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_user_mcc_quota(mut psoc: *mut wlan_objmgr_psoc, mut quota: *mut wlan_user_mcc_quota) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    if (!(!(quota).is_null())) {
        return (((29 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_user_mcc_quota\0".as_ptr()) as *const u8), (((7363 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(quota)).quota = ((((*(mlme_obj)).cfg).gen).user_mcc_quota).quota;
    (*(quota)).op_mode = ((((*(mlme_obj)).cfg).gen).user_mcc_quota).op_mode;
    (*(quota)).vdev_id = ((((*(mlme_obj)).cfg).gen).user_mcc_quota).vdev_id;
    return (0 as u32);
}

// source line 7375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_user_mcc_duty_cycle_percentage(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mcc_freq: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut quota_value: u32 = 0 as u32;
    let mut quota: wlan_user_mcc_quota = core::mem::zeroed::<wlan_user_mcc_quota>();
    let mut operating_channel: u8 = 0 as u8;
    let mut status: i32 = 0 as i32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    (quota).vdev_id = (((255 as i32)) as u8);
    (quota).quota = (0 as u8);
    if (((0 as u32)) != (wlan_mlme_get_user_mcc_quota(psoc, (((&raw mut (quota))) as *mut wlan_user_mcc_quota)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Error getting user quota set\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((((((quota).vdev_id) as i32)) == ((255 as i32)))) || ((((((quota).quota) as i32)) == ((0 as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid quota : vdev %u, quota %u\0".as_ptr()) as *const u8), (((quota).vdev_id) as i32), (((quota).quota) as i32));
        return (0 as u32);
    }
    status = ((policy_mgr_get_chan_by_session_id(psoc, (quota).vdev_id, (((&raw mut (ch_freq))) as *mut u32))) as i32);
    if (((0 as i32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Could not get vdev %u chan\0".as_ptr()) as *const u8), (((quota).vdev_id) as i32));
        return (0 as u32);
    }
    mcc_freq = policy_mgr_get_mcc_operating_channel(psoc, (quota).vdev_id);
    if ((mcc_freq) == ((0 as u32))) {
        return (0 as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((2 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((52 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_user_mcc_duty_cycle_percentage\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    operating_channel = wlan_reg_freq_to_chan(pdev, ch_freq);
    if (!((operating_channel) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Primary op channel is invalid\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((2 as i32)) as u32));
        return (0 as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Opmode (%d) vdev (%u) channel %u and quota %u\0".as_ptr()) as *const u8), (quota).op_mode, (((quota).vdev_id) as i32), ((operating_channel) as i32), (((quota).quota) as i32));
    quota_value = (((quota).quota) as u32);
    quota_value = ((quota_value) << (((8 as i32)) as u32));
    { let __old = quota_value; let __nv = (__old | (((operating_channel) as u32))); quota_value = __nv; __nv };
    operating_channel = wlan_reg_freq_to_chan(pdev, mcc_freq);
    if (!((operating_channel) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Secondary op channel is invalid\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((2 as i32)) as u32));
        return (0 as u32);
    }
    quota_value = ((quota_value) << (((8 as i32)) as u32));
    { let __old = quota_value; let __nv = (__old | (((operating_channel) as u32))); quota_value = __nv; __nv };
    { let __old = quota_value; let __nv = (__old | (((((wlan_reg_freq_to_band(ch_freq)) << (((24 as i32)) as u32))) & ((((50331648 as i32)) as u32))))); quota_value = __nv; __nv };
    { let __old = quota_value; let __nv = (__old | (((((wlan_reg_freq_to_band(mcc_freq)) << (((26 as i32)) as u32))) & ((((201326592 as i32)) as u32))))); quota_value = __nv; __nv };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"quota value: 0x%x\0".as_ptr()) as *const u8), quota_value);
    wlan_objmgr_pdev_release_ref(pdev, (((2 as i32)) as u32));
    return quota_value;
}

// source line 7472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_max_he_mcs_idx(mut mcs_ch_width: u32, mut hecap_rxmcsnssmap: *mut u16, mut hecap_txmcsnssmap: *mut u16) -> u8 {
    let mut rx_max_mcs: u8 = 0 as u8;
    let mut tx_max_mcs: u8 = 0 as u8;
    let mut max_mcs: u8 = (((255 as i32)) as u8);
    let __kf_sw_s_1: usize = match ((mcs_ch_width) as i128) {
        4 => 0,
        3 => 1,
        _ => 2,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if ((((((*(hecap_rxmcsnssmap).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0) && (((((*(hecap_txmcsnssmap).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0)) {
                rx_max_mcs = (((((((*(hecap_rxmcsnssmap).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
                tx_max_mcs = (((((((*(hecap_txmcsnssmap).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
                max_mcs = (((if ((((rx_max_mcs) as i32)) < (((tx_max_mcs) as i32))) { ((rx_max_mcs) as i32) } else { ((tx_max_mcs) as i32) })) as u8);
                if ((((max_mcs) as i32)) < ((3 as i32))) {
                    max_mcs = (((((7 as i32)).wrapping_add((((2 as i32)).wrapping_mul(((max_mcs) as i32)))))) as u8);
                }
            }
        }
        if __kf_sw_s_1 <= 1 {
            if ((((((*(hecap_rxmcsnssmap).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0) && (((((*(hecap_txmcsnssmap).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
                rx_max_mcs = (((((((*(hecap_rxmcsnssmap).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
                tx_max_mcs = (((((((*(hecap_txmcsnssmap).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
                max_mcs = (((if ((((rx_max_mcs) as i32)) < (((tx_max_mcs) as i32))) { ((rx_max_mcs) as i32) } else { ((tx_max_mcs) as i32) })) as u8);
                if ((((max_mcs) as i32)) < ((3 as i32))) {
                    max_mcs = (((((7 as i32)).wrapping_add((((2 as i32)).wrapping_mul(((max_mcs) as i32)))))) as u8);
                }
            }
        }
        if __kf_sw_s_1 <= 2 {
            if ((((((*(hecap_rxmcsnssmap).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) && (((((*(hecap_txmcsnssmap).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0)) {
                rx_max_mcs = (((((((*(hecap_rxmcsnssmap).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
                tx_max_mcs = (((((((*(hecap_txmcsnssmap).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
                max_mcs = (((if ((((rx_max_mcs) as i32)) < (((tx_max_mcs) as i32))) { ((rx_max_mcs) as i32) } else { ((tx_max_mcs) as i32) })) as u8);
                if ((((max_mcs) as i32)) < ((3 as i32))) {
                    max_mcs = (((((7 as i32)).wrapping_add((((2 as i32)).wrapping_mul(((max_mcs) as i32)))))) as u8);
                }
            }
        }
    }
    return max_mcs;
}

// source line 7513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_get_max_vht_mcs_idx(mut rx_vht_mcs_map: u16, mut tx_vht_mcs_map: u16) -> u8 {
    let mut rx_max_mcs: u8 = 0 as u8;
    let mut tx_max_mcs: u8 = 0 as u8;
    let mut max_mcs: u8 = (((255 as i32)) as u8);
    if (((((rx_vht_mcs_map) as i32)) != 0) && ((((tx_vht_mcs_map) as i32)) != 0)) {
        rx_max_mcs = ((((((rx_vht_mcs_map) as i32)) & ((3 as i32)))) as u8);
        tx_max_mcs = ((((((tx_vht_mcs_map) as i32)) & ((3 as i32)))) as u8);
        max_mcs = (((if ((((rx_max_mcs) as i32)) < (((tx_max_mcs) as i32))) { ((rx_max_mcs) as i32) } else { ((tx_max_mcs) as i32) })) as u8);
        if ((((max_mcs) as i32)) < ((3 as i32))) {
            return (((((7 as i32)).wrapping_add(((max_mcs) as i32)))) as u8);
        }
    }
    return max_mcs;
}

// source line 7570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_safe_mode_enable(mut psoc: *mut wlan_objmgr_psoc, mut safe_mode_enable: *mut bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_safe_mode_enable\0".as_ptr()) as *const u8), (((7575 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlme obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_safe_mode_enable\0".as_ptr()) as *const u8));
        (*(safe_mode_enable)) = ((0 as i32)) != 0;
        return;
    }
    (*(safe_mode_enable)) = (((*(mlme_obj)).cfg).gen).safe_mode_enable;
}

// source line 7585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_safe_mode_enable(mut psoc: *mut wlan_objmgr_psoc, mut safe_mode_enable: bool) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_safe_mode_enable\0".as_ptr()) as *const u8), (((7590 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlme obj\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_safe_mode_enable\0".as_ptr()) as *const u8));
        return;
    }
    (((*(mlme_obj)).cfg).gen).safe_mode_enable = safe_mode_enable;
}

// source line 7599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_6g_ap_power_type(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_obj: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_6g_ap_power_type\0".as_ptr()) as *const u8));
        return (((9 as i32)) as u32);
    }
    return ((((*(mlme_obj)).reg_tpc_obj).power_type_6g) as u32);
}

// source line 7613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connect_hw_mode_change_resp(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cm_id: u32, mut status: u32) -> u32 {
    return wlan_cm_handle_hw_mode_change_resp(pdev, vdev_id, cm_id, status);
}

// source line 7622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ch_width_from_phymode(mut phy_mode: u32) -> u32 {
    let mut ch_width: u32 = 0 as u32;
    if ({ let mut mode: u32 = phy_mode;
((((mode) == ((((40 as i32)) as u32)))) as i32) }) != 0 {
        ch_width = (((7 as i32)) as u32);
    } else {
        if ({ let mut mode: u32 = phy_mode;
((((((((((((mode) == ((((39 as i32)) as u32)))) || (((mode) == ((((20 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) as i32) }) != 0 {
            ch_width = (((3 as i32)) as u32);
        } else {
            if ({ let mut mode: u32 = phy_mode;
((((((((((((mode) == ((((37 as i32)) as u32)))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) as i32) }) != 0 {
                ch_width = (((2 as i32)) as u32);
            } else {
                if ({ let mut mode: u32 = phy_mode;
((((((((((((((((((((((((((((((((((mode) == ((((10 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) as i32) }) != 0 {
                    ch_width = (((1 as i32)) as u32);
                } else {
                    ch_width = (0 as u32);
                }
            }
        }
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"phymode: %d, ch_width: %d \0".as_ptr()) as *const u8), phy_mode, ch_width);
    return ch_width;
}

// source line 7643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_peer_ch_width(mut psoc: *mut wlan_objmgr_psoc, mut mac: *mut u8) -> u32 {
    let mut phy_mode: u32 = 0 as u32;
    let mut status: u32 = mlme_get_peer_phymode(psoc, mac, (((&raw mut (phy_mode))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to fetch phy_mode status: %d for mac: %pM\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_peer_ch_width\0".as_ptr()) as *const u8), status, mac);
        return (0 as u32);
    }
    return wlan_mlme_get_ch_width_from_phymode(phy_mode);
}

// source line 7659
unsafe extern "C" fn wlan_mlme_get_max_ch_width_from_phymode(mut phy_mode: u32) -> u32 {
    let mut ch_width: u32 = 0 as u32;
    if ({ let mut mode: u32 = phy_mode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0 {
        ch_width = (((7 as i32)) as u32);
    } else {
        if ((({ let mut mode: u32 = phy_mode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0) || (({ let mut mode: u32 = phy_mode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) != 0)) {
            ch_width = (((3 as i32)) as u32);
        } else {
            if ({ let mut mode: u32 = phy_mode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) != 0 {
                ch_width = (((1 as i32)) as u32);
            } else {
                ch_width = (0 as u32);
            }
        }
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"phymode: %d, Max allowed ch_width: %d \0".as_ptr()) as *const u8), phy_mode, ch_width);
    return ch_width;
}

// source line 7679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_max_peer_ch_width(mut psoc: *mut wlan_objmgr_psoc, mut mac: *mut u8) -> u32 {
    let mut phy_mode: u32 = 0 as u32;
    let mut status: u32 = mlme_get_peer_phymode(psoc, mac, (((&raw mut (phy_mode))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to fetch phy_mode status: %d for mac: %pM\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_max_peer_ch_width\0".as_ptr()) as *const u8), status, mac);
        return (0 as u32);
    }
    return wlan_mlme_get_max_ch_width_from_phymode(phy_mode);
}

// source line 7705
unsafe extern "C" fn wlan_mlme_get_latency_enable(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_latency_enable\0".as_ptr()) as *const u8), (((7709 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_latency_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).wlm_config).latency_enable;
    return (0 as u32);
}

// source line 7728
unsafe extern "C" fn wlan_mlme_get_adaptive11r_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_adaptive11r_enabled\0".as_ptr()) as *const u8), (((7732 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).enable_adaptive_11r;
    return (0 as u32);
}

// source line 7761
unsafe extern "C" fn wlan_mlme_get_p2p_p2p_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut no_p2p_concurrency: bool = (*(cfg_psoc_get_values(psoc))).__CFG_NO_P2P_CONCURRENCY_internal;
    if no_p2p_concurrency {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 7786
unsafe extern "C" fn wlan_mlme_get_sta_sap_nan_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut sta_sap_nan_concurrency: bool = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_STA_NDP_CONCURRENCY_internal;
    return sta_sap_nan_concurrency;
}

// source line 7802
unsafe extern "C" fn wlan_mlme_get_sta_sap_p2p_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut no_p2p_concurrency: bool = (*(cfg_psoc_get_values(psoc))).__CFG_NO_P2P_CONCURRENCY_internal;
    let mut sta_sap_p2p_concurrenecy: bool = (*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_P2P_CONCURRENCY_internal;
    if (((((no_p2p_concurrency) as i32)) != 0) && ((!(sta_sap_p2p_concurrenecy)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 7822
unsafe extern "C" fn wlan_mlme_get_sta_p2p_ndp_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut sta_p2p_ndp_concurrency: bool = (*(cfg_psoc_get_values(psoc))).__CFG_STA_P2P_NDP_CONCURRENCY_internal;
    return sta_p2p_ndp_concurrency;
}

// source line 7839
unsafe extern "C" fn wlan_mlme_get_sta_tdls_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((1 as i32)) != 0;
}

// source line 7845
unsafe extern "C" fn wlan_mlme_get_sta_p2p_tdls_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((1 as i32)) != 0;
}

// source line 7858
unsafe extern "C" fn wlan_mlme_get_sta_sap_p2p_tdls_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut no_p2p_concurrency: bool = (*(cfg_psoc_get_values(psoc))).__CFG_NO_P2P_CONCURRENCY_internal;
    let mut sta_sap_p2p_concurrenecy: bool = (*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_P2P_CONCURRENCY_internal;
    if (((((no_p2p_concurrency) as i32)) != 0) && ((!(sta_sap_p2p_concurrenecy)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 7898
unsafe extern "C" fn wlan_mlme_get_sta_p2p_p2p_tdls_host_conc_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut no_p2p_concurrency: bool = (*(cfg_psoc_get_values(psoc))).__CFG_NO_P2P_CONCURRENCY_internal;
    if no_p2p_concurrency {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 7923
unsafe extern "C" fn wlan_mlme_set_iface_combinations(mut psoc: *mut wlan_objmgr_psoc, mut mlme_feature_set: *mut wlan_mlme_features) {
    (*(mlme_feature_set)).iface_combinations = (0 as u32);
    { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    if wlan_mlme_get_sta_tdls_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if wlan_mlme_get_p2p_p2p_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if wlan_mlme_get_sta_sap_p2p_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if wlan_mlme_get_sta_p2p_tdls_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
    if wlan_mlme_get_sta_sap_p2p_tdls_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if wlan_mlme_get_sta_p2p_p2p_tdls_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if wlan_mlme_get_sta_sap_nan_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if wlan_mlme_get_sta_p2p_ndp_host_conc_support(psoc) {
        { let __lp = ((&raw mut (*(mlme_feature_set)).iface_combinations)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"iface combinations = %x\0".as_ptr()) as *const u8), (*(mlme_feature_set)).iface_combinations);
}

// source line 7962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_feature_info(mut psoc: *mut wlan_objmgr_psoc, mut mlme_feature_set: *mut wlan_mlme_features) {
    let mut roam_triggers: u32 = 0 as u32;
    let mut sap_max_num_clients: i32 = (0 as i32);
    let mut is_enable_idle_roam: bool = ((0 as i32)) != 0;
    let mut is_bss_load_enabled: bool = ((0 as i32)) != 0;
    wlan_mlme_get_latency_enable(psoc, (((&raw mut (*(mlme_feature_set)).enable_wifi_optimizer)) as *mut bool));
    wlan_mlme_get_sap_max_peers(psoc, (((&raw mut (sap_max_num_clients))) as *mut i32));
    (*(mlme_feature_set)).sap_max_num_clients = ((sap_max_num_clients) as u8);
    (*(mlme_feature_set)).vendor_req_1_version = (((6 as i32)) as u32);
    roam_triggers = wlan_mlme_get_roaming_triggers(psoc);
    wlan_mlme_get_bss_load_enabled(psoc, (((&raw mut (is_bss_load_enabled))) as *mut bool));
    (*(mlme_feature_set)).roaming_high_cu_roam_trigger = (((((((roam_triggers) as u64)) & ((4096 as u64)))) != 0) && ((((is_bss_load_enabled) as i32)) != 0));
    (*(mlme_feature_set)).roaming_emergency_trigger = (((((roam_triggers) as u64)) & ((512 as u64)))) != 0;
    (*(mlme_feature_set)).roaming_btm_trihgger = (((((roam_triggers) as u64)) & ((1024 as u64)))) != 0;
    wlan_mlme_get_enable_idle_roam(psoc, (((&raw mut (is_enable_idle_roam))) as *mut bool));
    (*(mlme_feature_set)).roaming_idle_trigger = (((((((roam_triggers) as u64)) & ((16384 as u64)))) != 0) && ((((is_enable_idle_roam) as i32)) != 0));
    (*(mlme_feature_set)).roaming_wtc_trigger = (((((roam_triggers) as u64)) & ((131072 as u64)))) != 0;
    (*(mlme_feature_set)).roaming_btcoex_trigger = (((((roam_triggers) as u64)) & ((524288 as u64)))) != 0;
    (*(mlme_feature_set)).roaming_btw_wpa_wpa2 = ((1 as i32)) != 0;
    (*(mlme_feature_set)).roaming_manage_chan_list_api = ((1 as i32)) != 0;
    wlan_mlme_get_adaptive11r_enabled(psoc, (((&raw mut (*(mlme_feature_set)).roaming_adaptive_11r)) as *mut bool));
    (*(mlme_feature_set)).roaming_ctrl_api_get_set = ((1 as i32)) != 0;
    (*(mlme_feature_set)).roaming_ctrl_api_reassoc = ((1 as i32)) != 0;
    (*(mlme_feature_set)).roaming_ctrl_get_cu = ((1 as i32)) != 0;
    (*(mlme_feature_set)).vendor_req_2_version = (((3 as i32)) as u32);
    wlan_mlme_set_iface_combinations(psoc, mlme_feature_set);
    wlan_mlme_get_vht_enable2x2(psoc, (((&raw mut (*(mlme_feature_set)).enable2x2)) as *mut bool));
}

// source line 8013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_chan_stats_scan_event_cb(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut arg: *mut core::ffi::c_void) {
    let mut success: bool = ((0 as i32)) != 0;
    if (!(util_is_scan_completed(event, (((&raw mut (success))) as *mut bool)))) {
        return;
    }
    mlme_send_scan_done_complete_cb((((*(event)).vdev_id) as u8));
}

// source line 8025
unsafe extern "C" fn wlan_mlme_update_vdev_chwidth_with_notify(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut ch_width: u32) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    (param).param_id = (((186 as i32)) as u32);
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_value = ch_width;
    status = tgt_vdev_mgr_set_param_send(vdev_mlme, (((&raw mut (param))) as *mut vdev_set_params));
    policy_mgr_handle_ml_sta_link_on_traffic_type_change(psoc, vdev);
    return status;
}

// source line 8049
unsafe extern "C" fn wlan_mlme_set_puncture(mut des_chan: *mut wlan_channel, mut puncture_bitmap: u16) {
    (*(des_chan)).puncture_bitmap = puncture_bitmap;
}

// source line 8062
unsafe extern "C" fn wlan_mlme_update_ch_width(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut ch_width: u32, mut puncture_bitmap: u16, mut sec_2g_freq: u32) -> u32 {
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut curr_op_freq: u16 = 0 as u16;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        return (((16 as i32)) as u32);
    }
    bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
    if (!(!(bss_chan).is_null())) {
        return (((16 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_ch_width\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    (ch_params).ch_width = ch_width;
    curr_op_freq = (*(des_chan)).ch_freq;
    wlan_reg_set_channel_params_for_pwrmode(pdev, ((curr_op_freq) as u32), sec_2g_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    (*(des_chan)).ch_width = ch_width;
    (*(des_chan)).ch_freq_seg1 = (ch_params).center_freq_seg0;
    (*(des_chan)).ch_freq_seg2 = (ch_params).center_freq_seg1;
    (*(des_chan)).ch_cfreq1 = (ch_params).mhz_freq_seg0;
    (*(des_chan)).ch_cfreq2 = (ch_params).mhz_freq_seg1;
    wlan_mlme_set_puncture(des_chan, puncture_bitmap);
    status = wlan_update_peer_phy_mode(des_chan, vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update phymode\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_ch_width\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy(((bss_chan) as *mut core::ffi::c_void), ((des_chan) as *const core::ffi::c_void), (((40u64)) as u32));
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev id %d freq %d seg0 %d seg1 %d ch_width %d mhz seg0 %d mhz seg1 %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((curr_op_freq) as i32), (((ch_params).center_freq_seg0) as i32), (((ch_params).center_freq_seg1) as i32), (ch_params).ch_width, (ch_params).mhz_freq_seg0, (ch_params).mhz_freq_seg1);
    return (0 as u32);
}

// source line 8120
unsafe extern "C" fn wlan_mlme_get_vht_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if ((((ch_width) == ((((4 as i32)) as u32)))) || (((ch_width) == ((((3 as i32)) as u32))))) {
        { let __old = rate_flags; let __nv = (__old | ((((4320 as i32)) as u32))); rate_flags = __nv; __nv };
    }
    if ((ch_width) == ((((2 as i32)) as u32))) {
        { let __old = rate_flags; let __nv = (__old | ((((224 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        if (ch_width) != 0 {
            { let __old = rate_flags; let __nv = (__old | ((((96 as i32)) as u32))); rate_flags = __nv; __nv };
        } else {
            { let __old = rate_flags; let __nv = (__old | ((((32 as i32)) as u32))); rate_flags = __nv; __nv };
        }
    }
    return rate_flags;
}

// source line 8136
unsafe extern "C" fn wlan_mlme_get_ht_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if (ch_width) != 0 {
        { let __old = rate_flags; let __nv = (__old | ((((6 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        { let __old = rate_flags; let __nv = (__old | ((((2 as i32)) as u32))); rate_flags = __nv; __nv };
    }
    return rate_flags;
}

// source line 8150
unsafe extern "C" fn wlan_mlme_get_eht_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if ((ch_width) == ((((7 as i32)) as u32))) {
        { let __old = rate_flags; let __nv = (__old | ((((253952 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        if ((((ch_width) == ((((3 as i32)) as u32)))) || (((ch_width) == ((((4 as i32)) as u32))))) {
            { let __old = rate_flags; let __nv = (__old | ((((122880 as i32)) as u32))); rate_flags = __nv; __nv };
        } else {
            if ((ch_width) == ((((2 as i32)) as u32))) {
                { let __old = rate_flags; let __nv = (__old | ((((57344 as i32)) as u32))); rate_flags = __nv; __nv };
            } else {
                if (ch_width) != 0 {
                    { let __old = rate_flags; let __nv = (__old | ((((24576 as i32)) as u32))); rate_flags = __nv; __nv };
                } else {
                    { let __old = rate_flags; let __nv = (__old | ((((8192 as i32)) as u32))); rate_flags = __nv; __nv };
                }
            }
        }
    }
    return rate_flags;
}

// source line 8171
unsafe extern "C" fn wlan_mlme_set_bss_rate_flags_eht(mut rate_flags: *mut u32, mut eht_present: u8, mut ch_width: u32) -> u32 {
    if (!((eht_present) != 0)) {
        return (((11 as i32)) as u32);
    }
    { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | (wlan_mlme_get_eht_rate_flags(ch_width))); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 8191
unsafe extern "C" fn wlan_mlme_get_he_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if ((((ch_width) == ((((3 as i32)) as u32)))) || (((ch_width) == ((((4 as i32)) as u32))))) {
        { let __old = rate_flags; let __nv = (__old | ((((3840 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        if ((ch_width) == ((((2 as i32)) as u32))) {
            { let __old = rate_flags; let __nv = (__old | ((((1792 as i32)) as u32))); rate_flags = __nv; __nv };
        } else {
            if (ch_width) != 0 {
                { let __old = rate_flags; let __nv = (__old | ((((768 as i32)) as u32))); rate_flags = __nv; __nv };
            } else {
                { let __old = rate_flags; let __nv = (__old | ((((256 as i32)) as u32))); rate_flags = __nv; __nv };
            }
        }
    }
    return rate_flags;
}

// source line 8209
unsafe extern "C" fn wlan_mlme_set_bss_rate_flags_he(mut rate_flags: *mut u32, mut he_present: u8, mut ch_width: u32) -> u32 {
    if (!((he_present) != 0)) {
        return (((11 as i32)) as u32);
    }
    { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | (wlan_mlme_get_he_rate_flags(ch_width))); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 8232
unsafe extern "C" fn wlan_mlme_cp_stats_set_rate_flags(mut vdev: *mut wlan_objmgr_vdev, mut flags: u32) -> u32 {
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_mlme_cp_stats_set_rate_flags\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
    vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
    (*(vdev_mc_stats)).tx_rate_flags = flags;
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    return (0 as u32);
}

// source line 8253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_vendor_set_disable_dfs_master_capability(mut psoc: *mut wlan_objmgr_psoc, mut disable: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_vendor_set_disable_dfs_master_capability\0".as_ptr()) as *const u8), (((8259 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"current dfs_master_capable %d set disable %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).dfs_cfg).dfs_master_capable) as i32), ((disable) as i32));
    if disable {
        (((*(mlme_obj)).cfg).dfs_cfg).dfs_master_capable = ((0 as i32)) != 0;
    } else {
        (((*(mlme_obj)).cfg).dfs_cfg).dfs_master_capable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DFS_MASTER_CAPABILITY_internal;
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"new dfs_master_capable %d\0".as_ptr()) as *const u8), (((((*(mlme_obj)).cfg).dfs_cfg).dfs_master_capable) as i32));
    policy_mgr_dfs_master_cfg_changed(psoc, (((*(mlme_obj)).cfg).dfs_cfg).dfs_master_capable);
    return (0 as u32);
}

// source line 8282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_bss_rate_flags(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cw: u32, mut eht_present: u8, mut he_present: u8, mut vht_present: u8, mut ht_present: u8) -> u32 {
    let mut rate_flags: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (((((((!((eht_present) != 0))) && ((!((he_present) != 0))))) && ((!((vht_present) != 0))))) && ((!((ht_present) != 0)))) {
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((5 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d vdev not found\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d mlme obj not found\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    rate_flags = (((&raw mut (((*(vdev_mlme)).mgmt).rate_info).rate_flags)) as *mut u32);
    (*(rate_flags)) = (0 as u32);
    status = wlan_mlme_set_bss_rate_flags_eht(rate_flags, eht_present, cw);
    if (((0 as u32)) != (status)) {
        status = wlan_mlme_set_bss_rate_flags_he(rate_flags, he_present, cw);
        if (((0 as u32)) != (status)) {
            if (vht_present) != 0 {
                (*(rate_flags)) = wlan_mlme_get_vht_rate_flags(cw);
            } else {
                if (ht_present) != 0 {
                    { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | (wlan_mlme_get_ht_rate_flags(cw))); *__lp = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev:%d, eht:%u, he:%u, vht:%u, ht:%u, flag:%x, cw:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((eht_present) as i32), ((he_present) as i32), ((vht_present) as i32), ((ht_present) as i32), (*(rate_flags)), cw);
    status = wlan_mlme_cp_stats_set_rate_flags(vdev, (*(rate_flags)));
    wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
    return status;
}

// source line 8335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_send_ch_width_update_with_notify(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut ch_width: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_chan_width: u32 = 0 as u32;
    let mut associated_ch_width: u32 = 0 as u32;
    let mut omn_ie_ch_width: u32 = 0 as u32;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut sec_2g_freq: u32 = (0 as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return (((4 as i32)) as u32);
    }
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        return (((4 as i32)) as u32);
    }
    omn_ie_ch_width = (((*(mlme_priv)).connect_info).assoc_chan_info).omn_ie_ch_width;
    if ((((omn_ie_ch_width) != ((((8 as i32)) as u32)))) && (((ch_width) > (omn_ie_ch_width)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: Invalid new chwidth:%d, omn_ie_cw:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ch_width, omn_ie_ch_width);
        return (((4 as i32)) as u32);
    }
    associated_ch_width = (((*(mlme_priv)).connect_info).assoc_chan_info).assoc_ch_width;
    if ((((associated_ch_width) == ((((8 as i32)) as u32)))) || (((ch_width) > (associated_ch_width)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: Invalid new chwidth:%d, assoc ch_width:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ch_width, associated_ch_width);
        return (((4 as i32)) as u32);
    }
    if wlan_reg_is_24ghz_ch_freq((((*(des_chan)).ch_freq) as u32)) {
        if ((((ch_width) == ((((1 as i32)) as u32)))) && (((((*(mlme_priv)).connect_info).assoc_chan_info).sec_2g_freq) != 0)) {
            sec_2g_freq = (((*(mlme_priv)).connect_info).assoc_chan_info).sec_2g_freq;
        } else {
            if ((ch_width) != ((0 as u32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: CW:%d update not supported for freq:%d sec_2g_freq %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ch_width, (((*(des_chan)).ch_freq) as i32), (((*(mlme_priv)).connect_info).assoc_chan_info).sec_2g_freq);
                return (((11 as i32)) as u32);
            }
        }
    }
    status = wlan_mlme_update_ch_width(vdev, vdev_id, ch_width, (0 as u16), sec_2g_freq);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Failed to update CW:%d to host, status:%d\0".as_ptr()) as *const u8), ((b"wlan_mlme_send_ch_width_update_with_notify\0".as_ptr()) as *const u8), ((vdev_id) as i32), ch_width, status);
        return status;
    }
    wmi_chan_width = target_if_phy_ch_width_to_wmi_chan_width(ch_width);
    status = wlan_mlme_update_vdev_chwidth_with_notify(psoc, vdev, vdev_id, wmi_chan_width);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Failed to update CW:%d to fw, status:%d\0".as_ptr()) as *const u8), ((b"wlan_mlme_send_ch_width_update_with_notify\0".as_ptr()) as *const u8), ((vdev_id) as i32), ch_width, status);
    }
    return status;
}

// source line 8407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_convert_vht_op_bw_to_phy_ch_width(mut channel_width: u8, mut chan_id: u8, mut ccfs0: u8, mut ccfs1: u8) -> u32 {
    let mut phy_bw: u32 = (0 as u32);
    if ((((channel_width) as i32)) == ((0 as i32))) {
        phy_bw = (0 as u32);
        if (({ let mut __x: i32 = ((((ccfs0) as i32)).wrapping_sub(((chan_id) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) == ((2 as i32))) {
            phy_bw = (((1 as i32)) as u32);
        }
    } else {
        if ((((channel_width) as i32)) == ((1 as i32))) {
            if (((((ccfs1) as i32)) != 0) && ((({ let mut __x: i32 = ((((ccfs1) as i32)).wrapping_sub(((ccfs0) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) == ((8 as i32))))) {
                phy_bw = (((3 as i32)) as u32);
            } else {
                phy_bw = (((2 as i32)) as u32);
            }
        } else {
            if ((((channel_width) as i32)) == ((2 as i32))) {
                phy_bw = (((3 as i32)) as u32);
            } else {
                if ((((channel_width) as i32)) == ((3 as i32))) {
                    phy_bw = (((1 as i32)) as u32);
                }
            }
        }
    }
    return phy_bw;
}

// source line 8444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_convert_he_6ghz_op_bw_to_phy_ch_width(mut channel_width: u8, mut chan_id: u8, mut ccfs0: u8, mut ccfs1: u8) -> u32 {
    let mut phy_bw: u32 = (0 as u32);
    if ((((channel_width) as i32)) == ((0 as i32))) {
        phy_bw = (0 as u32);
    } else {
        if ((((channel_width) as i32)) == ((1 as i32))) {
            phy_bw = (((1 as i32)) as u32);
        } else {
            if ((((channel_width) as i32)) == ((2 as i32))) {
                phy_bw = (((2 as i32)) as u32);
            } else {
                if ((((channel_width) as i32)) == ((3 as i32))) {
                    phy_bw = (((3 as i32)) as u32);
                    if (((((ccfs1) as i32)) != 0) && ((({ let mut __x: i32 = ((((ccfs0) as i32)).wrapping_sub(((ccfs1) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) > ((8 as i32))))) {
                        phy_bw = (((2 as i32)) as u32);
                    }
                }
            }
        }
    }
    return phy_bw;
}

// source line 8468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_edca_pifs_param(mut ep: *mut wlan_edca_pifs_param_ie, mut r#type: u32) {
    core::ptr::write_unaligned(((&raw mut (*(ep)).edca_param_type)) as *mut u8, ((r#type) as u8));
    if ((r#type) == ((0 as u32))) {
        edca_param::__bf_set_acvo_aifsn(((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param), (((2 as i32)) as u8));
        edca_param::__bf_set_acvo_acm(((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param), (0 as u8));
        edca_param::__bf_set_acvo_aci(((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param), (((3 as i32)) as u8));
        edca_param::__bf_set_acvo_cwmin(((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param), (((2 as i32)) as u8));
        edca_param::__bf_set_acvo_cwmax(((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param), (((3 as i32)) as u8));
        core::ptr::write_unaligned(((&raw mut (*((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param)).acvo_txoplimit)) as *mut u16, (((47 as i32)) as u16));
    } else {
        if ((r#type) == ((((1 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176)).pparam)) as *mut pifs_param)).sap_pifs_offset)) as *mut u8, (0 as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176)).pparam)) as *mut pifs_param)).leb_pifs_offset)) as *mut u8, (((1 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(ep)).edca_pifs_param)) as *mut __anon_rec_5765c2772176)).pparam)) as *mut pifs_param)).reb_pifs_offset)) as *mut u8, (((2 as i32)) as u8));
        }
    }
}

// source line 8491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_stats_get_periodic_display_time(mut psoc: *mut wlan_objmgr_psoc, mut periodic_display_time: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_stats_get_periodic_display_time\0".as_ptr()) as *const u8), (((8496 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(periodic_display_time)) = (((10 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(periodic_display_time)) = (((*(mlme_obj)).cfg).stats).stats_periodic_display_time;
    return (0 as u32);
}

// source line 8510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_bcn_prot_disabled_for_sap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_bcn_prot_disabled_for_sap\0".as_ptr()) as *const u8), (((8514 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sap_cfg).disable_bcn_prot;
}

// source line 8521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_src_addr_from_frame(mut frame: *mut element_info) -> *mut u8 {
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    if (((((!(!(frame).is_null()))) || ((!(((*(frame)).len) != 0))))) || ((((*(frame)).len) < ((((24 as i32)) as u32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    hdr = (((*(frame)).ptr) as *mut wlan_frame_hdr);
    return (((&raw mut (*(hdr)).i_addr2)) as *mut u8);
}

// source line 8534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_ps_with_twt(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_ps_with_twt\0".as_ptr()) as *const u8), (((8538 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).sap_cfg).sap_ps_with_twt_enable;
}

// source line 8557
unsafe extern "C" fn set_omi_ch_width(mut ch_width: u32, mut omi_data: *mut omi_ctrl_tx) -> u32 {
    match ((ch_width) as i128) {
        0 => '__kf_sw_1: {
            omi_ctrl_tx::__bf_set_ch_bw(((omi_data) as *mut omi_ctrl_tx), (0 as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            omi_ctrl_tx::__bf_set_ch_bw(((omi_data) as *mut omi_ctrl_tx), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            omi_ctrl_tx::__bf_set_ch_bw(((omi_data) as *mut omi_ctrl_tx), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            omi_ctrl_tx::__bf_set_ch_bw(((omi_data) as *mut omi_ctrl_tx), (((3 as i32)) as u32));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            omi_ctrl_tx::__bf_set_eht_ch_bw_ext(((omi_data) as *mut omi_ctrl_tx), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 8584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ul_mu_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ulmu_disable: u8) -> u32 {
    let mut omi_data: omi_ctrl_tx = core::mem::zeroed::<omi_ctrl_tx>();
    let mut param_val: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ch_width: u32 = 0 as u32;
    let mut rx_nss: u8 = 0 as u8;
    let mut tx_nsts: u8 = 0 as u8;
    let mut macaddr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut peer_phymode: u32 = 0 as u32;
    let mut op_chan_freq: u32 = 0 as u32;
    let mut freq_seg_0: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut mode__1: u32 = 0 as u32;
    '__lbl_err: {
        omi_data = { let mut __init: omi_ctrl_tx = core::mem::zeroed();
omi_ctrl_tx::__bf_set_omi_in_vht(&raw mut __init, (0 as u32));
__init };
        param_val = (0 as u32);
        macaddr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        if (!(cm_is_vdevid_connected(pdev, vdev_id))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA is not connected, Session_id: %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (macaddr))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bss peer mac, Err : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
            break '__lbl_err;
        }
        status = mlme_get_peer_phymode(psoc, (((&raw mut (macaddr).bytes)) as *mut u8), (((&raw mut (peer_phymode))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get peer phymode, Err : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
            break '__lbl_err;
        }
        if (!(((({ let mut mode: u32 = peer_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0) || (({ let mut mode__1: u32 = peer_phymode;
((((((((((((((((((((((mode__1) == ((((31 as i32)) as u32)))) || (((mode__1) == ((((32 as i32)) as u32)))))) || (((mode__1) == ((((33 as i32)) as u32)))))) || (((mode__1) == ((((36 as i32)) as u32)))))) || (((mode__1) == ((((34 as i32)) as u32)))))) || (((mode__1) == ((((35 as i32)) as u32)))))) || (((mode__1) == ((((37 as i32)) as u32)))))) || (((mode__1) == ((((38 as i32)) as u32)))))) || (((mode__1) == ((((39 as i32)) as u32)))))) || (((mode__1) == ((((40 as i32)) as u32)))))) as i32) }) != 0)))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mode\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        status = wlan_mlme_get_sta_rx_nss(psoc, vdev, (((&raw mut (rx_nss))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sta_rx_nss, Err : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
            break '__lbl_err;
        }
        status = wlan_mlme_get_sta_tx_nss(psoc, vdev, (((&raw mut (tx_nsts))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sta_tx_nss, Err : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
            break '__lbl_err;
        }
        status = wlan_get_op_chan_freq_info_vdev_id(pdev, vdev_id, (((&raw mut (op_chan_freq))) as *mut u32), (((&raw mut (freq_seg_0))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bw, Err : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
            break '__lbl_err;
        }
        omi_ctrl_tx::__bf_set_omi_in_vht((((&raw mut (omi_data))) as *mut omi_ctrl_tx), (((1 as i32)) as u32));
        omi_ctrl_tx::__bf_set_omi_in_he((((&raw mut (omi_data))) as *mut omi_ctrl_tx), (((1 as i32)) as u32));
        omi_ctrl_tx::__bf_set_a_ctrl_id((((&raw mut (omi_data))) as *mut omi_ctrl_tx), (((1 as i32)) as u32));
        status = set_omi_ch_width(ch_width, (((&raw mut (omi_data))) as *mut omi_ctrl_tx));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set bw, Err : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
            break '__lbl_err;
        }
        omi_ctrl_tx::__bf_set_rx_nss((((&raw mut (omi_data))) as *mut omi_ctrl_tx), ((((((rx_nss) as i32)).wrapping_sub((1 as i32)))) as u32));
        omi_ctrl_tx::__bf_set_tx_nsts((((&raw mut (omi_data))) as *mut omi_ctrl_tx), ((((((tx_nsts) as i32)).wrapping_sub((1 as i32)))) as u32));
        omi_ctrl_tx::__bf_set_ul_mu_dis((((&raw mut (omi_data))) as *mut omi_ctrl_tx), ((ulmu_disable) as u32));
        omi_ctrl_tx::__bf_set_ul_mu_data_dis((((&raw mut (omi_data))) as *mut omi_ctrl_tx), (0 as u32));
        qdf_mem_copy((((((&raw mut (param_val))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (omi_data))) as *mut omi_ctrl_tx)) as *const core::ffi::c_void), (((4u64)) as u32));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"OMI: BW %d TxNSTS %d RxNSS %d ULMU %d OMI_VHT %d OMI_HE %d, EHT OMI: BW %d RxNSS %d TxNSS %d, param val: %08X, bssid:%pM\0".as_ptr()) as *const u8), ((omi_ctrl_tx::__bf_get_ch_bw((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_tx_nsts((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_rx_nss((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_ul_mu_dis((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_omi_in_vht((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_omi_in_he((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_eht_ch_bw_ext((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_eht_rx_nss_ext((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), ((omi_ctrl_tx::__bf_get_eht_tx_nss_ext((((&raw mut (omi_data))) as *const omi_ctrl_tx))) as i32), param_val, (((&raw mut (macaddr).bytes)) as *mut u8));
        status = wlan_util_vdev_peer_set_param_send(vdev, (((&raw mut (macaddr).bytes)) as *mut u8), (((28 as i32)) as u32), param_val);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_peer_param_cmd returned %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ul_mu_config\0".as_ptr()) as *const u8), status);
        }
    } // label: err
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
    0 as u32
}

// source line 8694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_assemble_rate_code(mut preamble: u8, mut nss: u8, mut rate: u8) -> u32 {
    let mut set_value: u32 = 0 as u32;
    if wma_get_fw_wlan_feat_caps((((13 as i32)) as u32)) {
        set_value = (((((((((268435456 as i32)) | (((((preamble) as i32)) << (((8 as i32)) as u32))))) | (((((nss) as i32)) << (((5 as i32)) as u32))))) | (((rate) as i32)))) as u32);
    } else {
        set_value = ((((((((((preamble) as i32)) << (((6 as i32)) as u32))) | (((((nss) as i32)) << (((4 as i32)) as u32))))) | (((rate) as i32)))) as u32);
    }
    return set_value;
}

// source line 8707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ap_oper_ch_width(mut vdev: *mut wlan_objmgr_vdev, mut ch_width: u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ap_oper_ch_width\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    ((*(mlme_priv)).mlme_ap).oper_ch_width = ch_width;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"SAP oper ch_width: %d, vdev %d\0".as_ptr()) as *const u8), ((*(mlme_priv)).mlme_ap).oper_ch_width, ((wlan_vdev_get_id(vdev)) as i32));
    return (0 as u32);
}

// source line 8728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ap_oper_ch_width(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_ap_oper_ch_width\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((8 as i32)) as u32);
    }
    return ((*(mlme_priv)).mlme_ap).oper_ch_width;
}

// source line 8742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_ap_nss(mut vdev: *mut wlan_objmgr_vdev, mut ap_nss: u8) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_ap_nss\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).ap_nss = ap_nss;
}

// source line 8755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_ap_nss(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_ap_nss\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (*(mlme_priv)).ap_nss;
}

// source line 8769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_send_csa_event_status_ind(mut vdev: *mut wlan_objmgr_vdev, mut csa_status: u8) -> u32 {
    return wlan_mlme_send_csa_event_status_ind_cmd(vdev, csa_status);
}

// source line 8777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_bw_no_punct(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut bss_chan: *mut wlan_channel, mut new_ch_width: *mut u32) -> u32 {
    let mut new_punct_bitmap: u16 = 0 as u16;
    let mut ch_width: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut mode: u32 = 0 as u32;
    '__lbl_err: {
        new_punct_bitmap = (0 as u16);
        status = (((16 as i32)) as u32);
        if (!(wlan_mlme_get_eht_disable_punct_in_us_lpi(psoc))) {
            return status;
        }
        wlan_reg_read_current_country(psoc, (((&raw mut (country))) as *mut u8));
        if (((((((((!(wlan_reg_is_6ghz_chan_freq((*(bss_chan)).ch_freq)))) || ((!(((*(bss_chan)).puncture_bitmap) != 0))))) || ((qdf_mem_cmp((((((&raw mut (country))) as *mut u8)) as *const core::ffi::c_void), ((b"US\0".as_ptr()) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0))) || (((mlme_get_best_6g_power_type(vdev)) != ((0 as u32)))))) || ((!(({ let mut mode: u32 = (*(bss_chan)).ch_phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0)))) {
            break '__lbl_err;
        }
        ch_width = (*(bss_chan)).ch_width;
        '__kf_loop_1: while ((ch_width) != ((((8 as i32)) as u32))) {
            status = wlan_reg_extract_puncture_by_bw((*(bss_chan)).ch_width, (*(bss_chan)).puncture_bitmap, (((*(bss_chan)).ch_freq) as u32), (*(bss_chan)).ch_cfreq2, ch_width, (((&raw mut (new_punct_bitmap))) as *mut u16));
            if (((((0 as u32)) == (status))) && ((((new_punct_bitmap) as i32)) != 0)) {
                ch_width = wlan_get_next_lower_bandwidth(ch_width);
            } else {
                break '__kf_loop_1;
            }
        }
        if ((ch_width) == ((*(bss_chan)).ch_width)) {
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"freq %d ccfs2 %d punct 0x%x BW old %d, new %d\0".as_ptr()) as *const u8), (((*(bss_chan)).ch_freq) as i32), (*(bss_chan)).ch_cfreq2, (((*(bss_chan)).puncture_bitmap) as i32), (*(bss_chan)).ch_width, ch_width);
        (*(new_ch_width)) = ch_width;
        (*(bss_chan)).puncture_bitmap = (0 as u16);
    } // label: err
    return status;
    0 as u32
}

// source line 8828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_bw_no_punct(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut new_ch_width: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_rel_pdev: {
        '__lbl_rel_vdev: {
            status = (((16 as i32)) as u32);
            if (!(wlan_mlme_get_eht_disable_punct_in_us_lpi(psoc))) {
                return status;
            }
            pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((2 as i32)) as u32));
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((52 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_bw_no_punct\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((2 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV not found for vdev id : %d\0".as_ptr()) as *const u8), ((b"wlan_mlme_update_bw_no_punct\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_rel_pdev;
            }
            status = wlan_mlme_get_bw_no_punct(psoc, vdev, wlan_vdev_mlme_get_des_chan(vdev), (((&raw mut (new_ch_width))) as *mut u32));
            if (((0 as u32)) != (status)) {
                break '__lbl_rel_vdev;
            }
            status = wlan_mlme_send_ch_width_update_with_notify(psoc, vdev, vdev_id, new_ch_width);
        } // label: rel_vdev
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    } // label: rel_pdev
    wlan_objmgr_pdev_release_ref(pdev, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 8872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_hs_20_btm_offload_disabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_is_hs_20_btm_offload_disabled\0".as_ptr()) as *const u8), (((8877 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).hs20_btm_offload_disable;
    return (0 as u32);
}

// source line 8889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_reduce_pwr_scan_mode(mut psoc: *mut wlan_objmgr_psoc, mut scan_mode: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_reduce_pwr_scan_mode\0".as_ptr()) as *const u8), (((8894 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(scan_mode)) = ((1 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(scan_mode)) = ((*(mlme_obj)).cfg).reduce_pwr_scan_mode;
    return (0 as u32);
}

// source line 8905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_sap_suspend_supported(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return tgt_sap_is_suspend_supported(vdev);
}

// source line 8911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_suspend_resume(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut vdev_suspend_param) -> u32 {
    let mut param: vdev_suspend_params = { let mut __init: vdev_suspend_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    (param).vdev_id = (((*(params)).vdev_id) as u32);
    (param).suspend = (((*(params)).suspend) as u32);
    qdf_mem_copy((((((&raw mut (param).mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(params)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return tgt_sap_suspend_param_send(psoc, (((&raw mut (param))) as *mut vdev_suspend_params));
}

// source line 8922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_keepalive_period(mut vdev: *mut wlan_objmgr_vdev, mut keep_alive_period: u16) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_set_keepalive_period\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).keep_alive_period = keep_alive_period;
}

// source line 8936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_keepalive_period(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_get_keepalive_period\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return (*(mlme_priv)).keep_alive_period;
}

// source line 8949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_reset_sta_keepalive_period(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_reset_sta_keepalive_period\0".as_ptr()) as *const u8), (((8955 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlem object\0".as_ptr()) as *const u8), ((b"wlan_mlme_reset_sta_keepalive_period\0".as_ptr()) as *const u8));
        return;
    }
    (((*(mlme_obj)).cfg).sta).sta_keep_alive_period = (((30 as i32)) as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlme_reset_sta_keepalive_period\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlme_priv)).keep_alive_period = (((30 as i32)) as u16);
}

// source line 8973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sta_keep_alive_period(mut psoc: *mut wlan_objmgr_psoc, mut keep_alive_period: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sta_keep_alive_period\0".as_ptr()) as *const u8), (((8978 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(keep_alive_period)) = (((30 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(keep_alive_period)) = (((*(mlme_obj)).cfg).sta).sta_keep_alive_period;
    return (0 as u32);
}

// source line 8990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_24_chan_bonding_mode(mut psoc: *mut wlan_objmgr_psoc, mut chan_bonding: *mut i32) {
    (*(chan_bonding)) = (((*(cfg_psoc_get_values(psoc))).__CFG_CHANNEL_BONDING_MODE_24GHZ_internal) as i32);
}

// source line 8997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_sap_dfs_puncture(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_sap_dfs_puncture\0".as_ptr()) as *const u8), (((9001 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).dfs_cfg).enable_sap_dfs_puncture;
}

// source line 9009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_sap_dfs_puncture(mut psoc: *mut wlan_objmgr_psoc, mut enable_sap_dfs_puncture: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_sap_dfs_puncture\0".as_ptr()) as *const u8), (((9014 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).dfs_cfg).enable_sap_dfs_puncture = enable_sap_dfs_puncture;
    return (0 as u32);
}

// source line 9024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_p2p_device_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> u32 {
    return mlme_set_p2p_device_mac_addr(vdev, mac_addr);
}

// source line 9031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_p2p_device_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> u32 {
    return mlme_get_p2p_device_mac_addr(vdev, mac_addr);
}

// source line 9038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_clear_peer_private_object_data(mut peer: *mut wlan_objmgr_peer) -> u32 {
    return mlme_clear_peer_private_object_data(peer);
}

// source line 9044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_beacon_interval(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut bcn_interval: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    wlan_util_vdev_mlme_get_param(vdev_mlme, (((3 as i32)) as u32), (((&raw mut (bcn_interval))) as *mut u32));
    return bcn_interval;
}

// source line 9058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_p2p_go_cancel_one_shot_noa(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_p2p_go_cancel_one_shot_noa\0".as_ptr()) as *const u8), (((9062 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).p2p).p2p_go_cancel_one_shot_noa;
}

// source line 9069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_p2p_go_cancel_one_shot_noa(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_p2p_go_cancel_one_shot_noa\0".as_ptr()) as *const u8), (((9074 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).p2p).p2p_go_cancel_one_shot_noa = value;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set P2P GO cancel one-shot NoA: %d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

// source line 9084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_get_p2p_gc_keep_awake_during_noa(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_get_p2p_gc_keep_awake_during_noa\0".as_ptr()) as *const u8), (((9088 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).p2p).p2p_gc_keep_awake_during_noa;
}

// source line 9095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_set_p2p_gc_keep_awake_during_noa(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_mlme_set_p2p_gc_keep_awake_during_noa\0".as_ptr()) as *const u8), (((9100 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).p2p).p2p_gc_keep_awake_during_noa = value;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set P2P GC keep-awake during NoA: %d\0".as_ptr()) as *const u8), ((value) as i32));
    return (0 as u32);
}

