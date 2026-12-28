// ===========================================================================
// LAYER 1: Module Core Logic — lim_mlo
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_mlo.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_get_partner_link_info_from_rnr(mut rnr: *const u8, mut linkid: u8, mut bpcc: *mut u8, mut opclass: *mut u8, mut chan: *mut u8) -> u32 {
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rnr_end: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut neighbor_ap_info: *mut neighbor_ap_info_field = (core::ptr::null_mut::<core::ffi::c_void>() as *mut neighbor_ap_info_field);
    let mut tbtt_type: u8 = 0 as u8;
    let mut tbtt_len: u8 = 0 as u8;
    let mut tbtt_count: u8 = 0 as u8;
    let mut mld_pos: u8 = 0 as u8;
    let mut mld_id: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    let mut mld_param: *mut rnr_mld_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_mld_info);
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut nbr_ap_info_len: u8 = (((4u64)) as u8);
    if (!(!(rnr).is_null())) {
        return (((4 as i32)) as u32);
    }
    rnr_end = ((rnr).wrapping_offset(((((*(rnr).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize);
    data = (rnr).wrapping_offset(((2 as i32)) as isize);
    '__kf_loop_1: while (((data).wrapping_offset(((4u64)) as isize)) <= (rnr_end)) {
        neighbor_ap_info = ((data) as *mut neighbor_ap_info_field);
        (*(opclass)) = (*(neighbor_ap_info)).operating_class;
        (*(chan)) = (*(neighbor_ap_info)).channel_number;
        tbtt_count = ((tbtt_information_header::__bf_get_tbtt_info_count((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
        tbtt_len = ((tbtt_information_header::__bf_get_tbtt_info_length((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
        tbtt_type = ((tbtt_information_header::__bf_get_tbbt_info_fieldtype((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
        len = ((((((tbtt_len) as i32)).wrapping_mul(((((tbtt_count) as i32)).wrapping_add((1 as i32)))))).wrapping_add(((nbr_ap_info_len) as i32)));
        if (((data).wrapping_offset((len) as isize)) > (rnr_end)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"error about rnr length\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if ((((tbtt_len) as i32)) >= ((16 as i32))) {
            mld_pos = (((13 as i32)) as u8);
        } else {
            mld_pos = (0 as u8);
        }
        if ((((((mld_pos) as i32)) == ((0 as i32)))) || (((((tbtt_type) as i32)) != ((0 as i32))))) {
            { let __old = data; let __nv = __old.wrapping_offset((len) as isize); data = __nv; __nv };
            continue '__kf_loop_1;
        }
        { let __old = data; let __nv = __old.wrapping_offset((((nbr_ap_info_len) as i32)) as isize); data = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((tbtt_count) as i32)).wrapping_add((1 as i32)))))) { break '__kf_loop_2; }
                mld_param = ((((((data).wrapping_offset((mld_pos) as isize))) as *const u8)) as *mut rnr_mld_info);
                mld_id = core::ptr::read_unaligned(((&raw mut (*(mld_param)).mld_id)) as *const u8);
                if ((((mld_id) as i32)) == ((0 as i32))) {
                    link_id = ((rnr_mld_info::__bf_get_link_id(((mld_param) as *const rnr_mld_info))) as u8);
                    if ((((linkid) as i32)) == (((link_id) as i32))) {
                        (*(bpcc)) = ((rnr_mld_info::__bf_get_bss_param_change_cnt(((mld_param) as *const rnr_mld_info))) as u8);
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"rnr bpcc %d, chan %d, opclass %d, linkid %d\0".as_ptr()) as *const u8), (((*(bpcc))) as i32), (((*(chan))) as i32), (((*(opclass))) as i32), ((linkid) as i32));
                        return (0 as u32);
                    }
                }
                { let __old = data; let __nv = __old.wrapping_offset((((tbtt_len) as i32)) as isize); data = __nv; __nv };
            }
        }
    }
    return (((4 as i32)) as u32);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_get_bpcc_from_mlo_ie(mut bcn: *mut sSirProbeRespBeacon, mut bpcc: *mut u8) -> u32 {
    let mut mlo_ie: *mut sir_multi_link_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_multi_link_ie);
    let mut status: u32 = (((4 as i32)) as u32);
    if (!(!(bcn).is_null())) {
        return status;
    }
    mlo_ie = (((&raw mut (*(bcn)).mlo_ie)) as *mut sir_multi_link_ie);
    if ((((((*(mlo_ie)).mlo_ie_present) as i32)) != 0) && ((((wlan_mlo_ie::__bf_get_bss_param_change_cnt_present((((&raw mut (*(mlo_ie)).mlo_ie)) as *const wlan_mlo_ie))) as i32)) != 0)) {
        (*(bpcc)) = ((*(mlo_ie)).mlo_ie).bss_param_change_count;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"mlie bpcc %d\0".as_ptr()) as *const u8), (((*(bpcc))) as i32));
        status = (0 as u32);
    } else {
        (*(bpcc)) = (0 as u8);
    }
    return status;
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_check_cu_happens(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut new_bpcc: u8) -> bool {
    let mut bpcc: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return ((0 as i32)) != 0;
    }
    status = wlan_mlo_get_cu_bpcc(vdev, link_id, (((&raw mut (bpcc))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    if (((!((new_bpcc) != 0))) && ((!((bpcc) != 0)))) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"link id %d new bpcc %d, old bpcc %d\0".as_ptr()) as *const u8), ((link_id) as i32), ((new_bpcc) as i32), ((bpcc) as i32));
    if (((((new_bpcc) as i32)) != 0) && (((((new_bpcc) as i32)) < (((bpcc) as i32))))) {
        return ((0 as i32)) != 0;
    }
    wlan_mlo_set_cu_bpcc(vdev, link_id, new_bpcc);
    return ((1 as i32)) != 0;
}

// source line 161
unsafe extern "C" fn lim_send_mlo_ie_update(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) {
    if (((0 as u32)) != (sch_set_fixed_beacon_fields(mac_ctx, session))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to update mlo IE in beacon\0".as_ptr()) as *const u8), ((b"lim_send_mlo_ie_update\0".as_ptr()) as *const u8));
        return;
    }
    lim_send_beacon_ind(mac_ctx, session, (((6 as i32)) as u32));
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_partner_link_info_change(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_partner_link_info_change\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_partner_link_info_change\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"lim_partner_link_info_change\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    session = pe_find_session_by_vdev_id(mac, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session is NULL\0".as_ptr()) as *const u8), ((b"lim_partner_link_info_change\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(session)).mlo_link_info).bcn_tmpl_exist {
        lim_send_mlo_ie_update(mac, session);
    }
    return (0 as u32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_release_vdev_ref(mut vdev: *mut wlan_objmgr_vdev) {
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_find_partner_session_by_link_id(mut session: *mut pe_session, mut link_id: u8) -> *mut pe_session {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut partner_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"pe_find_partner_session_by_link_id\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"pe_find_partner_session_by_link_id\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    }
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session is null\0".as_ptr()) as *const u8), ((b"pe_find_partner_session_by_link_id\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    }
    vdev = mlo_get_vdev_by_link_id((*(session)).vdev, link_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"pe_find_partner_session_by_link_id\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    }
    partner_session = pe_find_session_by_vdev_id(mac, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(partner_session).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    }
    return partner_session;
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_get_mlo_vdev_list(mut session: *mut pe_session, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    mlo_ap_get_vdev_list((*(session)).vdev, vdev_count, wlan_vdev_list);
}

// source line 256
unsafe extern "C" fn lim_mlo_get_assoc_link_session_sta_ds(mut session: *mut pe_session, mut partner_peer_idx: u16, mut assoc_session: *mut *mut pe_session, mut assoc_sta: *mut *mut sDphHashNode) {
    let mut mlo_peer_ctx: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut aid: u16 = (0 as u16);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut partner_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    (*(assoc_session)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    (*(assoc_sta)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8));
        return;
    }
    mlo_peer_ctx = wlan_mlo_get_mlpeer_by_aid((*((*(session)).vdev)).mlo_dev_ctx, partner_peer_idx);
    if (!(!(mlo_peer_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo peer ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8));
        return;
    }
    peer = wlan_mlo_peer_get_assoc_peer(mlo_peer_ctx);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8));
        return;
    }
    partner_session = pe_find_session_by_vdev_id(mac, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(partner_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assoc session is null\0".as_ptr()) as *const u8), ((b"lim_mlo_get_assoc_link_session_sta_ds\0".as_ptr()) as *const u8));
        return;
    }
    (*(assoc_sta)) = dph_lookup_hash_entry(mac, (((&raw mut (*(peer)).macaddr)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(partner_session)).dph).dphHashTable)) as *mut dph_hash_table));
    (*(assoc_session)) = partner_session;
}

// source line 317
unsafe extern "C" fn lim_mlo_update_cleanup_trigger(mut session: *mut pe_session, mut sta_ds: *mut sDphHashNode, mut clnup_tri: u16) {
    let mut assoc_sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut link_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut assoc_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut link_sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut link_id: u8 = 0 as u8;
    let mut link: i32 = 0 as i32;
    let mut sta_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut assoc_id: u16 = 0 as u16;
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_update_cleanup_trigger\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_update_cleanup_trigger\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session is null\0".as_ptr()) as *const u8), ((b"lim_mlo_update_cleanup_trigger\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_update_cleanup_trigger\0".as_ptr()) as *const u8));
        return;
    }
    if lim_is_mlo_recv_assoc(sta_ds) {
        assoc_sta = sta_ds;
    } else {
        lim_mlo_get_assoc_link_session_sta_ds(session, (*(sta_ds)).assocId, (((&raw mut (assoc_session))) as *mut *mut pe_session), (((&raw mut (assoc_sta))) as *mut *mut sDphHashNode));
        if (!(!(assoc_sta).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assoc link sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_update_cleanup_trigger\0".as_ptr()) as *const u8));
            return;
        }
        ((*(assoc_sta)).mlmStaContext).cleanupTrigger = clnup_tri;
    }
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < (((((*(assoc_sta)).mlo_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
            link_id = ((*((((&raw mut ((*(assoc_sta)).mlo_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_id;
            link_session = pe_find_partner_session_by_link_id(session, link_id);
            if (!(!(link_session).is_null())) {
                continue '__kf_loop_1;
            }
            sta_addr = (((&raw mut (((*((((&raw mut ((*(assoc_sta)).mlo_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_addr).bytes)) as *mut u8);
            link_sta = dph_lookup_hash_entry(mac_ctx, sta_addr, (((&raw mut (assoc_id))) as *mut u16), (((&raw mut ((*(link_session)).dph).dphHashTable)) as *mut dph_hash_table));
            if (((!(!(link_sta).is_null()))) || (((link_sta) == (sta_ds)))) {
                lim_mlo_release_vdev_ref((*(link_session)).vdev);
                continue '__kf_loop_1;
            }
            ((*(link_sta)).mlmStaContext).cleanupTrigger = clnup_tri;
            lim_mlo_release_vdev_ref((*(link_session)).vdev);
        }
    }
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_notify_peer_disconn(mut pe_session: *mut pe_session, mut sta_ds: *mut sDphHashNode) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe session is null\0".as_ptr()) as *const u8), ((b"lim_mlo_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    mac_ctx = (*(pe_session)).mac_ctx;
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac context is null\0".as_ptr()) as *const u8), ((b"lim_mlo_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    peer = wlan_objmgr_get_peer_by_mac((*(mac_ctx)).psoc, (((&raw mut (*(sta_ds)).staAddr)) as *mut u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    if (wlan_peer_mlme_flag_ext_get(peer, (((1 as i32)) as u32))) != 0 {
        if wlan_vdev_mlme_is_mlo_ap((*(pe_session)).vdev) {
            lim_mlo_update_cleanup_trigger(pe_session, sta_ds, ((*(sta_ds)).mlmStaContext).cleanupTrigger);
        }
        wlan_mlo_partner_peer_disconnect_notify(peer);
    }
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_sta_notify_peer_disconn(mut pe_session: *mut pe_session) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe session is null\0".as_ptr()) as *const u8), ((b"lim_mlo_sta_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    mac_ctx = (*(pe_session)).mac_ctx;
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac context is null\0".as_ptr()) as *const u8), ((b"lim_mlo_sta_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    peer = wlan_objmgr_get_peer_by_mac((*(mac_ctx)).psoc, (((&raw mut (*(pe_session)).bssId)) as *mut u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_sta_notify_peer_disconn\0".as_ptr()) as *const u8));
        return;
    }
    if (wlan_peer_mlme_flag_ext_get(peer, (((1 as i32)) as u32))) != 0 {
        wlan_mlo_partner_peer_disconnect_notify(peer);
    }
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_roam_peer_disconn_del(mut vdev: *mut wlan_objmgr_vdev) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"lim_mlo_roam_peer_disconn_del\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lim_mlo_roam_peer_disconn_del\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d : failed to get bssid\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (bssid).bytes)) as *mut u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_roam_peer_disconn_del\0".as_ptr()) as *const u8));
        return;
    }
    if (wlan_peer_mlme_flag_ext_get(peer, (((1 as i32)) as u32))) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d disconn del peer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        wlan_mlo_partner_peer_disconnect_notify(peer);
        wlan_mlo_link_peer_delete(peer);
    }
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_cleanup_partner_peer(mut peer: *mut wlan_objmgr_peer) {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut aid: u16 = 0 as u16;
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut tmp_assoc_req: *mut sSirAssocReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAssocReq);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_cleanup_partner_peer\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_cleanup_partner_peer\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"lim_mlo_cleanup_partner_peer\0".as_ptr()) as *const u8));
        return;
    }
    pe_session = pe_find_session_by_vdev_id(mac_ctx, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe session is null\0".as_ptr()) as *const u8), ((b"lim_mlo_cleanup_partner_peer\0".as_ptr()) as *const u8));
        return;
    }
    sta_ds = dph_lookup_hash_entry(mac_ctx, (((&raw mut (*(peer)).macaddr)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_cleanup_partner_peer\0".as_ptr()) as *const u8));
        return;
    }
    lim_cleanup_rx_path(mac_ctx, sta_ds, pe_session, ((1 as i32)) != 0);
    if !((*(pe_session)).parsedAssocReq).is_null() {
        tmp_assoc_req = (((*((*(pe_session)).parsedAssocReq).wrapping_offset(((*(sta_ds)).assocId) as isize))) as *mut sSirAssocReq);
        if !(tmp_assoc_req).is_null() {
            lim_free_assoc_req_frm_buf(tmp_assoc_req);
            __qdf_mem_free(((tmp_assoc_req) as *mut core::ffi::c_void));
            tmp_assoc_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAssocReq);
        }
        (*((*(pe_session)).parsedAssocReq).wrapping_offset(((*(sta_ds)).assocId) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_set_mld_mac_peer(mut sta_ds: *mut sDphHashNode, mut peer_mld_addr: *mut u8) {
    qdf_mem_copy((((((&raw mut (*(sta_ds)).mld_addr)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_is_mlo_conn(mut session: *mut pe_session, mut sta_ds: *mut sDphHashNode) -> bool {
    let mut mlo_conn: bool = ((0 as i32)) != 0;
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_is_mlo_conn\0".as_ptr()) as *const u8));
        return mlo_conn;
    }
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session is null\0".as_ptr()) as *const u8), ((b"lim_is_mlo_conn\0".as_ptr()) as *const u8));
        return mlo_conn;
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev((*(session)).vdev)) as i32)) != 0) && ((!(qdf_is_macaddr_zero((((((((&raw mut (*(sta_ds)).mld_addr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        mlo_conn = ((1 as i32)) != 0;
    }
    return mlo_conn;
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_set_mlo_recv_assoc(mut sta_ds: *mut sDphHashNode, mut mlo_recv_assoc_frm: bool) {
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_set_mlo_recv_assoc\0".as_ptr()) as *const u8));
        return;
    }
    (*(sta_ds)).recv_assoc_frm = mlo_recv_assoc_frm;
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_is_mlo_recv_assoc(mut sta_ds: *mut sDphHashNode) -> bool {
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_is_mlo_recv_assoc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(sta_ds)).recv_assoc_frm;
}

// source line 644
#[inline(always)]
unsafe extern "C" fn lim_mlo_sap_vdev_get_link_id(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    return (0 as u8);
}

// source line 650
unsafe extern "C" fn wlan_mlo_peer_initialize_eml_info(mut link_peer: *mut wlan_objmgr_peer, mut eml_info: *mut wlan_mlo_eml_cap) {
}

// source line 656
unsafe extern "C" fn wlan_mlo_peer_initialize_mld_info(mut link_peer: *mut wlan_objmgr_peer, mut mld_info: *mut wlan_mlo_mld_cap) {
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_proc_assoc_req_frm(mut vdev: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut link_addr: *mut qdf_mac_addr, mut buf: *mut sk_buff) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sa: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut sub_type: u8 = 0 as u8;
    let mut frame_len: u32 = 0 as u32;
    let mut frm_body: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pHdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut fc: sSirMacFrameCtl = core::mem::zeroed::<sSirMacFrameCtl>();
    let mut assoc_req: *mut sSirAssocReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAssocReq);
    let mut status: u32 = 0 as u32;
    let mut link_frame_len: u64 = (0 as u64);
    let mut link_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut link_id: u8 = (0 as u8);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(link_addr).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link addr is null\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assoq req buf is null\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    session = pe_find_session_by_vdev_id(mac_ctx, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((qdf_nbuf_len(buf)) <= ((24u64))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid buf\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    frame_len = ((((qdf_nbuf_len(buf)).wrapping_sub((24u64)))) as u32);
    frm_body = (qdf_nbuf_data(buf)).wrapping_offset(((24u64)) as isize);
    pHdr = ((qdf_nbuf_data(buf)) as *mut sSirMacMgmtHdr);
    fc = core::ptr::read_unaligned(((&raw mut (*(pHdr)).fc)) as *const sSirMacFrameCtl);
    if ((((sSirMacFrameCtl::__bf_get_type((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32)) == ((0 as i32))) {
        if ((((sSirMacFrameCtl::__bf_get_subType((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32)) == ((0 as i32))) {
            sub_type = (0 as u8);
        } else {
            if ((((sSirMacFrameCtl::__bf_get_subType((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32)) == ((2 as i32))) {
                sub_type = (((1 as i32)) as u8);
            } else {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mgt_type %d, sub_type %d\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8), ((sSirMacFrameCtl::__bf_get_type((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32), ((sSirMacFrameCtl::__bf_get_subType((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32));
                return (((4 as i32)) as u32);
            }
        }
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mgt_type %d, sub_type %d\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8), ((sSirMacFrameCtl::__bf_get_type((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32), ((sSirMacFrameCtl::__bf_get_subType((((&raw mut (fc))) as *const sSirMacFrameCtl))) as i32));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (sa))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(link_addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = lim_check_assoc_req(mac_ctx, sub_type, (((&raw mut (sa))) as *mut u8), session);
    if (((0 as u32)) != (status)) {
        return status;
    }
    assoc_req = ((__qdf_mem_malloc((4008u64), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8), (((747 as i32)) as u32))) as *mut sSirAssocReq);
    if (!(!(assoc_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(assoc_req)).assoc_req_buf = qdf_nbuf_copy(buf);
    if (!(!((*(assoc_req)).assoc_req_buf).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: partner link assoc request buf clone failed\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8));
        __qdf_mem_free(((assoc_req) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    link_id = lim_mlo_sap_vdev_get_link_id(vdev);
    qdf_copy_macaddr((((&raw mut (link_bssid))) as *mut qdf_mac_addr), (((((((&raw mut (*(session)).bssId)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    status = util_gen_link_assoc_req(frm_body, ((frame_len) as u64), ((((sub_type) as i32)) == ((1 as i32))), link_id, link_bssid, qdf_nbuf_data((*(assoc_req)).assoc_req_buf), qdf_nbuf_len((*(assoc_req)).assoc_req_buf), (((&raw mut (link_frame_len))) as *mut u64));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Partner Assoc Req frame gen error. source addr:%pM\0".as_ptr()) as *const u8), ((b"lim_mlo_proc_assoc_req_frm\0".as_ptr()) as *const u8), (((&raw mut (sa))) as *mut u8));
        lim_free_assoc_req_frm_buf(assoc_req);
        __qdf_mem_free(((assoc_req) as *mut core::ffi::c_void));
        return status;
    }
    qdf_nbuf_set_len((*(assoc_req)).assoc_req_buf, ((link_frame_len) as u32));
    (*(assoc_req)).assocReqFrame = (qdf_nbuf_data((*(assoc_req)).assoc_req_buf)).wrapping_offset(((24u64)) as isize);
    (*(assoc_req)).assocReqFrameLength = ((((link_frame_len).wrapping_sub((24u64)))) as u32);
    qdf_copy_macaddr((((((&raw mut (*(assoc_req)).mld_mac)) as *mut u8)) as *mut qdf_mac_addr), (((((&raw mut (*(ml_peer)).peer_mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    status = lim_proc_assoc_req_frm_cmn(mac_ctx, sub_type, session, (((&raw mut (sa))) as *mut u8), assoc_req, (*(ml_peer)).assoc_id);
    if (((0 as u32)) != (status)) {
        lim_free_assoc_req_frm_buf(assoc_req);
        __qdf_mem_free(((assoc_req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_ap_sta_assoc_suc(mut peer: *mut wlan_objmgr_peer) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut aid: u16 = (0 as u16);
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_ap_sta_assoc_suc\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_suc\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_suc\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_peer_get_vdev(peer);
    pe_session = pe_find_session_by_vdev_id(mac, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_suc\0".as_ptr()) as *const u8));
        return;
    }
    sta = dph_lookup_hash_entry(mac, (((&raw mut (*(peer)).macaddr)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_suc\0".as_ptr()) as *const u8));
        return;
    }
    if ((lim_send_mlm_assoc_ind(mac, sta, pe_session)) != ((0 as u32))) {
        lim_reject_association(mac, (((&raw mut (*(sta)).staAddr)) as *mut u8), lim_sta_context::__bf_get_subType((((&raw mut (*(sta)).mlmStaContext)) as *const lim_sta_context)), (((1 as i32)) as u8), ((*(sta)).mlmStaContext).authType, (*(sta)).assocId, (((1 as i32)) as u8), (((1 as i32)) as u32), pe_session);
    }
}

// source line 832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ap_mlo_sta_peer_ind(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut sta: *mut sDphHashNode, mut add_sta_rsp_status: bool) {
    let mut assoc_req: *mut sSirAssocReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAssocReq);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut linfo: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(!(sta).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_ap_mlo_sta_peer_ind\0".as_ptr()) as *const u8));
        return;
    }
    if add_sta_rsp_status {
        peer = wlan_objmgr_get_peer_by_mac((*(mac)).psoc, (((&raw mut (*(sta)).staAddr)) as *mut u8), (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_ap_mlo_sta_peer_ind\0".as_ptr()) as *const u8));
            return;
        }
        if lim_is_mlo_recv_assoc(sta) {
            assoc_req = (((*((*(pe_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize))) as *mut sSirAssocReq);
            if ((((((*(assoc_req)).mlo_info).num_partner_links) as u64)) < ((3 as u64))) {
                qdf_mem_copy((((((&raw mut (info))) as *mut mlo_partner_info)) as *mut core::ffi::c_void), (((((&raw mut (*(assoc_req)).mlo_info)) as *mut mlo_partner_info)) as *const core::ffi::c_void), (((176u64)) as u32));
                linfo = (((((((&raw mut (info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((info).num_partner_links) as isize))) as *mut mlo_link_info);
                (*(linfo)).link_id = wlan_vdev_get_link_id((*(pe_session)).vdev);
                qdf_mem_copy((((((&raw mut ((*(linfo)).link_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(sta)).staAddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                { let __lp = ((&raw mut (info).num_partner_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                wlan_mlo_peer_create((*(pe_session)).vdev, peer, (((&raw mut (info))) as *mut mlo_partner_info), (*(assoc_req)).assoc_req_buf, (*(sta)).assocId);
                wlan_mlo_peer_initialize_eml_info(peer, (((&raw mut (*(sta)).eml_info)) as *mut wlan_mlo_eml_cap));
                wlan_mlo_peer_initialize_mld_info(peer, (((&raw mut (*(sta)).mld_info)) as *mut wlan_mlo_mld_cap));
            } else {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid partner link number %d\0".as_ptr()) as *const u8), ((b"lim_ap_mlo_sta_peer_ind\0".as_ptr()) as *const u8), ((((*(assoc_req)).mlo_info).num_partner_links) as i32));
            }
        } else {
            ml_peer = wlan_mlo_get_mlpeer_by_aid((*((*(pe_session)).vdev)).mlo_dev_ctx, (*(sta)).assocId);
            if !(ml_peer).is_null() {
                wlan_mlo_link_peer_attach(ml_peer, peer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            }
        }
        wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
    } else {
        if (!(lim_is_mlo_recv_assoc(sta))) {
            ml_peer = wlan_mlo_get_mlpeer_by_aid((*((*(pe_session)).vdev)).mlo_dev_ctx, (*(sta)).assocId);
            if !(ml_peer).is_null() {
                wlan_mlo_partner_peer_create_failed_notify(ml_peer);
            }
        }
    }
}

// source line 909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_partner_auth_type(mut session: *mut pe_session, mut partner_peer_idx: u16, mut auth_type: *mut u32) -> bool {
    let mut status: bool = ((0 as i32)) != 0;
    let mut assoc_link_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    lim_mlo_get_assoc_link_session_sta_ds(session, partner_peer_idx, (((&raw mut (assoc_link_session))) as *mut *mut pe_session), (((&raw mut (sta_ds))) as *mut *mut sDphHashNode));
    if !(sta_ds).is_null() {
        (*(auth_type)) = ((*(sta_ds)).mlmStaContext).authType;
        status = ((1 as i32)) != 0;
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_partner_auth_type\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_ap_sta_assoc_fail(mut peer: *mut wlan_objmgr_peer) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut aid: u16 = (0 as u16);
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_ap_sta_assoc_fail\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_fail\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_fail\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_fail\0".as_ptr()) as *const u8));
        return;
    }
    pe_session = pe_find_session_by_vdev_id(mac, ((*(vdev)).vdev_objmgr).vdev_id);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_fail\0".as_ptr()) as *const u8));
        return;
    }
    sta = dph_lookup_hash_entry(mac, (((&raw mut (*(peer)).macaddr)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_ap_sta_assoc_fail\0".as_ptr()) as *const u8));
        return;
    }
    lim_reject_association(mac, (((&raw mut (*(sta)).staAddr)) as *mut u8), lim_sta_context::__bf_get_subType((((&raw mut (*(sta)).mlmStaContext)) as *const lim_sta_context)), (((1 as i32)) as u8), ((*(sta)).mlmStaContext).authType, (*(sta)).assocId, (((1 as i32)) as u8), (((1 as i32)) as u32), pe_session);
}

// source line 974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_delete_link_peer(mut pe_session: *mut pe_session, mut sta_ds: *mut sDphHashNode) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_mlo_delete_link_peer\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx is null\0".as_ptr()) as *const u8), ((b"lim_mlo_delete_link_peer\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe session is null\0".as_ptr()) as *const u8), ((b"lim_mlo_delete_link_peer\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_delete_link_peer\0".as_ptr()) as *const u8));
        return;
    }
    if (!(lim_is_mlo_conn(pe_session, sta_ds))) {
        return;
    }
    peer = wlan_objmgr_get_peer_by_mac((*(mac)).psoc, (((&raw mut (*(sta_ds)).staAddr)) as *mut u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"lim_mlo_delete_link_peer\0".as_ptr()) as *const u8));
        return;
    }
    wlan_mlo_link_peer_delete(peer);
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
}

// source line 1017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_assoc_ind_upper_layer(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut mlo_info: *mut mlo_partner_info) -> u32 {
    let mut link: i32 = 0 as i32;
    let mut link_id: u8 = 0 as u8;
    let mut link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut lk_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut aid: u16 = 0 as u16;
    let mut sme_assoc_ind: *mut assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut lim_assoc_ind: *mut sLimMlmAssocInd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sLimMlmAssocInd);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(!(mlo_info).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_info is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
        return status;
    }
    status = (0 as u32);
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < ((((*(mlo_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            link_id = ((*((((&raw mut (*(mlo_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_id;
            link_addr = (((&raw mut ((*((((&raw mut (*(mlo_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_addr)) as *mut qdf_mac_addr);
            lk_session = pe_find_partner_session_by_link_id(pe_session, link_id);
            if (!(!(lk_session).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_session is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
            sta = dph_lookup_hash_entry(mac, (((&raw mut (*(link_addr)).bytes)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(lk_session)).dph).dphHashTable)) as *mut dph_hash_table));
            if (!(!(sta).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta_ds is NULL\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                lim_mlo_release_vdev_ref((*(lk_session)).vdev);
                break '__kf_loop_1;
            }
            lim_assoc_ind = ((__qdf_mem_malloc((2904u64), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8), (((1066 as i32)) as u32))) as *mut sLimMlmAssocInd);
            if (!(!(lim_assoc_ind).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lim assoc ind allocate error\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
                __qdf_mem_free((*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)));
                (*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                status = (((16 as i32)) as u32);
                lim_mlo_release_vdev_ref((*(lk_session)).vdev);
                break '__kf_loop_1;
            }
            if (!(lim_fill_lim_assoc_ind_params(lim_assoc_ind, mac, sta, lk_session))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lim assoc ind fill error\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
                __qdf_mem_free(((lim_assoc_ind) as *mut core::ffi::c_void));
                __qdf_mem_free((*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)));
                (*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                status = (((16 as i32)) as u32);
                lim_mlo_release_vdev_ref((*(lk_session)).vdev);
                break '__kf_loop_1;
            }
            sme_assoc_ind = ((__qdf_mem_malloc((2952u64), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8), (((1086 as i32)) as u32))) as *mut assoc_ind);
            if (!(!(sme_assoc_ind).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme assoc ind allocate error\0".as_ptr()) as *const u8), ((b"lim_mlo_assoc_ind_upper_layer\0".as_ptr()) as *const u8));
                __qdf_mem_free(((lim_assoc_ind) as *mut core::ffi::c_void));
                __qdf_mem_free((*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)));
                (*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                status = (((16 as i32)) as u32);
                lim_mlo_release_vdev_ref((*(lk_session)).vdev);
                break '__kf_loop_1;
            }
            (*(sme_assoc_ind)).messageType = (((5156 as i32)) as u16);
            lim_fill_sme_assoc_ind_params(mac, lim_assoc_ind, sme_assoc_ind, lk_session, ((1 as i32)) != 0);
            qdf_mem_zero((((((&raw mut (msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
            (msg).r#type = (((5156 as i32)) as u16);
            (msg).bodyptr = ((sme_assoc_ind) as *mut core::ffi::c_void);
            (msg).bodyval = (0 as u32);
            (*(sme_assoc_ind)).reassocReq = (lim_sta_context::__bf_get_subType((((&raw mut (*(sta)).mlmStaContext)) as *const lim_sta_context))) != 0;
            (*(sme_assoc_ind)).timingMeasCap = (*(sta)).timingMeasCap;
            {
            }
            lim_sys_process_mmh_msg_api(mac, (((&raw mut (msg))) as *mut scheduler_msg));
            __qdf_mem_free(((lim_assoc_ind) as *mut core::ffi::c_void));
            lim_free_assoc_req_frm_buf((((*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize))) as *mut sSirAssocReq));
            __qdf_mem_free((*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)));
            (*((*(lk_session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            lim_mlo_release_vdev_ref((*(lk_session)).vdev);
        }
    }
    return status;
}

// source line 1123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_save_mlo_info(mut sta_ds: *mut sDphHashNode, mut mlo_info: *mut mlo_partner_info) {
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ds is null\0".as_ptr()) as *const u8), ((b"lim_mlo_save_mlo_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(sta_ds)).mlo_info)) as *mut mlo_partner_info)) as *mut core::ffi::c_void), ((mlo_info) as *const core::ffi::c_void), (((176u64)) as u32));
}

// source line 1134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_mlo_save_eml_info(mut sta_ds: *mut sDphHashNode, mut eml_info: *mut wlan_mlo_eml_cap) {
    (*(sta_ds)).eml_info = (*(eml_info));
}

// source line 1140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_fill_complete_mlo_ie(mut session: *mut pe_session, mut total_len: u16, mut target: *mut u8) -> u32 {
    let mut sta_prof: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut mlo_ie_total_len: u16 = 0 as u16;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u16 = 0 as u16;
    let mut consumed: u16 = (0 as u16);
    let mut index: u16 = (0 as u16);
    let mut mlo_ie: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    if (!(!(session).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlo_ie = (((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie);
    if ((((total_len) as i32)) > ((257 as i32))) {
        (*((((&raw mut (*(mlo_ie)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
    } else {
        (*((((&raw mut (*(mlo_ie)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((total_len) as i32)).wrapping_sub((2 as i32)))) as u8);
    }
    buf = ((__qdf_mem_malloc(((total_len) as u64), ((b"lim_fill_complete_mlo_ie\0".as_ptr()) as *const u8), (((1160 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    pbuf = buf;
    qdf_mem_copy(((pbuf) as *mut core::ffi::c_void), (((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(mlo_ie)).num_data) as u32));
    { let __old = pbuf; let __nv = __old.wrapping_offset(((((*(mlo_ie)).num_data) as i32)) as isize); pbuf = __nv; __nv };
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(mlo_ie)).num_sta_profile) as i32)))) { break '__kf_loop_1; }
            sta_prof = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((i) as isize))) as *mut wlan_mlo_sta_profile);
            qdf_mem_copy(((pbuf) as *mut core::ffi::c_void), (((((&raw mut (*(sta_prof)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(sta_prof)).num_data) as u32));
            { let __old = pbuf; let __nv = __old.wrapping_offset(((((*(sta_prof)).num_data) as i32)) as isize); pbuf = __nv; __nv };
        }
    }
    (*(target).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
    (*(target).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
    mlo_ie_total_len = ((((((((((pbuf) as usize as isize).wrapping_sub((buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((2 as i32)) as i64)))) as u16);
    if ((((mlo_ie_total_len) as i32)) > (((((total_len) as i32)).wrapping_sub((2 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len: %u, %u\0".as_ptr()) as *const u8), ((b"lim_fill_complete_mlo_ie\0".as_ptr()) as *const u8), ((mlo_ie_total_len) as i32), ((total_len) as i32));
        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((mlo_ie_total_len) as i32)))) { break '__kf_loop_2; }
            if (((((i) as i32)) != 0) && ((({ let __a: i32 = ((i) as i32); let __b: i32 = (255 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))))) {
                (*(target).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (((242 as i32)) as u8);
                if ((((((mlo_ie_total_len) as i32)).wrapping_sub(((i) as i32)))) > ((255 as i32))) {
                    (*(target).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (((255 as i32)) as u8);
                } else {
                    (*(target).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = ((((((mlo_ie_total_len) as i32)).wrapping_sub(((i) as i32)))) as u8);
                }
            }
            (*(target).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        }
    }
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"pack mlo ie %d bytes, expected to copy %d bytes\0".as_ptr()) as *const u8), ((consumed) as i32), ((total_len) as i32));
    qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), ((target) as *mut core::ffi::c_void), ((consumed) as i32));
    return (0 as u32);
}

// source line 1203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_caculate_mlo_ie_length(mut mlo_ie: *mut wlan_mlo_ie) -> u16 {
    let mut sta_prof: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut total_len: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut tmp: u16 = 0 as u16;
    total_len = (*(mlo_ie)).num_data;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(mlo_ie)).num_sta_profile) as i32)))) { break '__kf_loop_1; }
            sta_prof = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((i) as isize))) as *mut wlan_mlo_sta_profile);
            { let __old = total_len; let __nv = __old.wrapping_add((((((*(sta_prof)).num_data) as i32)) as u16)); total_len = __nv; __nv };
        }
    }
    if ((((total_len) as i32)) > ((257 as i32))) {
        tmp = ((((((total_len) as i32)).wrapping_sub((257 as i32)))) as u16);
        '__kf_loop_2: while ((((tmp) as i32)) > ((255 as i32))) {
            { let __old = total_len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); total_len = __nv; __nv };
            { let __old = tmp; let __nv = __old.wrapping_sub((((255 as i32)) as u16)); tmp = __nv; __nv };
        }
        { let __old = total_len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); total_len = __nv; __nv };
    }
    return total_len;
}

// source line 1229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_store_mlo_ie_raw_info(mut ie: *mut u8, mut sta_prof_ie: *mut u8, mut total_len: u32, mut mlo_ie: *mut wlan_mlo_ie) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut frag_num: u32 = (0 as u32);
    let mut sta_index: u32 = 0 as u32;
    let mut ml_ie_len: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut copied: u32 = 0 as u32;
    let mut pfrm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut sta_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frag: bool = ((0 as i32)) != 0;
    if (!(!(ie).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((mlo_ie) as *mut core::ffi::c_void), (((1316u64)) as u32));
    (*(mlo_ie)).num_data = ((((((((sta_prof_ie) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    if (((((*(mlo_ie)).num_data) as i32)) > ((257 as i32))) {
        (*(mlo_ie)).num_data = (0 as u16);
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), (((*(mlo_ie)).num_data) as u32));
    pfrm = ie;
    ml_ie_len = (((((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
    '__kf_loop_1: while ((ml_ie_len) < (total_len)) {
        { let __old = frag_num; let __nv = (__old).wrapping_add(1); frag_num = __nv; __old };
        { let __old = pfrm; let __nv = __old.wrapping_offset(((((2 as i32)).wrapping_add((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as i32)))) as isize); pfrm = __nv; __nv };
        { let __old = ml_ie_len; let __nv = __old.wrapping_add((((((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32)); ml_ie_len = __nv; __nv };
    }
    ml_ie_len = ((total_len).wrapping_sub(((frag_num).wrapping_mul((((2 as i32)) as u32)))));
    __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"ml_ie_len: %d, total_len: %d, frag_num: %d\0".as_ptr()) as *const u8), ml_ie_len, total_len, frag_num);
    buf = ((__qdf_mem_malloc(((total_len) as u64), ((b"lim_store_mlo_ie_raw_info\0".as_ptr()) as *const u8), (((1274 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    index = (0 as u32);
    copied = (0 as u32);
    (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(ie).wrapping_offset(({ let __old = copied; let __nv = (__old).wrapping_add(1); copied = __nv; __old }) as isize));
    (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(ie).wrapping_offset(({ let __old = copied; let __nv = (__old).wrapping_add(1); copied = __nv; __old }) as isize));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((ml_ie_len).wrapping_sub((((2 as i32)) as u32)))))) { break '__kf_loop_2; }
            if (((i) != 0) && ((({ let __a: u32 = i; let __b: u32 = (((255 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
                { let __old = copied; let __nv = __old.wrapping_add((((2 as i32)) as u32)); copied = __nv; __nv };
            }
            (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(ie).wrapping_offset(({ let __old = copied; let __nv = (__old).wrapping_add(1); copied = __nv; __old }) as isize));
        }
    }
    sta_index = (0 as u32);
    copied = (((*(mlo_ie)).num_data) as u32);
    pfrm = (buf).wrapping_offset((copied) as isize);
    '__kf_loop_3: while ((((((copied) < (ml_ie_len))) && (((sta_index) < ((((2 as i32)) as u32)))))) && ((((((*(pfrm).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))))) {
        sta_prof = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((sta_index) as isize))) as *mut wlan_mlo_sta_profile);
        sta_data = (((&raw mut (*(sta_prof)).data)) as *mut u8);
        index = (0 as u32);
        (*(sta_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = copied; let __nv = (__old).wrapping_add(1); copied = __nv; __old }) as isize));
        (*(sta_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = copied; let __nv = (__old).wrapping_add(1); copied = __nv; __old }) as isize));
        '__kf_loop_4: loop {
            '__kf_dw_4: {
                if ((((index).wrapping_add((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as u32)))) > ((((514 as i32)) as u32))) {
                    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"no enough buf to store sta prof\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as u32)))) { break '__kf_loop_5; }
                        if ((copied) >= (ml_ie_len)) {
                            __qdf_trace_noop((((53 as i32)) as u32), ((b"Buf length exceeded, copied %d ml_ie_len %d\0".as_ptr()) as *const u8), copied, ml_ie_len);
                            __qdf_mem_free(((buf) as *mut core::ffi::c_void));
                            return (((4 as i32)) as u32);
                        }
                        (*(sta_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = copied; let __nv = (__old).wrapping_add(1); copied = __nv; __old }) as isize));
                    }
                }
                (*(sta_prof)).num_data = ((index) as u16);
                if ((((((copied) < (ml_ie_len))) && ((((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(pfrm).wrapping_offset(((257 as i32)) as isize))) as i32)) == ((254 as i32))))) {
                    frag = ((1 as i32)) != 0;
                    { let __old = copied; let __nv = __old.wrapping_add((((2 as i32)) as u32)); copied = __nv; __nv };
                } else {
                    frag = ((0 as i32)) != 0;
                }
                { let __old = pfrm; let __nv = __old.wrapping_offset(((((((*(pfrm).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pfrm = __nv; __nv };
            }
            if !(frag) { break '__kf_loop_4; }
        }
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"sta index: %d, sta_data len: %d, copied: %d\0".as_ptr()) as *const u8), sta_index, index, copied);
        { let __old = sta_index; let __nv = (__old).wrapping_add(1); sta_index = __nv; __old };
    }
    (*(mlo_ie)).num_sta_profile = ((sta_index) as u16);
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_add_frag_ie_for_sta_profile(mut data: *mut u8, mut len: *mut u16) -> u32 {
    let mut total_len: u16 = 0 as u16;
    let mut tmp: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut consumed: u16 = (0 as u16);
    let mut index: u16 = (0 as u16);
    total_len = (*(len));
    buf = ((__qdf_mem_malloc(((total_len) as u64), ((b"lim_add_frag_ie_for_sta_profile\0".as_ptr()) as *const u8), (((1352 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((total_len) as u32));
    if ((((total_len) as i32)) > ((257 as i32))) {
        tmp = ((((((total_len) as i32)).wrapping_sub((257 as i32)))) as u16);
        '__kf_loop_1: while ((((tmp) as i32)) > ((255 as i32))) {
            { let __old = total_len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); total_len = __nv; __nv };
            { let __old = tmp; let __nv = __old.wrapping_sub((((255 as i32)) as u16)); tmp = __nv; __nv };
        }
        { let __old = total_len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); total_len = __nv; __nv };
    }
    (*(data).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
    (*(data).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((((*(len))) as i32)).wrapping_sub((2 as i32)))))) { break '__kf_loop_2; }
            (*(data).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (*(buf).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
            if (((((i) as i32)) != 0) && ((({ let __a: i32 = ((i) as i32); let __b: i32 = (255 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))))) {
                (*(data).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (((254 as i32)) as u8);
                if (((((((((*(len))) as i32)).wrapping_sub((2 as i32)))).wrapping_sub(((i) as i32)))) > ((255 as i32))) {
                    (*(data).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (((255 as i32)) as u8);
                } else {
                    (*(data).wrapping_offset(({ let __old = consumed; let __nv = (__old).wrapping_add(1); consumed = __nv; __old }) as isize)) = (((((((((*(len))) as i32)).wrapping_sub((2 as i32)))).wrapping_sub(((i) as i32)))) as u8);
                }
            }
        }
    }
    (*(len)) = total_len;
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_fill_assoc_req_mlo_ie(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut frm: *mut sDot11fAssocRequest) -> u16 {
    let mut status: u32 = 0 as u32;
    (*(session)).mlo_ie_total_len = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie)) as *mut core::ffi::c_void), (((1316u64)) as u32));
    if ((((wlan_vdev_mlme_get_opmode((*(session)).vdev)) == ((0 as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev((*(session)).vdev)) as i32)) != 0)) {
        status = populate_dot11f_assoc_req_mlo_ie(mac_ctx, session, frm);
        if (((0 as u32)) == (status)) {
            (*(session)).mlo_ie_total_len = lim_caculate_mlo_ie_length((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie));
        }
    }
    return (*(session)).mlo_ie_total_len;
}

// source line 1411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_send_assoc_rsp_mgmt_frame_mlo(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut sta: *mut sDphHashNode, mut frm: *mut sDot11fAssocResponse) -> u16 {
    let mut status: u32 = 0 as u32;
    (*(session)).mlo_ie_total_len = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie)) as *mut core::ffi::c_void), (((1316u64)) as u32));
    status = populate_dot11f_assoc_rsp_mlo_ie(mac_ctx, session, sta, frm);
    if (((0 as u32)) == (status)) {
        (*(session)).mlo_ie_total_len = lim_caculate_mlo_ie_length((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie));
    }
    return (*(session)).mlo_ie_total_len;
}

// source line 1429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_send_bcn_frame_mlo(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u16 {
    let mut status: u32 = 0 as u32;
    (*(session)).mlo_ie_total_len = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie)) as *mut core::ffi::c_void), (((1316u64)) as u32));
    status = populate_dot11f_bcn_mlo_ie(mac_ctx, session);
    if (((0 as u32)) == (status)) {
        (*(session)).mlo_ie_total_len = lim_caculate_mlo_ie_length((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie));
    }
    return (*(session)).mlo_ie_total_len;
}

// source line 1445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_send_probe_req_frame_mlo(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u16 {
    let mut status: u32 = 0 as u32;
    (*(session)).mlo_ie_total_len = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie)) as *mut core::ffi::c_void), (((1316u64)) as u32));
    status = populate_dot11f_probe_req_mlo_ie(mac_ctx, session);
    if (((0 as u32)) == (status)) {
        (*(session)).mlo_ie_total_len = lim_caculate_mlo_ie_length((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie));
    }
    return (*(session)).mlo_ie_total_len;
}

// source line 1461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_send_tdls_mgmt_frame_mlo(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u16 {
    let mut status: u32 = 0 as u32;
    (*(session)).mlo_ie_total_len = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie)) as *mut core::ffi::c_void), (((1316u64)) as u32));
    status = populate_dot11f_tdls_mgmt_mlo_ie(mac_ctx, session);
    if (((0 as u32)) == (status)) {
        (*(session)).mlo_ie_total_len = lim_caculate_mlo_ie_length((((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie));
    }
    return (*(session)).mlo_ie_total_len;
}

// source line 1477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_get_frame_mlo_ie_len(mut session: *mut pe_session) -> u16 {
    if !(session).is_null() {
        return (*(session)).mlo_ie_total_len;
    } else {
        return (0 as u16);
    }
    0 as u16
}

// source line 1486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_is_ml_peer_state_disconn(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut mac_addr: *mut u8) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut is_ml_peer_disconn: bool = false;
    '__lbl_end: {
        ml_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
        is_ml_peer_disconn = ((0 as i32)) != 0;
        peer = wlan_objmgr_get_peer_by_mac((*(mac_ctx)).psoc, mac_addr, (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"lim_is_ml_peer_state_disconn\0".as_ptr()) as *const u8));
            return is_ml_peer_disconn;
        }
        if (((((*(session)).opmode) == ((0 as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev((*(session)).vdev)) as i32)) != 0)) {
            ml_peer = (*(peer)).mlo_peer_ctx;
        }
        if (!(!(ml_peer).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML peer ctx not found\0".as_ptr()) as *const u8), ((b"lim_is_ml_peer_state_disconn\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (((0 as u32)) == (wlan_mlo_peer_is_disconnect_progress(ml_peer))) {
            is_ml_peer_disconn = ((1 as i32)) != 0;
        }
    } // label: end
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
    return is_ml_peer_disconn;
    false
}

// source line 1519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_is_emlsr_band_supported(mut session: *mut pe_session) -> bool {
    let mut i: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    let mut partner_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    if (!(!((*(session)).lim_join_req).is_null())) {
        partner_info = (((&raw mut (*(session)).ml_partner_info)) as *mut mlo_partner_info);
    } else {
        partner_info = (((&raw mut (*((*(session)).lim_join_req)).partner_info)) as *mut mlo_partner_info);
    }
    if wlan_reg_is_24ghz_ch_freq((*(session)).curr_op_freq) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            freq = ((((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).chan_freq) as u32);
            if wlan_reg_is_24ghz_ch_freq(freq) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

