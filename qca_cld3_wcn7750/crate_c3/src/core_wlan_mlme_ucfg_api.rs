// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlme_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/src/wlan_mlme_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_global_init() -> u32 {
    mlme_register_mlme_ext_ops();
    return (0 as u32);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_global_deinit() -> u32 {
    return (0 as u32);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_init() -> u32 {
    let mut status: u32 = wlan_objmgr_register_peer_create_handler((0 as u32), Some(mlme_peer_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer create register notification failed\0".as_ptr()) as *const u8), ((b"ucfg_mlme_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_register_peer_destroy_handler((0 as u32), Some(mlme_peer_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer destroy register notification failed\0".as_ptr()) as *const u8), ((b"ucfg_mlme_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_register_mlo_ext_ops();
    return status;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    mlme_unregister_mlo_ext_ops();
    status = wlan_objmgr_unregister_peer_destroy_handler((0 as u32), Some(mlme_peer_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister peer destroy handle\0".as_ptr()) as *const u8), ((b"ucfg_mlme_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_peer_create_handler((0 as u32), Some(mlme_peer_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister peer create handle\0".as_ptr()) as *const u8), ((b"ucfg_mlme_deinit\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = mlme_cfg_on_psoc_enable(psoc);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize MLME CFG\0".as_ptr()) as *const u8), ((b"ucfg_mlme_psoc_open\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_psoc_close(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_mlme_psoc_flush_peer_trans_history(psoc);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_mlme: *mut pdev_mlme_obj = wlan_pdev_mlme_get_cmpt_obj(pdev);
    if (!(!(pdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV MLME is NULL\0".as_ptr()) as *const u8), ((b"ucfg_mlme_pdev_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pdev_mlme)).mlme_register_ops = Some(mlme_register_vdev_mgr_ops);
    return (0 as u32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_ml_link_control_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut value: u8) {
    wlan_mlme_set_ml_link_control_mode(psoc, vdev_id, value);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_bt_profile_con(mut psoc: *mut wlan_objmgr_psoc, mut bt_profile_con: bool) {
    wlan_mlme_set_bt_profile_con(psoc, bt_profile_con);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_ml_link_control_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u8 {
    return wlan_mlme_get_ml_link_control_mode(psoc, vdev_id);
}

// source line 172
unsafe extern "C" fn ucfg_mlme_convert_power_cfg_chan_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut max_length: u32, mut length: u64, mut power_chan_data: *mut u8, mut power_freq_data: *mut u8) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut rem_length: u32 = ((length) as u32);
    let mut copied_length: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut pwr_cfg_data: *mut pwr_channel_info = ((__qdf_mem_malloc(((max_length) as u64), ((b"ucfg_mlme_convert_power_cfg_chan_to_freq\0".as_ptr()) as *const u8), (((182 as i32)) as u32))) as *mut pwr_channel_info);
    if (!(!(pwr_cfg_data).is_null())) {
        return (0 as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"max_length %d length %zu\0".as_ptr()) as *const u8), max_length, length);
    '__kf_loop_1: while ((((rem_length) >= ((((3 as i32)) as u32)))) && (((((copied_length) as u64)) <= (((((max_length) as u64)).wrapping_sub((8u64))))))) {
        ((*(pwr_cfg_data).wrapping_offset((i) as isize))).first_freq = wlan_reg_legacy_chan_to_freq(pdev, (*(power_chan_data).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)));
        ((*(pwr_cfg_data).wrapping_offset((i) as isize))).num_chan = (*(power_chan_data).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize));
        ((*(pwr_cfg_data).wrapping_offset((i) as isize))).max_tx_pwr = (((*(power_chan_data).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize))) as i8);
        { let __old = copied_length; let __nv = __old.wrapping_add((((8u64)) as u32)); copied_length = __nv; __nv };
        { let __old = rem_length; let __nv = __old.wrapping_sub((((3 as i32)) as u32)); rem_length = __nv; __nv };
        __qdf_trace_noop((((31 as i32)) as u32), ((b"First freq %d num channels %d max tx power %d\0".as_ptr()) as *const u8), ((*(pwr_cfg_data).wrapping_offset((i) as isize))).first_freq, ((((*(pwr_cfg_data).wrapping_offset((i) as isize))).num_chan) as i32), ((((*(pwr_cfg_data).wrapping_offset((i) as isize))).max_tx_pwr) as i32));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    qdf_mem_zero(((power_freq_data) as *mut core::ffi::c_void), max_length);
    qdf_mem_copy(((power_freq_data) as *mut core::ffi::c_void), ((pwr_cfg_data) as *const core::ffi::c_void), copied_length);
    __qdf_mem_free(((pwr_cfg_data) as *mut core::ffi::c_void));
    return copied_length;
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_cfg_chan_to_freq(mut pdev: *mut wlan_objmgr_pdev) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut mlme_cfg: *mut wlan_mlme_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_cfg);
    let mut converted_data_len: u32 = (0 as u32);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_cfg_chan_to_freq\0".as_ptr()) as *const u8), (((216 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    mlme_cfg = (((&raw mut (*(mlme_obj)).cfg)) as *mut wlan_mlme_cfg);
    (((*(mlme_cfg)).power).max_tx_power_24).max_len = (((128 as i32)) as u64);
    converted_data_len = ucfg_mlme_convert_power_cfg_chan_to_freq(pdev, (((((*(mlme_cfg)).power).max_tx_power_24_chan).max_len) as u32), (((*(mlme_cfg)).power).max_tx_power_24_chan).len, (((&raw mut (((*(mlme_cfg)).power).max_tx_power_24_chan).data)) as *mut u8), (((&raw mut (((*(mlme_cfg)).power).max_tx_power_24).data)) as *mut u8));
    if (!((converted_data_len) != 0)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme cfg power 2_4 data chan number to freq failed\0".as_ptr()) as *const u8), ((b"ucfg_mlme_cfg_chan_to_freq\0".as_ptr()) as *const u8));
        return;
    }
    (((*(mlme_cfg)).power).max_tx_power_24).len = ((converted_data_len) as u64);
    (((*(mlme_cfg)).power).max_tx_power_5).max_len = (((256 as i32)) as u64);
    converted_data_len = ucfg_mlme_convert_power_cfg_chan_to_freq(pdev, (((((*(mlme_cfg)).power).max_tx_power_5_chan).max_len) as u32), (((*(mlme_cfg)).power).max_tx_power_5_chan).len, (((&raw mut (((*(mlme_cfg)).power).max_tx_power_5_chan).data)) as *mut u8), (((&raw mut (((*(mlme_cfg)).power).max_tx_power_5).data)) as *mut u8));
    if (!((converted_data_len) != 0)) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme cfg power 5 data chan number to freq failed\0".as_ptr()) as *const u8), ((b"ucfg_mlme_cfg_chan_to_freq\0".as_ptr()) as *const u8));
        return;
    }
    (((*(mlme_cfg)).power).max_tx_power_5).len = ((converted_data_len) as u64);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_sta_keep_alive_period(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    return wlan_mlme_get_sta_keep_alive_period(psoc, val);
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dfs_master_capability(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dfs_master_capability\0".as_ptr()) as *const u8), (((263 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).dfs_cfg).dfs_master_capable;
    return (0 as u32);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_vendor_set_disable_dfs_master_capability(mut psoc: *mut wlan_objmgr_psoc, mut disable: bool) -> u32 {
    return wlan_mlme_vendor_set_disable_dfs_master_capability(psoc, disable);
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_oem_6g_supported(mut psoc: *mut wlan_objmgr_psoc, mut oem_6g_disable: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_oem_6g_supported\0".as_ptr()) as *const u8), (((289 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(oem_6g_disable)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(oem_6g_disable)) = (((*(mlme_obj)).cfg).wifi_pos_cfg).oem_6g_support_disable;
    return (0 as u32);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_fine_time_meas_cap(mut psoc: *mut wlan_objmgr_psoc, mut fine_time_meas_cap: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_fine_time_meas_cap\0".as_ptr()) as *const u8), (((307 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(fine_time_meas_cap)) = (((781 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(fine_time_meas_cap)) = (((*(mlme_obj)).cfg).wifi_pos_cfg).fine_time_meas_cap;
    return (0 as u32);
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_fine_time_meas_cap(mut psoc: *mut wlan_objmgr_psoc, mut fine_time_meas_cap: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_fine_time_meas_cap\0".as_ptr()) as *const u8), (((325 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).wifi_pos_cfg).fine_time_meas_cap = fine_time_meas_cap;
    return (0 as u32);
}

// source line 335
unsafe extern "C" fn ucfg_mlme_set_vdev_traffic_type(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut set: bool, mut bit_mask: u8) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut prev_traffic_type: u8 = 0 as u8;
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((mode) != ((((1 as i32)) as u32)))) && (((mode) != ((((2 as i32)) as u32)))))) && (((mode) != ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev %d: not supported for opmode %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), mode);
        return (((11 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: bit_mask 0x%x, set %d, vdev mlme is null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_vdev_traffic_type\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((bit_mask) as i32), ((set) as i32));
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: bit_mask 0x%x, set %d, vmlme_priv is null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_vdev_traffic_type\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((bit_mask) as i32), ((set) as i32));
        return (((16 as i32)) as u32);
    }
    prev_traffic_type = (*(mlme_priv)).vdev_traffic_type;
    if set {
        { let __lp = ((&raw mut (*(mlme_priv)).vdev_traffic_type)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((bit_mask) as i32)) as u8))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(mlme_priv)).vdev_traffic_type)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(((bit_mask) as i32)))) as u8))); *__lp = __nv; __nv };
    }
    if ((((prev_traffic_type) as i32)) == ((((*(mlme_priv)).vdev_traffic_type) as i32))) {
        __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev %d: No change in value 0x%x, set %d mask 0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(mlme_priv)).vdev_traffic_type) as i32), ((set) as i32), ((bit_mask) as i32));
        return (0 as u32);
    }
    __qdf_trace_noop((((31 as i32)) as u32), ((b"vdev %d: vdev_traffic_type 0x%x (set %d with bit_mask 0x%x)\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(mlme_priv)).vdev_traffic_type) as i32), ((set) as i32), ((bit_mask) as i32));
    (param).param_id = (((182 as i32)) as u32);
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_value = (((*(mlme_priv)).vdev_traffic_type) as u32);
    status = tgt_vdev_mgr_set_param_send(vdev_mlme, (((&raw mut (param))) as *mut vdev_set_params));
    policy_mgr_handle_ml_sta_link_on_traffic_type_change(psoc, vdev);
    return status;
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_connected_chan_stats_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return mlme_connected_chan_stats_request(psoc, vdev_id);
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_chwidth_with_notify_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((2048 as i32)) as u32))) != 0;
}

// source line 403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_update_bss_rate_flags(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_width: u32, mut eht_present: u8, mut he_present: u8, mut vht_present: u8, mut ht_present: u8) -> u32 {
    return wlan_mlme_update_bss_rate_flags(psoc, vdev_id, ch_width, eht_present, he_present, vht_present, ht_present);
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_send_ch_width_update_with_notify(mut psoc: *mut wlan_objmgr_psoc, mut link_vdev: *mut wlan_objmgr_vdev, mut ch_width: u32, mut link_vdev_id: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    status = wlan_mlme_send_ch_width_update_with_notify(psoc, link_vdev, link_vdev_id, ch_width);
    return status;
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_vdev_wifi_std(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut wifi_std: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_vdev_wifi_std\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vmlme_priv is null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_vdev_wifi_std\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    (*(mlme_priv)).wifi_std = wifi_std;
    (*(mlme_priv)).is_user_std_set = ((1 as i32)) != 0;
    if ((wifi_std) < ((((4 as i32)) as u32))) {
        wlan_vdev_mlme_set_user_dis_eht_flag(vdev, ((1 as i32)) != 0);
    } else {
        wlan_vdev_mlme_set_user_dis_eht_flag(vdev, ((0 as i32)) != 0);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return (0 as u32);
}

// source line 467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_vdev_traffic_low_latency(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut set: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_vdev_traffic_low_latency\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    status = ucfg_mlme_set_vdev_traffic_type(psoc, vdev, set, (((1 as i32)) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_vdev_traffic_high_throughput(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut set: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_vdev_traffic_high_throughput\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    status = ucfg_mlme_set_vdev_traffic_type(psoc, vdev, set, (((2 as i32)) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dfs_disable_channel_switch(mut psoc: *mut wlan_objmgr_psoc, mut dfs_disable_channel_switch: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dfs_disable_channel_switch\0".as_ptr()) as *const u8), (((514 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(dfs_disable_channel_switch)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(dfs_disable_channel_switch)) = (((*(mlme_obj)).cfg).dfs_cfg).dfs_disable_channel_switch;
    return (0 as u32);
}

// source line 528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_dfs_disable_channel_switch(mut psoc: *mut wlan_objmgr_psoc, mut dfs_disable_channel_switch: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_dfs_disable_channel_switch\0".as_ptr()) as *const u8), (((533 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).dfs_cfg).dfs_disable_channel_switch = dfs_disable_channel_switch;
    return (0 as u32);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dfs_ignore_cac(mut psoc: *mut wlan_objmgr_psoc, mut dfs_ignore_cac: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dfs_ignore_cac\0".as_ptr()) as *const u8), (((550 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(dfs_ignore_cac)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(dfs_ignore_cac)) = (((*(mlme_obj)).cfg).dfs_cfg).dfs_ignore_cac;
    return (0 as u32);
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_dfs_ignore_cac(mut psoc: *mut wlan_objmgr_psoc, mut dfs_ignore_cac: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_dfs_ignore_cac\0".as_ptr()) as *const u8), (((567 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).dfs_cfg).dfs_ignore_cac = dfs_ignore_cac;
    return (0 as u32);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_sap_tx_leakage_threshold(mut psoc: *mut wlan_objmgr_psoc, mut sap_tx_leakage_threshold: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_sap_tx_leakage_threshold\0".as_ptr()) as *const u8), (((582 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(sap_tx_leakage_threshold)) = (((310 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(sap_tx_leakage_threshold)) = (((*(mlme_obj)).cfg).dfs_cfg).sap_tx_leakage_threshold;
    return (0 as u32);
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_sap_tx_leakage_threshold(mut psoc: *mut wlan_objmgr_psoc, mut sap_tx_leakage_threshold: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_sap_tx_leakage_threshold\0".as_ptr()) as *const u8), (((601 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).dfs_cfg).sap_tx_leakage_threshold = sap_tx_leakage_threshold;
    return (0 as u32);
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dfs_pri_multiplier(mut psoc: *mut wlan_objmgr_psoc, mut dfs_pri_multiplier: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dfs_pri_multiplier\0".as_ptr()) as *const u8), (((617 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(dfs_pri_multiplier)) = (((2 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(dfs_pri_multiplier)) = (((*(mlme_obj)).cfg).dfs_cfg).dfs_pri_multiplier;
    return (0 as u32);
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_dfs_pri_multiplier(mut psoc: *mut wlan_objmgr_psoc, mut dfs_pri_multiplier: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_dfs_pri_multiplier\0".as_ptr()) as *const u8), (((636 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).dfs_cfg).dfs_pri_multiplier = dfs_pri_multiplier;
    return (0 as u32);
}

// source line 647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dfs_filter_offload(mut psoc: *mut wlan_objmgr_psoc, mut dfs_filter_offload: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dfs_filter_offload\0".as_ptr()) as *const u8), (((652 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(dfs_filter_offload)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(dfs_filter_offload)) = (((*(mlme_obj)).cfg).dfs_cfg).dfs_filter_offload;
    return (0 as u32);
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_dfs_filter_offload(mut psoc: *mut wlan_objmgr_psoc, mut dfs_filter_offload: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_dfs_filter_offload\0".as_ptr()) as *const u8), (((670 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).dfs_cfg).dfs_filter_offload = dfs_filter_offload;
    return (0 as u32);
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_pmkid_modes(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_pmkid_modes\0".as_ptr()) as *const u8), (((685 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((3 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).sta).pmkid_modes;
    return (0 as u32);
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_pmkid_modes(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_pmkid_modes\0".as_ptr()) as *const u8), (((702 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).sta).pmkid_modes = val;
    return (0 as u32);
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dot11p_mode(mut psoc: *mut wlan_objmgr_psoc, mut out_mode: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dot11p_mode\0".as_ptr()) as *const u8), (((717 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(out_mode)) = (0 as u32);
        return (((4 as i32)) as u32);
    }
    (*(out_mode)) = (((*(mlme_obj)).cfg).sta).dot11p_mode;
    return (0 as u32);
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_go_cts2self_for_sta(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_go_cts2self_for_sta\0".as_ptr()) as *const u8), (((734 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).sta).enable_go_cts2self_for_sta;
    return (0 as u32);
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_qcn_ie_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_qcn_ie_support\0".as_ptr()) as *const u8), (((751 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).sta).qcn_ie_support;
    return (0 as u32);
}

// source line 763
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_tgt_gtx_usr_cfg(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_tgt_gtx_usr_cfg\0".as_ptr()) as *const u8), (((768 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((32 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).sta).tgt_gtx_usr_cfg;
    return (0 as u32);
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_override_ht20_40_24g(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_override_ht20_40_24g\0".as_ptr()) as *const u8), (((784 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).obss_ht40).is_override_ht20_40_24g;
    return (0 as u32);
}

// source line 796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_roam_disable_config(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_roam_disable_config\0".as_ptr()) as *const u8), (((801 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (0 as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).sta_roam_disable;
    return (0 as u32);
}

// source line 813
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_roaming_offload(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_mlme_get_roaming_offload(psoc, val);
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_roaming_offload(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_roaming_offload\0".as_ptr()) as *const u8), (((825 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).lfr3_roaming_offload = val;
    return (0 as u32);
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_mawc_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_mawc_enabled\0".as_ptr()) as *const u8), (((840 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mawc_enabled;
    return (0 as u32);
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_mawc_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_mawc_enabled\0".as_ptr()) as *const u8), (((855 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).mawc_enabled = val;
    return (0 as u32);
}

// source line 865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_fast_transition_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_fast_transition_enabled\0".as_ptr()) as *const u8), (((870 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).fast_transition_enabled;
    return (0 as u32);
}

// source line 882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_fast_transition_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_fast_transition_enabled\0".as_ptr()) as *const u8), (((887 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).fast_transition_enabled = val;
    return (0 as u32);
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_tgt_adaptive_11r_cap(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_tgt_adaptive_11r_cap\0".as_ptr()) as *const u8), (((903 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).tgt_adaptive_11r_cap = val;
    return (0 as u32);
}

// source line 913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_adaptive11r_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_adaptive11r_enabled\0".as_ptr()) as *const u8), (((917 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).enable_adaptive_11r;
    return (0 as u32);
}

// source line 930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_roam_scan_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_roam_scan_offload_enabled\0".as_ptr()) as *const u8), (((935 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled;
    return (0 as u32);
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_roam_scan_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_roam_scan_offload_enabled\0".as_ptr()) as *const u8), (((952 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled = val;
    return (0 as u32);
}

// source line 962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_neighbor_scan_max_chan_time(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_neighbor_scan_max_chan_time\0".as_ptr()) as *const u8), (((967 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((40 as i32)) as u16);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).neighbor_scan_max_chan_time;
    return (0 as u32);
}

// source line 979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_neighbor_scan_min_chan_time(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_neighbor_scan_min_chan_time\0".as_ptr()) as *const u8), (((984 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((20 as i32)) as u16);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).neighbor_scan_min_chan_time;
    return (0 as u32);
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_delay_before_vdev_stop(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_delay_before_vdev_stop\0".as_ptr()) as *const u8), (((1001 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((20 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).delay_before_vdev_stop;
    return (0 as u32);
}

// source line 1013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_roam_bmiss_final_bcnt(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    return wlan_mlme_get_roam_bmiss_final_bcnt(psoc, val);
}

// source line 1020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_validate_roam_bmiss_final_bcnt(mut bmiss_final_bcnt: u32) -> bool {
    let mut is_valid: bool = ((1 as i32)) != 0;
    let mut min: u32 = 0 as u32;
    let mut max: u32 = 0 as u32;
    if (!(((((bmiss_final_bcnt) >= ((((5 as i32)) as u32)))) && (((bmiss_final_bcnt) <= ((((100 as i32)) as u32))))))) {
        min = (((5 as i32)) as u32);
        max = (((100 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bmiss final bcnt %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"ucfg_mlme_validate_roam_bmiss_final_bcnt\0".as_ptr()) as *const u8), bmiss_final_bcnt, min, max);
        is_valid = ((0 as i32)) != 0;
    }
    return is_valid;
}

// source line 1038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dual_sta_roaming_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_get_dual_sta_roaming_enabled(psoc);
}

// source line 1044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_roam_bmiss_first_bcnt(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    return wlan_mlme_get_roam_bmiss_first_bcnt(psoc, val);
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_lfr_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_lfr_enabled\0".as_ptr()) as *const u8), (((1055 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).lfr_enabled;
    return (0 as u32);
}

// source line 1067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_lfr_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_lfr_enabled\0".as_ptr()) as *const u8), (((1071 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).lfr_enabled = val;
    return (0 as u32);
}

// source line 1081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_roam_prefer_5ghz(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_roam_prefer_5ghz\0".as_ptr()) as *const u8), (((1085 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_prefer_5ghz;
    return (0 as u32);
}

// source line 1096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_roam_intra_band(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_roam_intra_band\0".as_ptr()) as *const u8), (((1100 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).roam_intra_band;
}

// source line 1108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_roam_intra_band(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_roam_intra_band\0".as_ptr()) as *const u8), (((1112 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).roam_intra_band = val;
    return (0 as u32);
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_home_away_time(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_home_away_time\0".as_ptr()) as *const u8), (((1126 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (0 as u16);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).roam_scan_home_away_time;
    return (0 as u32);
}

// source line 1138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_fast_roam_in_concurrency_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_fast_roam_in_concurrency_enabled\0".as_ptr()) as *const u8), (((1143 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).enable_fast_roam_in_concurrency = val;
    return (0 as u32);
}

// source line 1153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_wlm_multi_client_ll_caps(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_get_wlm_multi_client_ll_caps(psoc);
}

// source line 1159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_cfg_get_multi_client_ll_ini_support(mut psoc: *mut wlan_objmgr_psoc, mut multi_client_ll_support: *mut bool) -> u32 {
    return mlme_get_cfg_multi_client_ll_ini_support(psoc, multi_client_ll_support);
}

// source line 1168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_vendor_handoff_control_caps(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_get_vendor_handoff_control_caps(psoc);
}

// source line 1176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_ese_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_ese_enabled\0".as_ptr()) as *const u8), (((1180 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).ese_enabled;
    return (0 as u32);
}

// source line 1193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_supported_mcs_set(mut psoc: *mut wlan_objmgr_psoc, mut buf: *mut u8, mut len: *mut u64) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_supported_mcs_set\0".as_ptr()) as *const u8), (((1198 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    return wlan_mlme_get_cfg_str(buf, (((&raw mut (((*(mlme_obj)).cfg).rates).supported_mcs_set)) as *mut mlme_cfg_str), len);
}

// source line 1208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_supported_mcs_set(mut psoc: *mut wlan_objmgr_psoc, mut buf: *mut u8, mut len: u64) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_supported_mcs_set\0".as_ptr()) as *const u8), (((1213 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    return wlan_mlme_set_cfg_str(buf, (((&raw mut (((*(mlme_obj)).cfg).rates).supported_mcs_set)) as *mut mlme_cfg_str), len);
}

// source line 1223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_current_mcs_set(mut psoc: *mut wlan_objmgr_psoc, mut buf: *mut u8, mut len: *mut u64) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_current_mcs_set\0".as_ptr()) as *const u8), (((1228 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    return wlan_mlme_get_cfg_str(buf, (((&raw mut (((*(mlme_obj)).cfg).rates).current_mcs_set)) as *mut mlme_cfg_str), len);
}

// source line 1238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_wmi_wq_watchdog_timeout(mut psoc: *mut wlan_objmgr_psoc, mut wmi_wq_watchdog_timeout: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_wmi_wq_watchdog_timeout\0".as_ptr()) as *const u8), (((1243 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(wmi_wq_watchdog_timeout)) = (((20 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(wmi_wq_watchdog_timeout)) = (((*(mlme_obj)).cfg).timeouts).wmi_wq_watchdog_timeout;
    return (0 as u32);
}

// source line 1256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_wmi_wq_watchdog_timeout(mut psoc: *mut wlan_objmgr_psoc, mut wmi_wq_watchdog_timeout: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_wmi_wq_watchdog_timeout\0".as_ptr()) as *const u8), (((1261 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(((((wmi_wq_watchdog_timeout) >= ((0 as u32)))) && (((wmi_wq_watchdog_timeout) <= ((((30 as i32)) as u32))))))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi watchdog bite timeout is invalid %d\0".as_ptr()) as *const u8), ((b"ucfg_mlme_set_wmi_wq_watchdog_timeout\0".as_ptr()) as *const u8), wmi_wq_watchdog_timeout);
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).timeouts).wmi_wq_watchdog_timeout = wmi_wq_watchdog_timeout;
    return (0 as u32);
}

// source line 1278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_stats_get_periodic_display_time(mut psoc: *mut wlan_objmgr_psoc, mut periodic_display_time: *mut u32) -> u32 {
    return wlan_mlme_stats_get_periodic_display_time(psoc, periodic_display_time);
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_stats_get_cfg_values(mut psoc: *mut wlan_objmgr_psoc, mut link_speed_rssi_high: *mut i32, mut link_speed_rssi_mid: *mut i32, mut link_speed_rssi_low: *mut i32, mut link_speed_rssi_report: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_stats_get_cfg_values\0".as_ptr()) as *const u8), (((1294 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(link_speed_rssi_high)) = ((55 as i32)).wrapping_neg();
        (*(link_speed_rssi_mid)) = ((65 as i32)).wrapping_neg();
        (*(link_speed_rssi_low)) = ((80 as i32)).wrapping_neg();
        (*(link_speed_rssi_report)) = (0 as u32);
        return (((4 as i32)) as u32);
    }
    (*(link_speed_rssi_high)) = (((*(mlme_obj)).cfg).stats).stats_link_speed_rssi_high;
    (*(link_speed_rssi_mid)) = (((*(mlme_obj)).cfg).stats).stats_link_speed_rssi_med;
    (*(link_speed_rssi_low)) = (((*(mlme_obj)).cfg).stats).stats_link_speed_rssi_low;
    (*(link_speed_rssi_report)) = (((*(mlme_obj)).cfg).stats).stats_report_max_link_speed_rssi;
    return (0 as u32);
}

// source line 1319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_stats_is_link_speed_report_actual(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut report_link_speed: i32 = (0 as i32);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_stats_is_link_speed_report_actual\0".as_ptr()) as *const u8), (((1324 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        report_link_speed = (0 as i32);
    } else {
        report_link_speed = (((((*(mlme_obj)).cfg).stats).stats_report_max_link_speed_rssi) as i32);
    }
    return ((report_link_speed) == ((0 as i32)));
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_stats_is_link_speed_report_max(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut report_link_speed: i32 = (0 as i32);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_stats_is_link_speed_report_max\0".as_ptr()) as *const u8), (((1339 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        report_link_speed = (0 as i32);
    } else {
        report_link_speed = (((((*(mlme_obj)).cfg).stats).stats_report_max_link_speed_rssi) as i32);
    }
    return ((report_link_speed) == ((1 as i32)));
}

// source line 1350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_stats_is_link_speed_report_max_scaled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut report_link_speed: i32 = (0 as i32);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_stats_is_link_speed_report_max_scaled\0".as_ptr()) as *const u8), (((1355 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        report_link_speed = (0 as i32);
    } else {
        report_link_speed = (((((*(mlme_obj)).cfg).stats).stats_report_max_link_speed_rssi) as i32);
    }
    return ((report_link_speed) == ((2 as i32)));
}

// source line 1366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_sta_keepalive_method(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_sta_keepalive_method\0".as_ptr()) as *const u8), (((1371 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).sta).sta_keepalive_method;
    return (0 as u32);
}

// source line 1380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_enable_deauth_to_disassoc_map(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_enable_deauth_to_disassoc_map\0".as_ptr()) as *const u8), (((1385 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).gen).enable_deauth_to_disassoc_map;
    return (0 as u32);
}

// source line 1395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_ap_random_bssid_enable(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_ap_random_bssid_enable\0".as_ptr()) as *const u8), (((1400 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).sap_cfg).ap_random_bssid_enable;
    return (0 as u32);
}

// source line 1409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_latency_enable(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_latency_enable\0".as_ptr()) as *const u8), (((1413 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_latency_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).wlm_config).latency_enable;
    return (0 as u32);
}

// source line 1424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_latency_level(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_latency_level\0".as_ptr()) as *const u8), (((1428 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_latency_level\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).wlm_config).latency_level;
    return (0 as u32);
}

// source line 1439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_latency_host_flags(mut psoc: *mut wlan_objmgr_psoc, mut latency_level: u8, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_latency_host_flags\0".as_ptr()) as *const u8), (((1444 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_latency_host_flags\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (*((((&raw mut (((*(mlme_obj)).cfg).wlm_config).latency_host_flags)) as *mut u32)).wrapping_offset((latency_level) as isize));
    return (0 as u32);
}

// source line 1456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_mws_coex_4g_quick_tdm(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_mws_coex_4g_quick_tdm\0".as_ptr()) as *const u8), (((1461 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (0 as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_mws_coex_4g_quick_tdm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).mwc).mws_coex_4g_quick_tdm;
    return (0 as u32);
}

// source line 1474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_mws_coex_5g_nr_pwr_limit(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_mws_coex_5g_nr_pwr_limit\0".as_ptr()) as *const u8), (((1479 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (0 as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_mws_coex_5g_nr_pwr_limit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).mwc).mws_coex_5g_nr_pwr_limit;
    return (0 as u32);
}

// source line 1492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_mws_coex_pcc_channel_avoid_delay(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_mws_coex_pcc_channel_avoid_delay\0".as_ptr()) as *const u8), (((1497 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((60 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_mws_coex_pcc_channel_avoid_delay\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).mwc).mws_coex_pcc_channel_avoid_delay;
    return (0 as u32);
}

// source line 1510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_mws_coex_scc_channel_avoid_delay(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_mws_coex_scc_channel_avoid_delay\0".as_ptr()) as *const u8), (((1515 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((120 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme obj null\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_mws_coex_scc_channel_avoid_delay\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).mwc).mws_coex_scc_channel_avoid_delay;
    return (0 as u32);
}

// source line 1529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_etsi_srd_chan_in_master_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_etsi_srd_chan_in_master_mode\0".as_ptr()) as *const u8), (((1534 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((6 as i32)) as u8);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_etsi_srd_chan_in_master_mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).etsi_srd_chan_in_master_mode;
    return (0 as u32);
}

// source line 1547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_5dot9_ghz_chan_in_master_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_5dot9_ghz_chan_in_master_mode\0".as_ptr()) as *const u8), (((1552 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_5dot9_ghz_chan_in_master_mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).fcc_5dot9_ghz_chan_in_master_mode;
    return (0 as u32);
}

// source line 1565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_srd_master_mode_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_opmode: u32, mut value: *mut bool) -> u32 {
    return wlan_mlme_get_srd_master_mode_for_vdev(psoc, vdev_opmode, value);
}

// source line 1574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_acs_avoid_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut freq_list: *mut u16, mut freq_list_num: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut avoid_acs_freq_list_num: u64 = 0 as u64;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_acs_avoid_freq_list\0".as_ptr()) as *const u8), (((1580 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_uint16_array_parse(((b"\0".as_ptr()) as *const u8), freq_list, (((100 as i32)) as u64), (((&raw mut (avoid_acs_freq_list_num))) as *mut u64));
        (*(freq_list_num)) = ((avoid_acs_freq_list_num) as u8);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_acs_avoid_freq_list\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(freq_list_num)) = (((*(mlme_obj)).cfg).reg).avoid_acs_freq_list_num;
    qdf_mem_copy(((freq_list) as *mut core::ffi::c_void), (((((&raw mut (((*(mlme_obj)).cfg).reg).avoid_acs_freq_list)) as *mut u16)) as *const core::ffi::c_void), (((((((*(freq_list_num))) as u64)).wrapping_mul((2u64)))) as u32));
    return (0 as u32);
}

// source line 1601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_11d_in_world_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_11d_in_world_mode\0".as_ptr()) as *const u8), (((1606 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_11d_in_world_mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).enable_11d_in_world_mode;
    return (0 as u32);
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_restart_beaconing_on_ch_avoid(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_restart_beaconing_on_ch_avoid\0".as_ptr()) as *const u8), (((1624 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((1 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_restart_beaconing_on_ch_avoid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).restart_beaconing_on_ch_avoid;
    return (0 as u32);
}

// source line 1637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_check_bit_in_rso_disabled_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reqs: u32) -> bool {
    let mut rso_disabled_bitmap: u8 = mlme_get_rso_disabled_bitmap(psoc, vdev_id);
    if (((((rso_disabled_bitmap) as u32)) & (reqs))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_indoor_channel_support(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_indoor_channel_support\0".as_ptr()) as *const u8), (((1656 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_indoor_channel_support\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).indoor_channel_support;
    return (0 as u32);
}

// source line 1669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_scan_11d_interval(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_scan_11d_interval\0".as_ptr()) as *const u8), (((1674 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((3600000 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_scan_11d_interval\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).scan_11d_interval;
    return (0 as u32);
}

// source line 1686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_nol_across_regdmn(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_nol_across_regdmn\0".as_ptr()) as *const u8), (((1690 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = ((1 as i32)) != 0;
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_nol_across_regdmn\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).reg).retain_nol_across_regdmn_update;
    return (0 as u32);
}

// source line 1703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_subnet_detection_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_is_subnet_detection_enabled\0".as_ptr()) as *const u8), (((1707 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).enable_lfr_subnet_detection;
    return (0 as u32);
}

// source line 1719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_current_tx_power_level(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_current_tx_power_level\0".as_ptr()) as *const u8), (((1724 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).power).current_tx_power_level = value;
    return (0 as u32);
}

// source line 1734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_current_tx_power_level(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_current_tx_power_level\0".as_ptr()) as *const u8), (((1739 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(value)) = (((27 as i32)) as u8);
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((*(mlme_obj)).cfg).power).current_tx_power_level;
    return (0 as u32);
}

// source line 1750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_mlme_get_reg_tpc_info(mut vdev: *mut wlan_objmgr_vdev, mut tpc_info: *mut reg_tpc_power_info) -> u32 {
    let mut mlme_obj: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_wlan_mlme_get_reg_tpc_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy(((tpc_info) as *mut core::ffi::c_void), (((((&raw mut (*(mlme_obj)).reg_tpc_obj)) as *mut reg_tpc_power_info)) as *const core::ffi::c_void), (((408u64)) as u32));
    return (0 as u32);
}

// source line 1769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_obss_detection_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_obss_detection_offload_enabled\0".as_ptr()) as *const u8), (((1774 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).obss_ht40).obss_detection_offload_enabled = (value) != 0;
    return (0 as u32);
}

// source line 1784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_bss_color_collision_det_sta(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_bss_color_collision_det_sta\0".as_ptr()) as *const u8), (((1789 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).obss_ht40).bss_color_collision_det_sta = value;
    return (0 as u32);
}

// source line 1799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_bss_color_collision_det_support(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_bss_color_collision_det_support\0".as_ptr()) as *const u8), (((1804 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).obss_ht40).bss_color_collision_det_tgt_support = val;
    return (0 as u32);
}

// source line 1814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_bss_color_collision_det_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_bss_color_collision_det_support\0".as_ptr()) as *const u8), (((1819 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).obss_ht40).bss_color_collision_det_tgt_support;
    return (0 as u32);
}

// source line 1829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_obss_color_collision_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_obss_color_collision_offload_enabled\0".as_ptr()) as *const u8), (((1834 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).obss_ht40).obss_color_collision_offload_enabled = (value) != 0;
    return (0 as u32);
}

// source line 1843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_restricted_80p80_bw_supp(mut psoc: *mut wlan_objmgr_psoc, mut restricted_80p80_supp: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_restricted_80p80_bw_supp\0".as_ptr()) as *const u8), (((1848 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).restricted_80p80_bw_supp = restricted_80p80_supp;
    return (0 as u32);
}

// source line 1858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_restricted_80p80_bw_supp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_restricted_80p80_bw_supp\0".as_ptr()) as *const u8), (((1862 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).restricted_80p80_bw_supp;
}

// source line 1871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_channel_bonding_24ghz(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_channel_bonding_24ghz\0".as_ptr()) as *const u8), (((1876 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (((1 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).feature_flags).channel_bonding_mode_24ghz;
    return (0 as u32);
}

// source line 1887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_channel_bonding_24ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_channel_bonding_24ghz\0".as_ptr()) as *const u8), (((1892 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).feature_flags).channel_bonding_mode_24ghz = value;
    return (0 as u32);
}

// source line 1902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_update_chan_width_allowed(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) -> u32 {
    return wlan_mlme_get_update_chan_width_allowed(psoc, value);
}

// source line 1909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_channel_bonding_5ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u32) -> u32 {
    return wlan_mlme_get_channel_bonding_5ghz(psoc, value);
}

// source line 1916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_channel_bonding_5ghz(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_channel_bonding_5ghz\0".as_ptr()) as *const u8), (((1921 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).feature_flags).channel_bonding_mode_5ghz = value;
    return (0 as u32);
}

// source line 1930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_validate_full_roam_scan_period(mut full_roam_scan_period: u32) -> bool {
    let mut is_valid: bool = ((1 as i32)) != 0;
    let mut min: u32 = 0 as u32;
    let mut max: u32 = 0 as u32;
    if (!(((((full_roam_scan_period) >= ((0 as u32)))) && (((full_roam_scan_period) <= ((((600 as i32)) as u32))))))) {
        min = (0 as u32);
        max = (((600 as i32)) as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Full roam scan period value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"ucfg_mlme_validate_full_roam_scan_period\0".as_ptr()) as *const u8), full_roam_scan_period, min, max);
        is_valid = ((0 as i32)) != 0;
    }
    return is_valid;
}

// source line 1947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_validate_scan_period(mut psoc: *mut wlan_objmgr_psoc, mut roam_scan_period: u32) -> bool {
    let mut is_valid: bool = ((1 as i32)) != 0;
    let mut val: bool = ((0 as i32)) != 0;
    if (!(((((roam_scan_period) >= ((0 as u32)))) && (((roam_scan_period) <= ((((60000 as i32)) as u32))))))) {
        ucfg_mlme_get_connection_roaming_ini_present(psoc, (((&raw mut (val))) as *mut bool));
        if val {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam scan period value %d msec is out of range (Min: %d msec Max: %d msec)\0".as_ptr()) as *const u8), ((b"ucfg_mlme_validate_scan_period\0".as_ptr()) as *const u8), roam_scan_period, (0 as i32), (20000 as i32));
        } else {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam scan period value %d msec is out of range (Min: %d msec Max: %d msec)\0".as_ptr()) as *const u8), ((b"ucfg_mlme_validate_scan_period\0".as_ptr()) as *const u8), roam_scan_period, (0 as i32), (60000 as i32));
        }
        is_valid = ((0 as i32)) != 0;
    }
    return is_valid;
}

// source line 1972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap(psoc);
}

// source line 1978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap(psoc);
}

// source line 1984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_coex_unsafe_chan_reg_disable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_coex_unsafe_chan_reg_disable\0".as_ptr()) as *const u8), (((1989 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_coex_unsafe_chan_reg_disable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).reg).coex_unsafe_chan_reg_disable;
}

// source line 1998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_is_chan_switch_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return mlme_is_chan_switch_in_progress(vdev);
}

// source line 2098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_vdev_phy_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut phymode: u32 = 0 as u32;
    '__lbl_done: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed for vdev_id: %d\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_vdev_phy_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (0 as u32);
        }
        mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(mlme_obj).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get mlme_obj vdev_id: %d\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_vdev_phy_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            phymode = (0 as u32);
            break '__lbl_done;
        }
        phymode = (((*(mlme_obj)).mgmt).generic).phy_mode;
    } // label: done
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return phymode;
    0 as u32
}

// source line 2126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_valid_channels(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut list_len: *mut u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut num_valid_chan: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_valid_channels\0".as_ptr()) as *const u8), (((2133 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(list_len)) = (0 as u32);
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_valid_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    num_valid_chan = (((*(mlme_obj)).cfg).reg).valid_channel_list_num;
    if ((num_valid_chan) > ((*(list_len)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: list len size %d less than expected %d\0".as_ptr()) as *const u8), ((b"ucfg_mlme_get_valid_channels\0".as_ptr()) as *const u8), (*(list_len)), num_valid_chan);
        num_valid_chan = (*(list_len));
    }
    (*(list_len)) = num_valid_chan;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(list_len))))) { break '__kf_loop_1; }
            (*(ch_freq_list).wrapping_offset((i) as isize)) = (*((((&raw mut (((*(mlme_obj)).cfg).reg).valid_channel_freq_list)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    return (0 as u32);
}

// source line 2154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_dfs_discard_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_dfs_discard_mode\0".as_ptr()) as *const u8), (((2159 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = (0 as u8);
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).dfs_cfg).dfs_discard_mode;
    return (0 as u32);
}

// source line 2171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_set_mrsno_support(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_set_mrsno_support\0".as_ptr()) as *const u8), (((2175 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).cfg).lfr).mrsno_support = val;
    return (0 as u32);
}

// source line 2185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mlme_get_mrsno_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_mlme_get_mrsno_support\0".as_ptr()) as *const u8), (((2189 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(mlme_obj)).cfg).lfr).mrsno_support;
    return (0 as u32);
}

