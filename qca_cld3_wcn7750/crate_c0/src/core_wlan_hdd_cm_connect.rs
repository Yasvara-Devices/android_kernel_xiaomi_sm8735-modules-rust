// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_cm_connect
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_cm_connect.c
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
    pub static acm_mask_bit: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u8);
__init[1] = (((8 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init } };
}
use __globals::acm_mask_bit;

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_is_vdev_associated(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_vdev_active: bool = false;
    let mut opmode: u32 = 0 as u32;
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if (((*((*(link_info)).adapter)).device_mode) == ((((11 as i32)) as u32))) {
        return ((((*(sta_ctx)).conn_info).conn_state) == ((((2 as i32)) as u32)));
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_associated\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_associated\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_vdev_active = ucfg_cm_is_vdev_active(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_associated\0".as_ptr()) as *const u8));
    return is_vdev_active;
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_is_vdev_connected(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_vdev_connected: bool = false;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut opmode: u32 = (*((*(link_info)).adapter)).device_mode;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if ((opmode) == ((((11 as i32)) as u32))) {
        return ((((*(sta_ctx)).conn_info).conn_state) == ((((2 as i32)) as u32)));
    }
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_connected\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    is_vdev_connected = ucfg_cm_is_vdev_connected(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_connected\0".as_ptr()) as *const u8));
    return is_vdev_connected;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_is_connecting(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_vdev_connecting: bool = false;
    let mut opmode: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"hdd_cm_is_connecting\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_connecting\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_vdev_connecting = ucfg_cm_is_vdev_connecting(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_connecting\0".as_ptr()) as *const u8));
    return is_vdev_connecting;
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_is_disconnected(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_vdev_disconnected: bool = false;
    let mut opmode: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"hdd_cm_is_disconnected\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_disconnected\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_vdev_disconnected = ucfg_cm_is_vdev_disconnected(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_disconnected\0".as_ptr()) as *const u8));
    return is_vdev_disconnected;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_is_vdev_roaming(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_vdev_roaming: bool = false;
    let mut opmode: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_roaming\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_roaming\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_vdev_roaming = ucfg_cm_is_vdev_roaming(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_is_vdev_roaming\0".as_ptr()) as *const u8));
    return is_vdev_roaming;
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_set_peer_authenticate(mut link_info: *mut wlan_hdd_link_info, mut bssid: *mut qdf_mac_addr, mut is_auth_required: bool) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sta: %pMChanging TL state to %s\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8), (if (((is_auth_required) as i32)) != 0 { ((b"CONNECTED\0".as_ptr()) as *mut u8) } else { ((b"AUTHENTICATED\0".as_ptr()) as *mut u8) }));
    hdd_change_peer_state(link_info, (((&raw mut (*(bssid)).bytes)) as *mut u8), (((if (((is_auth_required) as i32)) != 0 { (2 as i32) } else { (3 as i32) })) as u32));
    hdd_conn_set_authenticated(link_info, (((!(is_auth_required))) as u8));
    hdd_objmgr_set_peer_mlme_auth_state((*(link_info)).vdev, (!(is_auth_required)));
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_update_rssi_snr_by_bssid(mut link_info: *mut wlan_hdd_link_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut snr: i8 = (0 as i8);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    if (!(!(adapter).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null hdd_adapter pointer\0".as_ptr()) as *const u8), ((b"hdd_cm_update_rssi_snr_by_bssid\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    mac_handle = hdd_adapter_get_mac_handle(adapter);
    if (!(!(mac_handle).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mac_handle pointer\0".as_ptr()) as *const u8), ((b"hdd_cm_update_rssi_snr_by_bssid\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_get_rssi_snr_by_bssid(mac_handle, (((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const u8), (((&raw mut (*(link_info)).rssi)) as *mut i8), (((&raw mut (snr))) as *mut i8));
    if (((((*(link_info)).rssi) as i32)) > ((0 as i32))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"RSSI invalid %d\0".as_ptr()) as *const u8), (((*(link_info)).rssi) as i32));
        (*(link_info)).rssi = (0 as i8);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"snr: %d, rssi: %d\0".as_ptr()) as *const u8), ((snr) as i32), (((*(link_info)).rssi) as i32));
    ((*(sta_ctx)).conn_info).signal = (*(link_info)).rssi;
    ((*(sta_ctx)).conn_info).noise = ((((((((*(sta_ctx)).conn_info).signal) as i32)).wrapping_sub(((snr) as i32)))) as i8);
    ((*(sta_ctx)).cache_conn_info).signal = ((*(sta_ctx)).conn_info).signal;
    ((*(sta_ctx)).cache_conn_info).noise = ((*(sta_ctx)).conn_info).noise;
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_handle_assoc_event(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut u8) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_handle_assoc_event\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut ret: i32 = 0 as i32;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_handle_assoc_event\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_handle_assoc_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    ret = hdd_objmgr_set_peer_mlme_state((*(link_info)).vdev, (((4 as i32)) as u32));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object %pM fail to set associated state\0".as_ptr()) as *const u8), ((b"hdd_cm_handle_assoc_event\0".as_ptr()) as *const u8), peer_mac);
    }
    ucfg_dp_add_latency_critical_client(vdev, hdd_convert_cfgdot11mode_to_80211mode(((*(sta_ctx)).conn_info).dot11mode));
    ucfg_dp_bus_bw_compute_prev_txrx_stats(vdev);
    ucfg_dp_bus_bw_compute_timer_start((*(hdd_ctx)).psoc);
    if (ucfg_pkt_capture_get_pktcap_mode((*(hdd_ctx)).psoc)) != 0 {
        ucfg_pkt_capture_record_channel((*(link_info)).vdev);
    }
}

// source line 283
unsafe extern "C" fn hdd_cm_netif_features_update_required(mut adapter: *mut hdd_adapter) -> bool {
    let mut is_legacy_connection: bool = hdd_is_legacy_connection((*(adapter)).deflink);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Legacy Connection: %d, TSO_CSUM Feature Enabled:%d\0".as_ptr()) as *const u8), ((is_legacy_connection) as i32), (((*(adapter)).tso_csum_feature_enabled) as i32));
    if ((((((*(adapter)).tso_csum_feature_enabled) as i32)) != 0) && ((((is_legacy_connection) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((!((*(adapter)).tso_csum_feature_enabled))) && ((!(is_legacy_connection)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_netif_queue_enable(mut adapter: *mut hdd_adapter) {
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"hdd_cm_netif_queue_enable\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    if (((cdp_cfg_get(soc, (((4 as i32)) as u32))) != 0) && ((((hdd_cm_netif_features_update_required(adapter)) as i32)) != 0)) {
        hdd_adapter_ops_record_event(hdd_ctx, (0 as u32), (((*((*(adapter)).deflink)).vdev_id) as i32));
        qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(hdd_ctx)).adapter_ops_wq, (((&raw mut (*(adapter)).netdev_features_update_work)) as *mut __qdf_work_t));
    }
    wlan_hdd_netif_queue_control(adapter, (((3 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_clear_pmf_stats(mut adapter: *mut hdd_adapter) {
    qdf_mem_zero((((((&raw mut ((*((*(adapter)).deflink)).hdd_stats).hdd_pmf_stats)) as *mut hdd_pmf_stats)) as *mut core::ffi::c_void), (((2u64)) as u32));
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_save_connect_status(mut link_info: *mut wlan_hdd_link_info, mut reason_code: u32) {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    (*((*(link_info)).adapter)).connect_req_status = reason_code;
    ((*(hdd_sta_ctx)).conn_info).assoc_status_code = ((reason_code) as i32);
    ((*(hdd_sta_ctx)).cache_conn_info).assoc_status_code = ((reason_code) as i32);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_save_connected_links_info(mut self_mac: *mut qdf_mac_addr, mut bssid: *mut qdf_mac_addr, mut link_id: i32) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_save_connected_links_info\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_save_connected_links_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_link_addr(hdd_ctx, self_mac);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No link info with MAC: %pM\0".as_ptr()) as *const u8), ((b"hdd_cm_save_connected_links_info\0".as_ptr()) as *const u8), (((&raw mut (*(self_mac)).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_cm_set_ieee_link_id(link_info, ((link_id) as u8), ((0 as i32)) != 0);
    hdd_cm_set_ieee_link_id(link_info, ((link_id) as u8), ((1 as i32)) != 0);
    qdf_copy_macaddr((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
    return (0 as u32);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_set_ieee_link_id(mut link_info: *mut wlan_hdd_link_info, mut link_id: u8, mut is_cache: bool) {
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s: old_link_id:%d new_link_id:%d\0".as_ptr()) as *const u8), (if (((is_cache) as i32)) != 0 { ((b"cache_conn_info\0".as_ptr()) as *mut u8) } else { ((b"conn_info\0".as_ptr()) as *mut u8) }), (if (((is_cache) as i32)) != 0 { ((*(sta_ctx)).cache_conn_info).ieee_link_id } else { ((*(sta_ctx)).conn_info).ieee_link_id }), ((link_id) as i32));
    if is_cache {
        ((*(sta_ctx)).cache_conn_info).ieee_link_id = ((link_id) as i32);
    } else {
        ((*(sta_ctx)).conn_info).ieee_link_id = ((link_id) as i32);
    }
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_clear_ieee_link_id(mut link_info: *mut wlan_hdd_link_info, mut is_cache: bool) {
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s: clear link id:%d\0".as_ptr()) as *const u8), (if (((is_cache) as i32)) != 0 { ((b"cache_conn_info\0".as_ptr()) as *mut u8) } else { ((b"conn_info\0".as_ptr()) as *mut u8) }), (if (((is_cache) as i32)) != 0 { ((*(sta_ctx)).cache_conn_info).ieee_link_id } else { ((*(sta_ctx)).conn_info).ieee_link_id }));
    if is_cache {
        ((*(sta_ctx)).cache_conn_info).ieee_link_id = (255 as i32);
    } else {
        ((*(sta_ctx)).conn_info).ieee_link_id = (255 as i32);
    }
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_get_ieee_link_id(mut link_info: *mut wlan_hdd_link_info, mut is_cache: bool) -> i32 {
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if is_cache {
        return ((*(sta_ctx)).cache_conn_info).ieee_link_id;
    } else {
        return ((*(sta_ctx)).conn_info).ieee_link_id;
    }
    0 as i32
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_save_conn_info_mld_addr(mut link_info: *mut wlan_hdd_link_info, mut rsp: *mut wlan_cm_connect_resp) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    if (!(wlan_vdev_mlme_is_mlo_vdev((*(link_info)).vdev))) {
        return;
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    qdf_copy_macaddr((((&raw mut ((*(sta_ctx)).conn_info).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(rsp)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_clear_conn_info_mld_addr(mut sta_ctx: *mut hdd_station_ctx) {
    qdf_mem_zero((((((&raw mut ((*(sta_ctx)).conn_info).mld_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 429
unsafe extern "C" fn hdd_cm_is_wapi_sta(mut auth_type: u32) -> bool {
    if ((((auth_type) == ((((12 as i32)) as u32)))) || (((auth_type) == ((((13 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 444
unsafe extern "C" fn hdd_update_scan_ie_for_connect(mut adapter: *mut hdd_adapter, mut params: *mut osif_connect_params) {
    if (((*(adapter)).device_mode) == ((((2 as i32)) as u32))) {
        ((*(params)).scan_ie).ptr = (((((((&raw mut (((*(adapter)).scan_info).scan_add_ie).addIEdata)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        ((*(params)).scan_ie).len = (((((*(adapter)).scan_info).scan_add_ie).length) as u32);
    } else {
        if !(((*(adapter)).scan_info).default_scan_ies).is_null() {
            ((*(params)).scan_ie).ptr = ((*(adapter)).scan_info).default_scan_ies;
            ((*(params)).scan_ie).len = ((((*(adapter)).scan_info).default_scan_ies_len) as u32);
        } else {
            if ((((*(adapter)).scan_info).scan_add_ie).length) != 0 {
                ((*(params)).scan_ie).ptr = (((&raw mut (((*(adapter)).scan_info).scan_add_ie).addIEdata)) as *mut u8);
                ((*(params)).scan_ie).len = (((((*(adapter)).scan_info).scan_add_ie).length) as u32);
            }
        }
    }
}

// source line 479
unsafe extern "C" fn hdd_update_action_oui_for_connect(mut hdd_ctx: *mut hdd_context, mut req: *mut cfg80211_connect_params) {
    let mut status: u32 = 0 as u32;
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut usr_disable_eht: bool = false;
    '__lbl_send_oui: {
        if (!(ucfg_action_oui_enabled((*(hdd_ctx)).psoc))) {
            return;
        }
        usr_disable_eht = ucfg_mlme_get_usr_disable_sta_eht((*(hdd_ctx)).psoc);
        if ((((((*(req)).flags) & ((((32 as i32)) as u32)))) != 0) || ((!(((((*(req)).flags) & ((((64 as i32)) as u32)))) != 0)))) {
            if usr_disable_eht {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"user eht is disabled already\0".as_ptr()) as *const u8));
                return;
            }
            status = ucfg_action_oui_cleanup((*(hdd_ctx)).psoc, (((9 as i32)) as u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to cleanup oui id %d\0".as_ptr()) as *const u8), ((b"hdd_update_action_oui_for_connect\0".as_ptr()) as *const u8), (9 as i32));
                return;
            }
            status = ucfg_action_oui_parse((*(hdd_ctx)).psoc, ((b"ffffff 00 01\0".as_ptr()) as *const u8), (((9 as i32)) as u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse action_oui str for id %d\0".as_ptr()) as *const u8), ((b"hdd_update_action_oui_for_connect\0".as_ptr()) as *const u8), (9 as i32));
                return;
            }
        } else {
            if (!(usr_disable_eht)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"user eht is enabled already\0".as_ptr()) as *const u8));
                return;
            }
            status = ucfg_action_oui_cleanup((*(hdd_ctx)).psoc, (((9 as i32)) as u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to cleanup oui id %d\0".as_ptr()) as *const u8), ((b"hdd_update_action_oui_for_connect\0".as_ptr()) as *const u8), (9 as i32));
                return;
            }
            str = ucfg_action_oui_get_config((*(hdd_ctx)).psoc, (((9 as i32)) as u32));
            if (!((qdf_str_len(((str) as *const u8))) != 0)) {
                break '__lbl_send_oui;
            }
            status = ucfg_action_oui_parse((*(hdd_ctx)).psoc, ((str) as *const u8), (((9 as i32)) as u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse action_oui str for id %d\0".as_ptr()) as *const u8), ((b"hdd_update_action_oui_for_connect\0".as_ptr()) as *const u8), (9 as i32));
                return;
            }
        }
    } // label: send_oui
    status = ucfg_action_oui_send_by_id((*(hdd_ctx)).psoc, (((9 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send oui id %d\0".as_ptr()) as *const u8), ((b"hdd_update_action_oui_for_connect\0".as_ptr()) as *const u8), (9 as i32));
        return;
    }
    ucfg_mlme_set_usr_disable_sta_eht((*(hdd_ctx)).psoc, (!(usr_disable_eht)));
}

// source line 556
#[inline(always)]
unsafe extern "C" fn hdd_config_is_dot11mode_11be_only(mut config: *mut hdd_config) -> bool {
    if (((*(config)).dot11Mode) == ((((14 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 581
unsafe extern "C" fn hdd_get_dot11mode_filter(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut config: *mut hdd_config = (*(hdd_ctx)).config;
    if (((*(config)).dot11Mode) == ((((6 as i32)) as u32))) {
        return (((1 as i32)) as u32);
    } else {
        if (((*(config)).dot11Mode) == ((((8 as i32)) as u32))) {
            return (((2 as i32)) as u32);
        } else {
            if (((*(config)).dot11Mode) == ((((11 as i32)) as u32))) {
                return (((3 as i32)) as u32);
            } else {
                if hdd_config_is_dot11mode_11be_only(config) {
                    return (((4 as i32)) as u32);
                } else {
                    return (0 as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 606
unsafe extern "C" fn hdd_get_sap_adapter_of_dfs(mut hdd_ctx: *mut hdd_context) -> *mut hdd_adapter {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = 0 as u32;
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                next_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                dbgid = (((25 as i32)) as u32);
                ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_sap_adapter_of_dfs\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!((!((!(!(adapter).is_null())))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((*(adapter)).device_mode) != ((((1 as i32)) as u32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                        if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
                        if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"hdd_get_sap_adapter_of_dfs\0".as_ptr()) as *const u8))) != 0 {
                            continue '__kf_loop_1;
                        }
                        if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((((((*(hdd_ctx)).dev_dfs_cac_status) as i32)) != ((1 as i32))))) {
                            continue '__kf_loop_1;
                        }
                        wlan_objmgr_vdev_get_ref((*(link_info)).vdev, (((5 as i32)) as u32));
                        chan = wlan_vdev_get_active_channel((*(link_info)).vdev);
                        if (!(!(chan).is_null())) {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"Can not get active channel\0".as_ptr()) as *const u8));
                            wlan_objmgr_vdev_release_ref((*(link_info)).vdev, (((5 as i32)) as u32));
                            continue '__kf_loop_1;
                        }
                        wlan_objmgr_vdev_release_ref((*(link_info)).vdev, (((5 as i32)) as u32));
                        if (!(wlan_reg_is_5ghz_ch_freq((((*(chan)).ch_freq) as u32)))) {
                            continue '__kf_loop_1;
                        }
                        (ch_params).ch_width = (*(chan)).ch_width;
                        if (((ch_params).ch_width) == ((((3 as i32)) as u32))) {
                            wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
                        }
                        if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(hdd_ctx)).pdev, (((*(chan)).ch_freq) as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32))) {
                            hdd_adapter_dev_put_debug(adapter, dbgid);
                            if !(next_adapter).is_null() {
                                hdd_adapter_dev_put_debug(next_adapter, dbgid);
                            }
                            return adapter;
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: loop_next
            2 => {
                hdd_adapter_dev_put_debug(adapter, dbgid);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_sap_adapter_of_dfs\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter)
}

// source line 684
unsafe extern "C" fn wlan_hdd_cm_handle_sap_sta_dfs_conc(mut hdd_ctx: *mut hdd_context, mut req: *mut cfg80211_connect_params) -> bool {
    let mut ap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut status: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut ch_bw: u32 = 0 as u32;
    let mut ch_state: u32 = 0 as u32;
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut cur_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut is_6ghz_cap: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    '__lbl_def_chan: {
        '__lbl_purge_list: {
            ch_freq = (0 as u32);
            list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
            cur_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            is_6ghz_cap = ((0 as i32)) != 0;
            ap_adapter = hdd_get_sap_adapter_of_dfs(hdd_ctx);
            if (!(!(ap_adapter).is_null())) {
                return ((1 as i32)) != 0;
            }
            if (((((*(hdd_ctx)).dev_dfs_cac_status) as i32)) == ((1 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Concurrent SAP is in CAC state, STA is not allowed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            hdd_ap_ctx = (((&raw mut ((*((*(ap_adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
            if (!(!(hdd_ap_ctx).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AP context not found\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            if ((!((*(req)).channel).is_null()) && (((*((*(req)).channel)).center_freq) != 0)) {
                ch_freq = (*((*(req)).channel)).center_freq;
                break '__lbl_def_chan;
            }
            scan_filter = ((__qdf_mem_malloc((728u64), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8), (((730 as i32)) as u32))) as *mut scan_filter);
            if (!(!(scan_filter).is_null())) {
                break '__lbl_def_chan;
            }
            if !((*(req)).bssid).is_null() {
                (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
            }
            if (((*(req)).ssid_len) > ((((32 as i32)) as u64))) {
                (*(scan_filter)).num_of_ssid = (0 as u8);
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req ssid len invalid %zu\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8), (*(req)).ssid_len);
            } else {
                (*(scan_filter)).num_of_ssid = (((1 as i32)) as u8);
                ((*((((&raw mut (*(scan_filter)).ssid_list)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).length = (((*(req)).ssid_len) as u8);
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).ssid_list)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).ssid) as *const core::ffi::c_void), ((((*((((&raw mut (*(scan_filter)).ssid_list)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))).length) as u32));
            }
            scan_filter::__bf_set_ignore_auth_enc_type(((scan_filter) as *mut scan_filter), (((1 as i32)) as u16));
            list = ucfg_scan_get_result((*(hdd_ctx)).pdev, scan_filter);
            __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
            if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"scan list empty\0".as_ptr()) as *const u8));
                break '__lbl_purge_list;
            }
            qdf_list_peek_front(list, (((&raw mut (cur_lst))) as *mut *mut list_head));
            if (!(!(cur_lst).is_null())) {
                break '__lbl_purge_list;
            }
            cur_node = { {
}
(((((((cur_lst) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
            ch_freq = ((*((*(cur_node)).entry)).channel).chan_freq;
        } // label: purge_list
        if !(list).is_null() {
            ucfg_scan_purge_results(list);
        }
    } // label: def_chan
    if wlan_reg_is_24ghz_ch_freq(ch_freq) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sap is on dfs, new sta conn on 2.4 is allowed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if (((((((policy_mgr_is_hw_sbs_capable((*(hdd_ctx)).psoc)) as i32)) != 0) && ((ch_freq) != 0))) && ((((policy_mgr_are_sbs_chan((*(hdd_ctx)).psoc, ch_freq, (*(hdd_ap_ctx)).operating_chan_freq)) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sta freq %d sap freq %d in sbs mode is allowed\0".as_ptr()) as *const u8), ch_freq, (*(hdd_ap_ctx)).operating_chan_freq);
        return ((1 as i32)) != 0;
    }
    ch_bw = ((*(hdd_ap_ctx)).sap_config).ch_width_orig;
    if (ch_freq) != 0 {
        is_6ghz_cap = policy_mgr_get_ap_6ghz_capable((*(hdd_ctx)).psoc, (*((*(ap_adapter)).deflink)).vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    }
    if (((((((((!((ch_freq) != 0))) || ((((wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, ch_freq)) as i32)) != 0))) || ((!(policy_mgr_is_safe_channel((*(hdd_ctx)).psoc, ch_freq)))))) || ((((wlan_reg_is_passive_for_freq((*(hdd_ctx)).pdev, ch_freq)) as i32)) != 0))) || ((((((wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16))) as i32)) != 0) && ((!(is_6ghz_cap)))))) {
        ch_freq = policy_mgr_get_nondfs_preferred_channel((*(hdd_ctx)).psoc, (((1 as i32)) as u32), ((1 as i32)) != 0, (*((*(ap_adapter)).deflink)).vdev_id);
    }
    if (((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0) && (((ch_bw) > ((0 as u32))))) {
        qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
        (ch_params).ch_width = ch_bw;
        ch_state = wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(hdd_ctx)).pdev, ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
        '__kf_loop_1: while ((((ch_bw) > ((0 as u32)))) && (((ch_state) != ((((3 as i32)) as u32))))) {
            ch_bw = wlan_reg_get_next_lower_bandwidth(ch_bw);
            (ch_params).ch_width = ch_bw;
            ch_state = wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(hdd_ctx)).pdev, ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"bw change from %d to %d\0".as_ptr()) as *const u8), ((*(hdd_ap_ctx)).sap_config).ch_width_orig, ch_bw);
    }
    hostapd_state = (((&raw mut (*((((&raw mut ((*((*(ap_adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
    qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
    wlan_hdd_set_sap_csa_reason((*(hdd_ctx)).psoc, (*((*(ap_adapter)).deflink)).vdev_id, (((1 as i32)) as u8));
    ret = hdd_softap_set_channel_change((*(ap_adapter)).deflink, ((ch_freq) as i32), (0 as u32), ch_bw, (0 as u32), ((0 as i32)) != 0, ((1 as i32)) != 0);
    if (((ret) != 0) && (((qdf_atomic_read((((&raw mut (*(hdd_ap_ctx)).ch_switch_in_progress)) as *mut atomic_t))) <= ((1 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set channel with CSA IE failed, can't allow STA\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = qdf_wait_for_event_completion((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt), (((10000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for qdf_event failed, STA not allowed!!\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_handle_sap_sta_dfs_conc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
    false
}

// source line 861
#[inline(always)]
unsafe extern "C" fn hdd_clear_disconnect_receive(mut adapter: *mut hdd_adapter) {
    (*(adapter)).discon_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cm_connect(mut wiphy: *mut wiphy, mut ndev: *mut net_device, mut req: *mut cfg80211_connect_params) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut params: osif_connect_params = core::mem::zeroed::<osif_connect_params>();
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((ndev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut ch_freq: u32 = (0 as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((33 as i32)) as u16), (*((*(adapter)).deflink)).vdev_id, (*(adapter)).device_mode);
    if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Device_mode %s(%d) is not supported\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return status;
    }
    hdd_reg_wait_for_country_change(hdd_ctx);
    if (((((policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc)) as i32)) != 0) && ((!(wlan_hdd_cm_handle_sap_sta_dfs_conc(hdd_ctx, req))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap-sta conc will fail, can't allow sta\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*(req)).channel).is_null()) && (((*((*(req)).channel)).center_freq) != 0)) {
        ch_freq = (*((*(req)).channel)).center_freq;
    }
    if (((((ch_freq) != 0) && ((((wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16))) as i32)) != 0))) && ((!(wlan_reg_is_6ghz_band_set((*(hdd_ctx)).pdev))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6 GHz band disabled\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (params))) as *mut osif_connect_params)) as *mut core::ffi::c_void), (((32u64)) as u32));
    ucfg_dlm_dump_deny_list_ap((*(hdd_ctx)).pdev);
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((88 as i32)) as u32), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ucfg_pmo_flush_gtk_offload_req(vdev);
    qdf_mem_zero((((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag)) as *mut core::ffi::c_void), (((1u64)) as u32));
    ((*(hdd_sta_ctx)).conn_info).gtk_installed = ((0 as i32)) != 0;
    ((*(hdd_sta_ctx)).conn_info).ptk_installed = ((0 as i32)) != 0;
    (*(adapter)).last_disconnect_reason = (0 as u32);
    qdf_runtime_pm_prevent_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).connect)) as *mut qdf_runtime_lock));
    hdd_prevent_suspend_timeout((((6000 as i32)) as u32), (((19 as i32)) as u32));
    (params).force_rsne_override = (*(hdd_ctx)).force_rsne_override;
    (params).dot11mode_filter = hdd_get_dot11mode_filter(hdd_ctx);
    hdd_update_scan_ie_for_connect(adapter, (((&raw mut (params))) as *mut osif_connect_params));
    hdd_update_action_oui_for_connect(hdd_ctx, req);
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        ucfg_clear_user_disabled_roaming((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id);
    }
    status = osif_cm_connect(ndev, vdev, ((req) as *const cfg80211_connect_params), (((((&raw mut (params))) as *mut osif_connect_params)) as *const osif_connect_params));
    if (((status) != 0) || ((((ucfg_cm_is_vdev_roaming(vdev)) as i32)) != 0)) {
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d connect failed status %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), status);
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d: connect lead to roam invoke\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        }
        qdf_runtime_pm_allow_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).connect)) as *mut qdf_runtime_lock));
        hdd_allow_suspend((((19 as i32)) as u32));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"wlan_hdd_cm_connect\0".as_ptr()) as *const u8));
    hdd_clear_disconnect_receive(adapter);
    return status;
}

// source line 980
unsafe extern "C" fn hdd_cm_rec_connect_info(mut rsp: *mut wlan_cm_connect_resp) {
    if (wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) != 0 {
        wlan_rec_debug_log((((1 as i32)) as u32), (*(rsp)).vdev_id, (((21 as i32)) as u8), (0 as u16), (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(rsp)).cm_id, (0 as u32));
    } else {
        wlan_rec_debug_log((((1 as i32)) as u32), (*(rsp)).vdev_id, (((18 as i32)) as u8), (0 as u16), (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((((*(rsp)).cm_id) << (((16 as i32)) as u32))) | ((*(rsp)).reason)), (*(rsp)).status_code);
    }
}

// source line 993
unsafe extern "C" fn hdd_cm_connect_failure_pre_user_update(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_connect_failure_pre_user_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut time_buffer_size: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut is_link_switch: bool = wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_failure_pre_user_update\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(rsp)).vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_failure_pre_user_update\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
        return;
    }
    adapter = (*(link_info)).adapter;
    hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    time_buffer_size = (((24u64)) as u32);
    qdf_mem_zero((((((&raw mut ((*(hdd_sta_ctx)).conn_info).connect_time)) as *mut u8)) as *mut core::ffi::c_void), time_buffer_size);
    hdd_init_scan_reject_params(hdd_ctx);
    hdd_cm_save_connect_status(link_info, (*(rsp)).status_code);
    if (!(is_link_switch)) {
        hdd_conn_remove_connect_info(hdd_sta_ctx);
        hdd_adapter_reset_station_ctx(adapter);
    }
    ucfg_dp_remove_conn_info(vdev);
    hdd_cm_update_rssi_snr_by_bssid(link_info);
    hdd_cm_rec_connect_info(rsp);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Invoking packetdump deregistration API\0".as_ptr()) as *const u8));
    wlan_deregister_txrx_packetdump((0 as u8));
}

// source line 1037
unsafe extern "C" fn hdd_cm_connect_failure_post_user_update(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_connect_failure_post_user_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut is_roam: bool = (wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) != 0;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_failure_post_user_update\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(rsp)).vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_failure_post_user_update\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
        return;
    }
    if (!(is_roam)) {
        qdf_runtime_pm_allow_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).connect)) as *mut qdf_runtime_lock));
        hdd_allow_suspend((((19 as i32)) as u32));
    }
    adapter = (*(link_info)).adapter;
    wlan_hdd_connectivity_fail_event(vdev, rsp);
    hdd_clear_roam_profile_ie(adapter);
    ucfg_cm_reset_key((*(hdd_ctx)).pdev, (*(link_info)).vdev_id);
    hdd_wmm_dscp_initial_state(adapter);
    if (!(((((*(rsp)).cm_id) & ((((268435456 as i32)) as u32)))) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Disabling queues\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
    }
    ucfg_dp_periodic_sta_stats_start(vdev);
    wlan_twt_concurrency_update(hdd_ctx);
}

// source line 1082
unsafe extern "C" fn hdd_cm_connect_failure(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut r#type: u32) {
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            hdd_cm_connect_failure_pre_user_update(vdev, rsp);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            hdd_cm_connect_failure_post_user_update(vdev, rsp);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            hdd_cm_connect_failure_pre_user_update(vdev, rsp);
            hdd_cm_connect_failure_post_user_update(vdev, rsp);
        },
    }
}

// source line 1109
unsafe extern "C" fn hdd_cm_update_prev_ap_ie(mut hdd_sta_ctx: *mut hdd_station_ctx, mut rsp: *mut wlan_cm_connect_resp) {
    let mut bcn_probe_rsp: *mut element_info = (((&raw mut ((*(rsp)).connect_ies).bcn_probe_rsp)) as *mut element_info);
    let mut bcn_ie: *mut element_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut element_info);
    let mut len: u32 = 0 as u32;
    bcn_ie = (((&raw mut ((*(hdd_sta_ctx)).conn_info).prev_ap_bcn_ie)) as *mut element_info);
    if !((*(bcn_ie)).ptr).is_null() {
        __qdf_mem_free((((*(bcn_ie)).ptr) as *mut core::ffi::c_void));
        (*(bcn_ie)).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(bcn_ie)).len = (0 as u32);
    }
    if ((!((*(bcn_probe_rsp)).ptr).is_null()) && ((((((*(bcn_probe_rsp)).len) as u64)) > ((24u64))))) {
        len = (((((((*(bcn_probe_rsp)).len) as u64)).wrapping_sub((24u64)))) as u32);
        (*(bcn_ie)).ptr = ((__qdf_mem_malloc(((len) as u64), ((b"hdd_cm_update_prev_ap_ie\0".as_ptr()) as *const u8), (((1126 as i32)) as u32))) as *mut u8);
        if (!(!((*(bcn_ie)).ptr).is_null())) {
            (*(bcn_ie)).len = (0 as u32);
            return;
        }
        qdf_mem_copy((((*(bcn_ie)).ptr) as *mut core::ffi::c_void), ((((*(bcn_probe_rsp)).ptr).wrapping_offset(((24u64)) as isize)) as *const core::ffi::c_void), len);
        (*(bcn_ie)).len = len;
    }
}

// source line 1137
unsafe extern "C" fn hdd_cm_update_roam_count(mut sta_ctx: *mut hdd_station_ctx) {
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta_ctx. Unable to update roam count\0".as_ptr()) as *const u8), ((b"hdd_cm_update_roam_count\0".as_ptr()) as *const u8));
        return;
    }
    { let __lp = ((&raw mut ((*(sta_ctx)).conn_info).roam_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((*(sta_ctx)).conn_info).roam_count) > ((((999 as i32)) as u32))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Resetting the roam_count value to 0\0".as_ptr()) as *const u8));
        ((*(sta_ctx)).conn_info).roam_count = (0 as u32);
    }
}

// source line 1153
unsafe extern "C" fn hdd_cm_save_bss_info(mut link_info: *mut wlan_hdd_link_info, mut rsp: *mut wlan_cm_connect_resp) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle(adapter);
    let mut assoc_resp: *mut sDot11fAssocResponse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fAssocResponse);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac handle is null\0".as_ptr()) as *const u8), ((b"hdd_cm_save_bss_info\0".as_ptr()) as *const u8));
        return;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    assoc_resp = ((__qdf_mem_malloc((5120u64), ((b"hdd_cm_save_bss_info\0".as_ptr()) as *const u8), (((1171 as i32)) as u32))) as *mut sDot11fAssocResponse);
    if (!(!(assoc_resp).is_null())) {
        return;
    }
    qdf_mem_zero((((((&raw mut ((*(hdd_sta_ctx)).conn_info).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if !((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).is_null() {
        sme_get_hs20vendor_ie(mac_handle, (((*(rsp)).connect_ies).bcn_probe_rsp).ptr, (((*(rsp)).connect_ies).bcn_probe_rsp).len, (((&raw mut ((*(hdd_sta_ctx)).conn_info).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie));
    }
    status = sme_unpack_assoc_rsp(mac_handle, rsp, assoc_resp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not parse assoc response\0".as_ptr()) as *const u8), ((b"hdd_cm_save_bss_info\0".as_ptr()) as *const u8));
        __qdf_mem_free(((assoc_resp) as *mut core::ffi::c_void));
        return;
    }
    if (((*(assoc_resp)).VHTCaps).present) != 0 {
        hdd_conn_flag::__bf_set_vht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
        hdd_copy_vht_caps((((&raw mut ((*(hdd_sta_ctx)).conn_info).vht_caps)) as *mut ieee80211_vht_cap), (((&raw mut (*(assoc_resp)).VHTCaps)) as *mut sDot11fIEVHTCaps));
    } else {
        hdd_conn_flag::__bf_set_vht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (((*(assoc_resp)).HTCaps).present) != 0 {
        hdd_conn_flag::__bf_set_ht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
        hdd_copy_ht_caps((((&raw mut ((*(hdd_sta_ctx)).conn_info).ht_caps)) as *mut ieee80211_ht_cap), (((&raw mut (*(assoc_resp)).HTCaps)) as *mut sDot11fIEHTCaps));
    } else {
        hdd_conn_flag::__bf_set_ht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) != 0 {
        hdd_cm_update_roam_count(hdd_sta_ctx);
    }
    if (((*(assoc_resp)).HTInfo).present) != 0 {
        hdd_conn_flag::__bf_set_ht_op_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
        hdd_copy_ht_operation(hdd_sta_ctx, (((&raw mut (*(assoc_resp)).HTInfo)) as *mut sDot11fIEHTInfo));
    } else {
        hdd_conn_flag::__bf_set_ht_op_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (((*(assoc_resp)).VHTOperation).present) != 0 {
        hdd_conn_flag::__bf_set_vht_op_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
        hdd_copy_vht_operation(hdd_sta_ctx, (((&raw mut (*(assoc_resp)).VHTOperation)) as *mut sDot11fIEVHTOperation));
    } else {
        hdd_conn_flag::__bf_set_vht_op_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (((*(assoc_resp)).he_cap).present) != 0 {
        hdd_conn_flag::__bf_set_he_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
    } else {
        hdd_conn_flag::__bf_set_he_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (((*(assoc_resp)).eht_cap).present) != 0 {
        hdd_conn_flag::__bf_set_eht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
    } else {
        hdd_conn_flag::__bf_set_eht_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (((*(assoc_resp)).eht_op).present) != 0 {
        hdd_conn_flag::__bf_set_eht_op_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (((1 as i32)) as u8));
    } else {
        hdd_conn_flag::__bf_set_eht_op_present((((&raw mut ((*(hdd_sta_ctx)).conn_info).conn_flag)) as *mut hdd_conn_flag), (0 as u8));
    }
    if (((*(adapter)).device_mode) == ((0 as u32))) {
        hdd_cleanup_conn_info(link_info);
        hdd_copy_eht_operation(hdd_sta_ctx, (((&raw mut (*(assoc_resp)).eht_op)) as *mut sDot11fIEeht_op));
        qdf_mem_copy((((((&raw mut (*(hdd_sta_ctx)).cache_conn_info)) as *mut hdd_connection_info)) as *mut core::ffi::c_void), (((((&raw mut (*(hdd_sta_ctx)).conn_info)) as *mut hdd_connection_info)) as *const core::ffi::c_void), (((552u64)) as u32));
        hdd_copy_he_operation(hdd_sta_ctx, (((&raw mut (*(assoc_resp)).he_op)) as *mut sDot11fIEhe_op));
        hdd_cm_update_prev_ap_ie(hdd_sta_ctx, rsp);
    }
    __qdf_mem_free(((assoc_resp) as *mut core::ffi::c_void));
}

// source line 1256
unsafe extern "C" fn hdd_is_ese_assoc(mut auth_type: u32, mut bcn_ie: *mut sDot11fBeaconIEs, mut mac_ctx: *mut mac_context) -> bool {
    if (((((((csr_is_auth_type_ese(auth_type)) as i32)) != 0) || ((((((((*(bcn_ie)).ESEVersion).present) as i32)) != 0) && (((auth_type) == ((((1 as i32)) as u32)))))))) && ((((((*((*(mac_ctx)).mlme_cfg)).lfr).ese_enabled) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1285
unsafe extern "C" fn hdd_wmm_cm_connect(mut vdev: *mut wlan_objmgr_vdev, mut adapter: *mut hdd_adapter, mut bcn_ie: *mut sDot11fBeaconIEs, mut auth_type: u32) {
    let mut ac: i32 = 0 as i32;
    let mut qap: bool = false;
    let mut qos_connection: bool = false;
    let mut acm_mask: u8 = (0 as u8);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle(adapter);
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac handle is null\0".as_ptr()) as *const u8), ((b"hdd_wmm_cm_connect\0".as_ptr()) as *const u8));
        return;
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"hdd_wmm_cm_connect\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((((*(bcn_ie)).WMMParams).present) as i32)) != 0) || ((((((*(bcn_ie)).WMMInfoAp).present) as i32)) != 0))) || ((((((*(bcn_ie)).HTCaps).present) as i32)) != 0)) {
        qap = ((1 as i32)) != 0;
    } else {
        qap = ((0 as i32)) != 0;
    }
    qos_connection = ((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).qos_enabled;
    acm_mask = sme_qos_get_acm_mask(mac_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bss_description), bcn_ie);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"qap is %d, qos_connection is %d, acm_mask is 0x%x\0".as_ptr()) as *const u8), ((qap) as i32), ((qos_connection) as i32), ((acm_mask) as i32));
    ((*(adapter)).hdd_wmm_status).qap = qap;
    ((*(adapter)).hdd_wmm_status).qos_connection = qos_connection;
    if (acm_mask) != 0 {
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw const (acm_mask_bit))) as *const u8)) as *mut u8)) as *mut core::ffi::c_void), (4 as i32));
    }
    {
        ac = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ac; let __nv = (__old).wrapping_add(1); ac = __nv; __old }; }
            if !(((ac) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((((qap) as i32)) != 0) && ((((qos_connection) as i32)) != 0))) && ((((((acm_mask) as i32)) & ((((*((((&raw const (acm_mask_bit))) as *const u8)).wrapping_offset((ac) as isize))) as i32)))) != 0)) {
                ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_required = ((1 as i32)) != 0;
                ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed = ((0 as i32)) != 0;
                ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).was_access_granted = ((0 as i32)) != 0;
                if (((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_tspec_valid) as i32)) != 0) && (((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).tspec).ts_info).direction) != ((((1 as i32)) as u32))))) {
                    ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed = ((1 as i32)) != 0;
                }
                if (((!(sme_neighbor_roam_is11r_assoc(mac_handle, (*((*(adapter)).deflink)).vdev_id)))) && ((!(hdd_is_ese_assoc(auth_type, bcn_ie, mac_ctx))))) {
                    ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_tspec_valid = ((0 as i32)) != 0;
                    ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed = ((0 as i32)) != 0;
                }
            } else {
                ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_required = ((0 as i32)) != 0;
                ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed = ((1 as i32)) != 0;
            }
        }
    }
}

// source line 1368
unsafe extern "C" fn hdd_cm_save_connect_info(mut link_info: *mut wlan_hdd_link_info, mut rsp: *mut wlan_cm_connect_resp) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ie_field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut bcn_ie: *mut sDot11fBeaconIEs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeaconIEs);
    let mut p_ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle(adapter);
    let mut phymode: u32 = 0 as u32;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    bcn_ie = ((__qdf_mem_malloc((5504u64), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8), (((1384 as i32)) as u32))) as *mut sDot11fBeaconIEs);
    if (!(!(bcn_ie).is_null())) {
        return;
    }
    qdf_copy_macaddr((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_conn_info_set_bssid(vdev, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr));
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8));
    }
    phymode = wlan_reg_get_max_phymode((*((*(adapter)).hdd_ctx)).pdev, (((8 as i32)) as u32), (*(rsp)).freq);
    (*(sta_ctx)).reg_phymode = csr_convert_from_reg_phy_mode(phymode);
    ((*(sta_ctx)).conn_info).assoc_status_code = (((*(rsp)).status_code) as i32);
    crypto_params = wlan_crypto_vdev_get_crypto_params((*(link_info)).vdev);
    if !(crypto_params).is_null() {
        sme_fill_enc_type((((&raw mut ((*(sta_ctx)).conn_info).uc_encrypt_type)) as *mut u32), (*(crypto_params)).ucastcipherset);
        sme_fill_auth_type((((&raw mut ((*(sta_ctx)).conn_info).auth_type)) as *mut u32), (*(crypto_params)).authmodeset, (*(crypto_params)).key_mgmt, (*(crypto_params)).ucastcipherset);
        ((*(sta_ctx)).conn_info).last_auth_type = ((*(sta_ctx)).conn_info).auth_type;
    }
    des_chan = wlan_vdev_mlme_get_des_chan((*(link_info)).vdev);
    ((*(sta_ctx)).conn_info).chan_freq = (*(rsp)).freq;
    qdf_mem_copy((((((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).ssId)) as *mut [u8; 33])) as *mut core::ffi::c_void), (((((&raw mut ((*(rsp)).ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), ((((*(rsp)).ssid).length) as u32));
    qdf_mem_copy((((((&raw mut ((((*(sta_ctx)).conn_info).last_ssid).SSID).ssId)) as *mut [u8; 33])) as *mut core::ffi::c_void), (((((&raw mut ((*(rsp)).ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), ((((*(rsp)).ssid).length) as u32));
    core::ptr::write_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).length)) as *mut u8, ((*(rsp)).ssid).length);
    core::ptr::write_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).last_ssid).SSID).length)) as *mut u8, ((*(rsp)).ssid).length);
    ((*(sta_ctx)).conn_info).dot11mode = sme_phy_mode_to_dot11mode((*(des_chan)).ch_phymode);
    ((*(sta_ctx)).conn_info).ch_width = (*(des_chan)).ch_width;
    hdd_cm_save_conn_info_mld_addr(link_info, rsp);
    if (((!(!((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).is_null()))) || ((((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64)) < ((36 as u64))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: beacon len is invalid %d\0".as_ptr()) as *const u8), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8), (((*(rsp)).connect_ies).bcn_probe_rsp).len);
        __qdf_mem_free(((bcn_ie) as *mut core::ffi::c_void));
        return;
    }
    ie_len = (((((((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64)).wrapping_sub((24u64)))).wrapping_sub((12 as u64)))) as u32);
    ie_field = (((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).wrapping_offset(((24u64)) as isize)).wrapping_offset(((12 as u64)) as isize);
    status = dot11f_unpack_beacon_i_es(((MAC_CONTEXT(mac_handle)) as *mut core::ffi::c_void), ie_field, ie_len, bcn_ie, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse beacon ie\0".as_ptr()) as *const u8), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8));
        __qdf_mem_free(((bcn_ie) as *mut core::ffi::c_void));
        return;
    }
    if (((*(bcn_ie)).ExtCap).present) != 0 {
        p_ext_cap = (((((&raw mut ((*(bcn_ie)).ExtCap).bytes)) as *mut u8)) as *mut s_ext_cap);
        ((*(sta_ctx)).conn_info).proxy_arp_service = s_ext_cap::__bf_get_proxy_arp_service(((p_ext_cap) as *const s_ext_cap));
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ((*(sta_ctx)).conn_info).nss = wlan_vdev_mlme_get_nss(vdev);
        ((*(sta_ctx)).conn_info).ap_nss = wlan_mlme_get_ap_nss(vdev);
        ucfg_wlan_vdev_mgr_get_param(vdev, (((38 as i32)) as u32), (((&raw mut ((*(sta_ctx)).conn_info).rate_flags)) as *mut u32));
        hdd_wmm_cm_connect(vdev, adapter, bcn_ie, ((*(sta_ctx)).conn_info).auth_type);
        if !(p_ext_cap).is_null() {
            ucfg_dp_conn_info_set_arp_service(vdev, s_ext_cap::__bf_get_proxy_arp_service(((p_ext_cap) as *const s_ext_cap)));
        }
        __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"hdd_cm_save_connect_info\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((bcn_ie) as *mut core::ffi::c_void));
    hdd_cm_save_bss_info(link_info, rsp);
}

// source line 1492
unsafe extern "C" fn hdd_cm_is_fils_connection(mut rsp: *mut wlan_cm_connect_resp) -> bool {
    return (*(rsp)).is_fils_connection;
}

// source line 1505
unsafe extern "C" fn hdd_cm_is_roam_auth_required(mut sta_ctx: *mut hdd_station_ctx, mut rsp: *mut wlan_cm_connect_resp) -> bool {
    if (!(!((*(rsp)).roaming_info).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((((*((*(rsp)).roaming_info)).auth_status) as i32)) == ((2 as i32))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1551
unsafe extern "C" fn hdd_set_immediate_power_save(mut adapter: *mut hdd_adapter, mut is_immediate_powersave: bool) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            (*(sta_ctx)).ap_supports_immediate_power_save = is_immediate_powersave;
        }
    }
}

// source line 1604
unsafe extern "C" fn hdd_cm_mlme_send_standby_link_chn_width(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut link_id: u8 = wlan_vdev_get_link_id(vdev);
    let mut ch_width: u8 = 0 as u8;
    let mut connection_ch_width: u32 = (((8 as i32)) as u32);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get PSOC Object\0".as_ptr()) as *const u8), ((b"hdd_cm_mlme_send_standby_link_chn_width\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_ieee_link_id(adapter, ((link_id) as i32), ((0 as i32)) != 0);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link info not found by linkid:%u\0".as_ptr()) as *const u8), ((b"hdd_cm_mlme_send_standby_link_chn_width\0".as_ptr()) as *const u8), ((link_id) as i32));
        return (((4 as i32)) as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    ch_width = (*(sta_ctx)).user_cfg_chn_width;
    wlan_mlme_get_sta_ch_width(vdev, (((&raw mut (connection_ch_width))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if ((((ch_width) as i32)) == ((8 as i32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"no cached bandwidth for the link %u\0".as_ptr()) as *const u8), ((link_id) as i32));
        return (0 as u32);
    }
    if ((((ch_width) as u32)) == (connection_ch_width)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"user config max bd same as connection ch bw:%u\0".as_ptr()) as *const u8), ((ch_width) as i32));
        return (0 as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"send vdev id:%u, chwidth:%u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((ch_width) as i32));
    wlan_mlme_send_ch_width_update_with_notify(psoc, vdev, (*(link_info)).vdev_id, ((ch_width) as u32));
    return (0 as u32);
}

// source line 1659
unsafe extern "C" fn hdd_cm_connect_success_pre_user_update(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut rc: u64 = 0 as u64;
    let mut ie_len: u32 = 0 as u32;
    let mut ie_field: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut is_auth_required: bool = ((1 as i32)) != 0;
    let mut is_roam_offload: bool = ((0 as i32)) != 0;
    let mut is_roam: bool = (wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) != 0;
    let mut is_vdev_repurpose: bool = false;
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"hdd_cm_connect_success_pre_user_update\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut uapsd_mask: u8 = (0 as u8);
    let mut time_buffer_size: u32 = 0 as u32;
    let mut assoc_link_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut is_immediate_power_save: bool = false;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut status: u32 = (((4 as i32)) as u32);
    let mut alt_pipe: bool = false;
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_connect_success_pre_user_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_success_pre_user_update\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_success_pre_user_update\0".as_ptr()) as *const u8));
        return;
    }
    adapter = (*(link_info)).adapter;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    mac_handle = hdd_adapter_get_mac_handle(adapter);
    wlan_hdd_ft_set_key_delay(vdev);
    hdd_cm_update_rssi_snr_by_bssid(link_info);
    hdd_cm_save_connect_status(link_info, (*(rsp)).status_code);
    hdd_init_scan_reject_params(hdd_ctx);
    time_buffer_size = (((24u64)) as u32);
    qdf_mem_zero((((((&raw mut ((*(sta_ctx)).conn_info).connect_time)) as *mut u8)) as *mut core::ffi::c_void), time_buffer_size);
    qdf_get_time_of_the_day_in_hr_min_sec_usec((((&raw mut ((*(sta_ctx)).conn_info).connect_time)) as *mut u8), ((time_buffer_size) as i32));
    hdd_start_tsf_sync(adapter);
    hdd_cm_rec_connect_info(rsp);
    hdd_cm_save_connect_info(link_info, rsp);
    if (((((*(adapter)).device_mode) == ((0 as u32)))) && ((((hdd_mlo_adapter_info::__bf_get_is_ml_adapter((((&raw mut (*(adapter)).mlo_adapter_info)) as *const hdd_mlo_adapter_info))) as i32)) != 0)) {
        assoc_link_adapter = hdd_get_assoc_link_adapter(adapter);
        if !(assoc_link_adapter).is_null() {
            hdd_cm_save_connect_info((*(assoc_link_adapter)).deflink, rsp);
        }
    }
    hdd_add_beacon_filter(hdd_ctx, (*(link_info)).vdev_id);
    ((*(adapter)).wapi_info).is_wapi_sta = hdd_cm_is_wapi_sta(((*(sta_ctx)).conn_info).auth_type);
    if (((((((*(adapter)).device_mode) == ((0 as u32)))) && (!((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).is_null()))) && ((((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64)) > ((36 as u64))))) {
        ie_len = (((((((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64)).wrapping_sub((24u64)))).wrapping_sub((12 as u64)))) as u32);
        ie_field = (((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).wrapping_offset(((24u64)) as isize)).wrapping_offset(((12 as u64)) as isize);
        is_immediate_power_save = wlan_hdd_is_ap_supports_immediate_power_save(ie_field, ((ie_len) as i32));
        hdd_set_immediate_power_save(adapter, is_immediate_power_save);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ap_supports_immediate_power_save flag [%d]\0".as_ptr()) as *const u8), (((*(sta_ctx)).ap_supports_immediate_power_save) as i32));
    }
    hdd_green_ap_start_state_mc(hdd_ctx, (*(adapter)).device_mode, ((1 as i32)) != 0);
    hdd_cm_handle_assoc_event(vdev, (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8));
    is_vdev_repurpose = ucfg_cm_is_link_switch_connect_resp(rsp);
    if is_vdev_repurpose {
        if (hdd_cm_mlme_send_standby_link_chn_width(adapter, vdev)) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"send standby link chn width fail\0".as_ptr()) as *const u8));
        }
    }
    wlan_hdd_set_tx_flow_info();
    hdd_place_marker(adapter, ((b"ASSOCIATION COMPLETE\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if policy_mgr_is_mcc_in_24G((*(hdd_ctx)).psoc) {
        if ((*(hdd_ctx)).miracast_value) != 0 {
            wlan_hdd_set_mas(adapter, (*(hdd_ctx)).miracast_value);
        }
    }
    if (((!(is_roam))) && ((!(is_vdev_repurpose)))) {
        reinit_completion((((&raw mut (*(adapter)).linkup_event_var)) as *mut completion));
        (*(adapter)).is_link_up_service_needed = ((1 as i32)) != 0;
        wlan_hdd_netif_queue_control(adapter, (((8 as i32)) as u32), (((1 as i32)) as u32));
        rc = wait_for_completion_timeout((((&raw mut (*(adapter)).linkup_event_var)) as *mut completion), msecs_to_jiffies((((60 as i32)) as u32)));
        (*(adapter)).is_link_up_service_needed = ((0 as i32)) != 0;
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if !(vdev_mlme).is_null() {
        uapsd_mask = ((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).uapsd_per_ac_bitmask;
    }
    cdp_hl_fc_set_td_limit(soc, (*(link_info)).vdev_id, ((*(sta_ctx)).conn_info).chan_freq);
    hdd_wmm_assoc(adapter, ((0 as i32)) != 0, uapsd_mask);
    if (((((is_vdev_repurpose) as i32)) != 0) || ((((((!((wlan_cm_connect_resp::__bf_get_is_wps_connection(((rsp) as *const wlan_cm_connect_resp))) != 0))) && ((!((wlan_cm_connect_resp::__bf_get_is_osen_connection(((rsp) as *const wlan_cm_connect_resp))) != 0))))) && (((((((((((*(sta_ctx)).conn_info).auth_type) == ((0 as u32)))) || (((((*(sta_ctx)).conn_info).auth_type) == ((((1 as i32)) as u32)))))) || (((((*(sta_ctx)).conn_info).auth_type) == ((((2 as i32)) as u32)))))) || ((((hdd_cm_is_fils_connection(rsp)) as i32)) != 0)))))) {
        is_auth_required = ((0 as i32)) != 0;
    }
    if is_roam {
        ucfg_mlme_get_roaming_offload((*(hdd_ctx)).psoc, (((&raw mut (is_roam_offload))) as *mut bool));
    }
    if (((((is_roam_offload) as i32)) != 0) || ((!(is_roam)))) {
        if is_roam {
            is_auth_required = hdd_cm_is_roam_auth_required(sta_ctx, rsp);
            if is_auth_required {
                wlan_acquire_peer_key_wakelock(vdev, (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8));
            }
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"is_roam_offload %d is_roam %d vdev repurpose %d is_auth_required %d\0".as_ptr()) as *const u8), ((is_roam_offload) as i32), ((is_roam) as i32), ((is_vdev_repurpose) as i32), ((is_auth_required) as i32));
        hdd_roam_register_sta(link_info, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr), is_auth_required);
    } else {
        hdd_cm_set_peer_authenticate(link_info, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr), is_auth_required);
    }
    if (!(is_vdev_repurpose)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Enabling queues\0".as_ptr()) as *const u8));
        hdd_cm_netif_queue_enable(adapter);
        if (((*(adapter)).device_mode) == ((0 as u32))) {
            cdp_reset_rx_hw_ext_stats(soc);
        }
        wlan_hdd_auto_shutdown_enable(hdd_ctx, ((0 as i32)) != 0);
        if ((*(adapter)).keep_alive_interval) != 0 {
            hdd_vdev_send_sta_keep_alive_interval(link_info, hdd_ctx, (*(adapter)).keep_alive_interval);
        }
    }
    if !(vdev_mlme).is_null() {
        hdd_send_peer_status_ind_to_app((((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr), (((1 as i32)) as u8), ((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).timing_meas_cap, (*(link_info)).vdev_id, (((&raw mut ((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).chan_info)) as *mut oem_channel_info), (*(adapter)).device_mode);
    }
    if (((((ucfg_ipa_is_enabled()) as i32)) != 0) && ((!(is_auth_required)))) {
        status = hdd_ipa_get_tx_pipe(hdd_ctx, link_info, (((&raw mut (alt_pipe))) as *mut bool));
        if (!((((0 as u32)) == (status)))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get alternate pipe for vdev %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
            alt_pipe = ((0 as i32)) != 0;
        }
        ucfg_ipa_wlan_evt((*(hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*(link_info)).vdev_id, (((4 as i32)) as u32), (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), alt_pipe);
    }
    if is_roam {
        ucfg_dp_nud_indicate_roam(vdev);
    }
}

// source line 1891
unsafe extern "C" fn hdd_post_conn_clear_bcn_rssi_stats(mut psoc: *mut wlan_objmgr_psoc, mut link_info: *mut wlan_hdd_link_info, mut rsp: *mut wlan_cm_connect_resp) {
    let mut rsp_partner_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_id: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    let mut parnter_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(ucfg_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc))) {
        return;
    }
    wlan_hdd_reset_bcn_rssi_history_stats(link_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(rsp)).ml_parnter_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
            rsp_partner_info = (((((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            link_id = (*(rsp_partner_info)).link_id;
            parnter_link_info = hdd_get_link_info_by_ieee_link_id((*(link_info)).adapter, ((link_id) as i32), ((0 as i32)) != 0);
            if (!(!(parnter_link_info).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"no found link info for %d\0".as_ptr()) as *const u8), ((link_id) as i32));
                continue '__kf_loop_1;
            }
            wlan_hdd_reset_bcn_rssi_history_stats(parnter_link_info);
        }
    }
}

// source line 1931
unsafe extern "C" fn hdd_cm_connect_success_post_user_update(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_connect_success_post_user_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut is_roam: bool = (wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) != 0;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_success_post_user_update\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(rsp)).vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_success_post_user_update\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
        return;
    }
    if (!(is_roam)) {
        qdf_runtime_pm_allow_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).connect)) as *mut qdf_runtime_lock));
        hdd_allow_suspend((((19 as i32)) as u32));
    }
    adapter = (*(link_info)).adapter;
    hdd_cm_clear_pmf_stats(adapter);
    hdd_post_conn_clear_bcn_rssi_stats((*(hdd_ctx)).psoc, link_info, rsp);
    if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        if (((*(adapter)).device_mode) == ((0 as u32))) {
            hdd_ftm_time_sync_sta_state_notify(adapter, (0 as u32));
        }
        ucfg_mlme_init_twt_context((*(hdd_ctx)).psoc, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr), (((255 as i32)) as u8));
        ucfg_twt_init_context((*(hdd_ctx)).psoc, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr), (((255 as i32)) as u8));
    }
    ucfg_dp_periodic_sta_stats_start(vdev);
    wlan_twt_concurrency_update(hdd_ctx);
    if wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev) {
        hdd_send_ps_config_to_fw(adapter);
    }
    hdd_clear_disconnect_receive(adapter);
}

// source line 1981
unsafe extern "C" fn hdd_cm_connect_success(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut r#type: u32) {
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            hdd_cm_connect_success_pre_user_update(vdev, rsp);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            hdd_cm_connect_success_post_user_update(vdev, rsp);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            hdd_cm_connect_success_pre_user_update(vdev, rsp);
            hdd_cm_connect_success_post_user_update(vdev, rsp);
        },
    }
}

// source line 1999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_connect_active_notify(mut vdev_id: u8) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_connect_active_notify\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_active_notify\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link info not found for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_connect_active_notify\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if hdd_adapter_restore_link_vdev_map((*(link_info)).adapter, ((1 as i32)) != 0) {
        hdd_adapter_update_mlo_mgr_mac_addr((*(link_info)).adapter);
    }
}

// source line 2020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_connect_complete(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut r#type: u32) -> u32 {
    if (((0 as u32)) != ((*(rsp)).connect_status)) {
        hdd_cm_connect_failure(vdev, rsp, r#type);
    } else {
        hdd_cm_connect_success(vdev, rsp, r#type);
    }
    return (0 as u32);
}

// source line 2032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_send_vdev_keys(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut pairwise: bool, mut cipher_type: u32) -> u32 {
    return wlan_hdd_send_key_vdev(vdev, key_index, pairwise, cipher_type);
}

// source line 2041
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_get_handoff_param(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut retval: i32 = 0 as i32;
    let mut vendor_handoff_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_error: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"hdd_cm_get_handoff_param\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            break '__lbl_error;
        }
        vendor_handoff_context = osif_request_cookie(request);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sending vendor handoff param request for :0x%x\0".as_ptr()) as *const u8), param_id);
        status = ucfg_cm_roam_send_vendor_handoff_param_req(psoc, vdev_id, param_id, vendor_handoff_context);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get vendor handoff param\0".as_ptr()) as *const u8), ((b"hdd_cm_get_handoff_param\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        retval = osif_request_wait_for_response(request);
        if (retval) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"hdd_cm_get_handoff_param\0".as_ptr()) as *const u8));
            ucfg_cm_roam_reset_vendor_handoff_req(psoc, vdev_id);
            status = qdf_status_from_os_return(retval);
        }
    } // label: error
    if !(request).is_null() {
        osif_request_put(request);
    }
    return status;
    0 as u32
}

// source line 2086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_get_vendor_handoff_params(mut psoc: *mut wlan_objmgr_psoc, mut vendor_handoff_context: *mut core::ffi::c_void) -> u32 {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Received vendor handoff event from FW\0".as_ptr()) as *const u8));
    request = osif_request_get(vendor_handoff_context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid request\0".as_ptr()) as *const u8), ((b"hdd_cm_get_vendor_handoff_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 2109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_get_scan_ie_params(mut vdev: *mut wlan_objmgr_vdev, mut scan_ie: *mut element_info, mut dot11mode_filter: *mut u32) -> u32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_get_scan_ie_params\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut scan_info: *mut hdd_scan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_scan_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_get_scan_ie_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_get_scan_ie_params\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    scan_info = (((&raw mut (*((*(link_info)).adapter)).scan_info)) as *mut hdd_scan_info);
    if (((*((*(link_info)).adapter)).device_mode) == ((((2 as i32)) as u32))) {
        (*(scan_ie)).ptr = (((((((&raw mut ((*(scan_info)).scan_add_ie).addIEdata)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        (*(scan_ie)).len = ((((*(scan_info)).scan_add_ie).length) as u32);
    } else {
        if !((*(scan_info)).default_scan_ies).is_null() {
            (*(scan_ie)).ptr = (*(scan_info)).default_scan_ies;
            (*(scan_ie)).len = (((*(scan_info)).default_scan_ies_len) as u32);
        } else {
            if (((*(scan_info)).scan_add_ie).length) != 0 {
                (*(scan_ie)).ptr = (((&raw mut ((*(scan_info)).scan_add_ie).addIEdata)) as *mut u8);
                (*(scan_ie)).len = ((((*(scan_info)).scan_add_ie).length) as u32);
            }
        }
    }
    (*(dot11mode_filter)) = hdd_get_dot11mode_filter(hdd_ctx);
    return (0 as u32);
}

// source line 2147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_save_gtk(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut kek: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut kek_len: u32 = 0 as u32;
    let mut kck: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut kck_len: u8 = (0 as u8);
    let mut replay_ctr_def: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut replay_ctr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_save_gtk\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_save_gtk\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(rsp)).vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_save_gtk\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (((((wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) as i32)) != 0) && (!((*(rsp)).roaming_info).is_null())) {
        kek = (((&raw mut (*((*(rsp)).roaming_info)).kek)) as *mut u8);
        kek_len = (((*((*(rsp)).roaming_info)).kek_len) as u32);
        kck = (((&raw mut (*((*(rsp)).roaming_info)).kck)) as *mut u8);
        kck_len = (*((*(rsp)).roaming_info)).kck_len;
        replay_ctr = (((&raw mut (*((*(rsp)).roaming_info)).replay_ctr)) as *mut u8);
    } else {
        if !(((*(rsp)).connect_ies).fils_ie).is_null() {
            kek = (((&raw mut (*(((*(rsp)).connect_ies).fils_ie)).kek)) as *mut u8);
            kek_len = (((*(((*(rsp)).connect_ies).fils_ie)).kek_len) as u32);
            replay_ctr = (((&raw mut (replay_ctr_def))) as *mut u8);
        } else {
            return (0 as u32);
        }
    }
    wlan_hdd_save_gtk_offload_params((*(link_info)).adapter, kck, kck_len, kek, kek_len, replay_ctr, ((1 as i32)) != 0);
    return (0 as u32);
}

// source line 2235
unsafe extern "C" fn hdd_update_hlp_info(mut dev: *mut net_device, mut rsp: *mut wlan_cm_connect_resp) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u16 = 0 as u16;
    let mut llc_hdr: *mut llc_snap_hdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llc_snap_hdr_t);
    let mut status: u32 = 0 as u32;
    let mut hlp_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hlp_data_len: u16 = 0 as u16;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (((!(!(rsp).is_null()))) || ((!(!(((*(rsp)).connect_ies).fils_ie).is_null())))) {
        return;
    }
    if (!(((*(((*(rsp)).connect_ies).fils_ie)).hlp_data_len) != 0)) {
        return;
    }
    hlp_data = (((&raw mut (*(((*(rsp)).connect_ies).fils_ie)).hlp_data)) as *mut u8);
    hlp_data_len = (*(((*(rsp)).connect_ies).fils_ie)).hlp_data_len;
    skb_len = (((((12 as i32)).wrapping_add(((hlp_data_len) as i32)))) as u16);
    skb = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), ((skb_len) as u64), (0 as i32), (4 as i32), (0 as i32), ((b"hdd_update_hlp_info\0".as_ptr()) as *const u8), (((2259 as i32)) as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HLP packet nbuf alloc fails\0".as_ptr()) as *const u8), ((b"hdd_update_hlp_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy(skb_put(skb, (((6 as i32)) as u32)), (((((&raw mut ((*(((*(rsp)).connect_ies).fils_ie)).dst_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy(skb_put(skb, (((6 as i32)) as u32)), (((((&raw mut ((*(((*(rsp)).connect_ies).fils_ie)).src_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    llc_hdr = ((hlp_data) as *mut llc_snap_hdr_t);
    if (((((((((*(llc_hdr)).dsap) as i32)) == ((170 as i32)))) && ((((((*(llc_hdr)).ssap) as i32)) == ((170 as i32)))))) && ((((((*(llc_hdr)).cntl) as i32)) == ((3 as i32))))) {
        { let __old = hlp_data; let __nv = __old.wrapping_offset(((6 as u64)) as isize); hlp_data = __nv; __nv };
        { let __old = hlp_data_len; let __nv = __old.wrapping_add((((6 as u64)) as u16)); hlp_data_len = __nv; __nv };
    }
    qdf_mem_copy(skb_put(skb, ((hlp_data_len) as u32)), ((hlp_data) as *const core::ffi::c_void), ((hlp_data_len) as u32));
    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((1 as i32)) as u8));
    status = ucfg_dp_rx_packet_cbk((*((*(adapter)).deflink)).vdev, skb);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending HLP packet fails\0".as_ptr()) as *const u8), ((b"hdd_update_hlp_info\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"send HLP packet to netif successfully\0".as_ptr()) as *const u8));
}

// source line 2302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_set_hlp_data(mut dev: *mut net_device, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    hdd_update_hlp_info(dev, rsp);
    return (0 as u32);
}

