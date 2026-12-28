// ===========================================================================
// LAYER 1: Module Core Logic — nan_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/src/nan_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn nan_cfg_init(mut psoc: *mut wlan_objmgr_psoc, mut nan_obj: *mut nan_psoc_priv_obj) {
    nan_cfg_params::__bf_set_enable((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_ENABLE_internal) as u32));
    nan_cfg_params::__bf_set_support_mp0_discovery((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_SUPPORT_MP0_DISCOVERY_internal) as u32));
    ((*(nan_obj)).cfg_param).ndp_keep_alive_period = (((*(cfg_psoc_get_values(psoc))).__CFG_NDP_KEEP_ALIVE_PERIOD_internal) as u16);
    ((*(nan_obj)).cfg_param).max_ndp_sessions = (*(cfg_psoc_get_values(psoc))).__CFG_NDP_MAX_SESSIONS_internal;
    ((*(nan_obj)).cfg_param).max_ndi = (*(cfg_psoc_get_values(psoc))).__CFG_NDI_MAX_SUPPORT_internal;
    ((*(nan_obj)).cfg_param).nan_feature_config = (*(cfg_psoc_get_values(psoc))).__CFG_NAN_FEATURE_CONFIG_internal;
    nan_cfg_params::__bf_set_disable_6g_nan((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_6G_NAN_internal) as u32));
    nan_cfg_params::__bf_set_enable_nan_eht_cap((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_ENABLE_EHT_CAP_internal) as u32));
    nan_cfg_params::__bf_set_support_sta_sap_ndp((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_SAP_STA_NDP_CONCURRENCY_internal) as u32));
    nan_cfg_params::__bf_set_support_sta_p2p_ndp((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_STA_P2P_NDP_CONCURRENCY_internal) as u32));
    nan_cfg_params::__bf_set_prefer_nan_chan_for_p2p((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_PREFER_NAN_CHAN_FOR_P2P_internal) as u32));
    ((*(nan_obj)).cfg_param).nan_config = (*(cfg_psoc_get_values(psoc))).__CFG_NAN_CONFIG_internal;
}

// source line 87
unsafe extern "C" fn nan_cfg_dp_init(mut psoc: *mut wlan_objmgr_psoc, mut nan_obj: *mut nan_psoc_priv_obj) {
    nan_cfg_params::__bf_set_dp_enable((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_DATAPATH_ENABLE_internal) as u32));
    nan_cfg_params::__bf_set_ndi_mac_randomize((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_RANDOMIZE_NDI_MAC_internal) as u32));
    ((*(nan_obj)).cfg_param).ndp_inactivity_timeout = (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_NDP_INACTIVITY_TIMEOUT_internal) as u16);
    nan_cfg_params::__bf_set_nan_separate_iface_support((((&raw mut (*(nan_obj)).cfg_param)) as *mut nan_cfg_params), (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_SEPARATE_IFACE_SUPP_internal) as u32));
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_disable_6g_nan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_get_disable_6g_nan\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_disable_6g_nan((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_psoc_open\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    nan_cfg_init(psoc, nan_obj);
    nan_cfg_dp_init(psoc, nan_obj);
    return (0 as u32);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_psoc_close(mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ucfg_nan_set_ndi_state(mut vdev: *mut wlan_objmgr_vdev, mut state: i32, mut func: *const u8) -> u32 {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    let mut current_state: i32 = 0 as i32;
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"__ucfg_nan_set_ndi_state\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"__ucfg_nan_set_ndi_state\0".as_ptr()) as *const u8));
    current_state = (*(priv_obj)).state;
    (*(priv_obj)).state = state;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((83 as i32)) as u32), ((b"%s: ndi state: current: %u, new: %u\0".as_ptr()) as *const u8), func, current_state, state);
    return (0 as u32);
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_ndi_state(mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    return wlan_nan_get_ndi_state(vdev);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_active_peers(mut vdev: *mut wlan_objmgr_vdev, mut val: u32) -> u32 {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_active_peers\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_set_active_peers\0".as_ptr()) as *const u8));
    (*(priv_obj)).active_ndp_peers = val;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 194
unsafe extern "C" fn ucfg_nan_update_mc_list(mut vdev: *mut wlan_objmgr_vdev) {
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_update_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't get callback object\0".as_ptr()) as *const u8), ((b"ucfg_nan_update_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((cb_obj).set_mc_list).is_some())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_mc_list callback not registered\0".as_ptr()) as *const u8), ((b"ucfg_nan_update_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    (((cb_obj).set_mc_list).unwrap_unchecked())(vdev);
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_peer_mc_list(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac_addr: qdf_mac_addr) {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    let mut max_ndp_sessions: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut i: i32 = 0 as i32;
    let mut list_idx: i32 = (0 as i32);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_peer_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_peer_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    cfg_nan_get_ndp_max_sessions(psoc, (((&raw mut (max_ndp_sessions))) as *mut u32));
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_set_peer_mc_list\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (max_ndp_sessions))) { break '__kf_loop_1; }
            if qdf_is_macaddr_zero((((((((((&raw mut (*(priv_obj)).peer_mc_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                list_idx = i;
                break '__kf_loop_1;
            }
        }
    }
    if ((((list_idx) as u32)) == (max_ndp_sessions)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer multicast address list is full\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_peer_mc_list\0".as_ptr()) as *const u8));
        qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    }
    (*((((&raw mut (peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((51 as i32)) as u8);
    (*((((&raw mut (peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((51 as i32)) as u8);
    (*((((&raw mut (peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((255 as i32)) as u8);
    (*((((&raw mut (*(priv_obj)).peer_mc_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((list_idx) as isize)) = peer_mac_addr;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    ucfg_nan_update_mc_list(vdev);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_peer_mc_list(mut vdev: *mut wlan_objmgr_vdev, mut peer_mc_addr_list: *mut *mut qdf_mac_addr) {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_peer_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    (*(peer_mc_addr_list)) = (((&raw mut (*(priv_obj)).peer_mc_addr_list)) as *mut qdf_mac_addr);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_clear_peer_mc_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut peer_mac_addr: *mut qdf_mac_addr) {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    let mut i: i32 = 0 as i32;
    let mut max_ndp_sessions: u32 = (0 as u32);
    let mut derived_peer_mc_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_clear_peer_mc_list\0".as_ptr()) as *const u8));
        return;
    }
    derived_peer_mc_addr = (*(peer_mac_addr));
    (*((((&raw mut (derived_peer_mc_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((51 as i32)) as u8);
    (*((((&raw mut (derived_peer_mc_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((51 as i32)) as u8);
    (*((((&raw mut (derived_peer_mc_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((255 as i32)) as u8);
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_clear_peer_mc_list\0".as_ptr()) as *const u8));
    cfg_nan_get_ndp_max_sessions(psoc, (((&raw mut (max_ndp_sessions))) as *mut u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (max_ndp_sessions))) { break '__kf_loop_1; }
            if qdf_is_macaddr_equal((((((((((&raw mut (*(priv_obj)).peer_mc_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (derived_peer_mc_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                qdf_zero_macaddr((((((((&raw mut (*(priv_obj)).peer_mc_addr_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr));
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    ucfg_nan_update_mc_list(vdev);
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_active_peers(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut val: u32 = 0 as u32;
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_active_peers\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_get_active_peers\0".as_ptr()) as *const u8));
    val = (*(priv_obj)).active_ndp_peers;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return val;
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_ndp_create_transaction_id(mut vdev: *mut wlan_objmgr_vdev, mut val: u16) -> u32 {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_ndp_create_transaction_id\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_set_ndp_create_transaction_id\0".as_ptr()) as *const u8));
    (*(priv_obj)).ndp_create_transaction_id = val;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_ndp_create_transaction_id(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut val: u16 = 0 as u16;
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_ndp_create_transaction_id\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_get_ndp_create_transaction_id\0".as_ptr()) as *const u8));
    val = (*(priv_obj)).ndp_create_transaction_id;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return val;
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_ndp_delete_transaction_id(mut vdev: *mut wlan_objmgr_vdev, mut val: u16) -> u32 {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_ndp_delete_transaction_id\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_set_ndp_delete_transaction_id\0".as_ptr()) as *const u8));
    (*(priv_obj)).ndp_delete_transaction_id = val;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_ndp_delete_transaction_id(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut val: u16 = 0 as u16;
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_ndp_delete_transaction_id\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_get_ndp_delete_transaction_id\0".as_ptr()) as *const u8));
    val = (*(priv_obj)).ndp_delete_transaction_id;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return val;
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_ndi_delete_rsp_reason(mut vdev: *mut wlan_objmgr_vdev, mut val: u32) -> u32 {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_ndi_delete_rsp_reason\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_set_ndi_delete_rsp_reason\0".as_ptr()) as *const u8));
    (*(priv_obj)).ndi_delete_rsp_reason = val;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_ndi_delete_rsp_reason(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut val: u32 = 0 as u32;
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_ndi_delete_rsp_reason\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_get_ndi_delete_rsp_reason\0".as_ptr()) as *const u8));
    val = (*(priv_obj)).ndi_delete_rsp_reason;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return val;
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_ndi_delete_rsp_status(mut vdev: *mut wlan_objmgr_vdev, mut val: u32) -> u32 {
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_ndi_delete_rsp_status\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_set_ndi_delete_rsp_status\0".as_ptr()) as *const u8));
    (*(priv_obj)).ndi_delete_rsp_status = val;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_ndi_delete_rsp_status(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut val: u32 = 0 as u32;
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_ndi_delete_rsp_status\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_get_ndi_delete_rsp_status\0".as_ptr()) as *const u8));
    val = (*(priv_obj)).ndi_delete_rsp_status;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return val;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut nan_callbacks) -> u32 {
    let mut psoc_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_get_callbacks\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_get_callbacks\0".as_ptr()) as *const u8));
    qdf_mem_copy(((cb_obj) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_obj)).cb_obj)) as *mut nan_callbacks)) as *const core::ffi::c_void), (((184u64)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(psoc_obj)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 481
unsafe extern "C" fn ucfg_nan_sch_msg_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        return (((29 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        4 => '__kf_sw_1: {
            vdev = (*((((*(msg)).bodyptr) as *mut nan_datapath_initiator_req))).vdev;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            vdev = (*((((*(msg)).bodyptr) as *mut nan_datapath_responder_req))).vdev;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            vdev = (*((((*(msg)).bodyptr) as *mut nan_datapath_end_req))).vdev;
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            vdev = (*((((*(msg)).bodyptr) as *mut nan_datapath_end_all_ndps))).vdev;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NAN msg type during sch flush\0".as_ptr()) as *const u8), ((b"ucfg_nan_sch_msg_flush_cb\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
        __qdf_mem_free((*(msg)).bodyptr);
    }
    return (0 as u32);
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_req_processor(mut vdev: *mut wlan_objmgr_vdev, mut in_req: *mut core::ffi::c_void, mut req_type: u32) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut err: i32 = 0 as i32;
    let mut psoc_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((4000 as i32)) as u32);
__init } };
    '__lbl_fail: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        if (!(!(in_req).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: req is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        match ((req_type) as i128) {
            4 => '__kf_sw_1: {
                len = (((952u64)) as u32);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                len = (((944u64)) as u32);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                len = (((1040u64)) as u32);
                psoc_obj = nan_get_psoc_priv_obj(wlan_vdev_get_psoc(vdev));
                if (!(!(psoc_obj).is_null())) {
                    qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
                if (!(!(request).is_null())) {
                    qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8));
                    return (((2 as i32)) as u32);
                }
                (*(psoc_obj)).ndp_request_ctx = osif_request_cookie(request);
                break '__kf_sw_1;
            },
            16 => '__kf_sw_1: {
                len = (((8u64)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: in correct message req type: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8), req_type);
                return (((4 as i32)) as u32);
            },
        }
        (msg).bodyptr = __qdf_mem_malloc(((len) as u64), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8), (((564 as i32)) as u32));
        if (!(!((msg).bodyptr).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_fail;
        }
        qdf_mem_copy((msg).bodyptr, ((in_req) as *const core::ffi::c_void), len);
        (msg).r#type = ((req_type) as u16);
        (msg).callback = Some(nan_scheduled_msg_handler);
        (msg).flush_callback = Some(ucfg_nan_sch_msg_flush_cb);
        status = scheduler_post_message_debug((((51 as i32)) as u32), (((83 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (576 as i32), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg to NAN component, status: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_req_processor\0".as_ptr()) as *const u8), status);
            break '__lbl_fail;
        }
        if ((req_type) == ((((8 as i32)) as u32))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"Wait for NDP END indication\0".as_ptr()) as *const u8));
            err = osif_request_wait_for_response(request);
            if (err) != 0 {
                __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN request timed out: %d\0".as_ptr()) as *const u8), err);
            }
            osif_request_put(request);
            (*(psoc_obj)).ndp_request_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        return (0 as u32);
    } // label: fail
    __qdf_mem_free((msg).bodyptr);
    if ((req_type) == ((((8 as i32)) as u32))) {
        osif_request_put(request);
        (*(psoc_obj)).ndp_request_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return status;
    0 as u32
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_datapath_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32, mut msg: *mut core::ffi::c_void) {
    let mut psoc_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_datapath_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    ((((*(psoc_obj)).cb_obj).os_if_ndp_event_handler).unwrap_unchecked())(psoc, vdev, r#type, msg);
}

// source line 617
unsafe extern "C" fn ucfg_nan_request_process_cb(mut cookie: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = osif_request_get(cookie);
    if !(request).is_null() {
        osif_request_complete(request);
        osif_request_put(request);
    } else {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"Obsolete request (cookie:0x%pK), do nothing\0".as_ptr()) as *const u8), cookie);
    }
}

// source line 633
unsafe extern "C" fn nan_register_sr_concurrency_callback(mut psoc_obj: *mut nan_psoc_priv_obj, mut cb_obj: *mut nan_callbacks) {
    ((*(psoc_obj)).cb_obj).nan_sr_concurrency_update = (*(cb_obj)).nan_sr_concurrency_update;
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_register_hdd_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut nan_callbacks) -> i32 {
    let mut psoc_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_register_hdd_callbacks\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(psoc_obj)).cb_obj).ndi_open = (*(cb_obj)).ndi_open;
    ((*(psoc_obj)).cb_obj).ndi_set_mode = (*(cb_obj)).ndi_set_mode;
    ((*(psoc_obj)).cb_obj).ndi_start = (*(cb_obj)).ndi_start;
    ((*(psoc_obj)).cb_obj).ndi_delete = (*(cb_obj)).ndi_delete;
    ((*(psoc_obj)).cb_obj).ndi_close = (*(cb_obj)).ndi_close;
    ((*(psoc_obj)).cb_obj).drv_ndi_create_rsp_handler = (*(cb_obj)).drv_ndi_create_rsp_handler;
    ((*(psoc_obj)).cb_obj).drv_ndi_delete_rsp_handler = (*(cb_obj)).drv_ndi_delete_rsp_handler;
    ((*(psoc_obj)).cb_obj).new_peer_ind = (*(cb_obj)).new_peer_ind;
    ((*(psoc_obj)).cb_obj).peer_departed_ind = (*(cb_obj)).peer_departed_ind;
    ((*(psoc_obj)).cb_obj).os_if_ndp_event_handler = (*(cb_obj)).os_if_ndp_event_handler;
    ((*(psoc_obj)).cb_obj).os_if_nan_event_handler = (*(cb_obj)).os_if_nan_event_handler;
    ((*(psoc_obj)).cb_obj).ucfg_nan_request_process_cb = Some(ucfg_nan_request_process_cb);
    ((*(psoc_obj)).cb_obj).nan_concurrency_update = (*(cb_obj)).nan_concurrency_update;
    ((*(psoc_obj)).cb_obj).set_mc_list = (*(cb_obj)).set_mc_list;
    nan_register_sr_concurrency_callback(psoc_obj, cb_obj);
    return (0 as i32);
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_register_lim_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut nan_callbacks) -> i32 {
    let mut psoc_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_register_lim_callbacks\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(psoc_obj)).cb_obj).add_ndi_peer = (*(cb_obj)).add_ndi_peer;
    ((*(psoc_obj)).cb_obj).ndp_delete_peers = (*(cb_obj)).ndp_delete_peers;
    ((*(psoc_obj)).cb_obj).delete_peers_by_addr = (*(cb_obj)).delete_peers_by_addr;
    return (0 as i32);
}

// source line 699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_register_wma_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut nan_callbacks) -> i32 {
    let mut psoc_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_register_wma_callbacks\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(psoc_obj)).cb_obj).update_ndi_conn = (*(cb_obj)).update_ndi_conn;
    (((*(psoc_obj)).cb_obj).pasn_peer_ops).nan_pasn_peer_create_cb = ((*(cb_obj)).pasn_peer_ops).nan_pasn_peer_create_cb;
    (((*(psoc_obj)).cb_obj).pasn_peer_ops).nan_pasn_peer_delete_cb = ((*(cb_obj)).pasn_peer_ops).nan_pasn_peer_delete_cb;
    (((*(psoc_obj)).cb_obj).pasn_peer_ops).nan_pasn_peer_delete_all_cb = ((*(cb_obj)).pasn_peer_ops).nan_pasn_peer_delete_all_cb;
    (((*(psoc_obj)).cb_obj).pasn_peer_ops).nan_pasn_peer_delete_all_complete_cb = ((*(cb_obj)).pasn_peer_ops).nan_pasn_peer_delete_all_complete_cb;
    return (0 as i32);
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_tgt_caps(mut psoc: *mut wlan_objmgr_psoc, mut nan_caps: *mut nan_tgt_caps) {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_tgt_caps\0".as_ptr()) as *const u8));
        return;
    }
    (*(psoc_priv)).nan_caps = (*(nan_caps));
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_nan_conc_control_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_is_nan_conc_control_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((nan_tgt_caps::__bf_get_nan_conc_control((((&raw mut (*(psoc_priv)).nan_caps)) as *const nan_tgt_caps))) as i32)) == ((1 as i32)));
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_nan_dbs_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_is_nan_dbs_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((nan_tgt_caps::__bf_get_nan_dbs_supported((((&raw mut (*(psoc_priv)).nan_caps)) as *const nan_tgt_caps))) as i32)) == ((1 as i32)));
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_ndi_dbs_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_is_ndi_dbs_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((nan_tgt_caps::__bf_get_ndi_dbs_supported((((&raw mut (*(psoc_priv)).nan_caps)) as *const nan_tgt_caps))) as i32)) == ((1 as i32)));
}

// source line 774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_nan_enable_allowed(mut psoc: *mut wlan_objmgr_psoc, mut nan_ch_freq: u32, mut vdev_id: u8) -> bool {
    return nan_is_enable_allowed(psoc, nan_ch_freq, vdev_id);
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_nan_disc_active(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return nan_is_disc_active(psoc);
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_discovery_req(mut in_req: *mut core::ffi::c_void, mut req_type: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut err: i32 = 0 as i32;
    let mut recovery: bool = false;
    let mut req: *mut nan_enable_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_enable_req);
    let mut req__1: *mut nan_disable_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_disable_req);
    let mut req__2: *mut nan_generic_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_generic_req);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((4000 as i32)) as u32);
__init } };
    '__lbl_post_msg: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        err = (0 as i32);
        if (!(!(in_req).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: NAN Discovery req is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        match ((req_type) as i128) {
            1 => '__kf_sw_1: {
                {
                    req = ((in_req) as *mut nan_enable_req);
                    psoc = (*(req)).psoc;
                    psoc_priv = nan_get_psoc_priv_obj(psoc);
                    if (!(!(psoc_priv).is_null())) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
                        return (((4 as i32)) as u32);
                    }
                    if policy_mgr_is_sta_mon_concurrency(psoc) {
                        return (((4 as i32)) as u32);
                    }
                    status = wlan_objmgr_psoc_try_get_ref(psoc, (((20 as i32)) as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't obtain psoc ref\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
                        return status;
                    }
                    status = nan_discovery_pre_enable((*(req)).pdev, (*(req)).social_chan_2g_freq);
                    if (((0 as u32)) == (status)) {
                        len = (((((40u64)).wrapping_add(((((*(req)).params).request_data_len) as u64)))) as u32);
                    } else {
                        wlan_objmgr_psoc_release_ref(psoc, (((20 as i32)) as u32));
                        return status;
                    }
                    break '__kf_sw_1;
                }
            },
            2 => '__kf_sw_1: {
                {
                    req__1 = ((in_req) as *mut nan_disable_req);
                    psoc = (*(req__1)).psoc;
                    psoc_priv = nan_get_psoc_priv_obj(psoc);
                    if (!(!(psoc_priv).is_null())) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
                        return (((4 as i32)) as u32);
                    }
                    status = wlan_objmgr_psoc_try_get_ref(psoc, (((20 as i32)) as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't obtain psoc ref\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
                        return status;
                    }
                    status = nan_set_discovery_state((*(req__1)).psoc, (((3 as i32)) as u32));
                    if (((0 as u32)) == (status)) {
                        len = (((((24u64)).wrapping_add(((((*(req__1)).params).request_data_len) as u64)))) as u32);
                    } else {
                        wlan_objmgr_psoc_release_ref(psoc, (((20 as i32)) as u32));
                        return status;
                    }
                    break '__kf_sw_1;
                }
            },
            0 => '__kf_sw_1: {
                {
                    req__2 = ((in_req) as *mut nan_generic_req);
                    psoc = (*(req__2)).psoc;
                    psoc_priv = nan_get_psoc_priv_obj(psoc);
                    if (!(!(psoc_priv).is_null())) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
                        return (((4 as i32)) as u32);
                    }
                    status = wlan_objmgr_psoc_try_get_ref(psoc, (((20 as i32)) as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't obtain psoc ref\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
                        return status;
                    }
                    len = (((((24u64)).wrapping_add(((((*(req__2)).params).request_data_len) as u64)))) as u32);
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: in correct message req type: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8), req_type);
                return (((4 as i32)) as u32);
            },
        }
        (msg).bodyptr = __qdf_mem_malloc(((len) as u64), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8), (((897 as i32)) as u32));
        if (!(!((msg).bodyptr).is_null())) {
            wlan_objmgr_psoc_release_ref(psoc, (((20 as i32)) as u32));
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((msg).bodyptr, ((in_req) as *const core::ffi::c_void), len);
        (msg).r#type = ((req_type) as u16);
        (msg).callback = Some(nan_discovery_scheduled_handler);
        (msg).flush_callback = Some(nan_discovery_flush_callback);
        if ((req_type) == ((0 as u32))) {
            break '__lbl_post_msg;
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
            nan_discovery_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            return (((2 as i32)) as u32);
        }
        (*(psoc_priv)).nan_disc_request_ctx = osif_request_cookie(request);
        if ((req_type) == ((((2 as i32)) as u32))) {
            (*(psoc_priv)).is_explicit_disable = ((1 as i32)) != 0;
        }
    } // label: post_msg
    status = scheduler_post_message_debug((((83 as i32)) as u32), (((83 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (925 as i32), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg to NAN component, status: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_discovery_req\0".as_ptr()) as *const u8), status);
        nan_discovery_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
    }
    if ((req_type) != ((0 as u32))) {
        recovery = cds_is_driver_recovering();
        if (!(recovery)) {
            err = osif_request_wait_for_response(request);
        }
        if (((((recovery) as i32)) != 0) || ((err) != 0)) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN request: %u recovery %d or timed out %d\0".as_ptr()) as *const u8), req_type, ((recovery) as i32), err);
            if ((req_type) == ((((1 as i32)) as u32))) {
                nan_set_discovery_state(psoc, (0 as u32));
                if ucfg_is_nan_dbs_supported(psoc) {
                    policy_mgr_check_n_start_opportunistic_timer(psoc);
                }
                nan_handle_emlsr_concurrency(psoc, ((0 as i32)) != 0);
                ucfg_tdls_notify_connect_failure(psoc);
            } else {
                if ((req_type) == ((((2 as i32)) as u32))) {
                    nan_disable_cleanup(psoc);
                }
            }
        }
        if ((req_type) == ((((2 as i32)) as u32))) {
            (*(psoc_priv)).is_explicit_disable = ((0 as i32)) != 0;
        }
        osif_request_put(request);
    }
    return status;
    0 as u32
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_disable_concurrency(mut psoc: *mut wlan_objmgr_psoc) {
    let mut nan_req: nan_disable_req = { let mut __init: nan_disable_req = core::mem::zeroed();
__init.psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
__init };
    let mut curr_nan_state: u32 = 0 as u32;
    let mut psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL, no action will be taken\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    psoc_priv = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    if (!(ucfg_is_nan_conc_control_supported(psoc))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock), ((b"ucfg_nan_disable_concurrency\0".as_ptr()) as *const u8));
    curr_nan_state = nan_get_discovery_state(psoc);
    if ((((curr_nan_state) == ((0 as u32)))) || (((curr_nan_state) == ((((3 as i32)) as u32))))) {
        qdf_spin_unlock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock));
        return;
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock));
    (nan_req).psoc = psoc;
    (nan_req).disable_2g_discovery = ((1 as i32)) != 0;
    (nan_req).disable_5g_discovery = ((1 as i32)) != 0;
    status = ucfg_nan_cache_disable_req_info(psoc, (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set disable req flag\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_nan_discovery_req((((((&raw mut (nan_req))) as *mut nan_disable_req)) as *mut core::ffi::c_void), (((2 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to disable NAN Discovery\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN Disabled successfully\0".as_ptr()) as *const u8));
}

// source line 1018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_disable_ndi(mut psoc: *mut wlan_objmgr_psoc, mut ndi_vdev_id: u32) -> u32 {
    let mut curr_ndi_state: i32 = 0 as i32;
    let mut ndi_vdev_priv: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut req: nan_datapath_end_all_ndps = core::mem::zeroed::<nan_datapath_end_all_ndps>();
    let mut ndi_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut status: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((2000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        req = { let mut __init: nan_datapath_end_all_ndps = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        status = (0 as u32);
        ndi_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((ndi_vdev_id) as u8), (((20 as i32)) as u32));
        if (!(!(ndi_vdev).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot obtain NDI vdev object!\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        ndi_vdev_priv = nan_get_vdev_priv_obj(ndi_vdev);
        if (!(!(ndi_vdev_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ndi vdev priv object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(ndi_vdev, (((20 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        curr_ndi_state = ucfg_nan_get_ndi_state(ndi_vdev);
        if ((curr_ndi_state) == ((8 as i32))) {
            wlan_objmgr_vdev_release_ref(ndi_vdev, (((20 as i32)) as u32));
            return (0 as u32);
        }
        __ucfg_nan_set_ndi_state(ndi_vdev, (8 as i32), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
        if cds_is_driver_recovering() {
            nan_clean_up_all_ndp_peers(psoc, ((ndi_vdev_id) as u8));
            wlan_objmgr_vdev_release_ref(ndi_vdev, (((20 as i32)) as u32));
            break '__lbl_cleanup;
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            break '__lbl_cleanup;
        }
        (*(ndi_vdev_priv)).disable_context = osif_request_cookie(request);
        (req).vdev = ndi_vdev;
        status = ucfg_nan_req_processor((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), (((((&raw mut (req))) as *mut nan_datapath_end_all_ndps)) as *mut core::ffi::c_void), (((16 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to disable NDP's on NDI\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(ndi_vdev, (((20 as i32)) as u32));
            break '__lbl_cleanup;
        }
        __qdf_trace_noop((((83 as i32)) as u32), ((b"Disabling all NDP's on NDI vdev id - %d\0".as_ptr()) as *const u8), ndi_vdev_id);
        err = osif_request_wait_for_response(request);
        if (err) != 0 {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disabling NDP's timed out waiting for confirmation\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
            status = (((15 as i32)) as u32);
        }
    } // label: cleanup
    policy_mgr_decr_session_set_pcl(psoc, (((11 as i32)) as u32), ((ndi_vdev_id) as u8));
    __ucfg_nan_set_ndi_state(ndi_vdev, (9 as i32), ((b"ucfg_nan_disable_ndi\0".as_ptr()) as *const u8));
    if !(request).is_null() {
        osif_request_put(request);
    }
    return status;
    0 as u32
}

// source line 1105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_check_and_disable_unsupported_ndi(mut psoc: *mut wlan_objmgr_psoc, mut force: bool) -> u32 {
    let mut ndi_count: u32 = 0 as u32;
    let mut first_ndi_vdev_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL, no action will be taken\0".as_ptr()) as *const u8), ((b"ucfg_nan_check_and_disable_unsupported_ndi\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ndi_count = policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if force {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"Force disable all NDPs\0".as_ptr()) as *const u8));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (ndi_count))) { break '__kf_loop_1; }
                first_ndi_vdev_id = policy_mgr_mode_specific_vdev_id(psoc, (((4 as i32)) as u32));
                status = ucfg_nan_disable_ndi(psoc, first_ndi_vdev_id);
                if (((0 as u32)) != (status)) {
                    return status;
                }
            }
        }
        return (0 as u32);
    }
    if ((ndi_count) < ((((2 as i32)) as u32))) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"No more than one NDI is active, nothing to do...\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    first_ndi_vdev_id = policy_mgr_mode_specific_vdev_id(psoc, (((4 as i32)) as u32));
    status = ucfg_nan_disable_ndi(psoc, first_ndi_vdev_id);
    return status;
}

// source line 1147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ndi_remove_entry_from_policy_mgr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut vdev_priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    let mut state: i32 = 0 as i32;
    let mut active_ndp_peers: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get psoc\0".as_ptr()) as *const u8), ((b"ucfg_ndi_remove_entry_from_policy_mgr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_ndi_remove_entry_from_policy_mgr\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(vdev_priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_ndi_remove_entry_from_policy_mgr\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev_priv_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_ndi_remove_entry_from_policy_mgr\0".as_ptr()) as *const u8));
    state = (*(vdev_priv_obj)).state;
    active_ndp_peers = (*(vdev_priv_obj)).active_ndp_peers;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_priv_obj)).lock)) as *mut qdf_spinlock));
    if ((((((state) == ((3 as i32)))) && ((((((ucfg_is_ndi_dbs_supported(psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0))))) && ((active_ndp_peers) != 0)) {
        qdf_trace_msg((((83 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Delete NDP peers: %u and remove NDI from policy mgr\0".as_ptr()) as *const u8), ((b"ucfg_ndi_remove_entry_from_policy_mgr\0".as_ptr()) as *const u8), active_ndp_peers);
        policy_mgr_decr_session_set_pcl(psoc, (((11 as i32)) as u32), wlan_vdev_get_id(vdev));
    }
    return (0 as u32);
}

// source line 1189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_enable_disable_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_state: u32 = nan_get_discovery_state(psoc);
    if ((((nan_state) == ((((1 as i32)) as u32)))) || (((nan_state) == ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((83 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: NAN enable/disable is in progress, state: %u\0".as_ptr()) as *const u8), ((b"ucfg_nan_is_enable_disable_in_progress\0".as_ptr()) as *const u8), nan_state);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1216
#[inline(always)]
unsafe extern "C" fn is_sap_ndp_concurrency_allowed() -> bool {
    return ((0 as i32)) != 0;
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_sta_ndp_concurrency_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ndi_cnt: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut conc_ext_flags: u32 = 0 as u32;
    if nan_is_sta_sta_concurrency_present(psoc) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA+STA+NDP concurrency is not allowed\0".as_ptr()) as *const u8), ((b"ucfg_nan_is_sta_ndp_concurrency_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if is_sap_ndp_concurrency_allowed() {
        return ((1 as i32)) != 0;
    }
    if (((((policy_mgr_is_mlo_sta_present(psoc)) as i32)) != 0) && ((!(wlan_is_mlo_sta_nan_ndi_allowed(psoc))))) {
        return ((0 as i32)) != 0;
    }
    ndi_cnt = policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((4 as i32)) as u32));
    if (!((ndi_cnt) != 0)) {
        return ((1 as i32)) != 0;
    }
    {
        id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < (ndi_cnt))) { break '__kf_loop_1; }
            if ((((wlan_vdev_get_id(vdev)) as i32)) == ((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((id) as isize))) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    if (!(ucfg_nan_is_sta_nan_ndi_4_port_allowed(psoc))) {
        return ((0 as i32)) != 0;
    }
    conc_ext_flags = policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    return policy_mgr_allow_concurrency(psoc, (((4 as i32)) as u32), (0 as u32), (((3 as i32)) as u32), conc_ext_flags, wlan_vdev_get_id(vdev));
}

// source line 1280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_sta_nan_ndi_4_port_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_is_sta_nan_ndi_4_port_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_tgt_caps::__bf_get_sta_nan_ndi_ndi_allowed((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) != 0;
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_beamforming_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_is_beamforming_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_tgt_caps::__bf_get_ndi_txbf_supported((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) != 0;
}

// source line 1306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_sta_sap_ndp_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_is_sta_sap_ndp_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((((nan_cfg_params::__bf_get_support_sta_sap_ndp((((&raw mut (*(psoc_nan_obj)).cfg_param)) as *const nan_cfg_params))) as i32)) != 0) && ((((nan_tgt_caps::__bf_get_sta_sap_ndp_support((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) as i32)) != 0));
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_sta_p2p_ndp_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_nan_is_sta_p2p_ndp_supported(psoc);
}

// source line 1327
#[inline(always)]
unsafe extern "C" fn ucfg_nan_is_vdev_creation_supp_by_fw(mut psoc_nan_obj: *mut nan_psoc_priv_obj) -> bool {
    return (nan_tgt_caps::__bf_get_nan_vdev_allowed((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) != 0;
}

// source line 1333
#[inline(always)]
unsafe extern "C" fn ucfg_nan_is_vdev_creation_supp_by_host(mut nan_obj: *mut nan_psoc_priv_obj) -> bool {
    return (nan_cfg_params::__bf_get_nan_separate_iface_support((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 1338
unsafe extern "C" fn ucfg_nan_cleanup_all_ndps(mut psoc: *mut wlan_objmgr_psoc) {
    let mut status: u32 = 0 as u32;
    let mut ndi_count: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    ndi_count = policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (ndi_count))) { break '__kf_loop_1; }
            vdev_id = policy_mgr_mode_specific_vdev_id(psoc, (((4 as i32)) as u32));
            status = ucfg_nan_disable_ndi(psoc, vdev_id);
            if ((status) == ((((15 as i32)) as u32))) {
                policy_mgr_decr_session_set_pcl(psoc, (((11 as i32)) as u32), ((vdev_id) as u8));
            }
        }
    }
}

// source line 1362
unsafe extern "C" fn ucfg_nan_pasn_peer_delete_all(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut nan_pasn_peer_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_pasn_peer_req);
    let mut nan_vdev_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut err: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((4000 as i32)) as u32);
__init } };
    '__lbl_error: {
        '__lbl_ref_rel: {
            status = (0 as u32);
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
            if (!(nan_is_pairing_allowed(psoc))) {
                __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN pairing is not allowed\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((16 as i32)) as u32), (((20 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is not found\0".as_ptr()) as *const u8), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            vdev_id = wlan_vdev_get_id(vdev);
            nan_vdev_obj = nan_get_vdev_priv_obj(vdev);
            if (!(!(nan_vdev_obj).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN vdev priv obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_error;
            }
            if (((!(((*(nan_vdev_obj)).num_pasn_peers) != 0))) || (((((*(nan_vdev_obj)).is_delete_all_pasn_peer_in_progress) as i32)) != 0)) {
                __qdf_trace_noop((((83 as i32)) as u32), ((b"num pasn peer %d peer_deletion %d\0".as_ptr()) as *const u8), (((*(nan_vdev_obj)).num_pasn_peers) as i32), (((*(nan_vdev_obj)).is_delete_all_pasn_peer_in_progress) as i32));
                break '__lbl_ref_rel;
            }
            (*(nan_vdev_obj)).is_delete_all_pasn_peer_in_progress = ((1 as i32)) != 0;
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8));
                status = (((2 as i32)) as u32);
                break '__lbl_ref_rel;
            }
            psoc_priv = nan_get_psoc_priv_obj(psoc);
            if (!(!(psoc_priv).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_ref_rel;
            }
            (*(psoc_priv)).nan_delete_all_peer_ctx = osif_request_cookie(request);
            req = ((__qdf_mem_malloc((16u64), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8), (((1425 as i32)) as u32))) as *mut nan_pasn_peer_req);
            if (!(!(req).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_ref_rel;
            }
            (*(req)).vdev_id = vdev_id;
            (*(req)).psoc = psoc;
            (msg).r#type = (((2 as i32)) as u16);
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(nan_pasn_scheduled_handler);
            (msg).flush_callback = Some(nan_pasn_flush_callback);
            status = scheduler_post_message_debug((((83 as i32)) as u32), (((83 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1441 as i32), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg to NAN component, status: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8), status);
                nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
                break '__lbl_ref_rel;
            }
            err = osif_request_wait_for_response(request);
            if (err) != 0 {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN Delete all peer timed out waiting for confirmation\0".as_ptr()) as *const u8), ((b"ucfg_nan_pasn_peer_delete_all\0".as_ptr()) as *const u8));
                status = (((15 as i32)) as u32);
            }
        } // label: ref_rel
        (*(nan_vdev_obj)).is_delete_all_pasn_peer_in_progress = ((0 as i32)) != 0;
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    if !(request).is_null() {
        osif_request_put(request);
    }
    return status;
    0 as u32
}

// source line 1466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_disable_nan_discovery(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut u8, mut data_len: u32) -> u32 {
    let mut nan_req: *mut nan_disable_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_disable_req);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        ucfg_nan_cleanup_all_ndps(psoc);
        nan_req = ((__qdf_mem_malloc((((24u64)).wrapping_add(((data_len) as u64))), ((b"ucfg_disable_nan_discovery\0".as_ptr()) as *const u8), (((1474 as i32)) as u32))) as *mut nan_disable_req);
        if (!(!(nan_req).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as u32);
        }
        qdf_mem_zero(((nan_req) as *mut core::ffi::c_void), (((((24u64)).wrapping_add(((data_len) as u64)))) as u32));
        (*(nan_req)).psoc = psoc;
        (*(nan_req)).disable_2g_discovery = ((1 as i32)) != 0;
        (*(nan_req)).disable_5g_discovery = ((1 as i32)) != 0;
        if (((data_len) != 0) && (!(data).is_null())) {
            ((*(nan_req)).params).request_data_len = ((data_len) as u16);
            qdf_mem_copy((((((&raw mut ((*(nan_req)).params).request_data)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), data_len);
        }
        if cds_is_driver_recovering() {
            nan_cleanup_pasn_peers(psoc);
        } else {
            status = ucfg_nan_pasn_peer_delete_all(psoc);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to delete all NAN Peer : %u\0".as_ptr()) as *const u8), ((b"ucfg_disable_nan_discovery\0".as_ptr()) as *const u8), status);
                break '__lbl_end;
            }
        }
        status = ucfg_nan_discovery_req(((nan_req) as *mut core::ffi::c_void), (((2 as i32)) as u32));
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"Successfully sent NAN Disable request\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"Unable to send NAN Disable request: %u\0".as_ptr()) as *const u8), status);
        }
    } // label: end
    __qdf_mem_free(((nan_req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_vdev_creation_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut host_support: bool = false;
    let mut fw_support: bool = false;
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_is_vdev_creation_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(nan_is_allowed(psoc))) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN is not enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    host_support = ucfg_nan_is_vdev_creation_supp_by_host(psoc_nan_obj);
    fw_support = ucfg_nan_is_vdev_creation_supp_by_fw(psoc_nan_obj);
    if (((!(host_support))) || ((!(fw_support)))) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN separate vdev%s supported by host,%s supported by firmware\0".as_ptr()) as *const u8), (if (((host_support) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b" not\0".as_ptr()) as *mut u8) }), (if (((fw_support) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b" not\0".as_ptr()) as *mut u8) }));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_set_vdev_creation_supp_by_fw(mut psoc: *mut wlan_objmgr_psoc, mut set: bool) {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_set_vdev_creation_supp_by_fw\0".as_ptr()) as *const u8));
        return;
    }
    nan_tgt_caps::__bf_set_nan_vdev_allowed((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *mut nan_tgt_caps), ((set) as u32));
}

// source line 1552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_nan_feature_config(mut psoc: *mut wlan_objmgr_psoc, mut nan_feature_config: *mut u32) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_get_nan_feature_config\0".as_ptr()) as *const u8));
        (*(nan_feature_config)) = (0 as u32);
        return (((4 as i32)) as u32);
    }
    (*(nan_feature_config)) = ((*(psoc_nan_obj)).cfg_param).nan_feature_config;
    return (0 as u32);
}

// source line 1568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_nan_vdev(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((16 as i32)) as u32)))) || ((((!(ucfg_nan_is_vdev_creation_allowed(wlan_vdev_get_psoc(vdev))))) && (((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_disable_ind_to_userspace(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut disable_ind: *mut nan_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_event_params);
    let mut msg: nan_disable_ind_msg = { let mut __init: nan_disable_ind_msg = core::mem::zeroed();
nan_msg_hdr::__bf_set_msg_id(&raw mut __init.msg_hdr, (((26 as i32)) as u16));
__init.reason = (0 as u16);
__init };
    psoc_nan_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_disable_ind_to_userspace\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    disable_ind = ((__qdf_mem_malloc((44 as u64), ((b"ucfg_nan_disable_ind_to_userspace\0".as_ptr()) as *const u8), (((1593 as i32)) as u32))) as *mut nan_event_params);
    if (!(!(disable_ind).is_null())) {
        return (((2 as i32)) as u32);
    }
    { { let __lp = ((&raw mut (*(disable_ind)).psoc)) as *mut *mut wlan_objmgr_psoc; let __v: *mut wlan_objmgr_psoc = psoc; *__lp = __v; __v }; { let __lp = ((&raw mut (*(disable_ind)).evt_type)) as *mut u32; let __v: u32 = (((2 as i32)) as u32); *__lp = __v; __v } };
    (*(disable_ind)).buf_len = (((12u64)) as u32);
    qdf_mem_copy((((((&raw mut (*(disable_ind)).buf)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (msg))) as *mut nan_disable_ind_msg)) as *const core::ffi::c_void), (*(disable_ind)).buf_len);
    ((((*(psoc_nan_obj)).cb_obj).os_if_nan_event_handler).unwrap_unchecked())(disable_ind);
    __qdf_mem_free(((disable_ind) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_nan_allowed_on_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return wlan_is_nan_allowed_on_freq(pdev, freq);
}

// source line 1613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_mlo_sta_nan_ndi_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_is_mlo_sta_nan_ndi_allowed(psoc);
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_send_pasn_peer_create_cmd(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut peer_mac_addr: qdf_mac_addr) -> u32 {
    let mut psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut len: u32 = 0 as u32;
    let mut params: nan_pasn_peer_req = core::mem::zeroed::<nan_pasn_peer_req>();
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    static req_params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((4000 as i32)) as u32);
__init } };
    '__lbl_end: {
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        status = (0 as u32);
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        vdev_id = wlan_vdev_get_id(vdev);
        if (!(nan_is_pairing_allowed(psoc))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN Pairing is not supported\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if nan_is_peer_exist_for_opmode(psoc, (((&raw mut (peer_mac_addr))) as *mut qdf_mac_addr), (((11 as i32)) as u32)) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NDI peer exist with same mac address%pM\0".as_ptr()) as *const u8), (((&raw mut (peer_mac_addr).bytes)) as *mut u8));
            return (0 as u32);
        }
        if nan_is_peer_exist_for_opmode(psoc, (((&raw mut (peer_mac_addr))) as *mut qdf_mac_addr), (((16 as i32)) as u32)) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"NAN peer exist with same mac address%pM\0".as_ptr()) as *const u8), (((&raw mut (peer_mac_addr).bytes)) as *mut u8));
            peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (peer_mac_addr).bytes)) as *mut u8), (((20 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = wlan_mlme_clear_peer_private_object_data(peer);
            wlan_objmgr_peer_release_ref(peer, (((20 as i32)) as u32));
            return status;
        }
        len = (((16u64)) as u32);
        (params).psoc = psoc;
        (params).peer_addr = peer_mac_addr;
        (params).vdev_id = vdev_id;
        (msg).bodyptr = __qdf_mem_malloc(((len) as u64), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8), (((1671 as i32)) as u32));
        if (!(!((msg).bodyptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((msg).bodyptr, (((((&raw mut (params))) as *mut nan_pasn_peer_req)) as *const core::ffi::c_void), len);
        (msg).r#type = (0 as u16);
        (msg).callback = Some(nan_pasn_scheduled_handler);
        (msg).flush_callback = Some(nan_pasn_flush_callback);
        request = osif_request_alloc((((&raw const (req_params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8));
            nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            return (((2 as i32)) as u32);
        }
        psoc_priv = nan_get_psoc_priv_obj(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8));
            nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            status = (((29 as i32)) as u32);
            break '__lbl_end;
        }
        (*(psoc_priv)).nan_pairing_create_ctx = osif_request_cookie(request);
        status = scheduler_post_message_debug((((83 as i32)) as u32), (((83 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1700 as i32), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg to NAN component, status: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8), status);
            nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            break '__lbl_end;
        }
        status = ((osif_request_wait_for_response(request)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN request timed out %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_pasn_peer_create_cmd\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        nan_update_pasn_peer_count(vdev, ((1 as i32)) != 0);
        __qdf_trace_noop((((83 as i32)) as u32), ((b"peer created successfully\0".as_ptr()) as *const u8));
    } // label: end
    if !(request).is_null() {
        osif_request_put(request);
    }
    return status;
    0 as u32
}

// source line 1726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_send_delete_pasn_peer(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut psoc_priv: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut len: u32 = 0 as u32;
    let mut params: nan_pasn_peer_req = core::mem::zeroed::<nan_pasn_peer_req>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    static req_params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((4000 as i32)) as u32);
__init } };
    '__lbl_end: {
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        status = (0 as u32);
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        if (!(nan_is_pairing_allowed(psoc))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b" NAN pairing is not allowed\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if (!(nan_is_peer_exist_for_opmode(psoc, peer_mac_addr, (((16 as i32)) as u32)))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b" NAN peer does not exist\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        len = (((16u64)) as u32);
        (params).psoc = psoc;
        (params).peer_addr = (*(peer_mac_addr));
        (params).vdev_id = vdev_id;
        (msg).bodyptr = __qdf_mem_malloc(((len) as u64), ((b"ucfg_nan_send_delete_pasn_peer\0".as_ptr()) as *const u8), (((1757 as i32)) as u32));
        if (!(!((msg).bodyptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((msg).bodyptr, (((((&raw mut (params))) as *mut nan_pasn_peer_req)) as *const core::ffi::c_void), len);
        (msg).r#type = (((1 as i32)) as u16);
        (msg).callback = Some(nan_pasn_scheduled_handler);
        (msg).flush_callback = Some(nan_pasn_flush_callback);
        request = osif_request_alloc((((&raw const (req_params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_delete_pasn_peer\0".as_ptr()) as *const u8));
            nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            return (((2 as i32)) as u32);
        }
        psoc_priv = nan_get_psoc_priv_obj(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_delete_pasn_peer\0".as_ptr()) as *const u8));
            nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            status = (((29 as i32)) as u32);
            break '__lbl_end;
        }
        (*(psoc_priv)).nan_pairing_delete_ctx = osif_request_cookie(request);
        status = scheduler_post_message_debug((((83 as i32)) as u32), (((83 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1786 as i32), ((b"ucfg_nan_send_delete_pasn_peer\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg to NAN component, status: %d\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_delete_pasn_peer\0".as_ptr()) as *const u8), status);
            nan_pasn_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
            break '__lbl_end;
        }
        status = ((osif_request_wait_for_response(request)) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN PASN peer delete request fails\0".as_ptr()) as *const u8), ((b"ucfg_nan_send_delete_pasn_peer\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
        __qdf_trace_noop((((83 as i32)) as u32), ((b"peer deleted successfully\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    } // label: end
    if !(request).is_null() {
        osif_request_put(request);
    }
    return status;
    0 as u32
}

// source line 1812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_prefer_nan_chan_for_p2p(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return cfg_nan_get_prefer_nan_chan_for_p2p(psoc);
}

// source line 1817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_get_fw_addr(mut psoc: *mut wlan_objmgr_psoc) -> *mut qdf_mac_addr {
    return nan_get_fw_addr(psoc);
}

// source line 1822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_cache_ndp_peer_mac_addr(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    return nan_cache_ndp_peer_mac_addr(psoc, peer_mac_addr);
}

// source line 1828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_remove_ndp_peer_mac_addr(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac_addr: *mut qdf_mac_addr) -> u32 {
    return nan_remove_ndp_peer_mac_addr(psoc, peer_mac_addr);
}

// source line 1834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_is_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return nan_is_allowed(psoc);
}

// source line 1840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_nan_cache_disable_req_info(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    return nan_cache_disable_req_info(psoc, value);
}

