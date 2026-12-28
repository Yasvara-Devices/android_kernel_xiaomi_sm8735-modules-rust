// ===========================================================================
// LAYER 1: Module Core Logic — wlan_connectivity_logging
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/logging/src/wlan_connectivity_logging.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 100
unsafe extern "C" fn wlan_clear_ml_vdev_sae_auth_logs(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut i: u8 = 0 as u8;
    let mut link_vdev_id: u8 = 0 as u8;
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_dev ctx is NULL for vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_clear_ml_vdev_sae_auth_logs\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            link_vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            link_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            mlme_priv = wlan_vdev_mlme_get_ext_hdl(link_vdev);
            if (!(!(mlme_priv).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_clear_ml_vdev_sae_auth_logs\0".as_ptr()) as *const u8), ((link_vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return;
            }
            __qdf_trace_noop((((56 as i32)) as u32), ((b"vdev:%d clear sae auth logs cache\0".as_ptr()) as *const u8), ((link_vdev_id) as i32));
            qdf_mem_zero((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])) as *mut core::ffi::c_void), (((22968u64)) as u32));
        }
    }
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_clear_sae_auth_logs_cache(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_clear_sae_auth_logs_cache\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        wlan_clear_ml_vdev_sae_auth_logs(psoc, vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_clear_sae_auth_logs_cache\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    __qdf_trace_noop((((56 as i32)) as u32), ((b"vdev:%d clear sae auth logs cache\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    qdf_mem_zero((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])) as *mut core::ffi::c_void), (((22968u64)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_print_cached_sae_auth_logs(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut qdf_mac_addr, mut vdev_id: u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_print_cached_sae_auth_logs\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_print_cached_sae_auth_logs\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_1; }
            if (!((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *const u64)) != 0)) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) >= ((9 as i32))) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"No cached SAE auth logs\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    {
        j = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
            if (!((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset((j) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *const u64)) != 0)) {
                continue '__kf_loop_2;
            }
            {
                host_diag_event_report_payload((((3355 as i32)) as u16), (((319u64)) as u16), (((((((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset((j) as isize))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void));
            }
            qdf_mem_zero((((((((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset((j) as isize))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void), (((319u64)) as u32));
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return (0 as u32);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_log_record_present_for_bssid(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut qdf_mac_addr, mut vdev_id: u8) -> bool {
    let mut pkt_info: *mut wlan_diag_packet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_diag_packet_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut i: i32 = 0 as i32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_is_log_record_present_for_bssid\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_is_log_record_present_for_bssid\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pkt_info = (((((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_diag_packet_info);
            if (!((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt_info)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *const u64)) != 0)) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((((&raw mut (*(((&raw mut (*(pkt_info)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
                return ((1 as i32)) != 0;
            }
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return ((0 as i32)) != 0;
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_sae_auth_log_present_for_bssid(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut qdf_mac_addr, mut vdev_id: *mut u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut link_vdev_id: u8 = 0 as u8;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(vdev_id)), (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_is_sae_auth_log_present_for_bssid\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
        return wlan_is_log_record_present_for_bssid(psoc, bssid, (*(vdev_id)));
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    if (!(!(mlo_dev_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_dev ctx is NULL for vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_is_sae_auth_log_present_for_bssid\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return wlan_is_log_record_present_for_bssid(psoc, bssid, (*(vdev_id)));
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            link_vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            if wlan_is_log_record_present_for_bssid(psoc, bssid, link_vdev_id) {
                (*(vdev_id)) = link_vdev_id;
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 347
unsafe extern "C" fn wlan_add_sae_log_record_to_available_slot(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut pkt_info: *mut wlan_diag_packet_info) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut is_entry_exist: bool = wlan_is_log_record_present_for_bssid(psoc, (((((&raw mut (*(((&raw mut (*(pkt_info)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut qdf_mac_addr), vdev_id);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_add_sae_log_record_to_available_slot\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_1; }
            if (((((((is_entry_exist) as i32)) != 0) && ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *const u64)) != 0))) && ((((qdf_is_macaddr_equal((((((((&raw mut (*(((&raw mut (*(pkt_info)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                {
                    j = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                        if (core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset((j) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *const u64)) != 0 {
                            continue '__kf_loop_2;
                        }
                        __qdf_trace_noop((((56 as i32)) as u32), ((b"vdev:%d added at [i][j]:[%d][%d]\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32), ((j) as i32));
                        (*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset((j) as isize)) = (*(pkt_info));
                        break '__kf_loop_2;
                    }
                }
            } else {
                if (((!(is_entry_exist))) && ((!((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize))).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *const u64)) != 0)))) {
                    __qdf_trace_noop((((56 as i32)) as u32), ((b"vdev:%d added entry at [i][j]:[%d][%d]\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32), (0 as i32));
                    (*((((((((&raw mut (*(mlme_priv)).auth_log)) as *mut [wlan_diag_packet_info; 8])).wrapping_offset((i) as isize))) as *mut wlan_diag_packet_info)).wrapping_offset(((0 as i32)) as isize)) = (*(pkt_info));
                    break '__kf_loop_1;
                }
            }
        }
    }
    return (0 as u32);
}

// source line 402
unsafe extern "C" fn wlan_cache_connectivity_log(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut pkt_info: *mut wlan_diag_packet_info) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_cache_connectivity_log\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    wlan_add_sae_log_record_to_available_slot(psoc, vdev, pkt_info);
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_t2lm_req_resp_event(mut vdev: *mut wlan_objmgr_vdev, mut token: u8, mut t2lm_status: u32, mut tx_status: u32, mut freq: u32, mut is_rx: bool, mut subtype: u8) {
    let mut wlan_diag_event: wlan_diag_mlo_t2lm_req_resp = core::mem::zeroed::<wlan_diag_mlo_t2lm_req_resp>();
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).vdev_id)) as *mut u16, ((wlan_vdev_get_id(vdev)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, token);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, subtype);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).status)) as *mut u8, ((t2lm_status) as u8));
    wlan_diag_mlo_t2lm_req_resp::__bf_set_tx_status((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_t2lm_req_resp), ((wlan_get_diag_tx_status(tx_status)) as u8));
    wlan_diag_mlo_t2lm_req_resp::__bf_set_is_rx((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_t2lm_req_resp), ((is_rx) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).band)) as *mut u8, ((wlan_convert_freq_to_diag_band(((freq) as u16))) as u8));
    {
        host_diag_event_report_payload((((3418 as i32)) as u16), (((40u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_t2lm_req_resp)) as *mut core::ffi::c_void));
    }
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_mlo_reconfig_event(mut vdev: *mut wlan_objmgr_vdev) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut chan_info: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut link_id: u8 = 0 as u8;
    let mut wlan_diag_event: wlan_diag_mlo_reconfig = core::mem::zeroed::<wlan_diag_mlo_reconfig>();
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    wlan_diag_mlo_reconfig::__bf_set_version((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_reconfig), (((1 as i32)) as u32));
    link_id = wlan_vdev_get_link_id(vdev);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).link_id)) as *mut u8, link_id);
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return;
    }
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linl: %d Link info not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_mlo_reconfig_event\0".as_ptr()) as *const u8), ((link_id) as i32));
        return;
    }
    chan_info = (*(link_info)).link_chan_info;
    if (!(!(chan_info).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link: %d Chan info not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_mlo_reconfig_event\0".as_ptr()) as *const u8), ((link_id) as i32));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).band)) as *mut u8, ((wlan_convert_freq_to_diag_band((*(chan_info)).ch_freq)) as u8));
    {
        host_diag_event_report_payload((((3416 as i32)) as u16), (((48u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_reconfig)) as *mut core::ffi::c_void));
    }
}

// source line 492
unsafe extern "C" fn wlan_populate_link_addr(mut vdev: *mut wlan_objmgr_vdev, mut wlan_diag_event: *mut wlan_diag_sta_info) -> u32 {
    let mut i: u32 = (0 as u32);
    let mut link_ctx: *mut mlo_link_switch_context = (*((*(vdev)).mlo_dev_ctx)).link_ctx;
    let mut link_chan_info: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if (!(!(link_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            link_chan_info = ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_chan_info;
            if wlan_reg_is_24ghz_ch_freq((((*(link_chan_info)).ch_freq) as u32)) {
                qdf_mem_copy((((((&raw mut (*(wlan_diag_event)).mac_2g)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            } else {
                if wlan_reg_is_5ghz_ch_freq((((*(link_chan_info)).ch_freq) as u32)) {
                    qdf_mem_copy((((((&raw mut (*(wlan_diag_event)).mac_5g)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                } else {
                    if wlan_reg_is_6ghz_chan_freq((*(link_chan_info)).ch_freq) {
                        qdf_mem_copy((((((&raw mut (*(wlan_diag_event)).mac_6g)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 527
unsafe extern "C" fn wlan_populate_band_bitmap(mut link_ctx: *mut mlo_link_switch_context) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut band_bitmap: u8 = (0 as u8);
    let mut band: u8 = 0 as u8;
    let mut link_chan_info: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_chan_info = ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_chan_info;
            band = ((wlan_reg_freq_to_band((((*(link_chan_info)).ch_freq) as u32))) as u8);
            { let __old = band_bitmap; let __nv = (__old | ((((((1 as u64)) << ((((band) as i32)) as u32))) as u8))); band_bitmap = __nv; __nv };
        }
    }
    return band_bitmap;
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_populate_mlo_mgmt_event_param(mut vdev: *mut wlan_objmgr_vdev, mut data: *mut wlan_diag_packet_info, mut tag: u32) -> u32 {
    let mut link_ctx: *mut mlo_link_switch_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_switch_context);
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut peer_mld_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = (0 as u32);
    if (!(mlo_is_mld_sta(vdev))) {
        return status;
    }
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        return (((4 as i32)) as u32);
    }
    status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (peer_mac))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d bss peer not found\0".as_ptr()) as *const u8), ((b"wlan_populate_mlo_mgmt_event_param\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return status;
    }
    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(data)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (peer_mld_mac))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d failed to get mld mac address of peer\0".as_ptr()) as *const u8), ((b"wlan_populate_mlo_mgmt_event_param\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return status;
    }
    qdf_mem_copy((((((&raw mut (*(data)).mld_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (peer_mld_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if ((((tag) != ((((4 as i32)) as u32)))) && (((tag) != ((((6 as i32)) as u32))))) {
        return status;
    }
    link_ctx = (*((*(vdev)).mlo_dev_ctx)).link_ctx;
    if (!(!(link_ctx).is_null())) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"vdev: %d link_ctx not found\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    wlan_diag_packet_info::__bf_set_supported_links(((data) as *mut wlan_diag_packet_info), wlan_populate_band_bitmap(link_ctx));
    return status;
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_populate_roam_mld_log_param(mut vdev: *mut wlan_objmgr_vdev, mut data: *mut wlan_diag_packet_info, mut tag: u32) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = wlan_scan_get_mld_addr_by_link_addr(pdev, (((((&raw mut (*(((&raw mut (*(data)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut qdf_mac_addr), (((((&raw mut (*(data)).mld_addr)) as *mut u8)) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Not able to fetch MLD addr for link addr: %pM\0".as_ptr()) as *const u8), ((b"wlan_populate_roam_mld_log_param\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((&raw mut (*(((&raw mut (*(data)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return status;
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_mlo_setup_event(mut vdev: *mut wlan_objmgr_vdev, mut is_band_present: bool) {
    let mut i: u32 = (0 as u32);
    let mut link_ctx: *mut mlo_link_switch_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_switch_context);
    let mut chan_info: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut num_links: u8 = (0 as u8);
    let mut wlan_diag_event: wlan_diag_mlo_setup = core::mem::zeroed::<wlan_diag_mlo_setup>();
    if (((((((wlan_cm_is_vdev_connecting(vdev)) as i32)) != 0) && ((!(mlo_is_mld_sta(vdev)))))) || ((((((wlan_cm_is_vdev_active(vdev)) as i32)) != 0) && ((!(is_band_present)))))) {
        return;
    }
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_setup)) as *mut core::ffi::c_void), (((124u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((3 as i32)) as u8));
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d MLO dev ctx not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_mlo_setup_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    link_ctx = (*((*(vdev)).mlo_dev_ctx)).link_ctx;
    if (!(!(link_ctx).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d mlo link ctx not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_mlo_setup_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32)) == ((255 as i32))) {
                continue '__kf_loop_1;
            }
            chan_info = ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_chan_info;
            if (!(!(chan_info).is_null())) {
                __qdf_trace_noop((((56 as i32)) as u32), ((b"link %d: chan_info not found\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32));
                continue '__kf_loop_1;
            }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((num_links) as isize))).link_id)) as *mut u8, ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((num_links) as isize))).vdev_id)) as *mut u8, ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).vdev_id);
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((num_links) as isize))).link_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).ap_link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((num_links) as isize))).band)) as *mut u8, ((wlan_convert_freq_to_diag_band((*(chan_info)).ch_freq)) as u8));
            if ((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((num_links) as isize))).band)) as *const u8)) as i32)) == ((0 as i32))) {
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((i) as isize))).status)) as *mut u8, (((1 as i32)) as u8));
            }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((num_links) as isize))).link_id)) as *mut u8, ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((num_links) as isize))).vdev_id)) as *mut u8, ((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).vdev_id);
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((num_links) as isize))).link_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).ap_link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((num_links) as isize))).freq)) as *mut u32, (((*(chan_info)).ch_freq) as u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((num_links) as isize))).band)) as *mut u8, ((wlan_convert_freq_to_diag_band((*(chan_info)).ch_freq)) as u8));
            if ((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((num_links) as isize))).band)) as *const u8)) as i32)) == ((0 as i32))) {
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).status)) as *mut u8, (((1 as i32)) as u8));
            }
            { let __old = num_links; let __nv = (__old).wrapping_add(1); num_links = __nv; __old };
        }
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_links)) as *mut u8, num_links);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_link_ext)) as *mut u8, num_links);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).max_links_ext)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).ext_link_info_size)) as *mut u32, (((16u64)) as u32));
    {
        host_diag_event_report_payload((((3415 as i32)) as u16), (((124u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_setup)) as *mut core::ffi::c_void));
    }
}

// source line 742
unsafe extern "C" fn wlan_populate_tid_link_id_bitmap(mut t2lm: *mut wlan_t2lm_info, mut link_info: *mut mlo_link_info, mut buf: *mut wlan_diag_mlo_t2lm_status, mut bss_link: u8) {
    let mut link_id: u8 = 0 as u8;
    let mut dir: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut freq: u16 = 0 as u16;
    link_id = (*(link_info)).link_id;
    freq = (*((*(link_info)).link_chan_info)).ch_freq;
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).band)) as *mut u8, ((wlan_convert_freq_to_diag_band(freq)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).vdev_id)) as *mut u8, (*(link_info)).vdev_id);
    {
        dir = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((((dir) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((*(t2lm).wrapping_offset((dir) as isize))).default_link_mapping {
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).tid_ul)) as *mut u8, (((255 as i32)) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).tid_dl)) as *mut u8, (((255 as i32)) as u8));
                continue '__kf_loop_1;
            }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                    match ((((*(t2lm).wrapping_offset((dir) as isize))).direction) as i128) {
                        0 => '__kf_sw_3: {
                            if ((((((*((((&raw mut ((*(t2lm).wrapping_offset((dir) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u64)) & ((((1 as u64)) << ((((link_id) as i32)) as u32))))) != 0 {
                                { let __up = ((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).tid_dl)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((1 as u64)) << ((((i) as i32)) as u32))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
                            }
                            break '__kf_sw_3;
                        },
                        1 => '__kf_sw_3: {
                            if ((((((*((((&raw mut ((*(t2lm).wrapping_offset((dir) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u64)) & ((((1 as u64)) << ((((link_id) as i32)) as u32))))) != 0 {
                                { let __up = ((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).tid_ul)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((1 as u64)) << ((((i) as i32)) as u32))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
                            }
                            break '__kf_sw_3;
                        },
                        2 => '__kf_sw_3: {
                            if ((((((*((((&raw mut ((*(t2lm).wrapping_offset((dir) as isize))).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u64)) & ((((1 as u64)) << ((((link_id) as i32)) as u32))))) != 0 {
                                { let __up = ((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).tid_dl)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((1 as u64)) << ((((i) as i32)) as u32))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
                                { let __up = ((&raw mut ((*((((&raw mut (*(buf)).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((bss_link) as isize))).tid_ul)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((1 as u64)) << ((((i) as i32)) as u32))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            __qdf_trace_noop((((56 as i32)) as u32), ((b"Invalid direction %d\0".as_ptr()) as *const u8), ((*(t2lm).wrapping_offset((dir) as isize))).direction);
                            break '__kf_sw_3;
                        },
                    }
                }
            }
        }
    }
}

// source line 800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_t2lm_status_event(mut vdev: *mut wlan_objmgr_vdev) {
    let mut i: u8 = (0 as u8);
    let mut dir: u8 = 0 as u8;
    let mut num_links: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut t2lm: [wlan_t2lm_info; 3] = { let mut __init: [wlan_t2lm_info; 3] = core::mem::zeroed();
__init };
    let mut wlan_diag_event: wlan_diag_mlo_t2lm_status = core::mem::zeroed::<wlan_diag_mlo_t2lm_status>();
    if (!(mlo_is_mld_sta(vdev))) {
        return;
    }
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO dev ctx not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_t2lm_status_event\0".as_ptr()) as *const u8));
        return;
    }
    link_info = mlo_mgr_get_ap_link(vdev);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_info invalid\0".as_ptr()) as *const u8), ((b"wlan_connectivity_t2lm_status_event\0".as_ptr()) as *const u8));
        return;
    }
    if mlo_mgr_is_link_switch_in_progress(vdev) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    {
        dir = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((((dir) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (t2lm))) as *mut wlan_t2lm_info)).wrapping_offset((dir) as isize))).direction = (((4 as i32)) as u32);
        }
    }
    status = wlan_get_t2lm_mapping_status(vdev, (((&raw mut (t2lm))) as *mut wlan_t2lm_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get t2lm_mapping\0".as_ptr()) as *const u8), ((b"wlan_connectivity_t2lm_status_event\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((3 as i32)))) && (((((i) as i32)) < ((3 as i32)))))) { break '__kf_loop_2; }
            if (((((qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && ((((((*(link_info)).link_id) as i32)) == ((255 as i32))))) {
                continue '__kf_loop_2;
            }
            wlan_populate_tid_link_id_bitmap((((&raw mut (t2lm))) as *mut wlan_t2lm_info), link_info, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_t2lm_status), num_links);
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
            { let __old = num_links; let __nv = (__old).wrapping_add(1); num_links = __nv; __old };
        }
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_links)) as *mut u8, num_links);
    {
        host_diag_event_report_payload((((3417 as i32)) as u16), (((72u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_t2lm_status)) as *mut core::ffi::c_void));
    }
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_qdf_to_diag_txrx_status(mut tx_status: u32) -> u32 {
    match ((tx_status) as i128) {
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_convert_freq_to_diag_band(mut ch_freq: u16) -> u32 {
    let mut band: u32 = wlan_reg_freq_to_band(((ch_freq) as u32));
    match ((band) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cdp_set_peer_freq(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut u8, mut freq: u32, mut vdev_id: u8) {
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    (val).cdp_peer_param_freq = freq;
    cdp_txrx_set_peer_param(soc_txrx_handle, vdev_id, peer_mac, (((5 as i32)) as u32), val);
}

// source line 925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_sta_info_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut is_roam: bool) {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wlan_diag_event: wlan_diag_sta_info = core::mem::zeroed::<wlan_diag_sta_info>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_out: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"wlan_connectivity_sta_info_event\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) || ((((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as i32)) != 0) || ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)))))) {
            break '__lbl_out;
        }
        if (((!(is_roam))) && ((!(wlan_cm_is_first_candidate_connect_attempt(vdev))))) {
            break '__lbl_out;
        }
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).vdev_id)) as *mut u16, ((vdev_id) as u16));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).is_mlo)) as *mut u8, ((wlan_vdev_mlme_is_mlo_vdev(vdev)) as u8));
        if (core::ptr::read_unaligned(((&raw mut (wlan_diag_event).is_mlo)) as *const u8)) != 0 {
            qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_mldaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            status = wlan_populate_link_addr(vdev, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_sta_info));
            if (((0 as u32)) != (status)) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_populate_link_addr failed\0".as_ptr()) as *const u8), ((b"wlan_connectivity_sta_info_event\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                break '__lbl_out;
            }
        } else {
            qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        {
            host_diag_event_report_payload((((3414 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_sta_info)) as *mut core::ffi::c_void));
        }
    } // label: out
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_populate_vsie(mut vdev: *mut wlan_objmgr_vdev, mut data: *mut wlan_diag_packet_info, mut is_tx: bool) {
    let mut vsie_info: *mut element_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut element_info);
    if (!(is_tx)) {
        vsie_info = mlme_get_peer_disconnect_ies(vdev);
    }
    if (!(!(vsie_info).is_null())) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(data)).vsie_len)) as *mut u8, (((*(vsie_info)).len) as u8));
    if ((((core::ptr::read_unaligned(((&raw mut (*(data)).vsie_len)) as *const u8)) as i32)) > ((255 as i32))) {
        core::ptr::write_unaligned(((&raw mut (*(data)).vsie_len)) as *mut u8, (((255 as i32)) as u8));
    }
    qdf_mem_copy((((((&raw mut (*(data)).vsie)) as *mut u8)) as *mut core::ffi::c_void), (((*(vsie_info)).ptr) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(data)).vsie_len)) as *const u8)) as u32));
}

// source line 995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_mgmt_event(mut psoc: *mut wlan_objmgr_psoc, mut mac_hdr: *mut wlan_frame_hdr, mut vdev_id: u8, mut status_code: u16, mut tx_status: u32, mut peer_rssi: i8, mut auth_algo: u8, mut auth_type: u8, mut auth_seq: u8, mut aid: u16, mut tag: u32) {
    let mut opmode: u32 = 0 as u32;
    let mut cache_sae_frame_cap: bool = false;
    let mut is_initial_connection: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut wlan_diag_event: wlan_diag_packet_info = core::mem::zeroed::<wlan_diag_packet_info>();
    '__lbl_out: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            __qdf_trace_noop((((56 as i32)) as u32), ((b"Unable to find vdev:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((opmode) != ((0 as u32))) {
            break '__lbl_out;
        }
        is_initial_connection = wlan_cm_is_vdev_connecting(vdev);
        if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as i32)) != 0) || ((((((is_initial_connection) as i32)) != 0) && ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)))))) {
            __qdf_trace_noop((((56 as i32)) as u32), ((b"vdev:%d is_connection:%d | %s skip mgmt event\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((is_initial_connection) as i32), (if (((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0 { ((b"link_vdev\0".as_ptr()) as *mut u8) } else { (if (((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as i32)) != 0 { ((b"link switch in prog\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }) }));
            break '__lbl_out;
        }
        qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void), (((319u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).vdev_id)) as *mut u16, ((vdev_id) as u16));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u16, ((((tag) as u8)) as u16));
        qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(mac_hdr)).i_addr3)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if is_initial_connection {
            status = wlan_populate_mlo_mgmt_event_param(vdev, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), tag);
            if (((0 as u32)) != (status)) {
                break '__lbl_out;
            }
        }
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).tx_fail_reason)) as *mut u8, ((tx_status) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).tx_status)) as *mut u8, ((wlan_get_diag_tx_status(tx_status)) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, ((peer_rssi) as i32));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).sn)) as *mut u32, (((((((*((((((&raw mut (*(mac_hdr)).i_seq)) as *mut u8)) as *mut u16)))) as i32)) >> (((4 as i32)) as u32))) as u32));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).status)) as *mut u8, ((status_code) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).auth_algo)) as *mut u8, auth_algo);
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).auth_frame_type)) as *mut u8, auth_type);
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).auth_seq_num)) as *mut u8, auth_seq);
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).assoc_id)) as *mut u16, aid);
        if ((((tag) == ((((8 as i32)) as u32)))) || (((tag) == ((((10 as i32)) as u32))))) {
            wlan_populate_vsie(vdev, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), ((0 as i32)) != 0);
        }
        if ((((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) > ((7 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) < ((12 as i32))))) {
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u8, ((status_code) as u8));
        }
        wlan_diag_packet_info::__bf_set_is_retry_frame((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), (((((((*((((&raw mut (*(mac_hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((8 as i32)))) as u8));
        cache_sae_frame_cap = (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((8 as i32)) as u32))) != 0;
        if (((((((!(is_initial_connection))) && (((((tag) == ((((2 as i32)) as u32)))) || (((tag) == ((((3 as i32)) as u32)))))))) && (((((auth_algo) as i32)) == ((3 as i32)))))) && ((((cache_sae_frame_cap) as i32)) != 0)) {
            wlan_cache_connectivity_log(psoc, vdev_id, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info));
            break '__lbl_out;
        }
        {
            host_diag_event_report_payload((((3355 as i32)) as u16), (((319u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void));
        }
        if ((((tag) == ((((5 as i32)) as u32)))) || (((tag) == ((((7 as i32)) as u32))))) {
            wlan_connectivity_mlo_setup_event(vdev, ((0 as i32)) != 0);
        }
    } // label: out
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
}

// source line 1098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_connecting_event(mut vdev: *mut wlan_objmgr_vdev, mut con_req: *mut wlan_cm_connect_req) {
    let mut status: u32 = 0 as u32;
    let mut req: wlan_cm_connect_req = core::mem::zeroed::<wlan_cm_connect_req>();
    let mut wlan_diag_event: wlan_diag_connect = core::mem::zeroed::<wlan_diag_connect>();
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) || ((((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as i32)) != 0) || ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)))))) {
        return;
    }
    if (!(wlan_cm_is_first_candidate_connect_attempt(vdev))) {
        return;
    }
    if !(con_req).is_null() {
        req = (*(con_req));
        qdf_mem_zero((((((&raw mut (req).scan_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_zero((((((&raw mut (req).assoc_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
    } else {
        status = wlan_cm_get_active_connect_req_param(vdev, (((&raw mut (req))) as *mut wlan_cm_connect_req));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d failed to get active cmd request\0".as_ptr()) as *const u8), ((b"wlan_connectivity_connecting_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            return;
        }
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).vdev_id)) as *mut u16, ((wlan_vdev_get_id(vdev)) as u16));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).ssid_len)) as *mut u8, ((req).ssid).length);
    if ((((((req).ssid).length) as i32)) > ((32 as i32))) {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).ssid_len)) as *mut u8, (((32 as i32)) as u8));
    }
    qdf_mem_copy((((((&raw mut (wlan_diag_event).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((req).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).ssid_len)) as *const u8)) as u32));
    if (!(qdf_is_macaddr_zero((((((&raw mut (req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((req).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        if (!(qdf_is_macaddr_zero((((((&raw mut (req).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
            qdf_mem_copy((((((&raw mut (wlan_diag_event).bssid_hint)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((req).bssid_hint).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
    if ((req).chan_freq) != 0 {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).freq)) as *mut u32, (req).chan_freq);
    } else {
        if ((req).chan_freq_hint) != 0 {
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).freq_hint)) as *mut u32, (req).chan_freq_hint);
        }
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).pairwise_cipher)) as *mut u32, ((req).crypto).user_cipher_pairwise);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).grp_cipher)) as *mut u32, ((req).crypto).user_grp_cipher);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).akm)) as *mut u32, ((req).crypto).user_akm_suite);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).auth_algo)) as *mut u8, ((((req).crypto).user_auth_type) as u8));
    if (((req).scan_ie).len) != 0 {
        __qdf_mem_free(((((req).scan_ie).ptr) as *mut core::ffi::c_void));
        qdf_mem_zero((((((&raw mut (req).scan_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
    }
    if (((req).assoc_ie).len) != 0 {
        __qdf_mem_free(((((req).assoc_ie).ptr) as *mut core::ffi::c_void));
        qdf_mem_zero((((((&raw mut (req).assoc_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
    }
    wlan_diag_connect::__bf_set_bt_coex((((&raw mut (wlan_diag_event))) as *mut wlan_diag_connect), ((wlan_mlme_get_bt_profile_con(wlan_vdev_get_psoc(vdev))) as u8));
    {
        host_diag_event_report_payload((((3351 as i32)) as u16), (((104u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_connect)) as *mut core::ffi::c_void));
    }
}

// source line 1181
unsafe extern "C" fn wlan_convert_link_id_to_diag_band(mut peer_mld: *mut qdf_mac_addr, mut link_bitmap: u16) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut band_bitmap: u8 = (0 as u8);
    let mut band: u8 = 0 as u8;
    let mut mldev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlpeer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut freq: u32 = 0 as u32;
    mlpeer = wlan_mlo_get_mlpeer_by_peer_mladdr(peer_mld, (((&raw mut (mldev))) as *mut *mut wlan_mlo_dev_context));
    if (!(!(mlpeer).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml peer not found\0".as_ptr()) as *const u8), ((b"wlan_convert_link_id_to_diag_band\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((15 as i32)))) { break '__kf_loop_1; }
            if (((((link_bitmap) as u64)) & ((((1 as u64)) << ((((i) as i32)) as u32))))) != 0 {
                link_info = mlo_mgr_get_ap_link_by_link_id(mldev, ((i) as i32));
                if (!(!(link_info).is_null())) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link: %d info does not exist\0".as_ptr()) as *const u8), ((b"wlan_convert_link_id_to_diag_band\0".as_ptr()) as *const u8), ((i) as i32));
                    return (0 as u8);
                }
                freq = (((*((*(link_info)).link_chan_info)).ch_freq) as u32);
                band = ((wlan_convert_freq_to_diag_band(((freq) as u16))) as u8);
                if ((((band) as i32)) == ((0 as i32))) {
                    continue '__kf_loop_1;
                }
                { let __old = band_bitmap; let __nv = (__old | ((((((1 as u64)) << ((((((band) as i32)).wrapping_sub((1 as i32)))) as u32))) as u8))); band_bitmap = __nv; __nv };
            }
        }
    }
    return band_bitmap;
}

// source line 1217
unsafe extern "C" fn wlan_get_supported_link_band_bitmap(mut link_ctx: *mut mlo_link_switch_context) -> u8 {
    let mut band_bitmap: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut link_info: mlo_link_info = core::mem::zeroed::<mlo_link_info>();
    let mut chan_info: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut band: u32 = 0 as u32;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_info = (*((((&raw mut (*(link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize));
            chan_info = (link_info).link_chan_info;
            if (!(!(chan_info).is_null())) {
                continue '__kf_loop_1;
            }
            band = wlan_convert_freq_to_diag_band((*(chan_info)).ch_freq);
            if ((band) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            { let __old = band_bitmap; let __nv = (__old | ((((((1 as u64)) << ((((band).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u8))); band_bitmap = __nv; __nv };
        }
    }
    return band_bitmap;
}

// source line 1241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_connectivity_mld_link_status_event(mut psoc: *mut wlan_objmgr_psoc, mut src: *mut mlo_link_switch_params) {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut mld_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut wlan_diag_event: wlan_diag_mlo_link_status = core::mem::zeroed::<wlan_diag_mlo_link_status>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_link_status)) as *mut core::ffi::c_void), (((36u64)) as u32));
    ml_peer = wlan_mlo_get_mlpeer_by_peer_mladdr((((&raw mut (*(src)).mld_addr)) as *mut qdf_mac_addr), (((&raw mut (mld_ctx))) as *mut *mut wlan_mlo_dev_context));
    if (!(!(mld_ctx).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx for mld_mac: %pM not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_mld_link_status_event\0".as_ptr()) as *const u8), (((&raw mut ((*(src)).mld_addr).bytes)) as *mut u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    wlan_diag_mlo_link_status::__bf_set_active_link((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_link_status), ((wlan_convert_link_id_to_diag_band((((&raw mut (*(src)).mld_addr)) as *mut qdf_mac_addr), (((*(src)).active_link_bitmap) as u16))) as u16));
    if (!((wlan_diag_mlo_link_status::__bf_get_active_link((((&raw mut (wlan_diag_event))) as *const wlan_diag_mlo_link_status))) != 0)) {
        return;
    }
    wlan_diag_mlo_link_status::__bf_set_prev_active_link((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_link_status), ((wlan_convert_link_id_to_diag_band((((&raw mut (*(src)).mld_addr)) as *mut qdf_mac_addr), (((*(src)).prev_link_bitmap) as u16))) as u16));
    if (!(!((*(mld_ctx)).link_ctx).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link ctx for mld_mac: %pM not found\0".as_ptr()) as *const u8), ((b"wlan_connectivity_mld_link_status_event\0".as_ptr()) as *const u8), (((&raw mut ((*(src)).mld_addr).bytes)) as *mut u8));
        return;
    }
    wlan_diag_mlo_link_status::__bf_set_associated_links((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_link_status), ((wlan_get_supported_link_band_bitmap((*(mld_ctx)).link_ctx)) as u16));
    if (!((wlan_diag_mlo_link_status::__bf_get_associated_links((((&raw mut (wlan_diag_event))) as *const wlan_diag_mlo_link_status))) != 0)) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u8, (((*(src)).reason_code) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).fw_timestamp)) as *mut u64, (((((*(src)).fw_timestamp).wrapping_mul((((1000 as i32)) as u32)))) as u64));
    {
        host_diag_event_report_payload((((3420 as i32)) as u16), (((36u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_link_status)) as *mut core::ffi::c_void));
    }
}

