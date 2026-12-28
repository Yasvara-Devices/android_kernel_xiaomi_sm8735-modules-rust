// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_softap_txrx
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_softap_txrx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 75
#[inline(always)]
unsafe extern "C" fn dp_softap_dump_nbuf(mut nbuf: *mut sk_buff) {
}

// source line 97
unsafe extern "C" fn dp_softap_inspect_tx_eap_pkt(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff, mut tx_comp: bool) {
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut auth_type: u8 = 0 as u8;
    let mut eap_code: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut sta_info: *mut wlan_dp_sta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_sta_info);
    if ((core::hint::likely(((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != ((1 as i32))))) || (((qdf_nbuf_len(nbuf)) < ((((19 as i32)) as u64))))) {
        return;
    }
    if (((((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0))) || ((((cds_is_load_or_unload_in_progress()) as i32)) != 0)) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"Recovery/(Un)load in Progress. Ignore!!!\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(dp_intf)).device_mode) != ((((3 as i32)) as u32))) {
        return;
    }
    if (((*(dp_link)).bss_state) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"BSS intf state is not START\0".as_ptr()) as *const u8));
        return;
    }
    data = qdf_nbuf_data(nbuf);
    auth_type = (*((data).wrapping_offset(((15 as i32)) as isize)));
    if ((((auth_type) as i32)) != ((0 as i32))) {
        return;
    }
    eap_code = (*((data).wrapping_offset(((18 as i32)) as isize)));
    if ((((eap_code) as i32)) != ((4 as i32))) {
        return;
    }
    mac_addr = (((qdf_nbuf_data(nbuf)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize);
    peer = wlan_objmgr_get_peer_by_mac((*((*(dp_intf)).dp_ctx)).psoc, (((&raw mut (*(mac_addr)).bytes)) as *mut u8), (((97 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_tx_eap_pkt\0".as_ptr()) as *const u8));
        return;
    }
    priv_ctx = dp_get_peer_priv_obj(peer);
    if (!(!(priv_ctx).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
        return;
    }
    sta_info = (((&raw mut (*(priv_ctx)).sta_info)) as *mut wlan_dp_sta_info);
    if tx_comp {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: eap_failure frm tx done%pM\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_tx_eap_pkt\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
        qdf_atomic_clear_bit((0 as i32), (((((&raw mut (*(sta_info)).pending_eap_frm_type)) as *mut u64)) as *mut u64));
        qdf_event_set((((&raw mut (*(dp_intf)).qdf_sta_eap_frm_done_event)) as *mut qdf_evt));
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: eap_failure frm tx pending%pM\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_tx_eap_pkt\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
        qdf_event_reset((((&raw mut (*(dp_intf)).qdf_sta_eap_frm_done_event)) as *mut qdf_evt));
        qdf_atomic_set_bit((0 as i32), (((((&raw mut (*(sta_info)).pending_eap_frm_type)) as *mut u64)) as *mut u64));
        __anon_rec_a0a318d712e1::__bf_set_flag_notify_comp((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m)) as *mut __anon_rec_a0a318d712e1), (((1 as i32)) as u8));
    }
    wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_softap_check_wait_for_tx_eap_pkt(mut dp_intf: *mut wlan_dp_intf, mut mac_addr: *mut qdf_mac_addr) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut qdf_status: u32 = 0 as u32;
    if (((*(dp_intf)).device_mode) != ((((3 as i32)) as u32))) {
        return;
    }
    peer = wlan_objmgr_get_peer_by_mac((*((*(dp_intf)).dp_ctx)).psoc, (((&raw mut (*(mac_addr)).bytes)) as *mut u8), (((97 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found\0".as_ptr()) as *const u8), ((b"dp_softap_check_wait_for_tx_eap_pkt\0".as_ptr()) as *const u8));
        return;
    }
    priv_ctx = dp_get_peer_priv_obj(peer);
    if (qdf_atomic_test_bit((0 as i32), (((((&raw mut ((*(priv_ctx)).sta_info).pending_eap_frm_type)) as *mut u64)) as *mut u64))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: eap_failure frm pending%pM\0".as_ptr()) as *const u8), ((b"dp_softap_check_wait_for_tx_eap_pkt\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
        qdf_status = qdf_wait_for_event_completion((((&raw mut (*(dp_intf)).qdf_sta_eap_frm_done_event)) as *mut qdf_evt), (((80 as i32)) as u32));
        if (!((((0 as u32)) == (qdf_status)))) {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"eap_failure tx timeout\0".as_ptr()) as *const u8));
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_post_dhcp_ind(mut dp_link: *mut wlan_dp_link, mut mac_addr: *mut u8, mut dhcp_start: bool) -> i32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut msg: dp_dhcp_ind = core::mem::zeroed::<dp_dhcp_ind>();
    let mut sb_ops: *mut wlan_dp_psoc_sb_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_sb_ops);
    let mut status: u32 = (0 as u32);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Post DHCP indication,sta_mac=%pM ,  start=%u\0".as_ptr()) as *const u8), ((b"dp_post_dhcp_ind\0".as_ptr()) as *const u8), mac_addr, ((dhcp_start) as i32));
    if (!(is_dp_link_valid(dp_link))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL DP link\0".as_ptr()) as *const u8), ((b"dp_post_dhcp_ind\0".as_ptr()) as *const u8));
        return (4 as i32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((((!((*((*(dp_intf)).dp_ctx)).enable_dp_rx_threads))) && (((((*((*(dp_intf)).dp_ctx)).is_suspend) as i32)) != 0))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Device is system suspended, skip DHCP Ind\0".as_ptr()) as *const u8), ((b"dp_post_dhcp_ind\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (4 as i32);
    }
    sb_ops = (((&raw mut (*((*(dp_intf)).dp_ctx)).sb_ops)) as *mut wlan_dp_psoc_sb_ops);
    (msg).dhcp_start = dhcp_start;
    (msg).device_mode = (((*(dp_intf)).device_mode) as u8);
    qdf_mem_copy((((((&raw mut ((msg).intf_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut ((msg).peer_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = (((*(sb_ops)).dp_send_dhcp_ind).unwrap_unchecked())((((*(dp_link)).link_id) as u16), (((&raw mut (msg))) as *mut dp_dhcp_ind));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Post DHCP Ind MSG fail\0".as_ptr()) as *const u8), ((b"dp_post_dhcp_ind\0".as_ptr()) as *const u8));
        return (5 as i32);
    }
    return (0 as i32);
}

// source line 267
unsafe extern "C" fn dp_softap_notify_dhcp_ind(mut link_context: *mut core::ffi::c_void, mut nbuf: *mut sk_buff) {
    let mut dest_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dp_link: *mut wlan_dp_link = ((link_context) as *mut wlan_dp_link);
    if (!(is_dp_link_valid(dp_link))) {
        return;
    }
    dest_mac_addr = (qdf_nbuf_data(nbuf)).wrapping_offset(((70 as i32)) as isize);
    dp_post_dhcp_ind(dp_link, dest_mac_addr, ((0 as i32)) != 0);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_softap_inspect_dhcp_packet(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff, mut dir: u32) -> i32 {
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut subtype: u32 = (0 as u32);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut sta_info: *mut wlan_dp_sta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_sta_info);
    let mut errno: i32 = (0 as i32);
    let mut src_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut peer_info: cdp_peer_output_param = { let mut __init: cdp_peer_output_param = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"dp_softap_inspect_dhcp_packet\0".as_ptr()) as *const u8));
    if (((((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32)))))) && (((((((dir) == ((0 as u32)))) && ((((4 as i32)) == (((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)))))) || (((((dir) == ((((1 as i32)) as u32)))) && (((((qdf_nbuf_is_ipv4_dhcp_pkt(nbuf)) as i32)) == ((1 as i32))))))))) {
        src_mac = (((qdf_nbuf_data(nbuf)).wrapping_offset(((70 as i32)) as isize)) as *mut qdf_mac_addr);
        subtype = qdf_nbuf_get_dhcp_subtype(nbuf);
        peer = wlan_objmgr_get_peer_by_mac((*((*(dp_intf)).dp_ctx)).psoc, (((&raw mut (*(src_mac)).bytes)) as *mut u8), (((97 as i32)) as u32));
        if (!(!(peer).is_null())) {
            cdp_peer_get_info_by_peer_addr(((soc) as *mut cdp_soc_t), (((&raw mut (*(src_mac)).bytes)) as *mut u8), (0 as u8), (((&raw mut (peer_info))) as *mut cdp_peer_output_param));
            if (((((peer_info).state) != ((0 as u32)))) && (((((peer_info).mld_peer) as i32)) != 0)) {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"mld peer %pM no dhcp inspect\0".as_ptr()) as *const u8), (((&raw mut (*(src_mac)).bytes)) as *mut u8));
                return (4 as i32);
            }
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer %pM object not found\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_dhcp_packet\0".as_ptr()) as *const u8), (((&raw mut (*(src_mac)).bytes)) as *mut u8));
            return (4 as i32);
        }
        priv_ctx = dp_get_peer_priv_obj(peer);
        if (!(!(priv_ctx).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer priv ctx not found\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_dhcp_packet\0".as_ptr()) as *const u8));
            wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
            return (4 as i32);
        }
        sta_info = (((&raw mut (*(priv_ctx)).sta_info)) as *mut wlan_dp_sta_info);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ENTER: type=%d, phase=%d, nego_status=%d\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_dhcp_packet\0".as_ptr()) as *const u8), subtype, (*(sta_info)).dhcp_phase, (*(sta_info)).dhcp_nego_status);
        let __kf_sw_s_1: usize = match ((subtype) as i128) {
            5 => 0,
            7 => 1,
            6 => 2,
            12 => 3,
            8 => 4,
            9 => 5,
            _ => 6,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 0 {
                if ((dir) != ((((1 as i32)) as u32))) {
                    break '__kf_sw_1;
                }
                if (((*(sta_info)).dhcp_nego_status) == ((0 as u32))) {
                    errno = dp_post_dhcp_ind(dp_link, (((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8), ((1 as i32)) != 0);
                }
                (*(sta_info)).dhcp_phase = (((1 as i32)) as u32);
                if (((0 as i32)) == (errno)) {
                    (*(sta_info)).dhcp_nego_status = (((1 as i32)) as u32);
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 1 {
                (*(sta_info)).dhcp_phase = (((2 as i32)) as u32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 2 {
                if ((dir) != ((((1 as i32)) as u32))) {
                    break '__kf_sw_1;
                }
                if (((*(sta_info)).dhcp_nego_status) == ((0 as u32))) {
                    errno = dp_post_dhcp_ind(dp_link, (((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8), ((1 as i32)) != 0);
                }
                if (((0 as i32)) == (errno)) {
                    (*(sta_info)).dhcp_nego_status = (((1 as i32)) as u32);
                }
            }
            if __kf_sw_s_1 <= 3 {
                if ((dir) == ((((1 as i32)) as u32))) {
                    (*(sta_info)).dhcp_phase = (((3 as i32)) as u32);
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 5 {
                (*(sta_info)).dhcp_phase = (0 as u32);
                if (((*(sta_info)).dhcp_nego_status) == ((((1 as i32)) as u32))) {
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"Setting NOTIFY_COMP Flag\0".as_ptr()) as *const u8));
                    __anon_rec_a0a318d712e1::__bf_set_flag_notify_comp((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m)) as *mut __anon_rec_a0a318d712e1), (((1 as i32)) as u8));
                }
                (*(sta_info)).dhcp_nego_status = (0 as u32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 6 {
                break '__kf_sw_1;
            }
        }
        wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: EXIT: phase=%d, nego_status=%d\0".as_ptr()) as *const u8), ((b"dp_softap_inspect_dhcp_packet\0".as_ptr()) as *const u8), (*(sta_info)).dhcp_phase, (*(sta_info)).dhcp_nego_status);
    }
    return errno;
}

// source line 416
#[inline(always)]
unsafe extern "C" fn dp_sap_nbuf_orphan(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) -> *mut sk_buff {
    return dp_nbuf_orphan(dp_intf, nbuf);
}

// source line 469
#[inline(always)]
unsafe extern "C" fn dp_wds_replace_peer_mac(mut soc: *mut core::ffi::c_void, mut dp_link: *mut wlan_dp_link, mut mac_addr: *mut u8) {
}

// source line 482
#[inline(always)]
unsafe extern "C" fn dp_softap_is_mlo_dev(mut dp_link: *mut wlan_dp_link) -> bool {
    return (wlan_vdev_mlme_feat_ext2_cap_get((*(dp_link)).vdev, (((1 as i32)) as u32))) != 0;
}

// source line 505
#[inline(always)]
unsafe extern "C" fn dp_softap_get_bss_peer_tx_flow_idx(mut soc: *mut core::ffi::c_void, mut nbuf: *mut sk_buff, mut link_id: *mut u8) {
}

// source line 512
unsafe extern "C" fn dp_softap_validate_peer_state(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff, mut link_id: *mut u8) -> u32 {
    let mut dest_mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut peer_state: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut peer_info: cdp_peer_output_param = { let mut __init: cdp_peer_output_param = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut dp_link_first: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut mlo_dev: bool = ((0 as i32)) != 0;
    dest_mac_addr = (((qdf_nbuf_data(nbuf)).wrapping_offset(((0 as i32)) as isize)) as *mut qdf_mac_addr);
    soc = __cds_get_context((((71 as i32)) as u32), ((b"dp_softap_validate_peer_state\0".as_ptr()) as *const u8));
    {
        if (!(!(soc).is_null())) {
        }
    }
    if (((((__anon_rec_a55ed686e158::__bf_get_is_bcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != 0) || ((((__anon_rec_a55ed686e158::__bf_get_is_mcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != 0)) {
        dp_softap_get_bss_peer_tx_flow_idx(soc, nbuf, link_id);
        return (0 as u32);
    }
    qdf_copy_macaddr((((&raw mut (mac_addr))) as *mut qdf_mac_addr), ((dest_mac_addr) as *const qdf_mac_addr));
    dp_wds_replace_peer_mac(soc, dp_link, (((&raw mut (mac_addr).bytes)) as *mut u8));
    cdp_peer_get_info_by_peer_addr(((soc) as *mut cdp_soc_t), (((&raw mut (mac_addr).bytes)) as *mut u8), (*(link_id)), (((&raw mut (peer_info))) as *mut cdp_peer_output_param));
    dp_set_peer_search_idx(nbuf, (((&raw mut (peer_info))) as *mut cdp_peer_output_param));
    (*(link_id)) = (peer_info).vdev_id;
    peer_state = (peer_info).state;
    if ((peer_state) == ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    if ((peer_state) == ((0 as u32))) {
        return dp_get_hlp_peer_state((*(dp_link)).dp_intf, (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
    }
    if ((((peer_state) != ((((2 as i32)) as u32)))) && (((peer_state) != ((((3 as i32)) as u32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Station not connected yet\0".as_ptr()) as *const u8), ((b"dp_softap_validate_peer_state\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if ((peer_state) == ((((2 as i32)) as u32))) {
        if ((((((((((__fswab16(qdf_nbuf_get_protocol(nbuf))) as i32)) as u16)) as i32)) != ((34958 as i32)))) && (((((((((__fswab16(qdf_nbuf_get_protocol(nbuf))) as i32)) as u16)) as i32)) != ((34996 as i32))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NON-EAPOL/WAPI pkt in non-Auth state\0".as_ptr()) as *const u8), ((b"dp_softap_validate_peer_state\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
    }
    if ((((((((__fswab16(qdf_nbuf_get_protocol(nbuf))) as i32)) as u16)) as i32)) == ((34958 as i32))) {
        mlo_dev = dp_softap_is_mlo_dev(dp_link);
        if (((!((peer_info).mld_peer))) && ((((mlo_dev) as i32)) != 0)) {
            {
                { { { qdf_spin_lock_bh((((&raw mut (*((*(dp_link)).dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_softap_validate_peer_state\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock((*(dp_link)).dp_intf, (((&raw mut (dp_link_first))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock((*(dp_link)).dp_intf, dp_link_first, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*((*(dp_link)).dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*((*(dp_link)).dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_softap_validate_peer_state\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link_first = __v; __v } }; dp_get_next_link_no_lock((*(dp_link)).dp_intf, dp_link_first, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*((*(dp_link)).dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
                    if !((!((!(!(dp_link_first).is_null()))))) { break '__kf_loop_1; }
                    if (((((*(dp_link_first)).link_id) as i32)) == ((((*(link_id))) as i32))) {
                        qdf_mem_copy((((qdf_nbuf_data(nbuf)).wrapping_offset(((6 as i32)) as isize)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(dp_link_first)).mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 591
unsafe extern "C" fn dp_softap_validate_driver_state(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    if core::hint::unlikely(cds_is_driver_transitioning()) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: driver is transitioning, drop pkt\0".as_ptr()) as *const u8), ((b"dp_softap_validate_driver_state\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((10 as i32)) as u32);
    }
    if core::hint::unlikely((*(dp_intf)).sap_tx_block_mask) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Softap TX blocked mask: %u\0".as_ptr()) as *const u8), ((b"dp_softap_validate_driver_state\0".as_ptr()) as *const u8), (((*(dp_intf)).sap_tx_block_mask) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((10 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 613
unsafe extern "C" fn dp_softap_config_tx_pkt_tracing(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) {
    if dp_is_current_high_throughput((*(dp_intf)).dp_ctx) {
        return;
    }
    __anon_rec_a55ed686e158::__bf_set_packet_track((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    qdf_nbuf_set_state(nbuf, (((11 as i32)) as u8));
    qdf_dp_trace_set_track(nbuf, (0 as u32));
}

// source line 641
#[inline(always)]
unsafe extern "C" fn wlan_dp_traffic_end_indication_update_dscp(mut dp_intf: *mut wlan_dp_intf, mut tos: *mut u8) -> bool {
    let mut update: bool = false;
    let mut dscp: u8 = 0 as u8;
    let mut ecn: u8 = 0 as u8;
    ecn = (((((((*(tos))) as i32)) & ((!((252 as i32)))))) as u8);
    dscp = (((((((((*(tos))) as i32)) & ((252 as i32)))) >> (((2 as i32)) as u32))) as u8);
    update = ((((((*(dp_intf)).traffic_end_ind).spl_dscp) as i32)) == (((dscp) as i32)));
    if update {
        (*(tos)) = ((((((((((*(dp_intf)).traffic_end_ind).def_dscp) as i32)) << (((2 as i32)) as u32))) | (((ecn) as i32)))) as u8);
    }
    return update;
}

// source line 666
#[inline(always)]
unsafe extern "C" fn dp_softap_inspect_traffic_end_indication_pkt(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) {
    let mut tos: u8 = 0 as u8;
    let mut tc: u8 = 0 as u8;
    let mut ret: bool = false;
    if qdf_nbuf_data_is_ipv4_pkt(qdf_nbuf_data(nbuf)) {
        tos = qdf_nbuf_data_get_ipv4_tos(qdf_nbuf_data(nbuf));
        ret = wlan_dp_traffic_end_indication_update_dscp(dp_intf, (((&raw mut (tos))) as *mut u8));
        if ret {
            qdf_nbuf_data_set_ipv4_tos(qdf_nbuf_data(nbuf), tos);
            if qdf_nbuf_is_ipv4_last_fragment(nbuf) {
                __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((8 as i32)) as u8));
            }
        }
    } else {
        if qdf_nbuf_is_ipv6_pkt(nbuf) {
            tc = qdf_nbuf_data_get_ipv6_tc(qdf_nbuf_data(nbuf));
            ret = wlan_dp_traffic_end_indication_update_dscp(dp_intf, (((&raw mut (tc))) as *mut u8));
            if ret {
                qdf_nbuf_data_set_ipv6_tc(qdf_nbuf_data(nbuf), tc);
                __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((8 as i32)) as u8));
            }
        }
    }
}

// source line 700
#[inline(always)]
unsafe extern "C" fn dp_softap_traffic_end_indication_enabled(mut dp_intf: *mut wlan_dp_intf) -> bool {
    return core::hint::unlikely(((*(dp_intf)).traffic_end_ind).enabled);
}

// source line 807
#[inline(always)]
unsafe extern "C" fn dp_softap_is_exception_path(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff, mut param: *mut cdp_tx_exception_metadata) -> bool {
    return ((0 as i32)) != 0;
}

// source line 815
#[inline(always)]
unsafe extern "C" fn dp_link_override(mut dp_intf: *mut wlan_dp_intf, mut cur_dp_link: *mut wlan_dp_link, mut link_id: u8) -> *mut wlan_dp_link {
    return cur_dp_link;
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_softap_start_xmit(mut nbuf: *mut sk_buff, mut dp_link: *mut wlan_dp_link) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dest_mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut num_seg: u32 = 0 as u32;
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut cpu: i32 = 0 as i32;
    let mut link_id: u8 = 0 as u8;
    let mut tx_exc_metadata: cdp_tx_exception_metadata = core::mem::zeroed::<cdp_tx_exception_metadata>();
    let mut except: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_drop_pkt_accounting: {
        '__lbl_drop_pkt: {
            '__lbl_drop_pkt_and_release_skb: {
                dp_intf = (*(dp_link)).dp_intf;
                dp_ctx = (*(dp_intf)).dp_ctx;
                soc = __cds_get_context((((71 as i32)) as u32), ((b"dp_softap_start_xmit\0".as_ptr()) as *const u8));
                stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
                cpu = qdf_get_smp_processor_id();
                link_id = (*(dp_link)).link_id;
                tx_exc_metadata = { let mut __init: cdp_tx_exception_metadata = core::mem::zeroed();
__init.peer_id = (0 as u16);
__init };
                dest_mac_addr = (((qdf_nbuf_data(nbuf)).wrapping_offset(((0 as i32)) as isize)) as *mut qdf_mac_addr);
                { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu) as isize))).tx_called)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                (*(stats)).cont_txtimeout_cnt = (0 as u32);
                if (((0 as u32)) != (dp_softap_validate_driver_state(dp_intf))) {
                    break '__lbl_drop_pkt;
                }
                wlan_dp_pkt_add_timestamp(dp_intf, (0 as u32), nbuf);
                if (((0 as u32)) != (dp_softap_validate_peer_state(dp_link, nbuf, (((&raw mut (link_id))) as *mut u8)))) {
                    break '__lbl_drop_pkt;
                }
                dp_link = dp_link_override(dp_intf, dp_link, link_id);
                nbuf = dp_sap_nbuf_orphan(dp_intf, nbuf);
                if (!(!(nbuf).is_null())) {
                    break '__lbl_drop_pkt_accounting;
                }
                qdf_net_buf_debug_acquire_skb(nbuf, ((b"components/dp/core/src/wlan_dp_softap_txrx.c\0".as_ptr()) as *const u8), (((866 as i32)) as u32));
                qdf_net_stats_add_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_len(nbuf)) as u32));
                if (qdf_nbuf_is_tso(nbuf)) != 0 {
                    num_seg = qdf_nbuf_get_tso_num_seg(nbuf);
                    qdf_net_stats_add_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), num_seg);
                } else {
                    qdf_net_stats_add_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), (((1 as i32)) as u32));
                    { let __lp = ((&raw mut (*(dp_ctx)).no_tx_offload_pkt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                __anon_rec_a0a318d712e1::__bf_set_flag_notify_comp((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m)) as *mut __anon_rec_a0a318d712e1), (0 as u8));
                if core::hint::unlikely(((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) == ((4 as i32)))) {
                    dp_softap_inspect_dhcp_packet(dp_link, nbuf, (0 as u32));
                    if (((0 as u32)) == (dp_softap_handle_hlp(dp_intf, dest_mac_addr))) {
                        return (0 as u32);
                    }
                }
                if core::hint::unlikely(((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) == ((1 as i32)))) {
                    dp_softap_inspect_tx_eap_pkt(dp_link, nbuf, ((0 as i32)) != 0);
                    dp_event_eapol_log(nbuf, (0 as u32));
                }
                if dp_softap_traffic_end_indication_enabled(dp_intf) {
                    dp_softap_inspect_traffic_end_indication_pkt(dp_intf, nbuf);
                }
                dp_softap_config_tx_pkt_tracing(dp_intf, nbuf);
                if ((dp_nbuf_nontso_linearize(nbuf)) != ((0 as u32))) {
                    __qdf_trace_noop_ret((((69 as i32)) as u32), ((b"nbuf %pK linearize failed. drop the pkt\0".as_ptr()) as *const u8), nbuf);
                    break '__lbl_drop_pkt_and_release_skb;
                }
                except = dp_softap_is_exception_path(dp_link, nbuf, (((&raw mut (tx_exc_metadata))) as *mut cdp_tx_exception_metadata));
                if core::hint::likely((!(except))) {
                    if !((((((*(dp_intf)).txrx_ops).tx).tx).unwrap_unchecked())(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, nbuf)).is_null() {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send packet to txrx for sta: %pM\0".as_ptr()) as *const u8), ((b"dp_softap_start_xmit\0".as_ptr()) as *const u8), (((&raw mut (*(dest_mac_addr)).bytes)) as *mut u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        break '__lbl_drop_pkt_and_release_skb;
                    }
                } else {
                    if !((((((*(dp_intf)).txrx_ops).tx).tx_exception).unwrap_unchecked())(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, nbuf, (((&raw mut (tx_exc_metadata))) as *mut cdp_tx_exception_metadata))).is_null() {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Except path failed to send packet to txrx for sta: %pM\0".as_ptr()) as *const u8), ((b"dp_softap_start_xmit\0".as_ptr()) as *const u8), (((&raw mut (*(dest_mac_addr)).bytes)) as *mut u8));
                        break '__lbl_drop_pkt_and_release_skb;
                    }
                }
                return (0 as u32);
            } // label: drop_pkt_and_release_skb
            qdf_net_buf_debug_release_skb(nbuf);
        } // label: drop_pkt
        qdf_dp_trace_data_pkt(nbuf, (((255 as i32)) as u8), (((1 as i32)) as u32), (0 as u16), (0 as u32));
        qdf_nbuf_kfree(nbuf);
    } // label: drop_pkt_accounting
    qdf_net_stats_inc_tx_dropped((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_softap_tx_timeout(mut dp_intf: *mut wlan_dp_intf) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"dp_softap_tx_timeout\0".as_ptr()) as *const u8));
    cdp_dump_flow_pool_info(((__cds_get_context((((71 as i32)) as u32), ((b"dp_softap_tx_timeout\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).tx_timeout_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Detected data stall due to continuous TX timeouts\0".as_ptr()) as *const u8), ((b"dp_softap_tx_timeout\0".as_ptr()) as *const u8));
        (((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt = (0 as u32);
        if dp_is_data_stall_event_enabled((((131072 as u64)) as u32)) {
            cdp_post_data_stall_event(((soc) as *mut cdp_soc_t), (((1 as i32)) as u32), (((257 as i32)) as u32), (0 as u32), (((255 as i32)) as u32), (((2 as i32)) as u32));
        }
    }
}

// source line 973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_softap_notify_tx_compl_cbk(mut nbuf: *mut sk_buff, mut context: *mut core::ffi::c_void, mut flag: u16) {
    let mut dp_link: *mut wlan_dp_link = ((context) as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(is_dp_link_valid(dp_link))) {
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if (((4 as i32)) == (((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32))) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"sending DHCP indication\0".as_ptr()) as *const u8));
        dp_softap_notify_dhcp_ind(context, nbuf);
    } else {
        if ((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) == ((1 as i32))) {
            dp_softap_inspect_tx_eap_pkt(dp_link, nbuf, ((1 as i32)) != 0);
        }
    }
}

// source line 994
#[inline(always)]
unsafe extern "C" fn dp_softap_tsf_timestamp_rx(mut dp_ctx: *mut wlan_dp_psoc_context, mut netbuf: *mut sk_buff) {
    ((((*(dp_ctx)).dp_ops).dp_tsf_timestamp_rx).unwrap_unchecked())(((*(dp_ctx)).dp_ops).callback_ctx, netbuf);
}

// source line 1009
#[inline(always)]
unsafe extern "C" fn dp_nbuf_dst_addr_is_mld_addr(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) -> bool {
    let mut mld_addr: *mut qdf_mac_addr = (((&raw mut (*(dp_intf)).mac_addr)) as *mut qdf_mac_addr);
    if (((!(qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr))))) && ((!((qdf_mem_cmp((((((&raw mut (*(mld_addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((qdf_nbuf_data(nbuf)).wrapping_offset(((0 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_softap_rx_packet_cbk(mut link_ctx: *mut core::ffi::c_void, mut rx_buf: *mut sk_buff) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut qdf_status: u32 = 0 as u32;
    let mut cpu_index: u32 = 0 as u32;
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut is_eapol: bool = ((0 as i32)) != 0;
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    if core::hint::unlikely((((!(!(link_ctx).is_null()))) || ((!(!(rx_buf).is_null()))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"dp_softap_rx_packet_cbk\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_link = ((link_ctx) as *mut wlan_dp_link);
    dp_intf = (*(dp_link)).dp_intf;
    dp_ctx = (*(dp_intf)).dp_ctx;
    stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
    next = rx_buf;
    '__kf_loop_1: while !(next).is_null() {
        nbuf = next;
        next = qdf_nbuf_next(nbuf);
        qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        dp_softap_dump_nbuf(nbuf);
        qdf_nbuf_set_dev(nbuf, (*(dp_intf)).dev);
        cpu_index = ((qdf_get_cpu()) as u32);
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_packets)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        qdf_net_stats_add_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), (((1 as i32)) as u32));
        qdf_net_stats_add_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_get_gso_segs(nbuf)) as u32));
        qdf_net_stats_add_rx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_len(nbuf)) as u32));
        dp_softap_inspect_dhcp_packet(dp_link, nbuf, (((1 as i32)) as u32));
        if qdf_nbuf_is_ipv4_eapol_pkt(nbuf) {
            is_eapol = ((1 as i32)) != 0;
        }
        if core::hint::unlikely((((((is_eapol) as i32)) != 0) && ((!((((!((qdf_mem_cmp((((((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((qdf_nbuf_data(nbuf)).wrapping_offset(((0 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0))) || ((((dp_nbuf_dst_addr_is_mld_addr(dp_intf, nbuf)) as i32)) != 0))))))) {
            qdf_nbuf_free(nbuf);
            continue '__kf_loop_1;
        }
        wlan_dp_pkt_add_timestamp(dp_intf, (((3 as i32)) as u32), nbuf);
        dp_event_eapol_log(nbuf, (((1 as i32)) as u32));
        qdf_dp_trace_log_pkt((*(dp_link)).link_id, nbuf, (((1 as i32)) as u32), (((255 as i32)) as u8), (*(dp_intf)).device_mode);
        if dp_rx_pkt_tracepoints_enabled() {
            qdf_trace_dp_packet(nbuf, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t), (0 as u64), (0 as u8));
        }
        qdf_nbuf_set_protocol_eth_tye_trans(nbuf);
        if (((((((!(dp_is_current_high_throughput(dp_ctx)))) && ((((*(dp_ctx)).dp_cfg).rx_wakelock_timeout) != 0))) && ((!(qdf_nbuf_pkt_type_is_mcast(nbuf)))))) && ((!(qdf_nbuf_pkt_type_is_bcast(nbuf))))) {
            cds_host_diag_log_work((((&raw mut (*(dp_ctx)).rx_wake_lock)) as *mut qdf_wake_lock), ((*(dp_ctx)).dp_cfg).rx_wakelock_timeout, (((10 as i32)) as u32));
            qdf_wake_lock_timeout_acquire((((&raw mut (*(dp_ctx)).rx_wake_lock)) as *mut qdf_wake_lock), ((*(dp_ctx)).dp_cfg).rx_wakelock_timeout);
        }
        qdf_net_buf_debug_release_skb(nbuf);
        dp_softap_tsf_timestamp_rx(dp_ctx, nbuf);
        if (((((is_eapol) as i32)) != 0) && ((((*(dp_ctx)).dp_ops).dp_send_rx_pkt_over_nl).is_some())) {
            if ((((*(dp_ctx)).dp_ops).dp_send_rx_pkt_over_nl).unwrap_unchecked())((*(dp_intf)).dev, (((((&raw mut ((*(dp_link)).conn_info).peer_macaddr)) as *mut qdf_mac_addr)) as *mut u8), nbuf, ((0 as i32)) != 0) {
                qdf_status = (0 as u32);
            } else {
                qdf_status = (((4 as i32)) as u32);
            }
            qdf_nbuf_dev_kfree(nbuf);
        } else {
            qdf_status = wlan_dp_rx_deliver_to_stack(dp_intf, nbuf);
        }
        if (((0 as u32)) == (qdf_status)) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_delivered)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_refused)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
    }
    return (0 as u32);
}

