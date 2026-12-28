// ===========================================================================
// LAYER 1: Module Core Logic — reg_offload_11d_scan
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_offload_11d_scan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_11d_country(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut country_code: set_country = core::mem::zeroed::<set_country>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rd: cc_regdmn_s = core::mem::zeroed::<cc_regdmn_s>();
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    if (!(!(country).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null country code\0".as_ptr()) as *const u8), ((b"reg_set_11d_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null psoc reg component\0".as_ptr()) as *const u8), ((b"reg_set_11d_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((qdf_mem_cmp((((((&raw mut (*(psoc_priv_obj)).cur_country)) as *mut u8)) as *const core::ffi::c_void), ((country) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
        if (((*(psoc_priv_obj)).cc_src) == ((((5 as i32)) as u32))) {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"same country\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: set new 11d country:%c%c to fW\0".as_ptr()) as *const u8), ((b"reg_set_11d_country\0".as_ptr()) as *const u8), (((*(country).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(country).wrapping_offset(((1 as i32)) as isize))) as i32));
    qdf_mem_copy((((((&raw mut (country_code).country)) as *mut u8)) as *mut core::ffi::c_void), ((country) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (country_code).pdev_id = pdev_id;
    tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    (*((((&raw mut (*(psoc_priv_obj)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
    if (*(psoc_priv_obj)).offload_enabled {
        tx_ops = reg_get_psoc_tx_ops(psoc);
        if ((*(tx_ops)).set_country_code).is_some() {
            (((*(tx_ops)).set_country_code).unwrap_unchecked())(psoc, (((((&raw mut (country_code))) as *mut set_country)) as *mut core::ffi::c_void));
        } else {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country set fw handler not present\0".as_ptr()) as *const u8), ((b"reg_set_11d_country\0".as_ptr()) as *const u8));
            (*((((&raw mut (*(psoc_priv_obj)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
            return (((5 as i32)) as u32);
        }
        status = (0 as u32);
    } else {
        qdf_mem_copy((((((&raw mut ((rd).cc).alpha)) as *mut u8)) as *mut core::ffi::c_void), ((country) as *const core::ffi::c_void), (((3 as i32)) as u32));
        (rd).flags = (((3 as i32)) as u8);
        reg_program_chan_list(pdev, (((&raw mut (rd))) as *mut cc_regdmn_s));
        status = (0 as u32);
    }
    return status;
}

// source line 110
unsafe extern "C" fn reg_send_11d_flush_cbk(mut msg: *mut scheduler_msg) -> u32 {
    let mut scan_msg_11d: *mut reg_11d_scan_msg = (((*(msg)).bodyptr) as *mut reg_11d_scan_msg);
    let mut psoc: *mut wlan_objmgr_psoc = (*(scan_msg_11d)).psoc;
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
    __qdf_mem_free(((scan_msg_11d) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 127
unsafe extern "C" fn reg_send_11d_msg_cbk(mut msg: *mut scheduler_msg) -> u32 {
    let mut scan_msg_11d: *mut reg_11d_scan_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_11d_scan_msg);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut start_req: reg_start_11d_scan_req = core::mem::zeroed::<reg_start_11d_scan_req>();
    let mut stop_req: reg_stop_11d_scan_req = core::mem::zeroed::<reg_stop_11d_scan_req>();
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    '__lbl_end: {
        scan_msg_11d = (((*(msg)).bodyptr) as *mut reg_11d_scan_msg);
        psoc = (*(scan_msg_11d)).psoc;
        tx_ops = reg_get_psoc_tx_ops(psoc);
        psoc_priv_obj = reg_get_psoc_obj(psoc);
        if (!(!(psoc_priv_obj).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null psoc priv obj\0".as_ptr()) as *const u8), ((b"reg_send_11d_msg_cbk\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (((((*(psoc_priv_obj)).vdev_id_for_11d_scan) as i32)) == ((255 as i32))) {
            (*(psoc_priv_obj)).enable_11d_supp = ((0 as i32)) != 0;
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"reg_send_11d_msg_cbk\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (*(scan_msg_11d)).enable_11d_supp {
            (start_req).vdev_id = (*(psoc_priv_obj)).vdev_id_for_11d_scan;
            (start_req).scan_period_msec = (*(psoc_priv_obj)).scan_11d_interval;
            (start_req).start_interval_msec = (0 as u32);
            __qdf_trace_noop((((81 as i32)) as u32), ((b"sending start msg\0".as_ptr()) as *const u8));
            (((*(tx_ops)).start_11d_scan).unwrap_unchecked())(psoc, (((&raw mut (start_req))) as *mut reg_start_11d_scan_req));
        } else {
            (stop_req).vdev_id = (*(psoc_priv_obj)).vdev_id_for_11d_scan;
            __qdf_trace_noop((((81 as i32)) as u32), ((b"sending stop msg\0".as_ptr()) as *const u8));
            (((*(tx_ops)).stop_11d_scan).unwrap_unchecked())(psoc, (((&raw mut (stop_req))) as *mut reg_stop_11d_scan_req));
        }
    } // label: end
    __qdf_mem_free(((scan_msg_11d) as *mut core::ffi::c_void));
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
    return (0 as u32);
    0 as u32
}

// source line 172
unsafe extern "C" fn reg_sched_11d_msg(mut scan_msg_11d: *mut reg_11d_scan_msg) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = wlan_objmgr_psoc_try_get_ref((*(scan_msg_11d)).psoc, (((21 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_sched_11d_msg\0".as_ptr()) as *const u8));
        return status;
    }
    (msg).bodyptr = ((scan_msg_11d) as *mut core::ffi::c_void);
    (msg).callback = Some(reg_send_11d_msg_cbk);
    (msg).flush_callback = Some(reg_send_11d_flush_cbk);
    status = scheduler_post_message_debug((((81 as i32)) as u32), (((81 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (190 as i32), ((b"reg_sched_11d_msg\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_psoc_release_ref((*(scan_msg_11d)).psoc, (((21 as i32)) as u32));
    }
    return status;
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_run_11d_state_machine(mut psoc: *mut wlan_objmgr_psoc) {
    let mut temp_11d_support: bool = false;
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut world_mode: bool = false;
    let mut scan_msg_11d: *mut reg_11d_scan_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_11d_scan_msg);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null reg psoc private obj\0".as_ptr()) as *const u8), ((b"reg_run_11d_state_machine\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(psoc_priv_obj)).vdev_id_for_11d_scan) as i32)) == ((255 as i32))) {
        (*(psoc_priv_obj)).enable_11d_supp = ((0 as i32)) != 0;
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"reg_run_11d_state_machine\0".as_ptr()) as *const u8));
        return;
    }
    world_mode = reg_is_world_alpha2((((&raw mut (*(psoc_priv_obj)).cur_country)) as *mut u8));
    temp_11d_support = (*(psoc_priv_obj)).enable_11d_supp;
    if ((((((*(psoc_priv_obj)).enable_11d_in_world_mode) as i32)) != 0) && ((((world_mode) as i32)) != 0)) {
        (*(psoc_priv_obj)).enable_11d_supp = ((1 as i32)) != 0;
    } else {
        if ((((((*(psoc_priv_obj)).user_ctry_set) as i32)) != 0) && (((((*(psoc_priv_obj)).user_ctry_priority) as i32)) != 0)) {
            (*(psoc_priv_obj)).enable_11d_supp = ((0 as i32)) != 0;
        } else {
            (*(psoc_priv_obj)).enable_11d_supp = (*(psoc_priv_obj)).enable_11d_supp_original;
        }
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"inside 11d state machine:tmp %d 11d_supp %d org %d set %d pri %d vdev %d\0".as_ptr()) as *const u8), ((temp_11d_support) as i32), (((*(psoc_priv_obj)).enable_11d_supp) as i32), (((*(psoc_priv_obj)).enable_11d_supp_original) as i32), (((*(psoc_priv_obj)).user_ctry_set) as i32), (((*(psoc_priv_obj)).user_ctry_priority) as i32), (((*(psoc_priv_obj)).vdev_id_for_11d_scan) as i32));
    if ((((temp_11d_support) as i32)) != ((((*(psoc_priv_obj)).enable_11d_supp) as i32))) {
        if (*(psoc_priv_obj)).is_11d_offloaded {
            scan_msg_11d = ((__qdf_mem_malloc((16u64), ((b"reg_run_11d_state_machine\0".as_ptr()) as *const u8), (((239 as i32)) as u32))) as *mut reg_11d_scan_msg);
            if (!(!(scan_msg_11d).is_null())) {
                return;
            }
            (*(scan_msg_11d)).psoc = psoc;
            (*(scan_msg_11d)).enable_11d_supp = (*(psoc_priv_obj)).enable_11d_supp;
            reg_sched_11d_msg(scan_msg_11d);
        } else {
            reg_11d_host_scan(psoc_priv_obj);
        }
    }
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_11d_vdev_created_update(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut parent_pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut parent_psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    parent_pdev = wlan_vdev_get_pdev(vdev);
    parent_psoc = wlan_pdev_get_psoc(parent_pdev);
    psoc_priv_obj = reg_get_psoc_obj(parent_psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_11d_vdev_created_update\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if ((((((op_mode) == ((0 as u32)))) || (((op_mode) == ((((7 as i32)) as u32)))))) || (((op_mode) == ((((2 as i32)) as u32))))) {
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        if (!(((*(psoc_priv_obj)).vdev_cnt_11d) != 0)) {
            (*(psoc_priv_obj)).vdev_id_for_11d_scan = ((vdev_id) as u8);
            __qdf_trace_noop((((81 as i32)) as u32), ((b"running 11d state machine, opmode %d\0".as_ptr()) as *const u8), op_mode);
            reg_run_11d_state_machine(parent_psoc);
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(psoc_priv_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((255 as i32))) {
                    (*((((&raw mut (*(psoc_priv_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize)) = ((vdev_id) as u8);
                    break '__kf_loop_1;
                }
            }
        }
        { let __lp = ((&raw mut (*(psoc_priv_obj)).vdev_cnt_11d)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as u32);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_11d_vdev_delete_update(mut psoc: *mut wlan_objmgr_psoc, mut op_mode: u32, mut vdev_id: u32) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut i: u8 = 0 as u8;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL reg psoc private obj\0".as_ptr()) as *const u8), ((b"reg_11d_vdev_delete_update\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if ((((((op_mode) == ((0 as u32)))) || (((op_mode) == ((((7 as i32)) as u32)))))) || (((op_mode) == ((((2 as i32)) as u32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(psoc_priv_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize))) as u32)) == (vdev_id)) {
                    (*((((&raw mut (*(psoc_priv_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
                    { let __lp = ((&raw mut (*(psoc_priv_obj)).vdev_cnt_11d)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    break '__kf_loop_1;
                }
            }
        }
        if (((((*(psoc_priv_obj)).vdev_id_for_11d_scan) as u32)) != (vdev_id)) {
            return (0 as u32);
        }
        if (!(((*(psoc_priv_obj)).vdev_cnt_11d) != 0)) {
            (*(psoc_priv_obj)).vdev_id_for_11d_scan = (((255 as i32)) as u8);
            (*(psoc_priv_obj)).enable_11d_supp = ((0 as i32)) != 0;
            return (0 as u32);
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                if (((((*((((&raw mut (*(psoc_priv_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((255 as i32))) {
                    continue '__kf_loop_2;
                }
                (*(psoc_priv_obj)).vdev_id_for_11d_scan = (*((((&raw mut (*(psoc_priv_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize));
                (*(psoc_priv_obj)).enable_11d_supp = ((0 as i32)) != 0;
                __qdf_trace_noop((((81 as i32)) as u32), ((b"running 11d state machine, vdev %d\0".as_ptr()) as *const u8), (((*(psoc_priv_obj)).vdev_id_for_11d_scan) as i32));
                reg_run_11d_state_machine(psoc);
                break '__kf_loop_2;
            }
        }
    }
    return (0 as u32);
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_11d_scan_inprogress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL reg psoc private obj\0".as_ptr()) as *const u8), ((b"reg_is_11d_scan_inprogress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).enable_11d_supp;
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_save_new_11d_country(mut psoc: *mut wlan_objmgr_psoc, mut country: *mut u8) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut country_code: set_country = core::mem::zeroed::<set_country>();
    let mut pdev_id: u8 = 0 as u8;
    let mut ctr: u8 = 0 as u8;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL reg psoc private obj\0".as_ptr()) as *const u8), ((b"reg_save_new_11d_country\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(psoc_priv_obj)).num_phy) as i32)) > ((3 as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc %u: num_phy %u exceeds PSOC_MAX_PHY_REG_CAP\0".as_ptr()) as *const u8), ((b"reg_save_new_11d_country\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), (((*(psoc_priv_obj)).num_phy) as i32));
        return (((4 as i32)) as u32);
    }
    pdev_id = (((255 as i32)) as u8);
    {
        ctr = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ctr; let __nv = (__old).wrapping_add(1); ctr = __nv; __old }; }
            if !(((((ctr) as i32)) < ((((*(psoc_priv_obj)).num_phy) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(psoc_priv_obj)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((ctr) as isize)) = ((1 as i32)) != 0;
        }
    }
    qdf_mem_copy((((((&raw mut (country_code).country)) as *mut u8)) as *mut core::ffi::c_void), ((country) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (country_code).pdev_id = pdev_id;
    if (*(psoc_priv_obj)).offload_enabled {
        tx_ops = reg_get_psoc_tx_ops(psoc);
        if ((*(tx_ops)).set_country_code).is_some() {
            (((*(tx_ops)).set_country_code).unwrap_unchecked())(psoc, (((((&raw mut (country_code))) as *mut set_country)) as *mut core::ffi::c_void));
        } else {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL country set handler\0".as_ptr()) as *const u8), ((b"reg_save_new_11d_country\0".as_ptr()) as *const u8));
            {
                ctr = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ctr; let __nv = (__old).wrapping_add(1); ctr = __nv; __old }; }
                    if !(((((ctr) as i32)) < ((((*(psoc_priv_obj)).num_phy) as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(psoc_priv_obj)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((ctr) as isize)) = ((0 as i32)) != 0;
                }
            }
            return (((5 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_11d_enabled_on_host(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL reg psoc private obj\0".as_ptr()) as *const u8), ((b"reg_11d_enabled_on_host\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    return ((((((*(psoc_priv_obj)).enable_11d_supp) as i32)) != 0) && ((!((*(psoc_priv_obj)).is_11d_offloaded))));
}

// source line 425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_11d_offloaded(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc reg component\0".as_ptr()) as *const u8), ((b"reg_set_11d_offloaded\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).is_11d_offloaded = val;
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set is_11d_offloaded %d\0".as_ptr()) as *const u8), ((val) as i32));
    return (0 as u32);
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_11d_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL reg psoc private obj\0".as_ptr()) as *const u8), ((b"reg_is_11d_offloaded\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).is_11d_offloaded;
}

