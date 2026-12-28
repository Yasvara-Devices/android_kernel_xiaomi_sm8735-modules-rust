// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_cm_disconnect
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_cm_disconnect.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_handle_disassociation_event(mut link_info: *mut wlan_hdd_link_info, mut peer_macaddr: *mut qdf_mac_addr) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"hdd_handle_disassociation_event\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_green_ap_start_state_mc(hdd_ctx, (*(adapter)).device_mode, ((0 as i32)) != 0);
    wlan_hdd_auto_shutdown_enable(hdd_ctx, ((1 as i32)) != 0);
    if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        hdd_send_peer_status_ind_to_app(peer_macaddr, (((2 as i32)) as u8), (0 as u8), (*(link_info)).vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_channel_info), (*(adapter)).device_mode);
    }
    hdd_lpass_notify_disconnect(link_info);
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_handle_disassociation_event\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_del_latency_critical_client(vdev, hdd_convert_cfgdot11mode_to_80211mode(((*(sta_ctx)).conn_info).dot11mode));
        ucfg_dp_bus_bw_compute_reset_prev_txrx_stats(vdev);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_handle_disassociation_event\0".as_ptr()) as *const u8));
    }
    ucfg_dp_bus_bw_compute_timer_try_stop((*(hdd_ctx)).psoc);
    cdp_display_txrx_hw_info(soc);
}

// source line 100
unsafe extern "C" fn hdd_cm_print_bss_info(mut hdd_sta_ctx: *mut hdd_station_ctx) {
    let mut ht_cap_info: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut vht_cap_info: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut conn_info: *mut hdd_connection_info = (((&raw mut (*(hdd_sta_ctx)).conn_info)) as *mut hdd_connection_info);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"*********** WIFI DATA LOGGER **************\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"freq: %d dot11mode %d AKM %d ssid: \"%.*s\" ,roam_count %d nss %d legacy %d mcs %d signal %d noise: %d\0".as_ptr()) as *const u8), (*(conn_info)).chan_freq, (*(conn_info)).dot11mode, (*(conn_info)).last_auth_type, ((core::ptr::read_unaligned(((&raw mut (((*(conn_info)).last_ssid).SSID).length)) as *const u8)) as i32), (((&raw mut (((*(conn_info)).last_ssid).SSID).ssId)) as *mut u8), (*(conn_info)).roam_count, ((((*(conn_info)).txrate).nss) as i32), ((((*(conn_info)).txrate).legacy) as i32), ((((*(conn_info)).txrate).mcs) as i32), (((*(conn_info)).signal) as i32), (((*(conn_info)).noise) as i32));
    ht_cap_info = (((((&raw mut (*(conn_info)).ht_caps)) as *mut ieee80211_ht_cap)) as *mut u32);
    vht_cap_info = (((((&raw mut (*(conn_info)).vht_caps)) as *mut ieee80211_vht_cap)) as *mut u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"HT 0x%x VHT 0x%x ht20 info 0x%x\0".as_ptr()) as *const u8), (if (((hdd_conn_flag::__bf_get_ht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) as i32)) != 0 { (*(ht_cap_info)) } else { (0 as u32) }), (if (((hdd_conn_flag::__bf_get_vht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) as i32)) != 0 { (*(vht_cap_info)) } else { (0 as u32) }), (if (((hdd_conn_flag::__bf_get_hs20_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) as i32)) != 0 { ((sDot11fIEhs20vendor_ie::__bf_get_release_num((((&raw mut (*(conn_info)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) as i32) } else { (0 as i32) }));
}

// source line 164
unsafe extern "C" fn hdd_handle_ipa_sta_mlo_disconn(mut link_info: *mut wlan_hdd_link_info, mut sta_ctx: *mut hdd_station_ctx, mut mac_addr: *mut *mut u8) -> bool {
    let mut status: u32 = __wlan_hdd_validate_mac_address((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr), ((b"hdd_handle_ipa_sta_mlo_disconn\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    (*(mac_addr)) = (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8);
    return ((1 as i32)) != 0;
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __hdd_cm_disconnect_handler_pre_user_update(mut link_info: *mut wlan_hdd_link_info) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut time_buffer_size: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_stop_tsf_sync(adapter);
    time_buffer_size = (((24u64)) as u32);
    qdf_mem_zero((((((&raw mut ((*(sta_ctx)).conn_info).connect_time)) as *mut u8)) as *mut core::ffi::c_void), time_buffer_size);
    if (((((ucfg_ipa_is_enabled()) as i32)) != 0) && ((((hdd_handle_ipa_sta_mlo_disconn(link_info, sta_ctx, (((&raw mut (mac_addr))) as *mut *mut u8))) as i32)) != 0)) {
        ucfg_ipa_wlan_evt((*(hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*(link_info)).vdev_id, (((5 as i32)) as u32), ((mac_addr) as *const u8), ((0 as i32)) != 0);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"__hdd_cm_disconnect_handler_pre_user_update\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_periodic_sta_stats_stop(vdev);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__hdd_cm_disconnect_handler_pre_user_update\0".as_ptr()) as *const u8));
    }
    wlan_hdd_auto_shutdown_enable(hdd_ctx, ((1 as i32)) != 0);
    hdd_wmm_dscp_initial_state(adapter);
    wlan_deregister_txrx_packetdump((0 as u8));
    hdd_place_marker(adapter, ((b"DISCONNECTED\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
}

// source line 231
unsafe extern "C" fn hdd_reset_sta_keep_alive_interval(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context) {
    let mut device_mode: u32 = (*((*(link_info)).adapter)).device_mode;
    let mut keep_alive_interval: u32 = 0 as u32;
    if (!(((*((*(link_info)).adapter)).keep_alive_interval) != 0)) {
        return;
    }
    if ((device_mode) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not supported for device mode %s = \0".as_ptr()) as *const u8), device_mode_to_string(device_mode));
        return;
    }
    if (!(wlan_vdev_mlme_get_is_mlo_link((*(hdd_ctx)).psoc, (*(link_info)).vdev_id))) {
        wlan_hdd_save_sta_keep_alive_interval((*(link_info)).adapter, (0 as u16));
    }
    ucfg_mlme_get_sta_keep_alive_period((*(hdd_ctx)).psoc, (((&raw mut (keep_alive_interval))) as *mut u32));
    hdd_vdev_send_sta_keep_alive_interval(link_info, hdd_ctx, ((keep_alive_interval) as u16));
}

// source line 265
unsafe extern "C" fn hdd_clear_conn_info_roam_count(mut adapter: *mut hdd_adapter) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            if (!(!(hdd_sta_ctx).is_null())) {
                continue '__kf_loop_1;
            }
            ((*(hdd_sta_ctx)).conn_info).roam_count = (0 as u32);
        }
    }
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __hdd_cm_disconnect_handler_post_user_update(mut link_info: *mut wlan_hdd_link_info, mut vdev: *mut wlan_objmgr_vdev, mut source: u32) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut link_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut is_link_switch: bool = wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev);
    mac_handle = (*(hdd_ctx)).mac_handle;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    ucfg_p2p_status_disconnect(vdev);
    hdd_cfr_disconnect(vdev);
    ucfg_cm_ft_reset(vdev);
    ucfg_cm_reset_key((*(hdd_ctx)).pdev, (*(link_info)).vdev_id);
    hdd_clear_roam_profile_ie(adapter);
    wlan_hdd_reset_bcn_rssi_history_stats(link_info);
    if (((*(adapter)).device_mode) == ((0 as u32))) {
        wlan_crypto_reset_vdev_params(vdev);
    }
    hdd_remove_beacon_filter(hdd_ctx, (*(link_info)).vdev_id);
    if sme_is_beacon_report_started(mac_handle, (((*(link_info)).vdev_id) as u32)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending beacon pause indication to userspace\0".as_ptr()) as *const u8));
        hdd_beacon_recv_pause_indication(((hdd_ctx) as *mut opaque_hdd_handle), (*(link_info)).vdev_id, (((19 as i32)) as u32), ((1 as i32)) != 0);
    }
    if (((((*(adapter)).device_mode) == ((0 as u32)))) && ((((hdd_mlo_adapter_info::__bf_get_is_ml_adapter((((&raw mut (*(adapter)).mlo_adapter_info)) as *const hdd_mlo_adapter_info))) as i32)) != 0)) {
        link_adapter = hdd_get_assoc_link_adapter(adapter);
        if !(link_adapter).is_null() {
            link_sta_ctx = (((&raw mut ((*((*(link_adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
            hdd_conn_remove_connect_info(link_sta_ctx);
        }
    }
    if (!(is_link_switch)) {
        hdd_conn_remove_connect_info(sta_ctx);
        if ((source) != ((((15 as i32)) as u32))) {
            hdd_wmm_adapter_clear(adapter);
            hdd_adapter_reset_station_ctx(adapter);
        } else {
            hdd_cm_clear_ieee_link_id(link_info, ((0 as i32)) != 0);
        }
    }
    ucfg_dp_remove_conn_info(vdev);
    if (sme_cli_set_command((((*(link_info)).vdev_id) as i32), (44 as i32), (((*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_ENABLE_FW_RTS_PROFILE_internal) as u32), (1 as i32))) != 0 {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to set RTS_PROFILE\0".as_ptr()) as *const u8));
    }
    hdd_init_scan_reject_params(hdd_ctx);
    ucfg_pmo_flush_gtk_offload_req(vdev);
    if (((((0 as u32)) == ((*(adapter)).device_mode))) || ((((((2 as i32)) as u32)) == ((*(adapter)).device_mode)))) {
        sme_ps_disable_auto_ps_timer(mac_handle, (((*(link_info)).vdev_id) as u32));
        (*(adapter)).send_mode_change = ((1 as i32)) != 0;
    }
    wlan_hdd_clear_link_layer_stats(adapter);
    ucfg_dp_reset_cont_txtimeout_cnt(vdev);
    ucfg_dp_clear_net_dev_stats((*(adapter)).dev);
    ucfg_dp_nud_reset_tracking(vdev);
    hdd_reset_limit_off_chan(adapter);
    if (!(is_link_switch)) {
        hdd_reset_sta_keep_alive_interval(link_info, hdd_ctx);
    }
    hdd_cm_print_bss_info(sta_ctx);
    hdd_clear_conn_info_roam_count(adapter);
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset_mscs_params(mut link_info: *mut wlan_hdd_link_info) {
    mlme_set_is_mscs_req_sent((*(link_info)).vdev, ((0 as i32)) != 0);
    (*(link_info)).mscs_counter = (0 as u32);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cm_issue_disconnect(mut link_info: *mut wlan_hdd_link_info, mut reason: u32, mut sync: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((88 as i32)) as u32), ((b"wlan_hdd_cm_issue_disconnect\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_place_marker(adapter, ((b"TRY TO DISCONNECT\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    reset_mscs_params(link_info);
    hdd_conn_set_authenticated(link_info, (0 as u8));
    wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
    qdf_rtpm_sync_resume();
    wlan_rec_debug_log((((1 as i32)) as u32), (*(link_info)).vdev_id, (((22 as i32)) as u8), (0 as u16), (((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), reason);
    if sync {
        status = ((osif_cm_disconnect_sync(vdev, ((reason) as u16))) as u32);
    } else {
        status = ((osif_cm_disconnect((*(adapter)).dev, vdev, ((reason) as u16))) as u32);
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((88 as i32)) as u32), ((b"wlan_hdd_cm_issue_disconnect\0".as_ptr()) as *const u8));
    return status;
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cm_disconnect(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut reason: u16) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (*(adapter)).deflink;
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_disconnect\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cm_disconnect\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"wlan_hdd_cm_disconnect\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(hdd_ctx)).is_wiphy_suspended {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: wiphy is suspended retry disconnect\0".as_ptr()) as *const u8), ((b"wlan_hdd_cm_disconnect\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((11 as i32)).wrapping_neg();
    }
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((34 as i32)) as u16), (*(link_info)).vdev_id, ((reason) as u32));
    hdd_print_netdev_txq_status(dev);
    if ((((reason) as i32)) == ((3 as i32))) {
        qdf_dp_trace_dump_all((((100 as i32)) as u32), (((255 as i32)) as u8));
    }
    status = wlan_hdd_cm_issue_disconnect(link_info, ((reason) as u32), ((1 as i32)) != 0);
    return qdf_status_to_os_return(status);
}

// source line 475
unsafe extern "C" fn hdd_cm_disconnect_complete_pre_user_update(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_disconnect_complete_pre_user_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_disconnect_complete_pre_user_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_disconnect_complete_pre_user_update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    adapter = (*(link_info)).adapter;
    hdd_conn_set_authenticated(link_info, (0 as u8));
    hdd_napi_serialize((0 as i32));
    hdd_disable_and_flush_mc_addr_list(adapter, (((8 as i32)) as u32));
    __hdd_cm_disconnect_handler_pre_user_update(link_info);
    hdd_handle_disassociation_event(link_info, (((&raw mut (((*(rsp)).req).req).bssid)) as *mut qdf_mac_addr));
    wlan_rec_debug_log((((1 as i32)) as u32), (*(link_info)).vdev_id, (((23 as i32)) as u8), (0 as u16), (((((&raw mut ((((*(rsp)).req).req).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*(rsp)).req).cm_id, (((((((*(rsp)).req).req).reason_code) << (((16 as i32)) as u32))) | ((((*(rsp)).req).req).source)));
    wlan_hdd_set_tx_flow_info();
    (*(adapter)).last_disconnect_reason = osif_cm_mac_to_qca_reason((((*(rsp)).req).req).reason_code);
    hdd_set_disconnect_link_info_cb((*(link_info)).vdev_id, ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 526
unsafe extern "C" fn hdd_cm_set_default_wlm_mode(mut adapter: *mut hdd_adapter) {
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut reset: bool = false;
    let mut def_level: u8 = 0 as u8;
    let mut client_id_bitmap: u32 = 0 as u32;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_set_default_wlm_mode\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mlme_cfg_get_wlm_reset((*(hdd_ctx)).psoc, (((&raw mut (reset))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wlm reset flag\0".as_ptr()) as *const u8), ((b"hdd_cm_set_default_wlm_mode\0".as_ptr()) as *const u8));
        return;
    }
    if (!(reset)) {
        return;
    }
    status = ucfg_mlme_cfg_get_wlm_level((*(hdd_ctx)).psoc, (((&raw mut (def_level))) as *mut u8));
    if (((0 as u32)) != (status)) {
        def_level = (((1 as i32)) as u8);
    }
    if hdd_get_multi_client_ll_support(adapter) {
        client_id_bitmap = ((wlan_hdd_get_client_id_bitmap(adapter)) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"client_id_bitmap: 0x%x\0".as_ptr()) as *const u8), client_id_bitmap);
        status = wlan_hdd_set_wlm_latency_level(adapter, ((def_level) as u16), client_id_bitmap, ((1 as i32)) != 0);
        wlan_hdd_deinit_multi_client_info_table(adapter);
    } else {
        status = sme_set_wlm_latency_level((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u16), ((def_level) as u16), (0 as u32), ((0 as i32)) != 0);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"reset wlm mode %x on disconnection\0".as_ptr()) as *const u8), ((def_level) as i32));
            (*(adapter)).latency_level = ((def_level) as u16);
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reset wlm mode failed: %d\0".as_ptr()) as *const u8), ((b"hdd_cm_set_default_wlm_mode\0".as_ptr()) as *const u8), status);
        }
    }
}

// source line 579
unsafe extern "C" fn hdd_cm_reset_udp_qos_upgrade_config(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut reset: bool = false;
    let mut status: u32 = 0 as u32;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_reset_udp_qos_upgrade_config\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mlme_cfg_get_wlm_reset((*(hdd_ctx)).psoc, (((&raw mut (reset))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get the wlm reset flag\0".as_ptr()) as *const u8), ((b"hdd_cm_reset_udp_qos_upgrade_config\0".as_ptr()) as *const u8));
        return;
    }
    if reset {
        (*(adapter)).upgrade_udp_qos_threshold = (((1 as i32)) as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"UDP packets qos upgrade to: %d\0".as_ptr()) as *const u8), (((*(adapter)).upgrade_udp_qos_threshold) as i32));
    }
}

// source line 604
#[inline(always)]
unsafe extern "C" fn get_max_bw() -> u32 {
    let mut max_bw: u32 = wma_get_orig_eht_ch_width();
    if ((max_bw) == ((((4 as i32)) as u32))) {
        return (((5 as i32)) as u32);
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

// source line 621
unsafe extern "C" fn wlan_hdd_re_enable_320mhz_6g_conection(mut hdd_ctx: *mut hdd_context, mut assoc_ch_width: u32) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl((*(hdd_ctx)).psoc, ((b"wlan_hdd_re_enable_320mhz_6g_conection\0".as_ptr()) as *const u8), (((626 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    if ((assoc_ch_width) == ((((7 as i32)) as u32))) {
        sDot11fIEeht_cap::__bf_set_support_320mhz_6ghz((((&raw mut (((*(mlme_obj)).cfg).eht_caps).dot11_eht_cap)) as *mut sDot11fIEeht_cap), (((1 as i32)) as u32));
    }
}

// source line 662
unsafe extern "C" fn hdd_cm_restore_ch_width(mut vdev: *mut wlan_objmgr_vdev, mut link_info: *mut wlan_hdd_link_info) {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut max_bw: u32 = 0 as u32;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut link_id: u8 = (((255 as i32)) as u8);
    let mut ret: i32 = 0 as i32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut assoc_ch_width: u32 = 0 as u32;
    let mut cb_mode: u32 = 0 as u32;
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        return;
    }
    assoc_ch_width = (((*(mlme_priv)).connect_info).assoc_chan_info).assoc_ch_width;
    if (((!(ucfg_mlme_is_chwidth_with_notify_supported((*(hdd_ctx)).psoc)))) || (((assoc_ch_width) == ((((8 as i32)) as u32))))) {
        return;
    }
    cm_update_associated_ch_info(vdev, ((0 as i32)) != 0);
    if (((*(des_chan)).ch_width) != (assoc_ch_width)) {
        wlan_hdd_re_enable_320mhz_6g_conection(hdd_ctx, assoc_ch_width);
    }
    wlan_mlme_get_channel_bonding_5ghz((*(hdd_ctx)).psoc, (((&raw mut (cb_mode))) as *mut u32));
    if ((((cb_mode) == ((0 as u32)))) && ((!(wlan_reg_is_24ghz_ch_freq((((*(des_chan)).ch_freq) as u32)))))) {
        max_bw = cb_mode;
    } else {
        max_bw = get_max_bw();
    }
    ret = hdd_set_mac_chan_width(link_info, max_bw, link_id, ((1 as i32)) != 0);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d : fail to set max ch width\0".as_ptr()) as *const u8), ((b"hdd_cm_restore_ch_width\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d : updated ch width to: %d on disconnection\0".as_ptr()) as *const u8), ((vdev_id) as i32), max_bw);
}

// source line 710
unsafe extern "C" fn hdd_cm_disconnect_complete_post_user_update(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_disconnect_complete_post_user_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_disconnect_complete_post_user_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_disconnect_complete_post_user_update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    adapter = (*(link_info)).adapter;
    if (((*(adapter)).device_mode) == ((0 as u32))) {
        hdd_ftm_time_sync_sta_state_notify(adapter, (((1 as i32)) as u32));
    }
    hdd_cm_restore_ch_width(vdev, link_info);
    if (((((*(rsp)).req).req).source) != ((((17 as i32)) as u32))) {
        hdd_cm_set_default_wlm_mode(adapter);
    }
    __hdd_cm_disconnect_handler_post_user_update(link_info, vdev, (((*(rsp)).req).req).source);
    wlan_twt_concurrency_update(hdd_ctx);
    hdd_cm_reset_udp_qos_upgrade_config(adapter);
    ucfg_mlme_set_ml_link_control_mode((*(hdd_ctx)).psoc, ((*(vdev)).vdev_objmgr).vdev_id, (0 as u8));
    return (0 as u32);
}

// source line 762
unsafe extern "C" fn wlan_hdd_runtime_pm_wow_disconnect_handler(mut hdd_ctx: *mut hdd_context) {
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut is_any_sta_connected: bool = hdd_is_any_sta_connected(hdd_ctx);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_runtime_pm_wow_disconnect_handler\0".as_ptr()) as *const u8));
        return;
    }
    hif_ctx = ((__cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_runtime_pm_wow_disconnect_handler\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_runtime_pm_wow_disconnect_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (!(is_any_sta_connected)) {
        hif_rtpm_restore_autosuspend_delay();
    }
    if (((((is_any_sta_connected) as i32)) != 0) || ((((hdd_is_any_cli_connected(hdd_ctx)) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"active connections: runtime pm prevented: %d\0".as_ptr()) as *const u8), (((*(hdd_ctx)).runtime_pm_prevented) as i32));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Runtime allowed : %d\0".as_ptr()) as *const u8), (((*(hdd_ctx)).runtime_pm_prevented) as i32));
    qdf_spin_lock_irqsave((((&raw mut (*(hdd_ctx)).pm_qos_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_runtime_pm_wow_disconnect_handler\0".as_ptr()) as *const u8));
    if (*(hdd_ctx)).runtime_pm_prevented {
        qdf_rtpm_put((((4 as i32)) as u8), (((1 as i32)) as u32));
        (*(hdd_ctx)).runtime_pm_prevented = ((0 as i32)) != 0;
    }
    qdf_spin_unlock_irqrestore((((&raw mut (*(hdd_ctx)).pm_qos_lock)) as *mut qdf_spinlock));
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_disconnect_complete(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp, mut r#type: u32) -> u32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_disconnect_complete\0".as_ptr()) as *const u8))) as *mut hdd_context);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            return hdd_cm_disconnect_complete_pre_user_update(vdev, rsp);
        },
        0 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Wifi disconnected: vdev id %d\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
            wlan_hdd_runtime_pm_wow_disconnect_handler(hdd_ctx);
            return hdd_cm_disconnect_complete_post_user_update(vdev, rsp);
        },
        _ => '__kf_sw_1: {
            hdd_cm_disconnect_complete_pre_user_update(vdev, rsp);
            hdd_cm_disconnect_complete_post_user_update(vdev, rsp);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_netif_queue_control(mut vdev: *mut wlan_objmgr_vdev, mut action: u32, mut reason: u32) -> u32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_netif_queue_control\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_netif_queue_control\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cm_netif_queue_control\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    wlan_hdd_netif_queue_control((*(link_info)).adapter, action, reason);
    return (0 as u32);
}

// source line 847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_napi_serialize_control(mut action: bool) -> u32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cm_napi_serialize_control\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_cm_napi_serialize_control\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    hdd_napi_serialize(((action) as i32));
    if (!(action)) {
        hdd_init_scan_reject_params(hdd_ctx);
    }
    return (0 as u32);
}

