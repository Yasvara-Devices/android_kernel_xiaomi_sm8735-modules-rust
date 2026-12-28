// ===========================================================================
// LAYER 1: Module Core Logic — target_if_cfr
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/src/target_if_cfr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_stop_capture(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer) -> i32 {
    let mut pe: *mut peer_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr);
    let mut param: peer_cfr_params = { let mut __init: peer_cfr_params = core::mem::zeroed();
__init.request = (0 as u32);
__init };
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev_cfrobj: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut retv: i32 = (0 as i32);
    pe = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((30 as i32)) as u32))) as *mut peer_cfr);
    if ((pe) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr))) {
        return ((22 as i32)).wrapping_neg();
    }
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = wlan_peer_get_vdev(peer);
    qdf_mem_set((((((&raw mut (param))) as *mut peer_cfr_params)) as *mut core::ffi::c_void), (((32u64)) as u32), (0 as u32));
    (param).request = (0 as u32);
    (param).macaddr = wlan_peer_get_macaddr(peer);
    (param).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (param).periodicity = (*(pe)).period;
    (param).bandwidth = (((*(pe)).bandwidth) as u32);
    (param).capture_method = (((*(pe)).capture_method) as u32);
    retv = ((wmi_unified_send_peer_cfr_capture_cmd(pdev_wmi_handle, (((&raw mut (param))) as *mut peer_cfr_params))) as i32);
    pdev_cfrobj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pdev_cfrobj).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is null\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR capture stats for this capture:\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBR event count = %llu, Tx event count = %llu Release count = %llu\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8), (*(pdev_cfrobj)).dbr_evt_cnt, (*(pdev_cfrobj)).tx_evt_cnt, (*(pdev_cfrobj)).release_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_peer_status_cfr_fail = %llu\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8), (*(pdev_cfrobj)).tx_peer_status_cfr_fail);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_evt_status_cfr_fail = %llu\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8), (*(pdev_cfrobj)).tx_evt_status_cfr_fail);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_dbr_cookie_lookup_fail = %llu\0".as_ptr()) as *const u8), ((b"target_if_cfr_stop_capture\0".as_ptr()) as *const u8), (*(pdev_cfrobj)).tx_dbr_cookie_lookup_fail);
    (*(pdev_cfrobj)).dbr_evt_cnt = (0 as u64);
    (*(pdev_cfrobj)).tx_evt_cnt = (0 as u64);
    (*(pdev_cfrobj)).release_cnt = (0 as u64);
    (*(pdev_cfrobj)).tx_peer_status_cfr_fail = (0 as u64);
    (*(pdev_cfrobj)).tx_evt_status_cfr_fail = (0 as u64);
    (*(pdev_cfrobj)).tx_dbr_cookie_lookup_fail = (0 as u64);
    return retv;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_start_capture(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer, mut cfr_params: *mut cfr_capture_params) -> i32 {
    let mut param: peer_cfr_params = { let mut __init: peer_cfr_params = core::mem::zeroed();
__init.request = (0 as u32);
__init };
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut retv: i32 = (0 as i32);
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_start_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = wlan_peer_get_vdev(peer);
    qdf_mem_set((((((&raw mut (param))) as *mut peer_cfr_params)) as *mut core::ffi::c_void), (((32u64)) as u32), (0 as u32));
    (param).request = (((1 as i32)) as u32);
    (param).macaddr = wlan_peer_get_macaddr(peer);
    (param).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (param).periodicity = (*(cfr_params)).period;
    (param).bandwidth = (((*(cfr_params)).bandwidth) as u32);
    (param).capture_method = (((*(cfr_params)).method) as u32);
    retv = ((wmi_unified_send_peer_cfr_capture_cmd(pdev_wmi_handle, (((&raw mut (param))) as *mut peer_cfr_params))) as i32);
    return retv;
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_periodic_peer_cfr_enable(mut pdev: *mut wlan_objmgr_pdev, mut param_value: u32) -> i32 {
    let mut pparam: pdev_params = core::mem::zeroed::<pdev_params>();
    let mut pdev_id: u32 = 0 as u32;
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    if ((pdev_id) < ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_periodic_peer_cfr_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_set((((((&raw mut (pparam))) as *mut pdev_params)) as *mut core::ffi::c_void), (((12u64)) as u32), (0 as u32));
    (pparam).param_id = (((168 as i32)) as u32);
    (pparam).param_value = param_value;
    return ((wmi_unified_pdev_param_send(pdev_wmi_handle, (((&raw mut (pparam))) as *mut pdev_params), ((pdev_id) as u8))) as i32);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_lut_entry(mut pcfr: *mut pdev_cfr, mut offset: i32) -> *mut look_up_table {
    if ((((offset) as u32)) >= ((*(pcfr)).lut_num)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid offset %d, lut_num %d\0".as_ptr()) as *const u8), ((b"get_lut_entry\0".as_ptr()) as *const u8), offset, (*(pcfr)).lut_num);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    }
    return (*((*(pcfr)).lut).wrapping_offset((offset) as isize));
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release_lut_entry(mut pdev: *mut wlan_objmgr_pdev, mut lut: *mut look_up_table) {
    (*(lut)).dbr_recv = ((0 as i32)) != 0;
    (*(lut)).tx_recv = ((0 as i32)) != 0;
    (*(lut)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(lut)).data_len = (0 as u32);
    (*(lut)).dbr_ppdu_id = (0 as u16);
    (*(lut)).tx_ppdu_id = (0 as u16);
    (*(lut)).dbr_tstamp = (0 as u64);
    (*(lut)).txrx_tstamp = (0 as u64);
    (*(lut)).tx_address1 = (0 as u32);
    (*(lut)).tx_address2 = (0 as u32);
    (*(lut)).dbr_address = (0 as u64);
    qdf_mem_zero((((((&raw mut (*(lut)).header)) as *mut csi_cfr_header)) as *mut core::ffi::c_void), (((160u64)) as u32));
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lut_ageout_timer_task(mut timer_arg: *mut core::ffi::c_void) {
    let mut i: i32 = (0 as i32);
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut lut: *mut look_up_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    let mut diff: u64 = 0 as u64;
    let mut cur_tstamp: u64 = 0 as u64;
    let mut srng_id: u8 = (0 as u8);
    pcfr = ((timer_arg) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is null\0".as_ptr()) as *const u8), ((b"lut_ageout_timer_task\0".as_ptr()) as *const u8));
        return;
    }
    pdev = (*(pcfr)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"lut_ageout_timer_task\0".as_ptr()) as *const u8));
        return;
    }
    if ((wlan_objmgr_pdev_try_get_ref(pdev, (((48 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get pdev reference\0".as_ptr()) as *const u8), ((b"lut_ageout_timer_task\0".as_ptr()) as *const u8));
        return;
    }
    cur_tstamp = ((qdf_ktime_to_ms(qdf_ktime_get())) as u64);
    qdf_spin_lock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock), ((b"lut_ageout_timer_task\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pcfr)).lut_num))) { break '__kf_loop_1; }
            lut = get_lut_entry(pcfr, i);
            if (!(!(lut).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((*(lut)).dbr_recv) as i32)) != 0) && ((!((*(lut)).tx_recv)))) {
                diff = ((cur_tstamp).wrapping_sub((*(lut)).dbr_tstamp));
                if ((diff) > ((((3000 as i32)) as u64))) {
                    target_if_dbr_buf_release(pdev, (((1 as i32)) as u8), (*(lut)).dbr_address, ((i) as u32), srng_id);
                    { let __lp = ((&raw mut (*(pcfr)).flush_timeout_dbr_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    release_lut_entry(pdev, lut);
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
    if ((*(pcfr)).lut_timer_init) != 0 {
        qdf_timer_mod((((&raw mut (*(pcfr)).lut_age_timer)) as *mut __qdf_timer_t), (3000 as i32));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_free_pending_dbr_events(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut lut: *mut look_up_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    let mut i: i32 = (0 as i32);
    let mut retval: u32 = (0 as u32);
    retval = wlan_objmgr_pdev_try_get_ref(pdev, (((48 as i32)) as u32));
    if ((retval) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get pdev reference\0".as_ptr()) as *const u8), ((b"cfr_free_pending_dbr_events\0".as_ptr()) as *const u8));
        return;
    }
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is null\0".as_ptr()) as *const u8), ((b"cfr_free_pending_dbr_events\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pcfr)).lut_num))) { break '__kf_loop_1; }
            lut = get_lut_entry(pcfr, i);
            if (!(!(lut).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((((*(lut)).dbr_recv) as i32)) != 0) && ((!((*(lut)).tx_recv))))) && ((((*(lut)).dbr_tstamp) < ((*(pcfr)).last_success_tstamp)))) {
                target_if_dbr_buf_release(pdev, (((1 as i32)) as u8), (*(lut)).dbr_address, ((i) as u32), (0 as u8));
                { let __lp = ((&raw mut (*(pcfr)).flush_dbr_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                release_lut_entry(pdev, lut);
            }
        }
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_start_lut_age_timer(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pcfr: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((*(pcfr)).lut_timer_init) != 0 {
        qdf_timer_mod((((&raw mut (*(pcfr)).lut_age_timer)) as *mut __qdf_timer_t), (3000 as i32));
    }
}

// source line 327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_stop_lut_age_timer(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pcfr: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((*(pcfr)).lut_timer_init) != 0 {
        qdf_timer_stop((((&raw mut (*(pcfr)).lut_age_timer)) as *mut __qdf_timer_t));
    }
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_enable_cfr_timer(mut pdev: *mut wlan_objmgr_pdev, mut cfr_timer: u32) -> i32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut retval: i32 = 0 as i32;
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr))) {
        return (16 as i32);
    }
    if (!((cfr_timer) != 0)) {
        retval = target_if_cfr_periodic_peer_cfr_enable(pdev, (0 as u32));
        if ((retval) == ((0 as i32))) {
            (*(pa)).cfr_timer_enable = (0 as u8);
        }
    } else {
        retval = target_if_cfr_periodic_peer_cfr_enable(pdev, (((1 as i32)) as u32));
        if ((retval) == ((0 as i32))) {
            (*(pa)).cfr_timer_enable = (((1 as i32)) as u8);
        }
    }
    return retval;
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_get_target_type(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_get_target_type\0".as_ptr()) as *const u8));
        return ((target_type) as i32);
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    return ((target_type) as i32);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_fill_header(mut hdr: *mut csi_cfr_header, mut is_wifi_2_0: bool, mut target_type: u32, mut is_rcc: bool) {
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).start_magic_num)) as *mut u32, (3735928495 as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).vendorid)) as *mut u32, (((9240048 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).pltform_type)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_len)) as *mut u32, (((136 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_data_version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).host_real_ts)) as *mut u64, ((qdf_ktime_to_ns(qdf_ktime_real_get())) as u64));
    if ((target_type) == ((((24 as i32)) as u32))) {
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *mut u8, (((8 as i32)) as u8));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((23 as i32)) as u8));
    } else {
        if ((target_type) == ((((33 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *mut u8, (((8 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((31 as i32)) as u8));
        } else {
            if ((((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32))))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *mut u8, (((9 as i32)) as u8));
            } else {
                if ((((((((((((((((((((target_type) == ((((35 as i32)) as u32)))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((38 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *mut u8, (((7 as i32)) as u8));
                } else {
                    if ((((target_type) == ((((25 as i32)) as u32)))) || (((((target_type) == ((((29 as i32)) as u32)))) && ((!(is_rcc)))))) {
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *mut u8, (((5 as i32)) as u8));
                    } else {
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *mut u8, (((3 as i32)) as u8));
                    }
                }
            }
            if ((target_type) == ((((26 as i32)) as u32))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((26 as i32)) as u8));
            } else {
                if ((target_type) == ((((29 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((28 as i32)) as u8));
                } else {
                    if ((target_type) == ((((30 as i32)) as u32))) {
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((30 as i32)) as u8));
                    } else {
                        if ((target_type) == ((((36 as i32)) as u32))) {
                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((36 as i32)) as u8));
                        } else {
                            if ((target_type) == ((((39 as i32)) as u32))) {
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((38 as i32)) as u8));
                            } else {
                                if ((target_type) == ((((32 as i32)) as u32))) {
                                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((32 as i32)) as u8));
                                } else {
                                    if ((target_type) == ((((35 as i32)) as u32))) {
                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((35 as i32)) as u8));
                                    } else {
                                        if ((target_type) == ((((27 as i32)) as u32))) {
                                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((25 as i32)) as u8));
                                        } else {
                                            if ((target_type) == ((((28 as i32)) as u32))) {
                                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((29 as i32)) as u8));
                                            } else {
                                                if ((target_type) == ((((31 as i32)) as u32))) {
                                                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((33 as i32)) as u8));
                                                } else {
                                                    if ((target_type) == ((((34 as i32)) as u32))) {
                                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((34 as i32)) as u8));
                                                    } else {
                                                        if ((target_type) == ((((37 as i32)) as u32))) {
                                                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((37 as i32)) as u8));
                                                        } else {
                                                            if ((target_type) == ((((38 as i32)) as u32))) {
                                                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((39 as i32)) as u8));
                                                            } else {
                                                                if ((target_type) == ((((40 as i32)) as u32))) {
                                                                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((40 as i32)) as u8));
                                                                } else {
                                                                    if ((target_type) == ((((42 as i32)) as u32))) {
                                                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((41 as i32)) as u8));
                                                                    } else {
                                                                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdr)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (((24 as i32)) as u8));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 462
unsafe extern "C" fn target_if_cfr_init_target(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut target: u32) -> u32 {
    let mut cfr_pdev: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut cfr_psoc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut cfr_capable: bool = false;
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev or psoc\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfr_pdev = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(cfr_pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev cfr\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfr_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if (!(!(cfr_psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc cfr\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_cfr_is_feature_disabled(pdev) {
        (*(cfr_pdev)).is_cfr_capable = (0 as u8);
        (*(cfr_psoc)).is_cfr_capable = (0 as u8);
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfr disabled\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_target\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    cfr_capable = wmi_service_enabled(wmi_handle, (((174 as i32)) as u32));
    (*(cfr_pdev)).is_cfr_capable = ((cfr_capable) as u8);
    (*(cfr_psoc)).is_cfr_capable = ((cfr_capable) as u8);
    if (!(cfr_capable)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW doesn't support CFR\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_target\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    (*(cfr_psoc)).is_cfr_pdev_id_soc = ((wmi_service_enabled(wmi_handle, (((291 as i32)) as u32))) as u8);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"is_cfr_pdev_id_soc %d\0".as_ptr()) as *const u8), (((*(cfr_psoc)).is_cfr_pdev_id_soc) as i32));
    status = cfr_enh_init_pdev(psoc, pdev);
    if ((target) == ((((27 as i32)) as u32))) {
        (*(cfr_pdev)).chip_type = (((25 as i32)) as u8);
    } else {
        if ((target) == ((((28 as i32)) as u32))) {
            (*(cfr_pdev)).chip_type = (((29 as i32)) as u8);
        } else {
            if ((target) == ((((31 as i32)) as u32))) {
                (*(cfr_pdev)).chip_type = (((33 as i32)) as u8);
            } else {
                if ((target) == ((((34 as i32)) as u32))) {
                    (*(cfr_pdev)).chip_type = (((34 as i32)) as u8);
                } else {
                    if ((target) == ((((37 as i32)) as u32))) {
                        (*(cfr_pdev)).chip_type = (((37 as i32)) as u8);
                    } else {
                        if ((target) == ((((38 as i32)) as u32))) {
                            (*(cfr_pdev)).chip_type = (((39 as i32)) as u8);
                        } else {
                            if ((target) == ((((40 as i32)) as u32))) {
                                (*(cfr_pdev)).chip_type = (((40 as i32)) as u8);
                            } else {
                                if ((target) == ((((42 as i32)) as u32))) {
                                    (*(cfr_pdev)).chip_type = (((41 as i32)) as u8);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return status;
}

// source line 540
unsafe extern "C" fn target_if_cfr_deinit_target(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev or psoc\0".as_ptr()) as *const u8), ((b"target_if_cfr_deinit_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev cfr\0".as_ptr()) as *const u8), ((b"target_if_cfr_deinit_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(pcfr)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfr disabled or FW not support\0".as_ptr()) as *const u8), ((b"target_if_cfr_deinit_target\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return cfr_enh_deinit_pdev(psoc, pdev);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_init_pdev(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut target_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    target_type = ((target_if_cfr_get_target_type(psoc)) as u32);
    if ((((((((((((((((target_type) == ((((27 as i32)) as u32)))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((38 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
        status = target_if_cfr_init_target(psoc, pdev, target_type);
    } else {
        if ((target_type) == ((((19 as i32)) as u32))) {
            status = cfr_adrastea_init_pdev(psoc, pdev);
        } else {
            qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unsupported chip\0".as_ptr()) as *const u8), ((b"target_if_cfr_init_pdev\0".as_ptr()) as *const u8));
            status = (0 as u32);
        }
    }
    return status;
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_deinit_pdev(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut target_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    target_type = ((target_if_cfr_get_target_type(psoc)) as u32);
    if ((((((((((((((((target_type) == ((((27 as i32)) as u32)))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((38 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
        status = target_if_cfr_deinit_target(psoc, pdev);
    } else {
        if ((target_type) == ((((19 as i32)) as u32))) {
            status = cfr_adrastea_deinit_pdev(psoc, pdev);
        } else {
            qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unsupported chip\0".as_ptr()) as *const u8), ((b"target_if_cfr_deinit_pdev\0".as_ptr()) as *const u8));
            status = (0 as u32);
        }
    }
    return status;
}

// source line 797
unsafe extern "C" fn target_if_cfr_get_pdev_id(mut pdev: *mut wlan_objmgr_pdev) -> u8 {
    return wlan_objmgr_pdev_get_pdev_id(pdev);
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_config_rcc(mut pdev: *mut wlan_objmgr_pdev, mut rcc_info: *mut cfr_rcc_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cfr_config_rcc\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(rcc_info)).pdev_id = target_if_cfr_get_pdev_id(pdev);
    (*(rcc_info)).num_grp_tlvs = count_set_bits((((((((&raw mut (*(rcc_info)).modified_in_curr_session)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64));
    status = wmi_unified_send_cfr_rcc_cmd(pdev_wmi_handle, rcc_info);
    return status;
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_default_ta_ra_config(mut rcc_info: *mut cfr_rcc_param, mut allvalid: bool, mut reset_cfg: u16) {
    let mut curr_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    let mut grp_id: i32 = 0 as i32;
    let mut bitmap: u64 = ((reset_cfg) as u64);
    let mut def_mac: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init };
    let mut null_mac: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init };
    {
        grp_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = grp_id; let __nv = (__old).wrapping_add(1); grp_id = __nv; __old }; }
            if !(((grp_id) < ((16 as i32)))) { break '__kf_loop_1; }
            if __qdf_test_bit(((grp_id) as u32), (((&raw mut (bitmap))) as *mut u64)) {
                curr_cfg = (((((((&raw mut (*(rcc_info)).curr)) as *mut ta_ra_cfr_cfg)).wrapping_offset((grp_id) as isize))) as *mut ta_ra_cfr_cfg);
                qdf_mem_copy((((((&raw mut (*(curr_cfg)).tx_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (null_mac))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(curr_cfg)).tx_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (def_mac))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(curr_cfg)).rx_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (null_mac))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(curr_cfg)).rx_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (def_mac))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                ta_ra_cfr_cfg::__bf_set_bw(((curr_cfg) as *mut ta_ra_cfr_cfg), (((15 as i32)) as u16));
                ta_ra_cfr_cfg::__bf_set_nss(((curr_cfg) as *mut ta_ra_cfr_cfg), (((255 as i32)) as u16));
                core::ptr::write_unaligned(((&raw mut (*(curr_cfg)).mgmt_subtype_filter)) as *mut u16, (0 as u16));
                core::ptr::write_unaligned(((&raw mut (*(curr_cfg)).ctrl_subtype_filter)) as *mut u16, (0 as u16));
                core::ptr::write_unaligned(((&raw mut (*(curr_cfg)).data_subtype_filter)) as *mut u16, (0 as u16));
                if (!(allvalid)) {
                    ta_ra_cfr_cfg::__bf_set_valid_ta(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ta_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ra(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ra_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_bw_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_nss_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_mgmt_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ctrl_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_data_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (0 as u16));
                } else {
                    ta_ra_cfr_cfg::__bf_set_valid_ta(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ta_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ra(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ra_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_bw_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_nss_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_mgmt_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_ctrl_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                    ta_ra_cfr_cfg::__bf_set_valid_data_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
                }
            }
        }
    }
}

// source line 878
unsafe extern "C" fn target_if_enh_cfr_add_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    ((*(tx_ops)).cfr_tx_ops).cfr_subscribe_ppdu_desc = Some(target_if_cfr_subscribe_ppdu_desc);
}

// source line 888
unsafe extern "C" fn target_if_enh_cfr_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    ((*(tx_ops)).cfr_tx_ops).cfr_config_rcc = Some(target_if_cfr_config_rcc);
    ((*(tx_ops)).cfr_tx_ops).cfr_start_lut_timer = Some(target_if_cfr_start_lut_age_timer);
    ((*(tx_ops)).cfr_tx_ops).cfr_stop_lut_timer = Some(target_if_cfr_stop_lut_age_timer);
    ((*(tx_ops)).cfr_tx_ops).cfr_default_ta_ra_cfg = Some(target_if_cfr_default_ta_ra_config);
    ((*(tx_ops)).cfr_tx_ops).cfr_dump_lut_enh = Some(target_if_cfr_dump_lut_enh);
    ((*(tx_ops)).cfr_tx_ops).cfr_rx_tlv_process = Some(target_if_cfr_rx_tlv_process);
    ((*(tx_ops)).cfr_tx_ops).cfr_update_global_cfg = Some(target_if_cfr_update_global_cfg);
    target_if_enh_cfr_add_ops(tx_ops);
}

// source line 912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    ((*(tx_ops)).cfr_tx_ops).cfr_init_pdev = Some(target_if_cfr_init_pdev);
    ((*(tx_ops)).cfr_tx_ops).cfr_deinit_pdev = Some(target_if_cfr_deinit_pdev);
    ((*(tx_ops)).cfr_tx_ops).cfr_enable_cfr_timer = Some(target_if_cfr_enable_cfr_timer);
    ((*(tx_ops)).cfr_tx_ops).cfr_start_capture = Some(target_if_cfr_start_capture);
    ((*(tx_ops)).cfr_tx_ops).cfr_stop_capture = Some(target_if_cfr_stop_capture);
    target_if_enh_cfr_tx_ops(tx_ops);
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_set_cfr_support(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_set_cfr_support\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(rx_ops)).cfr_rx_ops).cfr_support_set).is_some() {
        ((((*(rx_ops)).cfr_rx_ops).cfr_support_set).unwrap_unchecked())(psoc, ((value) as u32));
    }
}

// source line 942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_set_capture_count_support(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_set_capture_count_support\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(rx_ops)).cfr_rx_ops).cfr_capture_count_support_set).is_some() {
        return ((((*(rx_ops)).cfr_rx_ops).cfr_capture_count_support_set).unwrap_unchecked())(psoc, ((value) as u32));
    }
    return (((4 as i32)) as u32);
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_set_mo_marking_support(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_set_mo_marking_support\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(rx_ops)).cfr_rx_ops).cfr_mo_marking_support_set).is_some() {
        return ((((*(rx_ops)).cfr_rx_ops).cfr_mo_marking_support_set).unwrap_unchecked())(psoc, ((value) as u32));
    }
    return (((4 as i32)) as u32);
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_set_aoa_for_rcc_support(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) -> u32 {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_set_aoa_for_rcc_support\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(rx_ops)).cfr_rx_ops).cfr_aoa_for_rcc_support_set).is_some() {
        return ((((*(rx_ops)).cfr_rx_ops).cfr_aoa_for_rcc_support_set).unwrap_unchecked())(psoc, ((value) as u32));
    }
    return (((4 as i32)) as u32);
}

// source line 998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_info_send(mut pdev: *mut wlan_objmgr_pdev, mut head: *mut core::ffi::c_void, mut hlen: u64, mut data: *mut core::ffi::c_void, mut dlen: u64, mut tail: *mut core::ffi::c_void, mut tlen: u64) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_info_send\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(rx_ops)).cfr_rx_ops).cfr_info_send).is_some() {
        ((((*(rx_ops)).cfr_rx_ops).cfr_info_send).unwrap_unchecked())(pdev, head, hlen, data, dlen, tail, tlen);
    }
}

