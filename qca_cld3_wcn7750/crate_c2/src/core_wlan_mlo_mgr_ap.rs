// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_ap
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_ap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mlo_ap_update_max_ml_peer_ids: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mlo_ap_update_max_ml_peer_ids ; .previous");

// source line 149
unsafe extern "C" fn wlan_mlme_mlo_set_mcast_vdev(mut vdev: *mut wlan_objmgr_vdev, mut mcast_vdev: bool) {
}

// source line 155
unsafe extern "C" fn wlan_mlme_mlo_get_mcast_vdev(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return ((1 as i32)) != 0;
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_vdev_attach(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut vdev_count: u16) -> bool {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).ap_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_ap_vdev_attach\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    wlan_vdev_set_link_id(vdev, link_id);
    wlan_vdev_mlme_set_mlo_vdev(vdev);
    mlo_dev_lock_acquire(dev_ctx);
    (*((*(dev_ctx)).ap_ctx)).num_ml_vdevs = ((vdev_count) as u8);
    mlo_dev_lock_release(dev_ctx);
    if (!(wlan_mlme_mlo_get_mcast_vdev((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset(((0 as i32)) as isize))))) {
        wlan_mlme_mlo_set_mcast_vdev((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset(((0 as i32)) as isize)), ((1 as i32)) != 0);
    }
    return ((1 as i32)) != 0;
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_first_vdev_by_ml_peer(mut mlo_peer_ctx: *mut wlan_mlo_peer_context) -> *mut wlan_objmgr_vdev {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_release: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        mlo_peer_lock_acquire(mlo_peer_ctx);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                peer_entry = (((((((&raw mut (*(mlo_peer_ctx)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
                link_peer = (*(peer_entry)).link_peer;
                if (!(!(link_peer).is_null())) {
                    continue '__kf_loop_1;
                }
                status = wlan_objmgr_vdev_try_get_ref(wlan_peer_get_vdev(link_peer), (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    continue '__kf_loop_1;
                }
                vdev = wlan_peer_get_vdev(link_peer);
                break '__lbl_release;
            }
        }
    } // label: release
    mlo_peer_lock_release(mlo_peer_ctx);
    return vdev;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev)
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_first_active_vdev_by_ml_dev_ctx(mut dev_ctx: *mut wlan_mlo_dev_context) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tmp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_get_first_active_vdev_by_ml_dev_ctx\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    mlo_dev_lock_acquire(dev_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            tmp_vdev = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if ((!(tmp_vdev).is_null()) && ((((wlan_vdev_mlme_is_mlo_vdev(tmp_vdev)) as i32)) != 0)) {
                if ((wlan_vdev_mlme_is_active(tmp_vdev)) != ((0 as u32))) {
                    continue '__kf_loop_1;
                }
                status = wlan_objmgr_vdev_try_get_ref(tmp_vdev, (((90 as i32)) as u32));
                if (((0 as u32)) == (status)) {
                    vdev = tmp_vdev;
                    break '__kf_loop_1;
                }
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
    return vdev;
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_get_vdev_list(mut peer: *mut wlan_objmgr_peer, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(vdev_count)) = (0 as u16);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_peer_get_vdev_list\0".as_ptr()) as *const u8));
        return;
    }
    mlo_peer_lock_acquire((*(peer)).mlo_peer_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            peer_entry = (((((((&raw mut (*((*(peer)).mlo_peer_ctx)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            link_peer = (*(peer_entry)).link_peer;
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            status = wlan_objmgr_vdev_try_get_ref(wlan_peer_get_vdev(link_peer), (((90 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
            (*(wlan_vdev_list).wrapping_offset(((*(vdev_count))) as isize)) = wlan_peer_get_vdev(link_peer);
            { let __lp = (vdev_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
        }
    }
    mlo_peer_lock_release((*(peer)).mlo_peer_ctx);
}

// source line 399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_get_vdev_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(vdev_count)) = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_ap_get_vdev_list\0".as_ptr()) as *const u8));
        return;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    (*(vdev_count)) = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()) && ((((wlan_vdev_mlme_is_mlo_ap((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                status = wlan_objmgr_vdev_try_get_ref((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                }
                (*(wlan_vdev_list).wrapping_offset(((*(vdev_count))) as isize)) = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                { let __lp = (vdev_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_get_active_vdev_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut partner_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    (*(vdev_count)) = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_ap_get_active_vdev_list\0".as_ptr()) as *const u8));
        return;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    (*(vdev_count)) = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            partner_vdev = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if ((!(partner_vdev).is_null()) && ((((wlan_vdev_mlme_is_mlo_ap(partner_vdev)) as i32)) != 0)) {
                if ((wlan_vdev_chan_config_valid(partner_vdev)) != ((0 as u32))) {
                    continue '__kf_loop_1;
                }
                status = wlan_objmgr_vdev_try_get_ref(partner_vdev, (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                }
                (*(wlan_vdev_list).wrapping_offset(((*(vdev_count))) as isize)) = partner_vdev;
                { let __lp = (vdev_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_get_partner_vdev_list_from_mld(mut vdev: *mut wlan_objmgr_vdev, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(vdev_count)) = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_ap_get_partner_vdev_list_from_mld\0".as_ptr()) as *const u8));
        return;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    (*(vdev_count)) = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()) && ((((((1 as i32)) as u32)) == (wlan_vdev_mlme_get_opmode((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))))) {
                status = wlan_objmgr_vdev_try_get_ref((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                }
                (*(wlan_vdev_list).wrapping_offset(((*(vdev_count))) as isize)) = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                { let __lp = (vdev_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
}

// source line 516
unsafe extern "C" fn mlo_ap_vdev_is_start_resp_rcvd(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"mlo_ap_vdev_is_start_resp_rcvd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(wlan_vdev_mlme_is_mlo_ap(vdev))) {
        return (((16 as i32)) as u32);
    }
    state = wlan_vdev_mlme_get_state(vdev);
    if ((((((state) == ((((3 as i32)) as u32)))) || (((state) == ((((2 as i32)) as u32)))))) || (((state) == ((((4 as i32)) as u32))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_ap_get_active_links(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut vdev_count: u16 = (0 as u16);
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).ap_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"wlan_mlo_ap_get_active_links\0".as_ptr()) as *const u8));
        return vdev_count;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()) && ((((0 as u32)) == (mlo_ap_vdev_is_start_resp_rcvd((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))))) {
                { let __old = vdev_count; let __nv = (__old).wrapping_add(1); vdev_count = __nv; __old };
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
    return vdev_count;
}

// source line 568
unsafe extern "C" fn mlo_is_ap_vdev_up_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_count: u16 = (0 as u16);
    let mut up_allowed: bool = ((0 as i32)) != 0;
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_is_ap_vdev_up_allowed\0".as_ptr()) as *const u8));
        return up_allowed;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    vdev_count = wlan_mlo_ap_get_active_links(vdev);
    if ((((vdev_count) as i32)) == ((((*((*(dev_ctx)).ap_ctx)).num_ml_vdevs) as i32))) {
        up_allowed = ((1 as i32)) != 0;
    }
    return up_allowed;
}

// source line 594
unsafe extern "C" fn mlo_pre_link_up(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"mlo_pre_link_up\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((wlan_vdev_mlme_get_state(vdev)) == ((((3 as i32)) as u32)))) && (((wlan_vdev_mlme_get_substate(vdev)) == ((((18 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 622
unsafe extern "C" fn mlo_handle_link_ready(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_list: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut mld_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut num_links: u16 = (0 as u16);
    let mut i: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_handle_link_ready\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((wlan_vdev_is_up(vdev)) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    mld_ctx = (*(vdev)).mlo_dev_ctx;
    idx = mlo_get_link_vdev_ix(mld_ctx, vdev);
    if ((((idx) as i32)) == ((255 as i32))) {
        return ((0 as i32)) != 0;
    }
    if wlan_util_map_index_is_set((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_up_bmap)) as *mut u64), idx) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Bmap is set for idx:%u mld_addr %pM\0".as_ptr()) as *const u8), ((idx) as i32), (((&raw mut ((*(mld_ctx)).mld_addr).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    mlo_ap_lock_acquire((*((*(vdev)).mlo_dev_ctx)).ap_ctx);
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((state) == ((((3 as i32)) as u32)))) && (((substate) == ((((18 as i32)) as u32))))) {
        idx = mlo_get_link_vdev_ix(mld_ctx, vdev);
        if ((((idx) as i32)) == ((255 as i32))) {
            mlo_ap_lock_release((*((*(vdev)).mlo_dev_ctx)).ap_ctx);
            return ((0 as i32)) != 0;
        }
        wlan_util_change_map_index((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_up_bmap)) as *mut u64), idx, (((1 as i32)) as u8));
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Setting Bmap for idx:%u mld_addr %pM\0".as_ptr()) as *const u8), ((idx) as i32), (((&raw mut ((*(mld_ctx)).mld_addr).bytes)) as *mut u8));
    }
    if (!(mlo_is_ap_vdev_up_allowed(vdev))) {
        mlo_ap_lock_release((*((*(vdev)).mlo_dev_ctx)).ap_ctx);
        return ((0 as i32)) != 0;
    }
    mlo_ap_get_vdev_list(vdev, (((&raw mut (num_links))) as *mut u16), (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev));
    if (((!((num_links) != 0))) || (((((num_links) as u64)) > ((2 as u64))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of VDEVs under AP-MLD\0".as_ptr()) as *const u8), ((b"mlo_handle_link_ready\0".as_ptr()) as *const u8));
        mlo_ap_lock_release((*((*(vdev)).mlo_dev_ctx)).ap_ctx);
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_links) as i32)))) { break '__kf_loop_1; }
            if mlo_pre_link_up((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) {
                if (((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) == (vdev)) {
                    mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                    continue '__kf_loop_1;
                }
                idx = mlo_get_link_vdev_ix(mld_ctx, (*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                if ((((idx) as i32)) == ((255 as i32))) {
                    mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                    continue '__kf_loop_1;
                }
                if wlan_util_map_index_is_set((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).ap_ctx)).mlo_vdev_up_bmap)) as *mut u64), idx) {
                    wlan_vdev_mlme_sm_deliver_evt((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((31 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
            mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
    idx = mlo_get_link_vdev_ix(mld_ctx, vdev);
    wlan_util_change_map_index((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_up_bmap)) as *mut u64), idx, (0 as u8));
    mlo_ap_lock_release((*((*(vdev)).mlo_dev_ctx)).ap_ctx);
    return ((1 as i32)) != 0;
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_link_sync_wait_notify(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return mlo_handle_link_ready(vdev);
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_link_start_rsp_notify(mut vdev: *mut wlan_objmgr_vdev) {
    mlo_handle_link_ready(vdev);
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_vdev_detach(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_ap_vdev_detach\0".as_ptr()) as *const u8));
        return;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    { let __lp = ((&raw mut (*((*(dev_ctx)).ap_ctx)).num_ml_vdevs)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mlo_dev_lock_release(dev_ctx);
    wlan_vdev_mlme_clear_mlo_vdev(vdev);
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_link_down_cmpl_notify(mut vdev: *mut wlan_objmgr_vdev) {
    mlo_ap_vdev_detach(vdev);
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_update_max_ml_peer_ids(mut pdev_id: u32, mut max_ml_peer_ids: u32) -> u32 {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut max_mlo_peer_id_stale: u16 = (*(mlo_mgr_ctx)).max_mlo_peer_id;
    ml_peerid_lock_acquire(mlo_mgr_ctx);
    (*(mlo_mgr_ctx)).max_mlo_peer_id = (((if (max_ml_peer_ids) != 0 { max_ml_peer_ids } else { (((1024 as i32)) as u32) })) as u16);
    qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: max_ml_peer_ids update from: %d to: %d for pdev: %d\0".as_ptr()) as *const u8), ((b"mlo_ap_update_max_ml_peer_ids\0".as_ptr()) as *const u8), ((max_mlo_peer_id_stale) as i32), (((*(mlo_mgr_ctx)).max_mlo_peer_id) as i32), pdev_id);
    qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: max_peer support from target obtained :%d\0".as_ptr()) as *const u8), ((b"mlo_ap_update_max_ml_peer_ids\0".as_ptr()) as *const u8), max_ml_peer_ids);
    ml_peerid_lock_release(mlo_mgr_ctx);
    return (0 as u32);
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_ml_peerid_alloc() -> u16 {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut i: u16 = 0 as u16;
    let mut mlo_peer_id: u16 = 0 as u16;
    ml_peerid_lock_acquire(mlo_ctx);
    mlo_peer_id = (*(mlo_ctx)).last_mlo_peer_id;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(mlo_ctx)).max_mlo_peer_id) as i32)))) { break '__kf_loop_1; }
            mlo_peer_id = (({ let __a: i32 = ((((mlo_peer_id) as i32)).wrapping_add((1 as i32))); let __b: i32 = (((*(mlo_ctx)).max_mlo_peer_id) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u16);
            if (!((mlo_peer_id) != 0)) {
                continue '__kf_loop_1;
            }
            if __qdf_test_bit(((mlo_peer_id) as u32), (((&raw mut (*(mlo_ctx)).mlo_peer_id_bmap)) as *mut u64)) {
                continue '__kf_loop_1;
            }
            __qdf_set_bit(((mlo_peer_id) as u32), (((&raw mut (*(mlo_ctx)).mlo_peer_id_bmap)) as *mut u64));
            break '__kf_loop_1;
        }
    }
    (*(mlo_ctx)).last_mlo_peer_id = mlo_peer_id;
    ml_peerid_lock_release(mlo_ctx);
    if ((((i) as i32)) == ((((*(mlo_ctx)).max_mlo_peer_id) as i32))) {
        return (((65535 as i32)) as u16);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b" ML peer id %d is allocated\0".as_ptr()) as *const u8), ((mlo_peer_id) as i32));
    return mlo_peer_id;
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_ml_peerid_free(mut mlo_peer_id: u16) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if ((((((mlo_peer_id) as i32)) == ((0 as i32)))) || (((((mlo_peer_id) as i32)) == ((65535 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML peer id %d is invalid\0".as_ptr()) as *const u8), ((b"mlo_ap_ml_peerid_free\0".as_ptr()) as *const u8), ((mlo_peer_id) as i32));
        return;
    }
    if ((((((mlo_peer_id) as i32)) > ((((*(mlo_ctx)).max_mlo_peer_id) as i32)))) || (((((mlo_peer_id) as i32)) > ((1024 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  ML peer id %d is invalid\0".as_ptr()) as *const u8), ((b"mlo_ap_ml_peerid_free\0".as_ptr()) as *const u8), ((mlo_peer_id) as i32));
        {
            {
            }
        }
        return;
    }
    ml_peerid_lock_acquire(mlo_ctx);
    if __qdf_test_bit(((mlo_peer_id) as u32), (((&raw mut (*(mlo_ctx)).mlo_peer_id_bmap)) as *mut u64)) {
        __qdf_clear_bit(((mlo_peer_id) as u32), (((&raw mut (*(mlo_ctx)).mlo_peer_id_bmap)) as *mut u64));
    }
    ml_peerid_lock_release(mlo_ctx);
    __qdf_trace_noop((((143 as i32)) as u32), ((b" ML peer id %d is freed\0".as_ptr()) as *const u8), ((mlo_peer_id) as i32));
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_vdev_quiet_set(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut idx: u8 = 0 as u8;
    if (((!(!(mld_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_ap(vdev))))) {
        return;
    }
    idx = mlo_get_link_vdev_ix(mld_ctx, vdev);
    if ((((idx) as i32)) == ((255 as i32))) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Quiet set for PSOC:%d vdev:%d\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(wlan_vdev_get_psoc(vdev))) as i32), ((wlan_vdev_get_id(vdev)) as i32));
    wlan_util_change_map_index((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_quiet_bmap)) as *mut u64), idx, (((1 as i32)) as u8));
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_vdev_quiet_clear(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut idx: u8 = 0 as u8;
    if (((!(!(mld_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_ap(vdev))))) {
        return;
    }
    idx = mlo_get_link_vdev_ix(mld_ctx, vdev);
    if ((((idx) as i32)) == ((255 as i32))) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Quiet clear for PSOC:%d vdev:%d\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(wlan_vdev_get_psoc(vdev))) as i32), ((wlan_vdev_get_id(vdev)) as i32));
    wlan_util_change_map_index((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_quiet_bmap)) as *mut u64), idx, (0 as u8));
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ap_vdev_quiet_is_any_idx_set(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mld_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mld_ctx).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_ap(vdev))))) {
        return ((0 as i32)) != 0;
    }
    return wlan_util_map_is_any_index_set((((&raw mut (*((*(mld_ctx)).ap_ctx)).mlo_vdev_quiet_bmap)) as *mut u64), (8u64));
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_create_get_frm_buf(mut ml_peer: *mut wlan_mlo_peer_context, mut peer_create: *mut peer_create_notif_s, mut frm_buf: *mut sk_buff) -> u32 {
    if (((((wlan_mlo_peer_is_nawds(ml_peer)) as i32)) != 0) || ((((wlan_mlo_peer_is_mesh(ml_peer)) as i32)) != 0)) {
        (*(peer_create)).frm_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        return (0 as u32);
    }
    if (!(!(frm_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(peer_create)).frm_buf = qdf_nbuf_clone(frm_buf);
    if (!(!((*(peer_create)).frm_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_update_tsf_sync_support(mut psoc: *mut wlan_objmgr_psoc, mut tsf_sync_enable: bool) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    (*(mlo_ctx)).tsf_sync_enabled = tsf_sync_enable;
}

// source line 990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_tsf_sync_support() -> bool {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    return (*(mlo_ctx)).tsf_sync_enabled;
}

