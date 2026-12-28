// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mlme_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/src/wlan_vdev_mlme_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_get_cmpt_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_get_cmpt_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_set_ext_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_set_ext_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_get_ext_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_get_ext_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_sm_deliver_evt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_sm_deliver_evt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_sm_deliver_evt_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_sm_deliver_evt_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_is_active: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_is_active ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_chan_config_valid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_chan_config_valid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_mlme_is_csa_restart: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_mlme_is_csa_restart ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_vdev_is_up_active_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_vdev_is_up_active_state ; .previous");

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_cmpt_obj(mut vdev: *mut wlan_objmgr_vdev) -> *mut vdev_mlme_obj {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_get_cmpt_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    }
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  MLME component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_get_cmpt_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    }
    return vdev_mlme;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_set_ext_hdl(mut vdev: *mut wlan_objmgr_vdev, mut ext_hdl: *mut mlme_legacy_priv) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (!(!(ext_hdl).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_set_ext_hdl\0".as_ptr()) as *const u8));
        return;
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if !(vdev_mlme).is_null() {
        (*(vdev_mlme)).ext_vdev_ptr = ext_hdl;
    }
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_ext_hdl(mut vdev: *mut wlan_objmgr_vdev) -> *mut mlme_legacy_priv {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if !(vdev_mlme).is_null() {
        return (*(vdev_mlme)).ext_vdev_ptr;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_sm_deliver_evt(mut vdev: *mut wlan_objmgr_vdev, mut event: u32, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = 0 as u32;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_sm_deliver_evt\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_vdev_sm_spin_lock(vdev_mlme);
    status = mlme_vdev_sm_deliver_event(vdev_mlme, event, event_data_len, event_data);
    mlme_vdev_sm_spin_unlock(vdev_mlme);
    return status;
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_sm_deliver_evt_sync(mut vdev: *mut wlan_objmgr_vdev, mut event: u32, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut status: u32 = 0 as u32;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_sm_deliver_evt_sync\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = mlme_vdev_sm_deliver_event(vdev_mlme, event, event_data_len, event_data);
    return status;
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_allow_connect_n_tx(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((((state) == ((((3 as i32)) as u32)))) && (((substate) == ((((19 as i32)) as u32)))))) || (((((state) == ((((4 as i32)) as u32)))) && (((substate) == ((((14 as i32)) as u32))))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_is_active(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = wlan_vdev_mlme_get_state(vdev);
    if ((((((state) == ((((3 as i32)) as u32)))) || (((state) == ((((2 as i32)) as u32)))))) || (((state) == ((((4 as i32)) as u32))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_chan_config_valid(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if (!(((((state) == ((0 as u32)))) || (((state) == ((((5 as i32)) as u32))))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_is_csa_restart(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((state) == ((((4 as i32)) as u32)))) && (((substate) == ((((14 as i32)) as u32))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_going_down(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((state) == ((((5 as i32)) as u32)))) || (((((state) == ((((4 as i32)) as u32)))) && (((substate) == ((((11 as i32)) as u32))))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_mlo_peer_create_allowed(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    let mut acs_in_progress: bool = false;
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_vdev_is_mlo_peer_create_allowed\0".as_ptr()) as *const u8));
        return status;
    }
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    acs_in_progress = ((0 as i32)) != 0;
    ret = mlme_ext_hdl_get_acs_in_progress(vdev, (((&raw mut (acs_in_progress))) as *mut bool));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ACS in progress status\0".as_ptr()) as *const u8), ((b"wlan_vdev_is_mlo_peer_create_allowed\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(acs_in_progress)) {
        if ((((((state) == ((((3 as i32)) as u32)))) || (((((state) == ((((4 as i32)) as u32)))) && (((substate) == ((((14 as i32)) as u32)))))))) || (((state) == ((((2 as i32)) as u32))))) {
            status = (0 as u32);
        }
    }
    if (((((wlan_vdev_mlme_op_flags_get(vdev, (((2097152 as i32)) as u32))) as i32)) != 0) || ((((wlan_vdev_mlme_op_flags_get(vdev, (((8388608 as i32)) as u32))) as i32)) != 0)) {
        status = (((16 as i32)) as u32);
    }
    return status;
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_restart_progress(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((state) == ((((1 as i32)) as u32)))) && (((substate) == ((((8 as i32)) as u32))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_dfs_cac_wait(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if ((wlan_vdev_mlme_get_state(vdev)) == ((((2 as i32)) as u32))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_cmd_lock(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_cmd_lock\0".as_ptr()) as *const u8));
        return;
    }
    mlme_vdev_cmd_mutex_acquire(vdev_mlme);
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_cmd_unlock(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_cmd_unlock\0".as_ptr()) as *const u8));
        return;
    }
    mlme_vdev_cmd_mutex_release(vdev_mlme);
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_is_scan_allowed(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((((state) == ((0 as u32)))) || (((((state) == ((((3 as i32)) as u32)))) && (((substate) == ((((19 as i32)) as u32)))))))) || (((state) == ((((5 as i32)) as u32))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_is_init_state(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = wlan_vdev_mlme_get_state(vdev);
    if ((state) == ((0 as u32))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_is_up_active_state(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut substate: u32 = 0 as u32;
    state = wlan_vdev_mlme_get_state(vdev);
    substate = wlan_vdev_mlme_get_substate(vdev);
    if ((((state) == ((((3 as i32)) as u32)))) && (((substate) == ((((19 as i32)) as u32))))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_is_mlo_link(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_link: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_get_is_mlo_link\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return is_link;
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)) {
        is_link = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return is_link;
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_vdev_mlme_get_is_mlo_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_mlo_vdev: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_vdev_mlme_get_is_mlo_vdev\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return is_mlo_vdev;
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        is_mlo_vdev = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return is_mlo_vdev;
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_update_sr_data(mut vdev: *mut wlan_objmgr_vdev, mut val: *mut i32, mut srg_pd_threshold: i32, mut non_srg_pd_threshold: i32, mut is_sr_enable: bool) {
    let mut ap_non_srg_pd_threshold: i8 = (0 as i8);
    let mut ap_srg_min_pd_threshold_offset: u8 = (0 as u8);
    let mut ap_srg_max_pd_threshold_offset: u8 = (0 as u8);
    let mut sr_ctrl: u8 = wlan_vdev_mlme_get_sr_ctrl(vdev);
    if (!((((((sr_ctrl) as i32)) & ((2 as i32)))) != 0)) {
        if (((!((sr_ctrl) != 0))) || ((!((((((sr_ctrl) as i32)) & ((4 as i32)))) != 0)))) {
            ap_non_srg_pd_threshold = ((((62 as i32)).wrapping_neg()) as i8);
        } else {
            if (((((sr_ctrl) as i32)) & ((4 as i32)))) != 0 {
                ap_non_srg_pd_threshold = ((((((wlan_vdev_mlme_get_non_srg_pd_offset(vdev)) as i32)).wrapping_add(((82 as i32)).wrapping_neg()))) as i8);
            }
        }
        if (((!((non_srg_pd_threshold) != 0))) || (((non_srg_pd_threshold) > (((ap_non_srg_pd_threshold) as i32))))) {
            non_srg_pd_threshold = ((ap_non_srg_pd_threshold) as i32);
        } else {
            if ((non_srg_pd_threshold) < (((82 as i32)).wrapping_neg())) {
                non_srg_pd_threshold = ((82 as i32)).wrapping_neg();
            }
        }
        if ((non_srg_pd_threshold) > (((62 as i32)).wrapping_neg())) {
            non_srg_pd_threshold = ((62 as i32)).wrapping_neg();
        }
        { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old | (((((is_sr_enable) as i32)) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    if (((((sr_ctrl) as i32)) & ((8 as i32)))) != 0 {
        wlan_vdev_mlme_get_srg_pd_offset(vdev, (((&raw mut (ap_srg_max_pd_threshold_offset))) as *mut u8), (((&raw mut (ap_srg_min_pd_threshold_offset))) as *mut u8));
        if (((!((srg_pd_threshold) != 0))) || (((((srg_pd_threshold) > (((((ap_srg_max_pd_threshold_offset) as i32)).wrapping_add(((82 as i32)).wrapping_neg()))))) || (((srg_pd_threshold) < (((((ap_srg_min_pd_threshold_offset) as i32)).wrapping_add(((82 as i32)).wrapping_neg())))))))) {
            srg_pd_threshold = ((((ap_srg_max_pd_threshold_offset) as i32)).wrapping_add(((82 as i32)).wrapping_neg()));
        }
        { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old | (((((is_sr_enable) as i32)) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((255 as i32))))); *__lp = __nv; __nv };
        { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old | (((((((non_srg_pd_threshold) as u8)) as i32)) & ((255 as i32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((65280 as i32))))); *__lp = __nv; __nv };
        { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old | (((((((((srg_pd_threshold) as u8)) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    { let __lp = (val) as *mut i32; let __old = *__lp; let __nv = (__old | ((536870912 as i32))); *__lp = __nv; __nv };
    wlan_vdev_mlme_set_current_non_srg_pd_threshold(vdev, non_srg_pd_threshold);
    wlan_vdev_mlme_set_current_srg_pd_threshold(vdev, srg_pd_threshold);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_disable_fd_in_6ghz_band(mut vdev: *mut wlan_objmgr_vdev, mut disable_fd: bool) {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    (((*(vdev_mlme)).mgmt).generic).disable_fd_in_6ghz_band = disable_fd;
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlme_is_fd_disabled_in_6ghz_band(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(vdev_mlme)).mgmt).generic).disable_fd_in_6ghz_band;
}

