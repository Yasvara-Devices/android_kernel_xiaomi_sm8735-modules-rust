// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_epcs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_epcs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn wlan_mlo_is_node_epcs_authorized(mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut epcs_ctx: *mut wlan_epcs_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_epcs_context);
    let mut opmode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = 0 as i32;
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_peer is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_node_epcs_authorized\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlo_dev_ctx = (*(ml_peer)).ml_dev;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_node_epcs_authorized\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            opmode = wlan_vdev_mlme_get_opmode(vdev);
            break '__kf_loop_1;
        }
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no valid vdev entry found\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_node_epcs_authorized\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((160 as i32)) as u32), ((b"ml peer type %d\0".as_ptr()) as *const u8), opmode);
    if ((opmode) != ((((1 as i32)) as u32))) {
        return (0 as u32);
    }
    epcs_ctx = (((&raw mut (*(mlo_dev_ctx)).epcs_ctx)) as *mut wlan_epcs_context);
    if (!(!(epcs_ctx).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: epcs info is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_node_epcs_authorized\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    epcs_dev_lock_acquire(epcs_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
            if (((((((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).valid) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).peer_mld_mac)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                epcs_dev_lock_release(epcs_ctx);
                return (0 as u32);
            }
        }
    }
    epcs_dev_lock_release(epcs_ctx);
    return (((4 as i32)) as u32);
}

// source line 107
unsafe extern "C" fn mlo_process_ml_priorityaccess_ie(mut ml_ie: *mut u8, mut ml_ie_len: u64, mut priority_access_info: *mut ml_pa_info) -> u32 {
    let mut ml_pa_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_pa_ie_len: u64 = (0 as u64);
    let mut status: u32 = 0 as u32;
    if (!(!(ml_ie).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL ml_ie\0".as_ptr()) as *const u8), ((b"mlo_process_ml_priorityaccess_ie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(priority_access_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL priority_access_info\0".as_ptr()) as *const u8), ((b"mlo_process_ml_priorityaccess_ie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = util_find_mlie_by_variant(ml_ie, ml_ie_len, (((&raw mut (ml_pa_ie))) as *mut *mut u8), (((&raw mut (ml_pa_ie_len))) as *mut u64), (4 as i32));
    if (((((0 as u32)) != (status))) || ((!(!(ml_pa_ie).is_null())))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ML IE for reconfig variant not found\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((160 as i32)) as u32), ((b"PAV ML IE with length %zu is present\0".as_ptr()) as *const u8), ml_pa_ie_len);
    status = util_get_pav_mlie_link_info(ml_pa_ie, ml_pa_ie_len, priority_access_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get sta link info from ML PAV IE\0".as_ptr()) as *const u8), ((b"mlo_process_ml_priorityaccess_ie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 155
unsafe extern "C" fn wlan_mlo_parse_epcs_request_action_frame(mut epcs: *mut wlan_epcs_info, mut action_frm: *mut wlan_action_frame, mut frm_len: u32) -> u32 {
    let mut epcs_action_frm: *mut epcs_frm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epcs_frm);
    let mut priority_access_info: *mut ml_pa_info = (((&raw mut (*(epcs)).pa_info)) as *mut ml_pa_info);
    let mut pa_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pa_ie_len: u16 = 0 as u16;
    epcs_action_frm = ((action_frm) as *mut epcs_frm);
    (*(epcs)).cat = (((*(epcs_action_frm)).protected_eht_action) as u32);
    (*(epcs)).dialog_token = (*(epcs_action_frm)).dialog_token;
    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: EPCS frame rcv : category:%d action:%d dialog_token:%d frmlen %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_epcs_request_action_frame\0".as_ptr()) as *const u8), (((*(epcs_action_frm)).category) as i32), (((*(epcs_action_frm)).protected_eht_action) as i32), (((*(epcs_action_frm)).dialog_token) as i32), frm_len);
    if ((frm_len) > ((((3 as i32)) as u32))) {
        pa_ie = (((epcs_action_frm) as *mut u8)).wrapping_offset(((3 as i32)) as isize);
        pa_ie_len = ((((frm_len).wrapping_sub((((3 as i32)) as u32)))) as u16);
        return mlo_process_ml_priorityaccess_ie(pa_ie, ((pa_ie_len) as u64), priority_access_info);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 206
unsafe extern "C" fn wlan_mlo_parse_epcs_response_action_frame(mut epcs: *mut wlan_epcs_info, mut action_frm: *mut wlan_action_frame, mut frm_len: u32) -> u32 {
    let mut epcs_action_frm: *mut epcs_frm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epcs_frm);
    let mut priority_access_info: *mut ml_pa_info = (((&raw mut (*(epcs)).pa_info)) as *mut ml_pa_info);
    let mut pa_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pa_ie_len: u16 = 0 as u16;
    epcs_action_frm = ((action_frm) as *mut epcs_frm);
    (*(epcs)).cat = (((*(epcs_action_frm)).protected_eht_action) as u32);
    (*(epcs)).dialog_token = (*(epcs_action_frm)).dialog_token;
    {
        { let __lp = ((&raw mut (*(epcs)).status)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((255 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(epcs)).status)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(epcs_action_frm)).resp).status_code)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(epcs)).status)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65280 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(epcs)).status)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut ((*(epcs_action_frm)).resp).status_code)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: EPCS frame rcv : category:%d action:%d dialog_token:%d status %x %x frmlen %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_epcs_response_action_frame\0".as_ptr()) as *const u8), (((*(epcs_action_frm)).category) as i32), (((*(epcs_action_frm)).protected_eht_action) as i32), (((*(epcs_action_frm)).dialog_token) as i32), (((*((((&raw mut ((*(epcs_action_frm)).resp).status_code)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*(epcs_action_frm)).resp).status_code)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), frm_len);
    if ((frm_len) > ((((5 as i32)) as u32))) {
        pa_ie = (((epcs_action_frm) as *mut u8)).wrapping_offset(((5 as i32)) as isize);
        pa_ie_len = ((((frm_len).wrapping_sub((((5 as i32)) as u32)))) as u16);
        return mlo_process_ml_priorityaccess_ie(pa_ie, ((pa_ie_len) as u64), priority_access_info);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 261
unsafe extern "C" fn wlan_mlo_parse_epcs_teardown_action_frame(mut epcs: *mut wlan_epcs_info, mut action_frm: *mut wlan_action_frame, mut frm_len: u32) -> u32 {
    let mut epcs_action_frm: *mut epcs_frm = ((action_frm) as *mut epcs_frm);
    (*(epcs)).cat = (((*(epcs_action_frm)).protected_eht_action) as u32);
    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: EPCS frame rcv : category:%d action:%d frmlen %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_epcs_teardown_action_frame\0".as_ptr()) as *const u8), (((*(epcs_action_frm)).category) as i32), (((*(epcs_action_frm)).protected_eht_action) as i32), frm_len);
    return (0 as u32);
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_parse_epcs_action_frame(mut epcs: *mut wlan_epcs_info, mut action_frm: *mut wlan_action_frame, mut frm_len: u32) -> u32 {
    let mut ret_val: u32 = (0 as u32);
    match ((((core::ptr::read_unaligned(((&raw mut (*(action_frm)).action)) as *const u8)) as i32)) as i128) {
        3 => '__kf_sw_1: {
            return wlan_mlo_parse_epcs_request_action_frame(epcs, action_frm, frm_len);
        },
        4 => '__kf_sw_1: {
            return wlan_mlo_parse_epcs_response_action_frame(epcs, action_frm, frm_len);
        },
        5 => '__kf_sw_1: {
            return wlan_mlo_parse_epcs_teardown_action_frame(epcs, action_frm, frm_len);
        },
        _ => '__kf_sw_1: {
            ret_val = (((4 as i32)) as u32);
            qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action :%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_parse_epcs_action_frame\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(action_frm)).action)) as *const u8)) as i32));
        },
    }
    return ret_val;
}

// source line 315
unsafe extern "C" fn wlan_mlo_add_epcs_request_action_frame(mut frm: *mut u8, mut args: *mut wlan_action_frame_args, mut buf: *mut u8) -> *mut u8 {
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).category;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).action;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((*(args)).arg1) as u8);
    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: EPCS frame: category:%d action:%d dialog_token:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_epcs_request_action_frame\0".as_ptr()) as *const u8), (((*(args)).category) as i32), (((*(args)).action) as i32), (*(args)).arg1);
    return frm;
}

// source line 332
unsafe extern "C" fn wlan_mlo_add_epcs_response_action_frame(mut frm: *mut u8, mut args: *mut wlan_action_frame_args, mut buf: *mut u8) -> *mut u8 {
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).category;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).action;
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((*(args)).arg1) as u8);
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((((*(args)).arg2) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((((((*(args)).arg2) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: EPCS response frame: category:%d action:%d dialog_token:%d status_code:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_epcs_response_action_frame\0".as_ptr()) as *const u8), (((*(args)).category) as i32), (((*(args)).action) as i32), (*(args)).arg1, (*(args)).arg2);
    return frm;
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_add_epcs_action_frame(mut frm: *mut u8, mut args: *mut wlan_action_frame_args, mut buf: *mut u8) -> *mut u8 {
    match (((((*(args)).action) as i32)) as i128) {
        3 => '__kf_sw_1: {
            return wlan_mlo_add_epcs_request_action_frame(frm, args, buf);
        },
        4 => '__kf_sw_1: {
            return wlan_mlo_add_epcs_response_action_frame(frm, args, buf);
        },
        5 => '__kf_sw_1: {
            (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).category;
            (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (*(args)).action;
            return frm;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid category:%d\0".as_ptr()) as *const u8), ((b"wlan_mlo_add_epcs_action_frame\0".as_ptr()) as *const u8), (((*(args)).category) as i32));
        },
    }
    return frm;
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_rcv_cmd(mut ml_peer: *mut wlan_mlo_peer_context, mut epcs: *mut wlan_epcs_info, mut updparam: *mut bool) -> u32 {
    let mut cur_state: u32 = 0 as u32;
    let mut new_state: u32 = 0 as u32;
    let mut status: u32 = (((4 as i32)) as u32);
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null MLO peer\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(updparam)) = ((0 as i32)) != 0;
    epcs_dev_peer_lock_acquire((((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info));
    cur_state = ((*(ml_peer)).epcs_info).state;
    match ((((*(ml_peer)).epcs_info).state) as i128) {
        0 => '__kf_sw_1: {
            if (((*(epcs)).cat) == ((((3 as i32)) as u32))) {
                if ((wlan_mlo_is_node_epcs_authorized(ml_peer)) == ((0 as u32))) {
                    status = (0 as u32);
                    (*(epcs)).dialog_token = { let __lp = ((&raw mut ((*(ml_peer)).epcs_info).self_gen_dialog_token)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                } else {
                    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer not authorized to enable EPCS\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8));
                }
            } else {
                if (((*(epcs)).cat) == ((((5 as i32)) as u32))) {
                    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer already in EPCS down state\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8));
                } else {
                    if (((*(epcs)).cat) == ((((4 as i32)) as u32))) {
                        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(epcs)).cat) == ((((5 as i32)) as u32))) {
                ((*(ml_peer)).epcs_info).state = (0 as u32);
                status = (0 as u32);
                (*(updparam)) = ((1 as i32)) != 0;
            } else {
                if (((*(epcs)).cat) == ((((3 as i32)) as u32))) {
                    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer already in EPCS enable state\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8));
                } else {
                    if (((*(epcs)).cat) == ((((4 as i32)) as u32))) {
                        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer state %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_cmd\0".as_ptr()) as *const u8), ((*(ml_peer)).epcs_info).state);
        },
    }
    new_state = ((*(ml_peer)).epcs_info).state;
    __qdf_trace_noop((((160 as i32)) as u32), ((b"cmd:old state %d new state %d ev cat %d dialog token %d status %d\0".as_ptr()) as *const u8), cur_state, new_state, (*(epcs)).cat, (((*(epcs)).dialog_token) as i32), (((*(epcs)).status) as i32));
    epcs_dev_peer_lock_release((((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info));
    return status;
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_peer_rcv_action_frame(mut ml_peer: *mut wlan_mlo_peer_context, mut epcs: *mut wlan_epcs_info, mut respond: *mut bool, mut updparam: *mut bool) -> u32 {
    let mut cur_state: u32 = 0 as u32;
    let mut new_state: u32 = 0 as u32;
    let mut status: u32 = (((4 as i32)) as u32);
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null MLO peer\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(respond)) = ((0 as i32)) != 0;
    (*(updparam)) = ((0 as i32)) != 0;
    epcs_dev_peer_lock_acquire((((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info));
    cur_state = ((*(ml_peer)).epcs_info).state;
    match ((((*(ml_peer)).epcs_info).state) as i128) {
        0 => '__kf_sw_1: {
            if (((*(epcs)).cat) == ((((4 as i32)) as u32))) {
                if (((((*(epcs)).status) as i32)) == ((0 as i32))) {
                    if (((((*(epcs)).dialog_token) as i32)) == (((((*(ml_peer)).epcs_info).self_gen_dialog_token) as i32))) {
                        ((*(ml_peer)).epcs_info).state = (((1 as i32)) as u32);
                        status = (0 as u32);
                        (*(updparam)) = ((1 as i32)) != 0;
                    } else {
                        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Response dialog token mismatch self_gen_dialog_token %d response token %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8), ((((*(ml_peer)).epcs_info).self_gen_dialog_token) as i32), (((*(epcs)).dialog_token) as i32));
                    }
                } else {
                    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: epcs rejected with status code %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8), (((*(epcs)).status) as i32));
                }
            } else {
                if (((*(epcs)).cat) == ((((3 as i32)) as u32))) {
                    if ((wlan_mlo_is_node_epcs_authorized(ml_peer)) == ((0 as u32))) {
                        ((*(ml_peer)).epcs_info).state = (((1 as i32)) as u32);
                        status = (0 as u32);
                        (*(respond)) = ((1 as i32)) != 0;
                        (*(updparam)) = ((1 as i32)) != 0;
                    } else {
                        qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer not authorized to enable EPCS\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8));
                    }
                } else {
                    if (((*(epcs)).cat) == ((((5 as i32)) as u32))) {
                        qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer not in EPCS enable state\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(epcs)).cat) == ((((5 as i32)) as u32))) {
                ((*(ml_peer)).epcs_info).state = (0 as u32);
                status = (0 as u32);
                (*(updparam)) = ((1 as i32)) != 0;
            } else {
                if (((*(epcs)).cat) == ((((3 as i32)) as u32))) {
                    qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer already in EPCS enable state\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8));
                } else {
                    if (((*(epcs)).cat) == ((((4 as i32)) as u32))) {
                        qdf_trace_msg((((160 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: peer already in EPCS enable state\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer state %d\0".as_ptr()) as *const u8), ((b"wlan_mlo_peer_rcv_action_frame\0".as_ptr()) as *const u8), ((*(ml_peer)).epcs_info).state);
        },
    }
    new_state = ((*(ml_peer)).epcs_info).state;
    __qdf_trace_noop((((160 as i32)) as u32), ((b"action:old state %d new state %d ev cat %d dialog token %d status %d\0".as_ptr()) as *const u8), cur_state, new_state, (*(epcs)).cat, (((*(epcs)).dialog_token) as i32), (((*(epcs)).status) as i32));
    epcs_dev_peer_lock_release((((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info));
    return status;
}

// source line 513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_update_authorize_epcs_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut peer_mld_mac: *mut u8) -> u32 {
    let mut found_entry: bool = ((0 as i32)) != 0;
    let mut free_index: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut epcs_ctx: *mut wlan_epcs_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_epcs_context);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_update_authorize_epcs_mac_addr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    epcs_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).epcs_ctx)) as *mut wlan_epcs_context);
    epcs_dev_lock_acquire(epcs_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if (((!(((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).valid))) && (((free_index) < ((0 as i32))))) {
                free_index = i;
            }
            if (((((((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).valid) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).peer_mld_mac)) as *mut u8)) as *const core::ffi::c_void), ((peer_mld_mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                found_entry = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if found_entry {
        __qdf_trace_noop((((160 as i32)) as u32), ((b"Mac add %pM is already authorized\0".as_ptr()) as *const u8), peer_mld_mac);
        epcs_dev_lock_release(epcs_ctx);
        return (((4 as i32)) as u32);
    }
    if ((free_index) < ((0 as i32))) {
        __qdf_trace_noop((((160 as i32)) as u32), ((b"EPCS authorize database is full\0".as_ptr()) as *const u8));
        epcs_dev_lock_release(epcs_ctx);
        return (((4 as i32)) as u32);
    }
    ((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((free_index) as isize))).valid = ((1 as i32)) != 0;
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((free_index) as isize))).peer_mld_mac)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mld_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    epcs_dev_lock_release(epcs_ctx);
    __qdf_trace_noop((((160 as i32)) as u32), ((b"EPCS Stored authorize mac addr is%pM at index %d\0".as_ptr()) as *const u8), peer_mld_mac, free_index);
    return (0 as u32);
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_update_deauthorize_epcs_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut peer_mld_mac: *mut u8) -> u32 {
    let mut i: i32 = (0 as i32);
    let mut epcs_ctx: *mut wlan_epcs_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_epcs_context);
    let mut found_entry: bool = ((0 as i32)) != 0;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((160 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_update_deauthorize_epcs_mac_addr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    epcs_ctx = (((&raw mut (*((*(vdev)).mlo_dev_ctx)).epcs_ctx)) as *mut wlan_epcs_context);
    epcs_dev_lock_acquire(epcs_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).peer_mld_mac)) as *mut u8)) as *const core::ffi::c_void), ((peer_mld_mac) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                found_entry = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found_entry)) {
        __qdf_trace_noop((((160 as i32)) as u32), ((b"Mac addr %pM not found in authorized database\0".as_ptr()) as *const u8), peer_mld_mac);
        epcs_dev_lock_release(epcs_ctx);
        return (((4 as i32)) as u32);
    }
    if (((((found_entry) as i32)) != 0) && ((!(((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).valid)))) {
        __qdf_trace_noop((((160 as i32)) as u32), ((b"Mac addr %pM is already deauthorized in database\0".as_ptr()) as *const u8), peer_mld_mac);
        epcs_dev_lock_release(epcs_ctx);
        return (((4 as i32)) as u32);
    }
    ((*((((&raw mut (*(epcs_ctx)).authorize_info)) as *mut epcs_peer_authorize_info)).wrapping_offset((i) as isize))).valid = ((0 as i32)) != 0;
    epcs_dev_lock_release(epcs_ctx);
    __qdf_trace_noop((((160 as i32)) as u32), ((b"EPCS Stored authorize mac addr is %pM at idx %d is removed\0".as_ptr()) as *const u8), peer_mld_mac, i);
    return (0 as u32);
}

