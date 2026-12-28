// ===========================================================================
// LAYER 1: Module Core Logic — wlan_if_mgr_roam
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/interface_mgr/src/wlan_if_mgr_roam.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_is_assoc_link_of_vdev(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut cur_vdev_id: u8) -> bool {
    let mut cur_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    cur_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, cur_vdev_id, (((78 as i32)) as u32));
    if (!(!(cur_vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    assoc_vdev = wlan_mlo_get_assoc_link_vdev(cur_vdev);
    wlan_objmgr_vdev_release_ref(cur_vdev, (((78 as i32)) as u32));
    if ((vdev) == (assoc_vdev)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 74
unsafe extern "C" fn if_mgr_enable_roaming_on_vdev(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut roam_arg: *mut change_roam_state_arg = ((arg) as *mut change_roam_state_arg);
    let mut vdev_id: u8 = 0 as u8;
    let mut curr_vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    curr_vdev_id = (*(roam_arg)).curr_vdev_id;
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    if (((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0) || ((((if_mgr_is_assoc_link_of_vdev(pdev, vdev, curr_vdev_id)) as i32)) != 0)) {
        return;
    }
    if ((((((curr_vdev_id) as i32)) != (((vdev_id) as i32)))) && (((((*(vdev)).vdev_mlme).mlme_state) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((120 as i32)) as u32), ((b"Enable roaming for vdev_id %d, requestor %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(roam_arg)).requestor);
        mlme_set_rso_pending_disable_req_bitmap(psoc, vdev_id, (*(roam_arg)).requestor, ((1 as i32)) != 0);
        wlan_cm_enable_rso(pdev, vdev_id, (*(roam_arg)).requestor, (((43 as i32)) as u8));
    }
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_enable_roaming(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut requestor: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut roam_arg: change_roam_state_arg = core::mem::zeroed::<change_roam_state_arg>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (roam_arg).requestor = requestor;
    (roam_arg).curr_vdev_id = vdev_id;
    status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_enable_roaming_on_vdev), (((((&raw mut (roam_arg))) as *mut change_roam_state_arg)) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
    return status;
}

// source line 130
unsafe extern "C" fn if_mgr_disable_roaming_on_vdev(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut roam_arg: *mut change_roam_state_arg = ((arg) as *mut change_roam_state_arg);
    let mut vdev_id: u8 = 0 as u8;
    let mut curr_vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    curr_vdev_id = (*(roam_arg)).curr_vdev_id;
    if ((((((((curr_vdev_id) as i32)) == (((vdev_id) as i32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))))) || (((((*(vdev)).vdev_mlme).mlme_state) != ((((3 as i32)) as u32))))) {
        return;
    }
    if wlan_cm_is_vdev_roaming(vdev) {
        mlme_set_rso_pending_disable_req_bitmap(psoc, vdev_id, (*(roam_arg)).requestor, ((0 as i32)) != 0);
        return;
    }
    __qdf_trace_noop((((120 as i32)) as u32), ((b"Roaming disabled on vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    wlan_cm_disable_rso(pdev, vdev_id, (*(roam_arg)).requestor, (((48 as i32)) as u8));
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_disable_roaming(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut requestor: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut roam_arg: change_roam_state_arg = core::mem::zeroed::<change_roam_state_arg>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (roam_arg).requestor = requestor;
    (roam_arg).curr_vdev_id = vdev_id;
    status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_disable_roaming_on_vdev), (((((&raw mut (roam_arg))) as *mut change_roam_state_arg)) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
    return status;
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_enable_roaming_on_connected_sta(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if mlo_mgr_is_link_switch_in_progress(vdev) {
        return (0 as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((((policy_mgr_is_sta_active_connection_exists(psoc)) as i32)) != 0) && ((((mlo_is_enable_roaming_on_connected_sta_allowed(vdev)) as i32)) != 0)) {
        wlan_cm_enable_roaming_on_connected_sta(pdev, vdev_id);
        policy_mgr_set_pcl_for_connected_vdev(psoc, vdev_id, ((1 as i32)) != 0);
    }
    return (0 as u32);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_enable_roaming_after_p2p_disconnect(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut requestor: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_arg: change_roam_state_arg = core::mem::zeroed::<change_roam_state_arg>();
    let mut vdev_id: u8 = 0 as u8;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    (roam_arg).requestor = requestor;
    (roam_arg).curr_vdev_id = vdev_id;
    if (((((ucfg_p2p_is_roam_config_disabled(psoc)) as i32)) != 0) && (((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32))))) {
        __qdf_trace_noop((((120 as i32)) as u32), ((b"P2P client disconnected, enable roam\0".as_ptr()) as *const u8));
        status = wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_enable_roaming_on_vdev), (((((&raw mut (roam_arg))) as *mut change_roam_state_arg)) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
    }
    return status;
}

// source line 278
unsafe extern "C" fn if_mgr_calculate_mcc_beacon_interval(mut sta_bi: u16, mut go_given_bi: u16) -> u16 {
    let mut num_beacons: u8 = 0 as u8;
    let mut is_multiple: u8 = 0 as u8;
    let mut go_calculated_bi: u16 = 0 as u16;
    let mut go_final_bi: u16 = 0 as u16;
    let mut sta_calculated_bi: u16 = 0 as u16;
    if ((((go_given_bi) as i32)) < ((100 as i32))) {
        go_calculated_bi = (((100 as i32)) as u16);
    } else {
        go_calculated_bi = (((((100 as i32)).wrapping_add({ let __a: i32 = ((go_given_bi) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }))) as u16);
    }
    if ((((sta_bi) as i32)) == ((0 as i32))) {
        sta_bi = (((100 as i32)) as u16);
        qdf_trace_msg((((120 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sta_bi 2nd parameter is zero, initialize to %d\0".as_ptr()) as *const u8), ((b"if_mgr_calculate_mcc_beacon_interval\0".as_ptr()) as *const u8), ((sta_bi) as i32));
    }
    if ((((sta_bi) as i32)) > (((go_calculated_bi) as i32))) {
        is_multiple = (((!(({ let __a: i32 = ((sta_bi) as i32); let __b: i32 = ((go_calculated_bi) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0))) as u8);
    } else {
        is_multiple = (((!(({ let __a: i32 = ((go_calculated_bi) as i32); let __b: i32 = ((sta_bi) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0))) as u8);
    }
    if (is_multiple) != 0 {
        return go_calculated_bi;
    }
    num_beacons = (({ let __a: i32 = ((sta_bi) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    if (num_beacons) != 0 {
        sta_calculated_bi = (({ let __a: i32 = ((sta_bi) as i32); let __b: i32 = ((num_beacons) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        go_final_bi = sta_calculated_bi;
    } else {
        go_final_bi = go_calculated_bi;
    }
    return go_final_bi;
}

// source line 331
unsafe extern "C" fn if_mgr_send_chng_mcc_beacon_interval(mut vdev: *mut wlan_objmgr_vdev, mut bss_arg: *mut beacon_interval_arg) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p_msg: *mut wlan_change_bi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_change_bi);
    let mut len: u16 = (0 as u16);
    let mut status: u32 = 0 as u32;
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!((*(bss_arg)).update_beacon_interval)) {
        return (0 as u32);
    }
    (*(bss_arg)).update_beacon_interval = ((0 as i32)) != 0;
    len = (((14u64)) as u16);
    p_msg = ((__qdf_mem_malloc(((len) as u64), ((b"if_mgr_send_chng_mcc_beacon_interval\0".as_ptr()) as *const u8), (((346 as i32)) as u32))) as *mut wlan_change_bi);
    if (!(!(p_msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(p_msg)).message_type = (((5160 as i32)) as u16);
    (*(p_msg)).length = len;
    mac_addr = wlan_vdev_get_hw_macaddr(vdev);
    qdf_mem_copy((((((&raw mut (*(p_msg)).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((120 as i32)) as u32), ((b"%pM\0".as_ptr()) as *const u8), mac_addr);
    (*(p_msg)).session_id = wlan_vdev_get_id(vdev);
    __qdf_trace_noop((((120 as i32)) as u32), ((b"session %d BeaconInterval %d\0".as_ptr()) as *const u8), (((*(p_msg)).session_id) as i32), (((*(bss_arg)).bss_beacon_interval) as i32));
    (*(p_msg)).beacon_interval = (*(bss_arg)).bss_beacon_interval;
    (msg).r#type = (((5160 as i32)) as u16);
    (msg).bodyval = (0 as u32);
    (msg).bodyptr = ((p_msg) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((((53 as i32)) as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (367 as i32), ((b"if_mgr_send_chng_mcc_beacon_interval\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((p_msg) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 375
unsafe extern "C" fn if_mgr_update_beacon_interval(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut allow_mcc_go_diff_bi: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut bss_persona: u32 = 0 as u32;
    let mut bss_arg: *mut beacon_interval_arg = ((arg) as *mut beacon_interval_arg);
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    policy_mgr_get_allow_mcc_go_diff_bi(psoc, (((&raw mut (allow_mcc_go_diff_bi))) as *mut u8));
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((78 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    bss_persona = wlan_peer_get_peer_type(peer);
    wlan_objmgr_peer_release_ref(peer, (((78 as i32)) as u32));
    if ((bss_persona) == ((((3 as i32)) as u32))) {
        return;
    }
    if ((((((allow_mcc_go_diff_bi) as i32)) == ((4 as i32)))) && (((((*(bss_arg)).update_beacon_interval) as i32)) != 0)) {
        (*(bss_arg)).status = if_mgr_send_chng_mcc_beacon_interval(vdev, bss_arg);
        return;
    } else {
        if (*(bss_arg)).update_beacon_interval {
            (*(bss_arg)).status = wlan_sap_disconnect_all_p2p_client(vdev_id);
            return;
        }
    }
}

// source line 429
unsafe extern "C" fn if_mgr_update_mcc_p2p_beacon_interval(mut vdev: *mut wlan_objmgr_vdev, mut bss_arg: *mut beacon_interval_arg) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut enable_mcc_mode: u8 = 0 as u8;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_mlme_get_mcc_feature(psoc, (((&raw mut (enable_mcc_mode))) as *mut u8));
    if (!((enable_mcc_mode) != 0)) {
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_update_beacon_interval), ((bss_arg) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
    return (*(bss_arg)).status;
}

// source line 456
unsafe extern "C" fn if_mgr_validate_sta_bcn_intrvl(mut vdev: *mut wlan_objmgr_vdev, mut bss_arg: *mut beacon_interval_arg) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut new_bcn_interval: u16 = 0 as u16;
    let mut beacon_interval: u32 = 0 as u32;
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut curr_persona: u32 = 0 as u32;
    let mut allow_mcc_go_diff_bi: u8 = 0 as u8;
    let mut conc_rule1: u8 = (0 as u8);
    let mut conc_rule2: u8 = (0 as u8);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((78 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return ((0 as i32)) != 0;
    }
    curr_persona = wlan_vdev_mlme_get_opmode(vdev);
    wlan_objmgr_peer_release_ref(peer, (((78 as i32)) as u32));
    if ((((curr_persona) == ((0 as u32)))) || (((curr_persona) == ((((2 as i32)) as u32))))) {
        __qdf_trace_noop((((120 as i32)) as u32), ((b"Bcn Intrvl validation not require for STA/CLIENT\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    chan = wlan_vdev_get_active_channel(vdev);
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get active channel\0".as_ptr()) as *const u8), ((b"if_mgr_validate_sta_bcn_intrvl\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    wlan_util_vdev_mlme_get_param(vdev_mlme, (((3 as i32)) as u32), (((&raw mut (beacon_interval))) as *mut u32));
    if ((((curr_persona) == ((((1 as i32)) as u32)))) && ((((((*(chan)).ch_cfreq1) != ((*(bss_arg)).ch_freq))) || ((((*(chan)).ch_cfreq2) != ((*(bss_arg)).ch_freq)))))) {
        __qdf_trace_noop((((120 as i32)) as u32), ((b"*** MCC with SAP+STA sessions ****\0".as_ptr()) as *const u8));
        (*(bss_arg)).status = (0 as u32);
        return ((1 as i32)) != 0;
    }
    if ((((((curr_persona) == ((((3 as i32)) as u32)))) && ((((((*(chan)).ch_cfreq1) != ((*(bss_arg)).ch_freq))) || ((((*(chan)).ch_cfreq2) != ((*(bss_arg)).ch_freq))))))) && (((beacon_interval) != ((((*(bss_arg)).bss_beacon_interval) as u32))))) {
        policy_mgr_get_allow_mcc_go_diff_bi(psoc, (((&raw mut (allow_mcc_go_diff_bi))) as *mut u8));
        match ((((allow_mcc_go_diff_bi) as i32)) as i128) {
            1 => '__kf_sw_1: {
                (*(bss_arg)).status = (0 as u32);
                return ((1 as i32)) != 0;
            },
            2 | 4 => '__kf_sw_1: {
                policy_mgr_get_conc_rule1(psoc, (((&raw mut (conc_rule1))) as *mut u8));
                policy_mgr_get_conc_rule2(psoc, (((&raw mut (conc_rule2))) as *mut u8));
                if (((((conc_rule1) as i32)) != 0) || ((((conc_rule2) as i32)) != 0)) {
                    new_bcn_interval = (((100 as i32)) as u16);
                } else {
                    new_bcn_interval = if_mgr_calculate_mcc_beacon_interval((*(bss_arg)).bss_beacon_interval, ((beacon_interval) as u16));
                }
                __qdf_trace_noop((((120 as i32)) as u32), ((b"Peer AP BI : %d, new Beacon Interval: %d\0".as_ptr()) as *const u8), (((*(bss_arg)).bss_beacon_interval) as i32), ((new_bcn_interval) as i32));
                if ((((new_bcn_interval) as u32)) != (beacon_interval)) {
                    qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon Interval got changed config used: %d\0".as_ptr()) as *const u8), ((b"if_mgr_validate_sta_bcn_intrvl\0".as_ptr()) as *const u8), ((allow_mcc_go_diff_bi) as i32));
                    (*(bss_arg)).bss_beacon_interval = new_bcn_interval;
                    (*(bss_arg)).update_beacon_interval = ((1 as i32)) != 0;
                    (*(bss_arg)).status = if_mgr_update_mcc_p2p_beacon_interval(vdev, bss_arg);
                    return ((1 as i32)) != 0;
                }
                (*(bss_arg)).status = (0 as u32);
                return ((1 as i32)) != 0;
            },
            3 => '__kf_sw_1: {
                (*(bss_arg)).update_beacon_interval = ((0 as i32)) != 0;
                (*(bss_arg)).status = wlan_sap_stop_bss(vdev_id);
                return ((1 as i32)) != 0;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BcnIntrvl is diff can't connect to preferred AP\0".as_ptr()) as *const u8), ((b"if_mgr_validate_sta_bcn_intrvl\0".as_ptr()) as *const u8));
                (*(bss_arg)).status = (((16 as i32)) as u32);
                return ((1 as i32)) != 0;
            },
        }
    }
    return ((0 as i32)) != 0;
}

// source line 568
unsafe extern "C" fn if_mgr_validate_p2pcli_bcn_intrvl(mut vdev: *mut wlan_objmgr_vdev, mut bss_arg: *mut beacon_interval_arg) -> bool {
    let mut curr_persona: u32 = 0 as u32;
    let mut bss_persona: u32 = 0 as u32;
    let mut beacon_interval: u32 = 0 as u32;
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    curr_persona = wlan_vdev_mlme_get_opmode(vdev);
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((78 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return ((0 as i32)) != 0;
    }
    bss_persona = wlan_peer_get_peer_type(peer);
    wlan_objmgr_peer_release_ref(peer, (((78 as i32)) as u32));
    chan = wlan_vdev_get_active_channel(vdev);
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get active channel\0".as_ptr()) as *const u8), ((b"if_mgr_validate_p2pcli_bcn_intrvl\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    wlan_util_vdev_mlme_get_param(vdev_mlme, (((3 as i32)) as u32), (((&raw mut (beacon_interval))) as *mut u32));
    if ((curr_persona) == ((0 as u32))) {
        __qdf_trace_noop((((120 as i32)) as u32), ((b"Ignore Beacon Interval Validation...\0".as_ptr()) as *const u8));
    } else {
        if ((bss_persona) == ((((3 as i32)) as u32))) {
            if (((((((*(chan)).ch_cfreq1) != ((*(bss_arg)).ch_freq))) || ((((*(chan)).ch_cfreq2) != ((*(bss_arg)).ch_freq))))) && (((beacon_interval) != ((((*(bss_arg)).bss_beacon_interval) as u32))))) {
                qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BcnIntrvl is diff can't connect to P2P_GO network\0".as_ptr()) as *const u8), ((b"if_mgr_validate_p2pcli_bcn_intrvl\0".as_ptr()) as *const u8));
                (*(bss_arg)).status = (((16 as i32)) as u32);
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 621
unsafe extern "C" fn if_mgr_validate_p2pgo_bcn_intrvl(mut vdev: *mut wlan_objmgr_vdev, mut bss_arg: *mut beacon_interval_arg) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut curr_persona: u32 = 0 as u32;
    let mut beacon_interval: u32 = 0 as u32;
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut conc_rule1: u8 = (0 as u8);
    let mut conc_rule2: u8 = (0 as u8);
    let mut new_bcn_interval: u16 = 0 as u16;
    curr_persona = wlan_vdev_mlme_get_opmode(vdev);
    chan = wlan_vdev_get_active_channel(vdev);
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get active channel\0".as_ptr()) as *const u8), ((b"if_mgr_validate_p2pgo_bcn_intrvl\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    wlan_util_vdev_mlme_get_param(vdev_mlme, (((3 as i32)) as u32), (((&raw mut (beacon_interval))) as *mut u32));
    if ((((curr_persona) == ((((2 as i32)) as u32)))) || (((curr_persona) == ((0 as u32))))) {
        if (((((((*(chan)).ch_cfreq1) == ((0 as u32)))) && ((((*(chan)).ch_cfreq2) == ((0 as u32)))))) && (((beacon_interval) == ((0 as u32))))) {
            return ((0 as i32)) != 0;
        }
        if ((((((wlan_vdev_mlme_get_state(vdev)) == ((((3 as i32)) as u32)))) && ((((((*(chan)).ch_cfreq1) != ((*(bss_arg)).ch_freq))) || ((((*(chan)).ch_cfreq2) != ((*(bss_arg)).ch_freq))))))) && (((beacon_interval) != ((((*(bss_arg)).bss_beacon_interval) as u32))))) {
            policy_mgr_get_conc_rule1(psoc, (((&raw mut (conc_rule1))) as *mut u8));
            policy_mgr_get_conc_rule2(psoc, (((&raw mut (conc_rule2))) as *mut u8));
            if (((((conc_rule1) as i32)) != 0) || ((((conc_rule2) as i32)) != 0)) {
                new_bcn_interval = (((100 as i32)) as u16);
            } else {
                new_bcn_interval = if_mgr_calculate_mcc_beacon_interval(((beacon_interval) as u16), (*(bss_arg)).bss_beacon_interval);
            }
            if ((((new_bcn_interval) as i32)) != ((((*(bss_arg)).bss_beacon_interval) as i32))) {
                (*(bss_arg)).bss_beacon_interval = new_bcn_interval;
            }
            (*(bss_arg)).status = (0 as u32);
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 692
unsafe extern "C" fn if_mgr_validate_beacon_interval(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut bss_arg: *mut beacon_interval_arg = ((arg) as *mut beacon_interval_arg);
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut iter_vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut is_done: bool = ((0 as i32)) != 0;
    if ((((iter_vdev_id) as i32)) == ((((*(bss_arg)).curr_vdev_id) as i32))) {
        return;
    }
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((3 as i32)) as u32))) {
        return;
    }
    if (*(bss_arg)).is_done {
        return;
    }
    match (((*(bss_arg)).curr_bss_opmode) as i128) {
        0 => '__kf_sw_1: {
            is_done = if_mgr_validate_sta_bcn_intrvl(vdev, bss_arg);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            is_done = if_mgr_validate_p2pcli_bcn_intrvl(vdev, bss_arg);
            break '__kf_sw_1;
        },
        1 | 5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            is_done = if_mgr_validate_p2pgo_bcn_intrvl(vdev, bss_arg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((120 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BSS opmode not supported: %d\0".as_ptr()) as *const u8), ((b"if_mgr_validate_beacon_interval\0".as_ptr()) as *const u8), (*(bss_arg)).curr_bss_opmode);
        },
    }
    if is_done {
        (*(bss_arg)).is_done = is_done;
    }
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_is_beacon_interval_valid(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut candidate: *mut validate_bss_data) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut bss_arg: beacon_interval_arg = core::mem::zeroed::<beacon_interval_arg>();
    let mut enable_mcc_mode: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    wlan_mlme_get_mcc_feature(psoc, (((&raw mut (enable_mcc_mode))) as *mut u8));
    if (!((enable_mcc_mode) != 0)) {
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((78 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    (bss_arg).curr_vdev_id = vdev_id;
    (bss_arg).curr_bss_opmode = wlan_vdev_mlme_get_opmode(vdev);
    (bss_arg).ch_freq = (*(candidate)).chan_freq;
    (bss_arg).bss_beacon_interval = (*(candidate)).beacon_interval;
    (bss_arg).is_done = ((0 as i32)) != 0;
    wlan_objmgr_vdev_release_ref(vdev, (((78 as i32)) as u32));
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_validate_beacon_interval), (((((&raw mut (bss_arg))) as *mut beacon_interval_arg)) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
    if (!((bss_arg).is_done)) {
        return ((1 as i32)) != 0;
    }
    if ((((((bss_arg).is_done) as i32)) != 0) && ((((0 as u32)) == ((bss_arg).status)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 775
unsafe extern "C" fn if_mgr_get_vdev_id_from_bssid(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut bssid_arg: *mut bssid_search_arg = ((arg) as *mut bssid_search_arg);
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (!(((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32))))))) {
        return;
    }
    if ((wlan_vdev_mlme_get_state(vdev)) != ((((3 as i32)) as u32))) {
        return;
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((78 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    if ((qdf_mem_cmp((((((&raw mut ((*(bssid_arg)).peer_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
        (*(bssid_arg)).vdev_id = wlan_vdev_get_id(vdev);
    }
    wlan_objmgr_peer_release_ref(peer, (((78 as i32)) as u32));
}

// source line 805
unsafe extern "C" fn if_mgr_t2lm_validate_candidate(mut cm_ctx: *mut cnx_mgr, mut scan_entry: *mut scan_cache_entry) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((((!(!(scan_entry).is_null()))) || ((!(!(cm_ctx).is_null()))))) || ((!(!((*(cm_ctx)).vdev).is_null())))) {
        return (((29 as i32)) as u32);
    }
    vdev = (*(cm_ctx)).vdev;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!((wlan_mlme_get_t2lm_negotiation_supported(psoc)) != 0)) {
        return (0 as u32);
    }
    if (((((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0) || (((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))))) || ((!(!((*((((&raw mut ((*(scan_entry)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
        return (0 as u32);
    }
    return wlan_t2lm_validate_candidate(scan_entry);
}

// source line 844
#[inline(always)]
unsafe extern "C" fn if_mgr_get_conc_ext_flags(mut vdev: *mut wlan_objmgr_vdev, mut candidate_info: *mut validate_bss_data) -> u32 {
    let mut mld_addr: *mut qdf_mac_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr)) {
        return policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0);
    }
    return policy_mgr_get_conc_ext_flags(vdev, (*(candidate_info)).is_mlo);
}

// source line 860
unsafe extern "C" fn if_mgr_update_candidate(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut candidate_info: *mut validate_bss_data) {
    let mut scan_entry: *mut scan_cache_entry = (*(candidate_info)).scan_entry;
    let mut attr: action_oui_search_attr = { let mut __init: action_oui_search_attr = core::mem::zeroed();
__init.ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    if (!(((((!(((*(scan_entry)).ie_list).multi_link_bv).is_null()) || (!(((*(scan_entry)).ie_list).ehtcap).is_null()))) || (!(((*(scan_entry)).ie_list).ehtop).is_null())))) {
        return;
    }
    (attr).ie_data = util_scan_entry_ie_data(scan_entry);
    (attr).ie_length = ((util_scan_entry_ie_len(scan_entry)) as u32);
    if (((((!(mlme_get_bss_11be_allowed(psoc, (((&raw mut (*(candidate_info)).peer_addr)) as *mut qdf_mac_addr), (attr).ie_data, (attr).ie_length)))) || ((((wlan_vdev_mlme_get_user_dis_eht_flag(vdev)) as i32)) != 0))) || ((!(wlan_reg_phybitmap_support_11be(wlan_vdev_get_pdev(vdev)))))) {
        ((*(scan_entry)).ie_list).multi_link_bv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(scan_entry)).ie_list).ehtcap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(scan_entry)).ie_list).ehtop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        qdf_mem_zero((((((&raw mut (*(scan_entry)).ml_info)) as *mut ml_info)) as *mut core::ffi::c_void), (((160u64)) as u32));
        (*(candidate_info)).is_mlo = ((0 as i32)) != 0;
        return;
    }
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn if_mgr_validate_candidate(mut vdev: *mut wlan_objmgr_vdev, mut event_data: *mut if_mgr_event_data) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut op_mode: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut bssid_arg: bssid_search_arg = core::mem::zeroed::<bssid_search_arg>();
    let mut candidate_info: *mut validate_bss_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut validate_bss_data);
    let mut chan_freq: u32 = 0 as u32;
    let mut conc_freq: u32 = 0 as u32;
    let mut conc_ext_flags: u32 = 0 as u32;
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut status: u32 = 0 as u32;
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie_len: u16 = 0 as u16;
    let mut is_dfs_owner: bool = false;
    let mut is_valid_ap_assist: bool = false;
    '__lbl_end: {
        candidate_info = (((&raw mut (*(event_data)).validate_bss_info)) as *mut validate_bss_data);
        chan_freq = (*(candidate_info)).chan_freq;
        conc_freq = (0 as u32);
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"if_mgr_validate_candidate\0".as_ptr()) as *const u8), (((922 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            return (((16 as i32)) as u32);
        }
        op_mode = wlan_vdev_mlme_get_opmode(vdev);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            return (((16 as i32)) as u32);
        }
        if_mgr_update_candidate(psoc, vdev, candidate_info);
        if ((op_mode) == ((0 as u32))) {
            if (!(policy_mgr_is_sta_chan_valid_for_connect_and_roam(pdev, chan_freq))) {
                __qdf_trace_noop((((120 as i32)) as u32), ((b"STA connection not allowed on bssid: %pM with freq: %d (6Ghz or indoor(%d)), as not valid for connection\0".as_ptr()) as *const u8), (((&raw mut ((*(candidate_info)).peer_addr).bytes)) as *mut u8), chan_freq, ((wlan_reg_is_freq_indoor(pdev, chan_freq)) as i32));
                return (((4 as i32)) as u32);
            }
            status = if_mgr_t2lm_validate_candidate(cm_ctx, (*(candidate_info)).scan_entry);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((120 as i32)) as u32), ((b"STA connection not allowed on bssid: %pM with freq: %d (6Ghz or indoor(%d)), as TTLM is not mapped on this link\0".as_ptr()) as *const u8), (((&raw mut ((*(candidate_info)).peer_addr).bytes)) as *mut u8), chan_freq, ((wlan_reg_is_freq_indoor(pdev, chan_freq)) as i32));
                return (((4 as i32)) as u32);
            }
        }
        qdf_copy_macaddr((((&raw mut (bssid_arg).peer_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(candidate_info)).peer_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (bssid_arg).vdev_id = (((255 as i32)) as u8);
        wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(if_mgr_get_vdev_id_from_bssid), (((((&raw mut (bssid_arg))) as *mut bssid_search_arg)) as *mut core::ffi::c_void), (0 as u8), (((78 as i32)) as u32));
        if (((((bssid_arg).vdev_id) as i32)) != ((255 as i32))) {
            qdf_trace_msg((((120 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev_id %d already connected to %pM. select next bss for vdev_id %d\0".as_ptr()) as *const u8), ((b"if_mgr_validate_candidate\0".as_ptr()) as *const u8), (((bssid_arg).vdev_id) as i32), (((&raw mut ((bssid_arg).peer_addr).bytes)) as *mut u8), ((wlan_vdev_get_id(vdev)) as i32));
            return (((4 as i32)) as u32);
        }
        mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, op_mode, wlan_vdev_get_id(vdev));
        conc_ext_flags = if_mgr_get_conc_ext_flags(vdev, candidate_info);
        if (((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev)))) && ((!(policy_mgr_is_concurrency_allowed(psoc, mode, chan_freq, (((3 as i32)) as u32), conc_ext_flags, (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)))))) {
            qdf_trace_msg((((120 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Concurrency not allowed for this channel freq %d bssid %pM, selecting next\0".as_ptr()) as *const u8), ((b"if_mgr_validate_candidate\0".as_ptr()) as *const u8), chan_freq, (((&raw mut ((bssid_arg).peer_addr).bytes)) as *mut u8));
            return (((4 as i32)) as u32);
        }
        if (!(policy_mgr_is_hwmode_set_for_given_chnl(psoc, chan_freq))) {
            qdf_trace_msg((((120 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: HW mode isn't properly set, freq %d BSSID %pM\0".as_ptr()) as *const u8), ((b"if_mgr_validate_candidate\0".as_ptr()) as *const u8), chan_freq, (((&raw mut ((bssid_arg).peer_addr).bytes)) as *mut u8));
            return (((4 as i32)) as u32);
        }
        if (((((policy_mgr_concurrent_open_sessions_running(psoc)) as i32)) != 0) && ((!(if_mgr_is_beacon_interval_valid(pdev, wlan_vdev_get_id(vdev), candidate_info))))) {
            conc_freq = wlan_get_conc_freq();
            __qdf_trace_noop((((120 as i32)) as u32), ((b"csr Conc Channel freq: %d\0".as_ptr()) as *const u8), conc_freq);
            if (conc_freq) != 0 {
                if ((((((conc_freq) == (chan_freq))) || ((((((policy_mgr_is_hw_sbs_capable(psoc)) as i32)) != 0) && ((((policy_mgr_are_sbs_chan(psoc, conc_freq, chan_freq)) as i32)) != 0))))) || ((((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((!(wlan_reg_is_same_band_freqs(conc_freq, chan_freq))))))) {
                    __qdf_trace_noop((((120 as i32)) as u32), ((b"Conc chnl freq match: %d\0".as_ptr()) as *const u8), conc_freq);
                    conc_freq = (0 as u32);
                }
            }
        }
        if (conc_freq) != 0 {
            return (((4 as i32)) as u32);
        }
        if ((((((op_mode) == ((((2 as i32)) as u32)))) && ((((wlan_reg_is_dfs_for_freq(pdev, chan_freq)) as i32)) != 0))) && ((((wlan_p2p_is_vdev_wfd_r2_mode(vdev)) as i32)) != 0)) {
            is_dfs_owner = ((0 as i32)) != 0;
            is_valid_ap_assist = ((0 as i32)) != 0;
            ie = ((util_scan_entry_ie_data((*(candidate_info)).scan_entry)) as *const u8);
            ie_len = util_scan_entry_ie_len((*(candidate_info)).scan_entry);
            wlan_p2p_extract_ap_assist_dfs_params(vdev, ie, ie_len, ((1 as i32)) != 0, chan_freq, ((1 as i32)) != 0);
            wlan_p2p_get_ap_assist_dfs_params(vdev, (((&raw mut (is_dfs_owner))) as *mut bool), (((&raw mut (is_valid_ap_assist))) as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if is_dfs_owner {
                break '__lbl_end;
            }
            if (!(wlan_p2p_fw_support_ap_assist_dfs_group(psoc))) {
                __qdf_trace_noop((((120 as i32)) as u32), ((b"FW doesn't support assisted AP for P2P\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            if (!(is_valid_ap_assist)) {
                __qdf_trace_noop((((120 as i32)) as u32), ((b"Invalid AP assist params\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
        }
    } // label: end
    return (0 as u32);
    0 as u32
}

