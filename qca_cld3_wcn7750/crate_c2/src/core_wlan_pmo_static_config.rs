// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_static_config
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_static_config.c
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
    pub static arp_ptrn: [u8; 2] = unsafe { { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u8);
__init[1] = (((6 as i32)) as u8);
__init } };
    pub static arp_mask: [u8; 2] = unsafe { { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init[1] = (((255 as i32)) as u8);
__init } };
    pub static ns_ptrn: [u8; 2] = unsafe { { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (((134 as i32)) as u8);
__init[1] = (((221 as i32)) as u8);
__init } };
    pub static discvr_ptrn: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((224 as i32)) as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (((248 as i32)) as u8);
__init } };
    pub static discvr_mask: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((240 as i32)) as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (((248 as i32)) as u8);
__init } };
    pub static arp_offset: u8 = (((12 as i32)) as u8);
}
use __globals::arp_ptrn;
use __globals::arp_mask;
use __globals::ns_ptrn;
use __globals::discvr_ptrn;
use __globals::discvr_mask;
use __globals::arp_offset;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_wow_wakeup_events(mut vdev: *mut wlan_objmgr_vdev) {
    let mut event_bitmap: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_opmode: u32 = 0 as u32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut is_low_pwr_mode: Option<unsafe extern "C" fn(u8) -> bool> = (Option::<unsafe extern "C" fn(u8) -> bool>::None);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    vdev_opmode = pmo_get_vdev_opmode(vdev);
    vdev_id = pmo_vdev_get_id(vdev);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev_opmode %d vdev_id %d\0".as_ptr()) as *const u8), vdev_opmode, ((vdev_id) as i32));
    vdev_ctx = pmo_vdev_get_priv(vdev);
    let __kf_sw_s_1: usize = match ((vdev_opmode) as i128) {
        0 => 0,
        2 => 1,
        7 => 2,
        8 => 3,
        6 => 4,
        5 => 5,
        3 => 6,
        1 => 7,
        11 => 8,
        _ => 9,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            pmo_set_wow_event_bitmap((((22 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (event_bitmap))) as *mut u32));
            psoc_ctx = pmo_vdev_get_psoc_priv(vdev);
            if ((((*(psoc_ctx)).psoc_cfg).auto_power_save_fail_mode) == ((((1 as i32)) as u32))) {
                qdf_spin_lock((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_register_wow_wakeup_events\0".as_ptr()) as *const u8));
                is_low_pwr_mode = (*(psoc_ctx)).is_device_in_low_pwr_mode;
                qdf_spin_unlock((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock));
                if (((is_low_pwr_mode).is_some()) && ((((((is_low_pwr_mode).unwrap_unchecked())(vdev_id)) as i32)) != 0)) {
                    pmo_set_wow_event_bitmap((((33 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (event_bitmap))) as *mut u32));
                }
            }
        }
        if __kf_sw_s_1 <= 4 {
            pmo_set_sta_wow_bitmask((((&raw mut (event_bitmap))) as *mut u32), (((4 as i32)) as u32));
            if (*(vdev_ctx)).magic_ptrn_enable {
                pmo_set_wow_event_bitmap((((3 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (event_bitmap))) as *mut u32));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            pmo_set_sta_wow_bitmask((((&raw mut (event_bitmap))) as *mut u32), (((4 as i32)) as u32));
            if (*(vdev_ctx)).magic_ptrn_enable {
                pmo_set_wow_event_bitmap((((3 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (event_bitmap))) as *mut u32));
            }
            pmo_set_wow_event_bitmap((((22 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (event_bitmap))) as *mut u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            pmo_set_sap_wow_bitmask((((&raw mut (event_bitmap))) as *mut u32), (((4 as i32)) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 8 {
            pmo_set_ndp_wow_bitmask((((&raw mut (event_bitmap))) as *mut u32), (((4 as i32)) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 9 {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Skipping wake event configuration for vdev_opmode %d\0".as_ptr()) as *const u8), ((b"pmo_register_wow_wakeup_events\0".as_ptr()) as *const u8), vdev_opmode);
            return;
        }
    }
    pmo_tgt_enable_wow_wakeup_event(vdev, (((&raw mut (event_bitmap))) as *mut u32));
}

// source line 119
unsafe extern "C" fn pmo_configure_wow_ap(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut mac_mask: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut bridgeaddr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_mem_set((((((&raw mut (mac_mask))) as *mut [u8; 6])) as *mut core::ffi::c_void), (((6 as i32)) as u32), (((255 as i32)) as u32));
    ret = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const u8), (((6 as i32)) as u8), (0 as u8), (((((&raw mut (mac_mask))) as *mut u8)) as *const u8), (((6 as i32)) as u8), ((0 as i32)) != 0);
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add WOW unicast pattern ret %d\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_ap\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    pmo_get_vdev_bridge_addr(vdev, (((&raw mut (bridgeaddr))) as *mut qdf_mac_addr));
    if (!(qdf_is_macaddr_zero((((((&raw mut (bridgeaddr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        ret = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), (((((&raw mut (bridgeaddr).bytes)) as *mut u8)) as *const u8), (((6 as i32)) as u8), (0 as u8), (((((&raw mut (mac_mask))) as *mut u8)) as *const u8), (((6 as i32)) as u8), ((0 as i32)) != 0);
        if ((ret) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add Bridge MAC address\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_ap\0".as_ptr()) as *const u8));
            return ret;
        }
    }
    ret = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), (((&raw const (arp_ptrn))) as *const u8), (((2u64)) as u8), arp_offset, (((&raw const (arp_mask))) as *const u8), (((2u64)) as u8), ((0 as i32)) != 0);
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add WOW ARP pattern\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_ap\0".as_ptr()) as *const u8));
        return ret;
    }
    return ret;
}

// source line 180
unsafe extern "C" fn pmo_configure_mc_ssdp(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ssdp_addr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (0 as u8);
__init[2] = (((94 as i32)) as u8);
__init[3] = (((127 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((250 as i32)) as u8);
__init };
    let mut multicast_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = (0 as u32);
    psoc = pmo_vdev_get_psoc(vdev);
    qdf_mem_copy((((((&raw mut (multicast_addr).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (ssdp_addr))) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = pmo_tgt_set_mc_filter_req(vdev, multicast_addr);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to set ssdp as mc addr list filter\0".as_ptr()) as *const u8), ((b"pmo_configure_mc_ssdp\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 208
unsafe extern "C" fn pmo_configure_wow_ssdp(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut discvr_offset: u8 = (((30 as i32)) as u8);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = pmo_vdev_get_priv(vdev);
    status = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), (((&raw const (discvr_ptrn))) as *const u8), (((4u64)) as u8), discvr_offset, (((&raw const (discvr_mask))) as *const u8), (((4u64)) as u8), ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add WOW mDNS/SSDP/LLMNR pattern\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_ssdp\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 241
unsafe extern "C" fn pmo_configure_ssdp(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = pmo_vdev_get_priv(vdev);
    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).ssdp)) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"mDNS, SSDP, LLMNR patterns are disabled from ini\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"enable_mc_list:%d\0".as_ptr()) as *const u8), ((((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).enable_mc_list) as i32));
    if ((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).enable_mc_list {
        return pmo_configure_mc_ssdp(vdev);
    }
    return pmo_configure_wow_ssdp(vdev);
}

// source line 269
unsafe extern "C" fn pmo_configure_wow_sta(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mac_mask: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ret: u32 = (0 as u32);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut ucast_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_mem_set((((((&raw mut (mac_mask))) as *mut [u8; 6])) as *mut core::ffi::c_void), (((6 as i32)) as u32), (((255 as i32)) as u32));
    ucast_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if qdf_is_macaddr_zero(((ucast_addr) as *const qdf_mac_addr)) {
        ucast_addr = ((wlan_vdev_mlme_get_macaddr(vdev)) as *mut qdf_mac_addr);
    }
    ret = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), ((((ucast_addr) as *mut u8)) as *const u8), (((6 as i32)) as u8), (0 as u8), (((((&raw mut (mac_mask))) as *mut u8)) as *const u8), (((6 as i32)) as u8), ((0 as i32)) != 0);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add WOW unicast pattern ret %d\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_sta\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    ret = pmo_configure_ssdp(vdev);
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure SSDP patterns to FW\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_sta\0".as_ptr()) as *const u8));
    }
    if (((!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).arp_offload_enable))) || ((!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).active_mode_offload)))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"ARP offload is disabled in INI enable WoW for ARP\0".as_ptr()) as *const u8));
        ret = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), (((&raw const (arp_ptrn))) as *const u8), (((2u64)) as u8), arp_offset, (((&raw const (arp_mask))) as *const u8), (((2u64)) as u8), ((0 as i32)) != 0);
        if ((ret) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add WOW ARP pattern\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_sta\0".as_ptr()) as *const u8));
            return ret;
        }
    }
    if (((!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).ns_offload_enable_static))) || ((!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).active_mode_offload)))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"NS offload is disabled in INI enable WoW for NS\0".as_ptr()) as *const u8));
        ret = pmo_tgt_send_wow_patterns_to_fw(vdev, pmo_get_and_increment_wow_default_ptrn(vdev_ctx), (((&raw const (ns_ptrn))) as *const u8), (((2u64)) as u8), arp_offset, (((&raw const (arp_mask))) as *const u8), (((2u64)) as u8), ((0 as i32)) != 0);
        if ((ret) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add WOW NS pattern\0".as_ptr()) as *const u8), ((b"pmo_configure_wow_sta\0".as_ptr()) as *const u8));
            return ret;
        }
    }
    return ret;
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_wow_default_patterns(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_opmode: u32 = (((18 as i32)) as u32);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    vdev_ctx = pmo_vdev_get_priv(vdev);
    vdev_id = pmo_vdev_get_id(vdev);
    if ((((vdev_id) as i32)) > ((6 as i32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_register_wow_default_patterns\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    vdev_opmode = pmo_get_vdev_opmode(vdev);
    if ((vdev_opmode) == ((((18 as i32)) as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev opmode %d\0".as_ptr()) as *const u8), ((b"pmo_register_wow_default_patterns\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if (!((*(vdev_ctx)).ptrn_match_enable)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ptrn_match is disable for vdev %d\0".as_ptr()) as *const u8), ((b"pmo_register_wow_default_patterns\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if pmo_is_vdev_in_beaconning_mode(vdev_opmode) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Config SAP default wow patterns vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        pmo_configure_wow_ap(vdev);
    } else {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Config STA default wow patterns vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        pmo_configure_wow_sta(vdev);
        psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
        if (!(!(psoc_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PMO PSOC Context is NULL!\0".as_ptr()) as *const u8), ((b"pmo_register_wow_default_patterns\0".as_ptr()) as *const u8));
            return;
        }
        if (((((((*(psoc_ctx)).psoc_cfg).ra_ratelimit_enable) as i32)) != 0) && ((((((((*(psoc_ctx)).psoc_cfg).ra_priority_enable) as i32)) != 0) || ((!(pmo_intersect_apf(psoc_ctx))))))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Config STA RA wow pattern vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            pmo_tgt_send_ra_filter_req(vdev);
        }
    }
}

// source line 409
#[inline(always)]
unsafe extern "C" fn set_action_id_drop_pattern_for_block_ack(mut action_category_map: *mut u32) {
}

// source line 420
unsafe extern "C" fn set_action_id_drop_pattern_for_spec_mgmt(mut action_id_per_category: *mut u32) {
    (*(action_id_per_category).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u32);
}

// source line 433
unsafe extern "C" fn set_action_id_drop_pattern_for_public_action(mut action_id_per_category: *mut u32) {
    (*(action_id_per_category).wrapping_offset(((4 as i32)) as isize)) = (((128 as i32)) as u32);
}

// source line 450
unsafe extern "C" fn set_action_id_drop_pattern_for_wnm_btm(mut vdev: *mut wlan_objmgr_vdev, mut action_id_per_category: *mut u32) {
    let mut temp: cm_roam_values_copy = { let mut __init: cm_roam_values_copy = core::mem::zeroed();
__init.uint_value = (0 as u32);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut btm_disabled: bool = false;
    psoc = pmo_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    wlan_cm_roam_cfg_get_value(psoc, pmo_vdev_get_id(vdev), (((31 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    btm_disabled = (temp).bool_value;
    if (!(btm_disabled)) {
        return;
    }
    (*(action_id_per_category).wrapping_offset(((10 as i32)) as isize)) = (((448 as i32)) as u32);
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev, mut suspend_type: u32) -> u32 {
    let mut cmd: *mut pmo_action_wakeup_set_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_action_wakeup_set_params);
    let mut i: i32 = (0 as i32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = (0 as u32);
    cmd = ((__qdf_mem_malloc((1064u64), ((b"pmo_register_action_frame_patterns\0".as_ptr()) as *const u8), (((491 as i32)) as u32))) as *mut pmo_action_wakeup_set_params);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for wakeup set params\0".as_ptr()) as *const u8), ((b"pmo_register_action_frame_patterns\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(cmd)).vdev_id = ((pmo_vdev_get_id(vdev)) as u32);
    (*(cmd)).operation = (((1 as i32)) as u32);
    if ((suspend_type) == ((0 as u32))) {
        (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((3016467 as i32)) as u32);
    } else {
        (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((3016499 as i32)) as u32);
    }
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((48 as i32)) as u32);
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((1073741824 as i32)) as u32);
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    set_action_id_drop_pattern_for_spec_mgmt((((&raw mut (*(cmd)).action_per_category)) as *mut u32));
    set_action_id_drop_pattern_for_public_action((((&raw mut (*(cmd)).action_per_category)) as *mut u32));
    set_action_id_drop_pattern_for_block_ack((((((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    set_action_id_drop_pattern_for_wnm_btm(vdev, (((&raw mut (*(cmd)).action_per_category)) as *mut u32));
    info = ((__qdf_mem_malloc((((350 as i32)) as u64), ((b"pmo_register_action_frame_patterns\0".as_ptr()) as *const u8), (((520 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
        return ((((12 as i32)).wrapping_neg()) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((i) < ((8 as i32))) {
                ret = scnprintf((info).wrapping_offset((len) as isize), (((((((350 as i32)) as u32)).wrapping_sub(len))) as u64), ((b" %d[0x%x]\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset((i) as isize)));
                if ((ret) <= ((0 as i32))) {
                    break '__kf_loop_1;
                }
                { let __old = len; let __nv = __old.wrapping_add(((ret) as u32)); len = __nv; __nv };
                if ((len) >= ((((330 as i32)) as u32))) {
                    __qdf_trace_noop((((77 as i32)) as u32), ((b"serial_num[action wakeup pattern in fw]:%s\0".as_ptr()) as *const u8), info);
                    len = (0 as u32);
                }
            } else {
                (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
            }
        }
    }
    if ((len) > ((0 as u32))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"serial_num[action wakeup pattern in fw]:%s\0".as_ptr()) as *const u8), info);
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"Action frame drop bitmasks - spec_mgmt: %x public_usage: %x wnm: %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(cmd)).action_per_category)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(cmd)).action_per_category)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), (*((((&raw mut (*(cmd)).action_per_category)) as *mut u32)).wrapping_offset(((10 as i32)) as isize)));
    status = pmo_tgt_send_action_frame_pattern_req(vdev, cmd);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config wow action frame map, ret %d\0".as_ptr()) as *const u8), ((b"pmo_register_action_frame_patterns\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    return status;
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_clear_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut cmd: *mut pmo_action_wakeup_set_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_action_wakeup_set_params);
    let mut status: u32 = (0 as u32);
    cmd = ((__qdf_mem_malloc((1064u64), ((b"pmo_clear_action_frame_patterns\0".as_ptr()) as *const u8), (((572 as i32)) as u32))) as *mut pmo_action_wakeup_set_params);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for wakeup set params\0".as_ptr()) as *const u8), ((b"pmo_clear_action_frame_patterns\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(cmd)).vdev_id = ((pmo_vdev_get_id(vdev)) as u32);
    (*(cmd)).operation = (0 as u32);
    status = pmo_tgt_send_action_frame_pattern_req(vdev, cmd);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to clear wow action frame map, ret %d\0".as_ptr()) as *const u8), ((b"pmo_clear_action_frame_patterns\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
    return status;
}

