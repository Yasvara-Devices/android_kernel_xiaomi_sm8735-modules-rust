// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_cmn
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_cmn.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_link_information(mut mld_addr: *mut qdf_mac_addr, mut info: *mut mlo_link_info) {
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_mlo_all_links_up(mut mldev: *mut wlan_mlo_dev_context) {
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_vdev_by_link_id(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut id: u32) -> *mut wlan_objmgr_vdev {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut partner_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_get_vdev_by_link_id\0".as_ptr()) as *const u8));
        return partner_vdev;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((!((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()) && ((((wlan_vdev_mlme_is_mlo_vdev((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0))) && (((((((*((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))).vdev_mlme).mlo_link_id) as i32)) == (((link_id) as i32))))) {
                if ((wlan_objmgr_vdev_try_get_ref((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), id)) == ((0 as u32))) {
                    partner_vdev = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                }
                break '__kf_loop_1;
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
    return partner_vdev;
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_release_vdev_ref(mut vdev: *mut wlan_objmgr_vdev) {
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_reg_mlme_ext_cb(mut ctx: *mut mlo_mgr_context, mut ops: *mut mlo_mlme_ext_ops) -> u32 {
    if (!(!(ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(ctx)).mlme_ops = ops;
    return (0 as u32);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_unreg_mlme_ext_cb(mut ctx: *mut mlo_mgr_context) -> u32 {
    if (!(!(ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(ctx)).mlme_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mlme_ext_ops);
    return (0 as u32);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_register_osif_ext_ops(mut mlo_ctx: *mut mlo_mgr_context, mut ops: *mut mlo_osif_ext_ops) -> u32 {
    if (((!(!(ops).is_null()))) || ((!(!(mlo_ctx).is_null())))) {
        return (((16 as i32)) as u32);
    }
    (*(mlo_ctx)).osif_ops = ops;
    return (0 as u32);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_mgr_unregister_osif_ext_ops(mut mlo_ctx: *mut mlo_mgr_context) -> u32 {
    if (!(!(mlo_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(mlo_ctx)).osif_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_osif_ext_ops);
    return (0 as u32);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_clone_sta_security(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = (0 as u32);
    if (((((((!(!(req).is_null()))) || ((!(!(mlo_ctx).is_null()))))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_validate_conn_req).is_some())))) {
        return (((16 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_clone_security_param).is_some() {
        status = (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_clone_security_param).unwrap_unchecked())(vdev_mlme, req);
    }
    return status;
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_sta_op_class(mut vdev: *mut wlan_objmgr_vdev, mut ml_ie: *mut u8) -> u32 {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = (0 as u32);
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_validate_conn_req).is_some())))) {
        return (((16 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_sta_op_class).is_some() {
        status = (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_sta_op_class).unwrap_unchecked())(vdev_mlme, ml_ie);
    }
    return status;
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_validate_conn_req(mut vdev: *mut wlan_objmgr_vdev, mut ext_data: *mut core::ffi::c_void) -> u32 {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = 0 as u32;
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_validate_conn_req).is_some())))) {
        return (((16 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_validate_conn_req).unwrap_unchecked())(vdev_mlme, ext_data);
    return status;
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_create_link_vdev(mut vdev: *mut wlan_objmgr_vdev, mut ext_data: *mut core::ffi::c_void) -> u32 {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = 0 as u32;
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_create_link_vdev).is_some())))) {
        return (((16 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_create_link_vdev).unwrap_unchecked())(vdev_mlme, ext_data);
    return status;
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_create(mut vdev: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut addr: *mut qdf_mac_addr, mut frm_buf: *mut sk_buff) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_create).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_create).unwrap_unchecked())(vdev, ml_peer, addr, frm_buf);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_bridge_peer_create(mut vdev: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut addr: *mut qdf_mac_addr, mut frm_buf: *mut sk_buff) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_bridge_peer_create).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_bridge_peer_create).unwrap_unchecked())(vdev, ml_peer, addr, frm_buf);
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_assoc(mut peer: *mut wlan_objmgr_peer) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_assoc).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_assoc).unwrap_unchecked())(peer);
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_assoc_fail(mut peer: *mut wlan_objmgr_peer) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_assoc_fail).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_assoc_fail).unwrap_unchecked())(peer);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_delete(mut peer: *mut wlan_objmgr_peer) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_delete).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_delete).unwrap_unchecked())(peer);
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_assoc_resp(mut peer: *mut wlan_objmgr_peer) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_assoc_resp).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_assoc_resp).unwrap_unchecked())(peer);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_get_link_assoc_req(mut peer: *mut wlan_objmgr_peer, mut link_ix: u8) -> *mut sk_buff {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_get_link_assoc_req).is_some())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_get_link_assoc_req).unwrap_unchecked())(peer, link_ix);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_deauth(mut peer: *mut wlan_objmgr_peer, mut is_disassoc: u8) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_deauth).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_deauth).unwrap_unchecked())(peer, is_disassoc);
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_peer_reassoc(mut vdev: *mut wlan_objmgr_vdev, mut ml_peer: *mut wlan_mlo_peer_context, mut addr: *mut qdf_mac_addr, mut frm_buf: *mut sk_buff) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_reassoc).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_peer_reassoc).unwrap_unchecked())(vdev, ml_peer, addr, frm_buf);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_link_vdev_ix(mut ml_dev: *mut wlan_mlo_dev_context, mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut i: u8 = 0 as u8;
    mlo_dev_lock_acquire(ml_dev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((vdev) == ((*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) {
                mlo_dev_lock_release(ml_dev);
                return i;
            }
        }
    }
    mlo_dev_lock_release(ml_dev);
    return ((((1 as i32)).wrapping_neg()) as u8);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_ml_vdev_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(vdev_count)) = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_get_ml_vdev_list\0".as_ptr()) as *const u8));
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
            if ((!((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null()) && ((((wlan_vdev_mlme_is_mlo_vdev((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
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

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_partner_vdev_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_count: *mut u16, mut wlan_vdev_list: *mut *mut wlan_objmgr_vdev) {
    let mut dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(vdev_count)) = (0 as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"mlo_get_partner_vdev_list\0".as_ptr()) as *const u8));
        return;
    }
    dev_ctx = (*(vdev)).mlo_dev_ctx;
    mlo_dev_lock_acquire(dev_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null() {
                status = wlan_objmgr_vdev_try_get_ref((*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    continue '__kf_loop_1;
                }
                (*(wlan_vdev_list).wrapping_offset(((*(vdev_count))) as isize)) = (*((((&raw mut (*(dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                { let __lp = (vdev_count) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
            }
        }
    }
    mlo_dev_lock_release(dev_ctx);
}

// source line 669
unsafe extern "C" fn mlo_link_set_active(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut mlo_link_set_active_req) -> u32 {
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    let mut param: *mut mlo_link_set_active_param = (((&raw mut (*(req)).param)) as *mut mlo_link_set_active_param);
    let mut status: u32 = 0 as u32;
    let mut rsp_evt: mlo_link_set_active_resp = core::mem::zeroed::<mlo_link_set_active_resp>();
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"mlo_link_set_active\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_tx_ops = target_if_mlo_get_tx_ops(psoc);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"mlo_link_set_active\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(mlo_tx_ops)).link_set_active).is_some())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_set_active function is null!\0".as_ptr()) as *const u8), ((b"mlo_link_set_active\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((*(req)).ctx).validate_set_mlo_link_cb).is_some() {
        status = ((((*(req)).ctx).validate_set_mlo_link_cb).unwrap_unchecked())(psoc, param);
        if (((0 as u32)) != (status)) {
            qdf_mem_zero((((((&raw mut (rsp_evt))) as *mut mlo_link_set_active_resp)) as *mut core::ffi::c_void), (((56u64)) as u32));
            (rsp_evt).status = status;
            if (((*(req)).ctx).set_mlo_link_cb).is_some() {
                ((((*(req)).ctx).set_mlo_link_cb).unwrap_unchecked())(((*(req)).ctx).vdev, ((*(req)).ctx).cb_arg, (((&raw mut (rsp_evt))) as *mut mlo_link_set_active_resp));
            }
            return status;
        }
    }
    return (((*(mlo_tx_ops)).link_set_active).unwrap_unchecked())(psoc, param);
}

// source line 717
unsafe extern "C" fn mlo_release_ser_link_set_active_cmd(mut vdev: *mut wlan_objmgr_vdev) {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    (cmd).cmd_type = (((28 as i32)) as u32);
    (cmd).requestor = (((40 as i32)) as u32);
    (cmd).cmd_id = (0 as u32);
    (cmd).vdev = vdev;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"release serialization command\0".as_ptr()) as *const u8));
    wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
}

// source line 740
unsafe extern "C" fn mlo_link_set_active_resp_vdev_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut req: *mut mlo_link_set_active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_req);
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut event: *mut mlo_link_set_active_resp = ((arg) as *mut mlo_link_set_active_resp);
    if (*(event)).evt_handled {
        return;
    }
    req = ((wlan_serialization_get_active_cmd(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev), (((28 as i32)) as u32))) as *mut mlo_link_set_active_req);
    if (!(!(req).is_null())) {
        return;
    }
    if (((*(req)).ctx).set_mlo_link_cb).is_some() {
        ((((*(req)).ctx).set_mlo_link_cb).unwrap_unchecked())(vdev, ((*(req)).ctx).cb_arg, event);
    }
    mlo_release_ser_link_set_active_cmd(vdev);
    (*(event)).evt_handled = ((1 as i32)) != 0;
}

// source line 763
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_process_link_set_active_resp(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut mlo_link_set_active_resp) -> u32 {
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(mlo_link_set_active_resp_vdev_handler), ((event) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((90 as i32)) as u32));
    if (!((*(event)).evt_handled)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"link set resp evt not handled\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 783
unsafe extern "C" fn mlo_ser_set_link_cb(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut req: *mut mlo_link_set_active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_req);
    let mut mlo_ctx: *mut mlo_mgr_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mgr_context);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).vdev).is_null())))) {
        return (((16 as i32)) as u32);
    }
    mlo_ctx = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc((*(cmd)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL, reason: %d\0".as_ptr()) as *const u8), ((b"mlo_ser_set_link_cb\0".as_ptr()) as *const u8), reason);
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut mlo_link_set_active_req);
    if (!(!(req).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev = (*(cmd)).vdev;
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = mlo_link_set_active(psoc, req);
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d command not execute: %d\0".as_ptr()) as *const u8), ((b"mlo_ser_set_link_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), reason);
            if (((*(req)).ctx).set_mlo_link_cb).is_some() {
                ((((*(req)).ctx).set_mlo_link_cb).unwrap_unchecked())(vdev, ((*(req)).ctx).cb_arg, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_resp));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ser_set_link_req(mut req: *mut mlo_link_set_active_req) -> u32 {
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(req).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev = ((*(req)).ctx).vdev;
    status = wlan_objmgr_vdev_try_get_ref(vdev, (((90 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d unable to get reference\0".as_ptr()) as *const u8), ((b"mlo_ser_set_link_req\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return status;
    }
    (cmd).cmd_type = (((28 as i32)) as u32);
    (cmd).cmd_id = (0 as u32);
    (cmd).cmd_cb = Some(mlo_ser_set_link_cb);
    (cmd).source = (((40 as i32)) as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
    (cmd).cmd_timeout_duration = (((14000 as i32)) as u32);
    (cmd).vdev = vdev;
    wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
    (cmd).umac_cmd = ((req) as *mut core::ffi::c_void);
    ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
    match ((ser_cmd_status) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ser cmd status %d\0".as_ptr()) as *const u8), ((b"mlo_ser_set_link_req\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ser_cmd_status);
            status = (((16 as i32)) as u32);
        },
    }
    if (((0 as u32)) == (status)) {
        return status;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return status;
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mlme_handle_sta_csa_param(mut vdev: *mut wlan_objmgr_vdev, mut csa_param: *mut csa_offload_params) {
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((!(!(mlo_ctx).is_null()))) || ((!(!((*(mlo_ctx)).mlme_ops).is_null()))))) || ((!(((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_handle_sta_csa_param).is_some())))) {
        return;
    }
    (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_handle_sta_csa_param).unwrap_unchecked())(vdev, csa_param);
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_mlstats_vdev_params(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut mlo_stats_vdev_params, mut vdev_id: u8) -> u32 {
    let mut ml_vdev_list: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = 0 as i32;
    let mut ml_vdev_cnt: u16 = (0 as u16);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"mlo_get_mlstats_vdev_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    mlo_get_ml_vdev_list(vdev, (((&raw mut (ml_vdev_cnt))) as *mut u16), (((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((ml_vdev_cnt) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(info)).ml_vdev_id)) as *mut u8)).wrapping_offset((i) as isize)) = wlan_vdev_get_id((*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            mlo_release_vdev_ref((*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
        }
    }
    (*(info)).ml_vdev_count = ((ml_vdev_cnt) as u8);
    mlo_release_vdev_ref(vdev);
    return (0 as u32);
}

// source line 925
unsafe extern "C" fn ml_extract_link_state(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut ml_link_state_info_event) {
    let mut status: u32 = 0 as u32;
    let mut resp_cb: Option<unsafe extern "C" fn(*mut ml_link_state_info_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut ml_link_state_info_event, *mut core::ffi::c_void)>::None);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev_id: u8 = (*(event)).vdev_id;
    status = mlo_get_link_state_context(psoc, (((&raw mut (resp_cb))) as *mut Option<unsafe extern "C" fn(*mut ml_link_state_info_event, *mut core::ffi::c_void)>), (((&raw mut (context))) as *mut *mut core::ffi::c_void), vdev_id);
    if (((0 as u32)) != (status)) {
        return;
    }
    if (resp_cb).is_some() {
        ((resp_cb).unwrap_unchecked())(event, context);
    }
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_handle_ml_link_state_info_event(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut ml_link_state_info_event) -> u32 {
    if (!(!(event).is_null())) {
        return (((29 as i32)) as u32);
    }
    ml_extract_link_state(psoc, event);
    return (0 as u32);
}

// source line 957
unsafe extern "C" fn ml_get_link_state_req_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (((*(msg)).bodyptr) as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut cmd: mlo_link_state_cmd_params = { let mut __init: mlo_link_state_cmd_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: i32 = (0 as i32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null input vdev\0".as_ptr()) as *const u8), ((b"ml_get_link_state_req_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ml_get_link_state_req_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_tx_ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"ml_get_link_state_req_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not MLO vdev\0".as_ptr()) as *const u8), ((b"ml_get_link_state_req_cb\0".as_ptr()) as *const u8));
        return ((status) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    (cmd).vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
    qdf_mem_copy((((((((((&raw mut (cmd).mld_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mlo_dev_ctx)).mld_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if (!(((*(mlo_tx_ops)).request_link_state_info_cmd).is_some())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handler is not registered\0".as_ptr()) as *const u8), ((b"ml_get_link_state_req_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((((*(mlo_tx_ops)).request_link_state_info_cmd).unwrap_unchecked())(psoc, (((&raw mut (cmd))) as *mut mlo_link_state_cmd_params))) as i32);
    if (((0 as i32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send ml link info command to FW\0".as_ptr()) as *const u8), ((b"ml_get_link_state_req_cb\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 1009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_link_state_register_resp_cb(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut ml_link_state_cmd_info) -> u32 {
    let mut mlo_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (((!(!(vdev).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return (((29 as i32)) as u32);
    }
    mlo_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_get_link_state_register_resp_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    sta_ctx = (*(mlo_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlo_dev_lock_acquire(mlo_ctx);
    ((*(sta_ctx)).ml_link_state).ml_link_state_resp_cb = (*(req)).ml_link_state_resp_cb;
    ((*(sta_ctx)).ml_link_state).ml_link_state_req_context = (*(req)).request_cookie;
    mlo_dev_lock_release(mlo_ctx);
    return (0 as u32);
}

// source line 1040
unsafe extern "C" fn ml_get_link_state_req_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    __qdf_trace_noop((((143 as i32)) as u32), ((b"ml_get_link_state_req flush callback\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_post_get_link_state_msg(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut qdf_status: u32 = (0 as u32);
    (msg).bodyptr = ((vdev) as *mut core::ffi::c_void);
    (msg).callback = Some(ml_get_link_state_req_cb);
    (msg).flush_callback = Some(ml_get_link_state_req_flush_cb);
    qdf_status = scheduler_post_message_debug((((72 as i32)) as u32), (((31 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1059 as i32), ((b"ml_post_get_link_state_msg\0".as_ptr()) as *const u8));
    return qdf_status;
}

// source line 1064
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_is_csa_allow(mut vdev: *mut wlan_objmgr_vdev, mut csa_freq: u16) -> bool {
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ml_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut ml_vdev_cnt: u16 = 0 as u16;
    let mut t_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = 0 as i32;
    let mut is_allow: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ml_vdev_list = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
                ml_vdev_cnt = (0 as u16);
                is_allow = ((1 as i32)) != 0;
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_csa_allow\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                    return ((1 as i32)) != 0;
                }
                mlo_get_ml_vdev_list(vdev, (((&raw mut (ml_vdev_cnt))) as *mut u16), (((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev));
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < (((ml_vdev_cnt) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                t_vdev = (*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if ((t_vdev) == (vdev)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                chan = wlan_vdev_get_active_channel(t_vdev);
                if (!(!(chan).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((csa_freq) as i32)) == ((((*(chan)).ch_freq) as i32))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d will SCC with vdev %d on freq %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_csa_allow\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_vdev_get_id(t_vdev)) as i32), ((csa_freq) as i32));
                    is_allow = ((0 as i32)) != 0;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                mlo_release_vdev_ref(t_vdev);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return is_allow;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 1105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_ttlm_send_cmd_register_resp_cb(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut ttlm_send_cmd_info) -> u32 {
    let mut mlo_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (((!(!(vdev).is_null()))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return (((29 as i32)) as u32);
    }
    mlo_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"mlo_ttlm_send_cmd_register_resp_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    sta_ctx = (*(mlo_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlo_dev_lock_acquire(mlo_ctx);
    ((*(sta_ctx)).ttlm_send_info).ttlm_send_cmd_resp_cb = (*(req)).ttlm_send_cmd_resp_cb;
    ((*(sta_ctx)).ttlm_send_info).context = (*(req)).cookie;
    mlo_dev_lock_release(mlo_ctx);
    return (0 as u32);
}

