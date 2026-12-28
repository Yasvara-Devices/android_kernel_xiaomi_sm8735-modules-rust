// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_softap_tx_rx
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_softap_tx_rx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ipa_update_rx_mcbc_stats(mut adapter: *mut hdd_adapter, mut skb: *mut sk_buff) {
    let mut hdd_sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut src_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    src_mac = ((((*(skb)).data).wrapping_offset(((6 as i32)) as isize)) as *mut qdf_mac_addr);
    hdd_sta_info = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (*(src_mac)).bytes)) as *mut u8)) as *const u8), (((30 as i32)) as u32), (((3 as i32)) as u32));
    if (!(!(hdd_sta_info).is_null())) {
        return;
    }
    if qdf_nbuf_data_is_ipv4_mcast_pkt((*(skb)).data) {
        { let __lp = ((&raw mut (*(hdd_sta_info)).rx_mc_bc_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    eh = ((qdf_nbuf_data(skb)) as *mut qdf_ether_header_t);
    if (((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
        { let __lp = ((&raw mut (*(hdd_sta_info)).rx_mc_bc_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (hdd_sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((30 as i32)) as u32));
}

// source line 203
unsafe extern "C" fn __hdd_softap_hard_start_xmit(mut skb: *mut sk_buff, mut dev: *mut net_device) {
    let mut ac: u32 = (((1 as i32)) as u32);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut stats: *mut hdd_tx_rx_stats = (((&raw mut ((*((*(adapter)).deflink)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    let mut cpu: i32 = qdf_get_smp_processor_id();
    let mut status: u32 = 0 as u32;
    osif_dp_mark_pkt_type(skb);
    hdd_tx_latency_record_ingress_ts(adapter, skb);
    ac = (((*((((&raw const (hdd_qdisc_ac_to_tl_ac))) as *const u8)).wrapping_offset(((*(skb)).queue_mapping) as isize))) as u32);
    { let __lp = ((((((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).tx_classified_ac)) as *mut u32)).wrapping_offset((ac) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    status = ucfg_dp_softap_start_xmit(skb, (*((*(adapter)).deflink)).vdev);
    if (((0 as u32)) != (status)) {
        { let __lp = ((((((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).tx_dropped_ac)) as *mut u32)).wrapping_offset((ac) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    }
    netif_trans_update(dev);
    wlan_hdd_sar_unsolicited_timer_start(hdd_ctx);
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_hard_start_xmit(mut skb: *mut sk_buff, mut net_dev: *mut net_device) -> i32 {
    __hdd_softap_hard_start_xmit(skb, net_dev);
    return (0 as i32);
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_ipa_start_xmit(mut nbuf: *mut sk_buff, mut dev: *mut net_device) -> u32 {
    if (((0 as i32)) == (hdd_softap_hard_start_xmit(nbuf, dev))) {
        return (0 as u32);
    } else {
        return (((16 as i32)) as u32);
    }
    0 as u32
}

// source line 249
unsafe extern "C" fn __hdd_softap_tx_timeout(mut dev: *mut net_device) {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut txq: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    let mut i: i32 = 0 as i32;
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((60 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Recovery in Progress. Ignore!!!\0".as_ptr()) as *const u8), ((b"__hdd_softap_tx_timeout\0".as_ptr()) as *const u8));
        return;
    }
    if (*(hdd_ctx)).hdd_wlan_suspended {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"wlan is suspended, ignore timeout\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((60 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transmission timeout occurred jiffies %lu\0".as_ptr()) as *const u8), ((b"__hdd_softap_tx_timeout\0".as_ptr()) as *const u8), core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dev)).num_tx_queues))) { break '__kf_loop_1; }
            txq = netdev_get_tx_queue(((dev) as *const net_device), ((i) as u32));
            qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"Queue: %d status: %d txq->trans_start: %lu\0".as_ptr()) as *const u8), i, ((netif_tx_queue_stopped(((txq) as *const netdev_queue))) as i32), (*(txq)).trans_start);
        }
    }
    wlan_hdd_display_adapter_netif_queue_history(adapter);
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"__hdd_softap_tx_timeout\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_softap_tx_timeout(vdev);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__hdd_softap_tx_timeout\0".as_ptr()) as *const u8));
    }
    qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"carrier state: %d\0".as_ptr()) as *const u8), ((netif_carrier_ok(((dev) as *const net_device))) as i32));
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_tx_timeout(mut net_dev: *mut net_device, mut txqueue: u32) {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_softap_tx_timeout\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __hdd_softap_tx_timeout(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_softap_tx_timeout\0".as_ptr()) as *const u8));
}

// source line 317
unsafe extern "C" fn hdd_reset_sta_info_during_reattach(mut sta_info: *mut hdd_station_info) {
    (*(sta_info)).in_use = ((0 as i32)) != 0;
    (*(sta_info)).sta_id = (0 as u8);
    (*(sta_info)).sta_type = (0 as u32);
    qdf_mem_zero((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    (*(sta_info)).peer_state = (0 as u32);
    (*(sta_info)).is_qos_enabled = ((0 as i32)) != 0;
    (*(sta_info)).is_deauth_in_progress = ((0 as i32)) != 0;
    (*(sta_info)).nss = (0 as u8);
    (*(sta_info)).rate_flags = (0 as u32);
    (*(sta_info)).ecsa_capable = (0 as u8);
    (*(sta_info)).max_phy_rate = (0 as u32);
    (*(sta_info)).tx_packets = (0 as u32);
    (*(sta_info)).tx_bytes = (0 as u64);
    (*(sta_info)).rx_packets = (0 as u32);
    (*(sta_info)).rx_bytes = (0 as u64);
    (*(sta_info)).last_tx_rx_ts = (0 as u64);
    (*(sta_info)).assoc_ts = (0 as u64);
    (*(sta_info)).disassoc_ts = (0 as u64);
    (*(sta_info)).tx_rate = (0 as u32);
    (*(sta_info)).rx_rate = (0 as u32);
    (*(sta_info)).ampdu = ((0 as i32)) != 0;
    (*(sta_info)).sgi_enable = ((0 as i32)) != 0;
    (*(sta_info)).tx_stbc = ((0 as i32)) != 0;
    (*(sta_info)).rx_stbc = ((0 as i32)) != 0;
    (*(sta_info)).ch_width = (0 as u32);
    (*(sta_info)).mode = (0 as u8);
    (*(sta_info)).max_supp_idx = (0 as u8);
    (*(sta_info)).max_ext_idx = (0 as u8);
    (*(sta_info)).max_mcs_idx = (0 as u8);
    (*(sta_info)).rx_mcs_map = (0 as u8);
    (*(sta_info)).tx_mcs_map = (0 as u8);
    (*(sta_info)).freq = (0 as u32);
    (*(sta_info)).dot11_mode = (0 as u8);
    (*(sta_info)).ht_present = ((0 as i32)) != 0;
    (*(sta_info)).vht_present = ((0 as i32)) != 0;
    qdf_mem_zero((((((&raw mut (*(sta_info)).ht_caps)) as *mut ieee80211_ht_cap)) as *mut core::ffi::c_void), (((26u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(sta_info)).vht_caps)) as *mut ieee80211_vht_cap)) as *mut core::ffi::c_void), (((12u64)) as u32));
    (*(sta_info)).reason_code = (0 as u32);
    (*(sta_info)).rssi = (0 as i8);
    (*(sta_info)).dhcp_phase = (0 as u32);
    (*(sta_info)).dhcp_nego_status = (0 as u32);
    (*(sta_info)).capability = (0 as u16);
    (*(sta_info)).support_mode = (0 as u8);
    (*(sta_info)).rx_retry_cnt = (0 as u32);
    (*(sta_info)).rx_mc_bc_cnt = (0 as u32);
    if (((*(sta_info)).assoc_req_ies).len) != 0 {
        __qdf_mem_free(((((*(sta_info)).assoc_req_ies).ptr) as *mut core::ffi::c_void));
        ((*(sta_info)).assoc_req_ies).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(sta_info)).assoc_req_ies).len = (0 as u32);
    }
    (*(sta_info)).pending_eap_frm_type = (0 as u64);
}

// source line 387
unsafe extern "C" fn hdd_sta_info_re_attach(mut sta_info_container: *mut hdd_sta_info_obj, mut sta_info: *mut hdd_station_info, mut sta_mac: *mut qdf_mac_addr) -> u32 {
    if (((!(!(sta_info_container).is_null()))) || ((!(!(sta_info).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_sta_info_re_attach\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_sta_info_re_attach\0".as_ptr()) as *const u8));
    if (*(sta_info)).is_attached {
        qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta info is already attached\0".as_ptr()) as *const u8), ((b"hdd_sta_info_re_attach\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    hdd_reset_sta_info_during_reattach(sta_info);
    hdd_take_sta_info_ref(sta_info_container, sta_info, ((0 as i32)) != 0, (((28 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((sta_mac) as *const core::ffi::c_void), (((6u64)) as u32));
    (*(sta_info)).is_attached = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_init_tx_rx_sta(mut link_info: *mut wlan_hdd_link_info, mut sta_mac: *mut qdf_mac_addr) -> u32 {
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut status: u32 = 0 as u32;
    sta_info = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (*(sta_mac)).bytes)) as *mut u8)) as *const u8), (((6 as i32)) as u32), (((1 as i32)) as u32));
    if !(sta_info).is_null() {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Reinit of in use station %pM\0".as_ptr()) as *const u8), ((b"hdd_softap_init_tx_rx_sta\0".as_ptr()) as *const u8), (((&raw mut (*(sta_mac)).bytes)) as *mut u8));
        status = hdd_sta_info_re_attach((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, sta_mac);
        hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((6 as i32)) as u32));
        return status;
    }
    sta_info = ((__qdf_mem_malloc((512u64), ((b"hdd_softap_init_tx_rx_sta\0".as_ptr()) as *const u8), (((438 as i32)) as u32))) as *mut hdd_station_info);
    if (!(!(sta_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(sta_info)).is_deauth_in_progress = ((0 as i32)) != 0;
    (*(sta_info)).link_info = link_info;
    qdf_mem_copy((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((sta_mac) as *const core::ffi::c_void), (((6u64)) as u32));
    status = hdd_sta_info_attach((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach station: %pM\0".as_ptr()) as *const u8), ((b"hdd_softap_init_tx_rx_sta\0".as_ptr()) as *const u8), (((&raw mut (*(sta_mac)).bytes)) as *mut u8));
        __qdf_mem_free(((sta_info) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_deregister_sta(mut adapter: *mut hdd_adapter, mut sta_info: *mut *mut hdd_station_info) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut sta: *mut hdd_station_info = (*(sta_info));
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL adapter\0".as_ptr()) as *const u8), ((b"hdd_softap_deregister_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter magic\0".as_ptr()) as *const u8), ((b"hdd_softap_deregister_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(sta).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid station\0".as_ptr()) as *const u8), ((b"hdd_softap_deregister_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"hdd_softap_deregister_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((((((((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
        mac_addr = (((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr);
    } else {
        if (((((wlan_vdev_mlme_is_mlo_vdev((*((*(adapter)).deflink)).vdev)) as i32)) != 0) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(sta)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
            mac_addr = (((&raw mut (*(sta)).mld_addr)) as *mut qdf_mac_addr);
        } else {
            mac_addr = (((&raw mut (*(sta)).sta_mac)) as *mut qdf_mac_addr);
        }
    }
    if ucfg_ipa_is_enabled() {
        if ((ucfg_ipa_wlan_evt((*(hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*((*(adapter)).deflink)).vdev_id, (((1 as i32)) as u32), (((((&raw mut (*(mac_addr)).bytes)) as *mut u8)) as *const u8), ((0 as i32)) != 0)) != ((0 as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"WLAN_CLIENT_DISCONNECT event failed\0".as_ptr()) as *const u8));
        }
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"hdd_softap_deregister_sta\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    ucfg_dp_del_latency_critical_client(vdev, (((*(sta)).dot11_mode) as u32));
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_softap_deregister_sta\0".as_ptr()) as *const u8));
    ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
    if (((!((((((((((((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && ((((((*(sta)).dot11_mode) as i32)) < ((7 as i32))))) {
        { let __lp = ((((((&raw mut (*(ap_ctx)).client_count)) as *mut u16)).wrapping_offset(((*(sta)).dot11_mode) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    hdd_sta_info_detach((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta))) as *mut *mut hdd_station_info));
    ucfg_mlme_update_oce_flags((*(hdd_ctx)).pdev);
    return (0 as u32);
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_register_sta(mut link_info: *mut wlan_hdd_link_info, mut auth_required: bool, mut privacy_required: bool, mut sta_mac: *mut qdf_mac_addr, mut event: *mut sap_StationAssocReassocCompleteEvent_s) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut txrx_desc: ol_txrx_desc_type = { let mut __init: ol_txrx_desc_type = core::mem::zeroed();
__init.is_qos_enabled = (0 as u8);
__init };
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut txrx_ops: ol_txrx_ops = core::mem::zeroed::<ol_txrx_ops>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_softap_register_sta\0".as_ptr()) as *const u8));
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut wmm_enabled: bool = ((0 as i32)) != 0;
    let mut dot11mode: u32 = (((7 as i32)) as u32);
    let mut is_macaddr_broadcast: bool = ((0 as i32)) != 0;
    let mut ch_width: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if !(event).is_null() {
        wmm_enabled = (*(event)).wmmEnabled;
        dot11mode = hdd_convert_dot11mode_from_phymode(((((*(event)).chan_info).info) as i32));
    }
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    if qdf_is_macaddr_broadcast(((sta_mac) as *const qdf_mac_addr)) {
        if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev((*((*(adapter)).deflink)).vdev)) as i32)) != 0)) {
            qdf_mem_copy((((((&raw mut (txrx_desc).peer_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            qdf_mem_copy((((((&raw mut (txrx_desc).peer_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        is_macaddr_broadcast = ((1 as i32)) != 0;
    } else {
        qdf_mem_copy((((((&raw mut (txrx_desc).peer_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((sta_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    qdf_status = hdd_softap_init_tx_rx_sta(link_info, sta_mac);
    sta_info = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (*(sta_mac)).bytes)) as *mut u8)) as *const u8), (((8 as i32)) as u32), (((1 as i32)) as u32));
    if (!(!(sta_info).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA not found\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (txrx_desc).is_qos_enabled = ((wmm_enabled) as u8);
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_softap_register_sta\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    ucfg_dp_add_latency_critical_client(vdev, dot11mode);
    if is_macaddr_broadcast {
        qdf_mem_zero((((((&raw mut (txrx_ops))) as *mut ol_txrx_ops)) as *mut core::ffi::c_void), (((168u64)) as u32));
        ((txrx_ops).tx).tx_classify_critical_pkt_cb = Some(hdd_wmm_classify_pkt_cb);
        ucfg_dp_softap_register_txrx_ops(vdev, (((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_softap_register_sta\0".as_ptr()) as *const u8));
    ch_width = ucfg_mlme_get_peer_ch_width((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8));
    (txrx_desc).bw = hdd_convert_ch_width_to_cdp_peer_bw(ch_width);
    qdf_status = cdp_peer_register(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (txrx_desc))) as *mut ol_txrx_desc_type));
    if (!((((0 as u32)) == (qdf_status)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d cdp_peer_register() failed to register.  Status = %d [0x%08X]\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), qdf_status, qdf_status);
        hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((8 as i32)) as u32));
        return qdf_status;
    }
    (*(sta_info)).is_qos_enabled = wmm_enabled;
    if (!(auth_required)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d open/shared/FILS auth STA %pM Changing TL state to AUTHENTICATED at Join time\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8));
        qdf_status = hdd_change_peer_state(link_info, (((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8), (((3 as i32)) as u32));
        (*(sta_info)).peer_state = (((3 as i32)) as u32);
        if (!(qdf_is_macaddr_broadcast(((sta_mac) as *const qdf_mac_addr)))) {
            qdf_status = wlan_hdd_send_sta_authorized_event(adapter, hdd_ctx, ((sta_mac) as *const qdf_mac_addr));
        }
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d ULA auth STA %pM Changing TL state to CONNECTED at Join time\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8));
        qdf_status = hdd_change_peer_state(link_info, (((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8), (((2 as i32)) as u32));
        (*(sta_info)).peer_state = (((2 as i32)) as u32);
    }
    if (((!(qdf_is_macaddr_broadcast(((sta_mac) as *const qdf_mac_addr))))) && (((dot11mode) < ((((7 as i32)) as u32))))) {
        { let __lp = ((((((&raw mut (*(ap_ctx)).client_count)) as *mut u16)).wrapping_offset((dot11mode) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((8 as i32)) as u32));
    if is_macaddr_broadcast {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Enabling queues\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        wlan_hdd_netif_queue_control(adapter, (((5 as i32)) as u32), (((1 as i32)) as u32));
    }
    ucfg_mlme_update_oce_flags((*(hdd_ctx)).pdev);
    ucfg_twt_init_context((*(hdd_ctx)).psoc, sta_mac, (((255 as i32)) as u8));
    return qdf_status;
}

// source line 679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_register_bc_sta(mut link_info: *mut wlan_hdd_link_info, mut privacy_required: bool) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut broadcast_macaddr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sta_id: u8 = 0 as u8;
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sta_id = (*(ap_ctx)).broadcast_sta_id;
    if ((((sta_id) as i32)) >= ((41 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error: Invalid sta_id: %u\0".as_ptr()) as *const u8), ((b"hdd_softap_register_bc_sta\0".as_ptr()) as *const u8), ((sta_id) as i32));
        return qdf_status;
    }
    qdf_status = hdd_softap_register_sta(link_info, ((0 as i32)) != 0, privacy_required, (((&raw mut (broadcast_macaddr))) as *mut qdf_mac_addr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationAssocReassocCompleteEvent_s));
    return qdf_status;
}

// source line 701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_stop_bss(mut adapter: *mut hdd_adapter) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut indoor_chnl_marking: u8 = (0 as u8);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = ucfg_policy_mgr_get_indoor_chnl_marking((*(hdd_ctx)).psoc, (((&raw mut (indoor_chnl_marking))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get indoor channel marking, using default\0".as_ptr()) as *const u8), ((b"hdd_softap_stop_bss\0".as_ptr()) as *const u8));
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_softap_stop_bss\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((25 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((25 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_softap_stop_bss\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((25 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
            if !(!(sta_info).is_null()) { break '__kf_loop_1; }
            status = hdd_softap_deregister_sta(adapter, (((&raw mut (sta_info))) as *mut *mut hdd_station_info));
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((25 as i32)) as u32));
        }
    }
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((!((*((*(hdd_ctx)).config)).disable_channel)))) {
        wlan_hdd_restore_channels(hdd_ctx);
    }
    if (((((indoor_chnl_marking) as i32)) != 0) && ((((*(adapter)).device_mode) == ((((1 as i32)) as u32))))) {
        hdd_update_indoor_channel(hdd_ctx, ((0 as i32)) != 0);
        sme_update_channel_list((*(hdd_ctx)).mac_handle);
    }
    if ucfg_ipa_is_enabled() {
        if ((ucfg_ipa_wlan_evt((*(hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*((*(adapter)).deflink)).vdev_id, (((3 as i32)) as u32), (*((*(adapter)).dev)).dev_addr, ((0 as i32)) != 0)) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WLAN_AP_DISCONNECT event failed\0".as_ptr()) as *const u8), ((b"hdd_softap_stop_bss\0".as_ptr()) as *const u8));
        }
    }
    if (sme_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (44 as i32), (((*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_ENABLE_FW_RTS_PROFILE_internal) as u32), (1 as i32))) != 0 {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to set RTS_PROFILE\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 767
unsafe extern "C" fn hdd_softap_change_per_sta_state(mut link_info: *mut wlan_hdd_link_info, mut sta_mac: *mut qdf_mac_addr, mut state: u32) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_put_ref: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*((*(link_info)).adapter)).dev)).name)) as *mut u8));
        sta_info = hdd_get_sta_info_by_mac((((&raw mut (*((*(link_info)).adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (*(sta_mac)).bytes)) as *mut u8)) as *const u8), (((26 as i32)) as u32), (((1 as i32)) as u32));
        if (!(!(sta_info).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to find right station MAC: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(sta_mac)).bytes)) as *mut u8));
            return (((4 as i32)) as u32);
        }
        if qdf_is_macaddr_broadcast((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            qdf_mem_copy((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            qdf_mem_copy((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((sta_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        qdf_status = hdd_change_peer_state(link_info, (((&raw mut (mac_addr).bytes)) as *mut u8), state);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d, Station %pM changed to state %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut (mac_addr).bytes)) as *mut u8), state);
        if (((0 as u32)) != (qdf_status)) {
            break '__lbl_put_ref;
        }
        (*(sta_info)).peer_state = (((3 as i32)) as u32);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_softap_change_per_sta_state\0".as_ptr()) as *const u8));
        if !(vdev).is_null() {
            p2p_peer_authorized(vdev, (((&raw mut (*(sta_mac)).bytes)) as *mut u8));
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_softap_change_per_sta_state\0".as_ptr()) as *const u8));
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_softap_change_per_sta_state\0".as_ptr()) as *const u8));
        }
    } // label: put_ref
    hdd_put_sta_info_ref((((&raw mut (*((*(link_info)).adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((26 as i32)) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return qdf_status;
    0 as u32
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_change_sta_state(mut link_info: *mut wlan_hdd_link_info, mut sta_mac: *mut qdf_mac_addr, mut state: u32) -> u32 {
    let mut mldaddr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = (((4 as i32)) as u32);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    status = hdd_softap_change_per_sta_state(link_info, sta_mac, state);
    if (((0 as u32)) != (status)) {
        return status;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd ctx is null\0".as_ptr()) as *const u8), ((b"hdd_softap_change_sta_state\0".as_ptr()) as *const u8));
        return status;
    }
    peer = wlan_objmgr_get_peer_by_mac((*(hdd_ctx)).psoc, (((&raw mut (*(sta_mac)).bytes)) as *mut u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"peer is null\0".as_ptr()) as *const u8));
        return status;
    }
    mldaddr = ((wlan_peer_mlme_get_mldaddr(peer)) as *mut qdf_mac_addr);
    if ((!(mldaddr).is_null()) && ((!(qdf_is_macaddr_zero(((mldaddr) as *const qdf_mac_addr)))))) {
        status = hdd_softap_change_per_sta_state(link_info, mldaddr, state);
    }
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
    return status;
}

