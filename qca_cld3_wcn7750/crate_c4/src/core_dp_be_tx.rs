// ===========================================================================
// LAYER 1: Module Core Logic — dp_be_tx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be_tx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 184
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_desc_invalidate(mut tx_comp_hal_desc: *mut core::ffi::c_void, mut r_tx_desc: *mut *mut dp_tx_desc_s, mut hw_cc_done: bool) -> u32 {
    return (0 as u32);
}

// source line 192
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_desc_validate(mut r_tx_desc: *mut *mut dp_tx_desc_s, mut tx_desc_va: u64) -> u32 {
    return (0 as u32);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_get_params_from_hal_desc_be(mut soc: *mut dp_soc, mut tx_comp_hal_desc: *mut core::ffi::c_void, mut r_tx_desc: *mut *mut dp_tx_desc_s) -> u32 {
    let mut tx_desc_id: u32 = 0 as u32;
    let mut tx_desc_va: u64 = (0 as u64);
    let mut status: u32 = 0 as u32;
    let mut hw_cc_done: bool = (hal_tx_comp_get_cookie_convert_done(tx_comp_hal_desc)) != 0;
    tx_desc_va = hal_tx_comp_get_desc_va(tx_comp_hal_desc);
    status = dp_tx_comp_desc_validate(r_tx_desc, tx_desc_va);
    if (((0 as u32)) != (status)) {
        return status;
    }
    if core::hint::likely(hw_cc_done) {
        (*(r_tx_desc)) = ((tx_desc_va) as *mut dp_tx_desc_s);
    } else {
        tx_desc_id = hal_tx_comp_get_desc_id(tx_comp_hal_desc);
        (*(r_tx_desc)) = ((dp_cc_desc_find(soc, tx_desc_id)) as *mut dp_tx_desc_s);
    }
    status = dp_tx_comp_desc_invalidate(tx_comp_hal_desc, r_tx_desc, hw_cc_done);
    if !((*(r_tx_desc))).is_null() {
        (*((*(r_tx_desc)))).peer_id = dp_tx_comp_get_peer_id_be(soc, tx_comp_hal_desc);
    }
    return status;
}

// source line 296
#[inline(always)]
unsafe extern "C" fn dp_tx_process_mec_notify_be(mut soc: *mut dp_soc, mut status: *mut u8) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut htt_desc: *mut u32 = ((status) as *mut u32);
    __dp_assert_always_internal((dp_soc::__bf_get_mec_fw_offload(((soc) as *const dp_soc))) != 0);
    vdev_id = (((((*(htt_desc).wrapping_offset(((4 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    if core::hint::unlikely(((((vdev_id) as i32)) >= ((6 as i32)))) {
        return;
    }
    vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((3 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    dp_tx_mec_handler(vdev, status);
    dp_vdev_unref_delete(soc, vdev, (((3 as i32)) as u32));
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_process_htt_completion_be(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut status: *mut u8, mut ring_id: u8) {
    let mut tx_status: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut ts: hal_tx_completion_status = core::mem::zeroed::<hal_tx_completion_status>();
    let mut htt_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tid_stats: *mut cdp_tid_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
    let mut htt_handle: *mut htt_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    let mut vdev_id: u8 = 0 as u8;
    let mut eapol_type: u8 = 0 as u8;
    let mut peer_id: u16 = 0 as u16;
    let mut xmit_type: u8 = 0 as u8;
    let mut pairwise: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut tid: u8 = 0 as u8;
    let mut transmit_cnt_valid: u8 = 0 as u8;
    let mut reinject_reason: u8 = 0 as u8;
    '__lbl_release_tx_desc: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        ts = { let mut __init: hal_tx_completion_status = core::mem::zeroed();
__init.reserved_va1 = (0 as u32);
__init };
        htt_desc = ((status) as *mut u32);
        txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        tid_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
        tx_status = (((((((*(htt_desc).wrapping_offset(((0 as i32)) as isize))) & ((((122880 as i32)) as u32)))) >> (((13 as i32)) as u32))) as u8);
        htt_handle = (*(soc)).htt_handle;
        htt_wbm_event_record((*(htt_handle)).htt_logger_handle, tx_status, status);
        dp_update_fw_rsn_cnt(soc, ring_id, tx_status);
        if ((((tx_status) as i32)) == ((5 as i32))) {
            dp_tx_process_mec_notify_be(soc, status);
            return;
        }
        if core::hint::unlikely((!(((*(tx_desc)).flags) != 0))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Descriptor freed in vdev_detach %d\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        if core::hint::unlikely((((((*(tx_desc)).vdev_id) as i32)) == ((255 as i32)))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_release_tx_desc;
        }
        pdev = (*(tx_desc)).pdev;
        if core::hint::unlikely((!(!(pdev).is_null()))) {
            qdf_trace_msg((((135 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: The pdev in TX desc is NULL, dropped.\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8));
            qdf_trace_msg((((135 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: tx_status: %u\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8), ((tx_status) as i32));
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_release_tx_desc;
        }
        if core::hint::unlikely((*((*(tx_desc)).pdev)).is_pdev_down) {
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pdev in down state %d\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_release_tx_desc;
        }
        vdev_id = (*(tx_desc)).vdev_id;
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((3 as i32)) as u32));
        if core::hint::unlikely((!(!(vdev).is_null()))) {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unable to get vdev ref  %d\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_release_tx_desc;
        }
        if ((((((*(htt_desc).wrapping_offset(((3 as i32)) as isize))) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0 {
            hal_tx_completion_status::__bf_set_peer_id((((&raw mut (ts))) as *mut hal_tx_completion_status), (((*(htt_desc).wrapping_offset(((3 as i32)) as isize))) & ((((65535 as i32)) as u32))));
            hal_tx_completion_status::__bf_set_tid((((&raw mut (ts))) as *mut hal_tx_completion_status), (((((*(htt_desc).wrapping_offset(((3 as i32)) as isize))) & ((((2031616 as i32)) as u32)))) >> (((16 as i32)) as u32)));
        } else {
            hal_tx_completion_status::__bf_set_peer_id((((&raw mut (ts))) as *mut hal_tx_completion_status), (((65535 as i32)) as u32));
            hal_tx_completion_status::__bf_set_tid((((&raw mut (ts))) as *mut hal_tx_completion_status), (((31 as i32)) as u32));
        }
        if core::hint::likely((((((7 as i32)) as u32)) != ((*(vdev)).opmode))) {
            txrx_peer = dp_txrx_peer_get_ref_by_id(soc, ((hal_tx_completion_status::__bf_get_peer_id((((&raw mut (ts))) as *const hal_tx_completion_status))) as u16), (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((3 as i32)) as u32));
            if core::hint::likely(!(txrx_peer).is_null()) {
                if core::hint::unlikely(qdf_nbuf_is_ipv4_eapol_pkt((*(tx_desc)).nbuf)) {
                    eapol_type = ((qdf_nbuf_get_eapol_subtype((*(tx_desc)).nbuf)) as u8);
                    pairwise = ((if ((((((eapol_type) as i32)) == ((60 as i32)))) || (((((eapol_type) as i32)) == ((61 as i32))))) { (0 as i32) } else { (1 as i32) })) != 0;
                    dp_tx_update_eapol_comp_status_stats(soc, vdev, (*(tx_desc)).nbuf, txrx_peer, (0 as u8), tx_status, pairwise);
                }
                dp_txrx_peer_unref_delete(txrx_ref_handle, (((3 as i32)) as u32));
            }
        }
        let __kf_sw_s_1: usize = match ((((tx_status) as i32)) as i128) {
            1 => 0,
            0 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            6 => 5,
            _ => 6,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 0 {
                if ((((*(tx_desc)).flags) & ((((2097152 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: opt_dp_ctrl: pkt dropped in fw, unvote clk\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8));
                    ipa_opt_dpath_disable_clk_req((((*(soc)).ctrl_psoc) as *mut core::ffi::c_void));
                }
            }
            if __kf_sw_s_1 <= 2 {
                {
                    transmit_cnt_valid = (0 as u8);
                    hal_tx_completion_status::__bf_set_release_src((((&raw mut (ts))) as *mut hal_tx_completion_status), (((3 as i32)) as u32));
                    hal_tx_completion_status::__bf_set_ppdu_id((((&raw mut (ts))) as *mut hal_tx_completion_status), (((*(htt_desc).wrapping_offset(((2 as i32)) as isize))) & ((((16777215 as i32)) as u32))));
                    hal_tx_completion_status::__bf_set_ack_frame_rssi((((&raw mut (ts))) as *mut hal_tx_completion_status), (((((*(htt_desc).wrapping_offset(((2 as i32)) as isize))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)));
                    transmit_cnt_valid = (((((((*(htt_desc).wrapping_offset(((3 as i32)) as isize))) & ((((268435456 as i32)) as u32)))) >> (((28 as i32)) as u32))) as u8);
                    if (transmit_cnt_valid) != 0 {
                        hal_tx_completion_status::__bf_set_transmit_cnt((((&raw mut (ts))) as *mut hal_tx_completion_status), (((((*(htt_desc).wrapping_offset(((1 as i32)) as isize))) & ((((4064 as i32)) as u32)))) >> (((5 as i32)) as u32)));
                    }
                    (ts).tsf = (*(htt_desc).wrapping_offset(((4 as i32)) as isize));
                    hal_tx_completion_status::__bf_set_first_msdu((((&raw mut (ts))) as *mut hal_tx_completion_status), (((1 as i32)) as u32));
                    hal_tx_completion_status::__bf_set_last_msdu((((&raw mut (ts))) as *mut hal_tx_completion_status), (((1 as i32)) as u32));
                    match ((((tx_status) as i32)) as i128) {
                        0 => '__kf_sw_2: {
                            hal_tx_completion_status::__bf_set_status((((&raw mut (ts))) as *mut hal_tx_completion_status), (0 as u32));
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            hal_tx_completion_status::__bf_set_status((((&raw mut (ts))) as *mut hal_tx_completion_status), (((1 as i32)) as u32));
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            hal_tx_completion_status::__bf_set_status((((&raw mut (ts))) as *mut hal_tx_completion_status), (((2 as i32)) as u32));
                            break '__kf_sw_2;
                        },
                        _ => {}
                    }
                    tid = ((hal_tx_completion_status::__bf_get_tid((((&raw mut (ts))) as *const hal_tx_completion_status))) as u8);
                    if core::hint::unlikely(((((tid) as i32)) >= ((9 as i32)))) {
                        tid = (((8 as i32)) as u8);
                    }
                    tid_stats = (((((((((((&raw mut (((*(pdev)).stats).tid_stats).tid_tx_stats)) as *mut [cdp_tid_tx_stats; 9])).wrapping_offset((ring_id) as isize))) as *mut cdp_tid_tx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_tx_stats);
                    if ((core::hint::unlikely((*(pdev)).delay_stats_flag)) || (core::hint::unlikely((dp_is_vdev_tx_delay_stats_enabled(vdev)) != 0))) {
                        dp_tx_compute_delay(vdev, tx_desc, tid, ring_id);
                    }
                    if ((((tx_status) as i32)) < ((7 as i32))) {
                        { let __lp = ((((((&raw mut (*(tid_stats)).htt_status_cnt)) as *mut u64)).wrapping_offset((tx_status) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    peer_id = dp_tx_comp_adjust_peer_id_be(soc, ((hal_tx_completion_status::__bf_get_peer_id((((&raw mut (ts))) as *const hal_tx_completion_status))) as u16));
                    txrx_peer = dp_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((3 as i32)) as u32));
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        dp_tx_update_peer_basic_stats(txrx_peer, ((qdf_nbuf_len((*(tx_desc)).nbuf)) as u32), tx_status, (dp_pdev::__bf_get_enhanced_stats_en(((pdev) as *const dp_pdev))) != 0);
                    }
                    dp_tx_comp_process_tx_status_n_desc_wrapper(soc, vdev, tx_desc, (((&raw mut (ts))) as *mut hal_tx_completion_status), txrx_peer, ring_id);
                    if ((((*(tx_desc)).flags) & ((((64 as i32)) as u32)))) != 0 {
                        dp_tx_comp_free_buf(soc, tx_desc, ((0 as i32)) != 0);
                    }
                    dp_tx_desc_release(soc, tx_desc, (*(tx_desc)).pool_id);
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        dp_txrx_peer_unref_delete(txrx_ref_handle, (((3 as i32)) as u32));
                    }
                    break '__kf_sw_1;
                }
            }
            if __kf_sw_s_1 <= 3 {
                {
                    reinject_reason = (((((*(htt_desc).wrapping_offset(((1 as i32)) as isize))) & ((((15 as i32)) as u32)))) as u8);
                    dp_tx_reinject_handler(soc, vdev, tx_desc, status, reinject_reason);
                    break '__kf_sw_1;
                }
            }
            if __kf_sw_s_1 <= 4 {
                {
                    dp_tx_inspect_handler(soc, vdev, tx_desc, status);
                    break '__kf_sw_1;
                }
            }
            if __kf_sw_s_1 <= 5 {
                {
                    xmit_type = qdf_nbuf_get_vdev_xmit_type((*(tx_desc)).nbuf);
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).fail_per_pkt_vdev_id_check)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_release_tx_desc;
                }
            }
            if __kf_sw_s_1 <= 6 {
                qdf_trace_msg((((135 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HTT tx_status %d\n\0".as_ptr()) as *const u8), ((b"dp_tx_process_htt_completion_be\0".as_ptr()) as *const u8), ((tx_status) as i32));
                break '__lbl_release_tx_desc;
            }
        }
        dp_vdev_unref_delete(soc, vdev, (((3 as i32)) as u32));
        return;
    } // label: release_tx_desc
    dp_tx_comp_free_buf(soc, tx_desc, ((0 as i32)) != 0);
    dp_tx_desc_release(soc, tx_desc, (*(tx_desc)).pool_id);
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((3 as i32)) as u32));
    }
}

// source line 573
#[inline(always)]
unsafe extern "C" fn dp_tx_get_rbm_id_be(mut soc: *mut dp_soc, mut tcl_index: u8) -> u8 {
    let mut rbm: u8 = ((wlan_cfg_get_rbm_id_for_index((*(soc)).wlan_cfg_ctx, ((tcl_index) as i32))) as u8);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"tcl_id %u rbm %u\0".as_ptr()) as *const u8), ((tcl_index) as i32), ((rbm) as i32));
    return rbm;
}

// source line 600
unsafe extern "C" fn dp_tx_set_min_rates_for_critical_frames(mut soc: *mut dp_soc, mut hal_tx_desc: *mut u32, mut nbuf: *mut sk_buff) {
    if (__anon_rec_099dc4e4abc5::__bf_get_is_critical((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).flags).bits)) as *const __anon_rec_099dc4e4abc5))) != 0 {
        hal_tx_desc_set_flow_override_enable(((hal_tx_desc) as *mut core::ffi::c_void), (((1 as i32)) as u8));
        hal_tx_desc_set_flow_override(((hal_tx_desc) as *mut core::ffi::c_void), (0 as u8));
        hal_tx_desc_set_who_classify_info_sel(((hal_tx_desc) as *mut core::ffi::c_void), (((1 as i32)) as u8));
        hal_tx_desc_set_tx_notify_frame(((hal_tx_desc) as *mut core::ffi::c_void), (((3 as i32)) as u8));
    }
}

// source line 656
#[inline(always)]
unsafe extern "C" fn dp_tx_set_particular_tx_queue(mut soc: *mut dp_soc, mut hal_tx_desc: *mut u32, mut nbuf: *mut sk_buff) {
}

// source line 1140
#[inline(always)]
unsafe extern "C" fn dp_tx_vdev_id_set_hal_tx_desc(mut hal_tx_desc_cached: *mut u32, mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s) {
    hal_tx_desc_set_vdev_id(((hal_tx_desc_cached) as *mut core::ffi::c_void), (*(vdev)).vdev_id);
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_mlo_mcast_handler_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) {
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_mlo_is_mcast_primary_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1261
#[inline(always)]
unsafe extern "C" fn dp_sawf_config_be(mut soc: *mut dp_soc, mut hal_tx_desc_cached: *mut u32, mut fw_metadata: *mut u16, mut tx_desc: *mut dp_tx_desc_s, mut msdu_info: *mut dp_tx_msdu_info_s) -> u8 {
    return (((31 as i32)) as u8);
}

// source line 1284
#[inline(always)]
unsafe extern "C" fn dp_sawf_tx_enqueue_fail_peer_stats(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s) -> u32 {
    return (0 as u32);
}

// source line 1644
#[inline(always)]
unsafe extern "C" fn dp_get_peer_from_tx_exc_meta(mut soc: *mut dp_soc, mut hal_tx_desc_cached: *mut u32, mut tx_exc_metadata: *mut cdp_tx_exception_metadata, mut ast_idx: *mut u16, mut ast_hash: *mut u16) {
}

// source line 1652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_hw_enqueue_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut fw_metadata: u16, mut tx_exc_metadata: *mut cdp_tx_exception_metadata, mut msdu_info: *mut dp_tx_msdu_info_s) -> u32 {
    let mut hal_tx_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hal_tx_desc_cached: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut coalesce: i32 = 0 as i32;
    let mut tx_q: *mut dp_tx_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_queue);
    let mut ring_id: u8 = 0 as u8;
    let mut tid: u8 = 0 as u8;
    let mut be_vdev: *mut dp_vdev_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev_be);
    let mut cached_desc: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut bm_id: u8 = 0 as u8;
    let mut hal_ring_hdl: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut status: u32 = 0 as u32;
    let mut num_desc_bytes: u8 = 0 as u8;
    let mut ast_idx: u16 = 0 as u16;
    let mut ast_hash: u16 = 0 as u16;
    let mut hp: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_ring_access_fail: {
        coalesce = (0 as i32);
        tx_q = (((&raw mut (*(msdu_info)).tx_queue)) as *mut dp_tx_queue);
        ring_id = (*(tx_q)).ring_id;
        cached_desc = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        bm_id = dp_tx_get_rbm_id_be(soc, ring_id);
        hal_ring_hdl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
        status = (((1 as i32)) as u32);
        num_desc_bytes = (((32 as i32)) as u8);
        ast_idx = (*(vdev)).bss_ast_idx;
        ast_hash = (*(vdev)).bss_ast_hash;
        be_vdev = dp_get_be_vdev_from_dp_vdev(vdev);
        if (!(dp_tx_is_desc_id_valid(soc, (*(tx_desc)).id))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tx desc id:%d\0".as_ptr()) as *const u8), ((b"dp_tx_hw_enqueue_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((1 as i32)) as u32);
        }
        if core::hint::unlikely(!(tx_exc_metadata).is_null()) {
            if __dp_assert_always_internal((((((((*(tx_exc_metadata)).tx_encap_type) as i32)) == ((6 as i32)))) || ((((((*(tx_exc_metadata)).tx_encap_type) as u32)) == ((*(vdev)).tx_encap_type))))) {
                return (((4 as i32)) as u32);
            }
            if (((((*(tx_exc_metadata)).tx_encap_type) as i32)) == ((0 as i32))) {
                if __dp_assert_always_internal((((((*(tx_exc_metadata)).sec_type) == ((((12 as i32)) as u32)))) || ((((*(tx_exc_metadata)).sec_type) == ((*(vdev)).sec_type))))) {
                    return (((4 as i32)) as u32);
                }
            }
            dp_get_peer_from_tx_exc_meta(soc, (((((((&raw mut (cached_desc))) as *mut u8)) as *mut core::ffi::c_void)) as *mut u32), tx_exc_metadata, (((&raw mut (ast_idx))) as *mut u16), (((&raw mut (ast_hash))) as *mut u16));
        }
        hal_tx_desc_cached = (((((((&raw mut (cached_desc))) as *mut u8)) as *mut core::ffi::c_void)) as *mut u32);
        if dp_sawf_tag_valid_get((*(tx_desc)).nbuf) {
            dp_sawf_config_be(soc, hal_tx_desc_cached, (((&raw mut (fw_metadata))) as *mut u16), tx_desc, msdu_info);
        }
        hal_tx_desc_set_buf_addr_be((*(soc)).hal_soc, ((hal_tx_desc_cached) as *mut core::ffi::c_void), (*(tx_desc)).dma_addr, bm_id, (*(tx_desc)).id, (((((*(tx_desc)).flags) & ((((1 as i32)) as u32)))) as u8));
        hal_tx_desc_set_lmac_id_be((*(soc)).hal_soc, ((hal_tx_desc_cached) as *mut core::ffi::c_void), (*(vdev)).lmac_id);
        if core::hint::unlikely((__anon_rec_a0a318d712e1::__bf_get_peer_search_idx_valid((((&raw mut ((((*((((((&raw mut (*((*(tx_desc)).nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m)) as *const __anon_rec_a0a318d712e1))) != 0) {
            hal_tx_desc_set_search_index_be((*(soc)).hal_soc, ((hal_tx_desc_cached) as *mut core::ffi::c_void), (((((((*((((((&raw mut (*((*(tx_desc)).nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m).peer_search_idx_value) as u32));
        } else {
            hal_tx_desc_set_search_index_be((*(soc)).hal_soc, ((hal_tx_desc_cached) as *mut core::ffi::c_void), ((ast_idx) as u32));
        }
        hal_tx_desc_set_cache_set_num((*(soc)).hal_soc, ((hal_tx_desc_cached) as *mut core::ffi::c_void), ((((((ast_hash) as i32)) & ((15 as i32)))) as u8));
        hal_tx_desc_set_fw_metadata(((hal_tx_desc_cached) as *mut core::ffi::c_void), fw_metadata);
        hal_tx_desc_set_buf_length(((hal_tx_desc_cached) as *mut core::ffi::c_void), (*(tx_desc)).length);
        hal_tx_desc_set_buf_offset(((hal_tx_desc_cached) as *mut core::ffi::c_void), (*(tx_desc)).pkt_offset);
        if ((((*(tx_desc)).flags) & ((((2 as i32)) as u32)))) != 0 {
            hal_tx_desc_set_to_fw(((hal_tx_desc_cached) as *mut core::ffi::c_void), (((1 as i32)) as u8));
        }
        if (((((*(vdev)).opmode) != ((((7 as i32)) as u32)))) && (((((qdf_nbuf_get_tx_cksum((*(tx_desc)).nbuf)) == ((((2 as i32)) as u32)))) || ((((qdf_nbuf_is_tso((*(tx_desc)).nbuf)) as i32)) != 0)))) {
            hal_tx_desc_set_l3_checksum_en(((hal_tx_desc_cached) as *mut core::ffi::c_void), (((1 as i32)) as u8));
            hal_tx_desc_set_l4_checksum_en(((hal_tx_desc_cached) as *mut core::ffi::c_void), (((1 as i32)) as u8));
        }
        hal_tx_desc_set_bank_id(((hal_tx_desc_cached) as *mut core::ffi::c_void), (*(vdev)).bank_id);
        dp_tx_vdev_id_set_hal_tx_desc(hal_tx_desc_cached, vdev, msdu_info);
        tid = (*(msdu_info)).tid;
        if ((((tid) as i32)) != ((31 as i32))) {
            hal_tx_desc_set_hlos_tid(((hal_tx_desc_cached) as *mut core::ffi::c_void), tid);
        }
        dp_tx_set_min_rates_for_critical_frames(soc, hal_tx_desc_cached, (*(tx_desc)).nbuf);
        dp_tx_set_particular_tx_queue(soc, hal_tx_desc_cached, (*(tx_desc)).nbuf);
        dp_tx_desc_set_ktimestamp(vdev, tx_desc);
        hal_ring_hdl = dp_tx_get_hal_ring_hdl(soc, ring_id);
        if core::hint::unlikely((dp_tx_hal_ring_access_start(soc, hal_ring_hdl)) != 0) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HAL RING Access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_tx_hw_enqueue_be\0".as_ptr()) as *const u8), hal_ring_hdl);
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset((ring_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).dropped).enqueue_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_sawf_tx_enqueue_fail_peer_stats(soc, tx_desc);
            return status;
        }
        hal_tx_desc = hal_srng_src_get_next((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        if core::hint::unlikely((!(!(hal_tx_desc).is_null()))) {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"TCL ring full ring_id:%d\0".as_ptr()) as *const u8), ((ring_id) as i32));
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset((ring_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).dropped).enqueue_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_sawf_tx_enqueue_fail_peer_stats(soc, tx_desc);
            break '__lbl_ring_access_fail;
        }
        { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
        dp_vdev_peer_stats_update_protocol_cnt_tx(vdev, (*(tx_desc)).nbuf);
        hal_tx_desc_sync(((hal_tx_desc_cached) as *mut core::ffi::c_void), hal_tx_desc, num_desc_bytes);
        dp_tx_update_proto_stats(vdev, (*(tx_desc)).nbuf, ring_id, (((2 as i32)) as u8));
        coalesce = dp_tx_attempt_coalescing(soc, vdev, tx_desc, tid, msdu_info, ring_id);
        if core::hint::unlikely(dp_tx_pkt_tracepoints_enabled()) {
            hp = hal_srng_src_get_hp(hal_ring_hdl);
            qdf_trace_dp_tx_enqueue((*(tx_desc)).nbuf, hp, ring_id, coalesce);
        }
        {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).processed).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).processed).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((dp_tx_get_pkt_len(tx_desc)) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((((((&raw mut (((*(soc)).stats).tx).tcl_enq)) as *mut u32)).wrapping_offset((ring_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        dp_tx_update_stats(soc, tx_desc, ring_id);
        status = (0 as u32);
        dp_tx_hw_desc_update_evt(((hal_tx_desc_cached) as *mut u8), hal_ring_hdl, soc, ring_id);
    } // label: ring_access_fail
    dp_tx_ring_access_end_wrapper(soc, hal_ring_hdl, coalesce);
    return status;
    0 as u32
}

// source line 1872
#[inline(always)]
unsafe extern "C" fn dp_tx_init_ipa_bank_profile(mut be_soc: *mut dp_soc_be) {
}

// source line 1877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_init_bank_profiles(mut be_soc: *mut dp_soc_be) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut num_tcl_banks: i32 = 0 as i32;
    num_tcl_banks = ((hal_tx_get_num_tcl_banks(((*(be_soc)).soc).hal_soc)) as i32);
    __dp_assert_always_internal((num_tcl_banks) != 0);
    (*(be_soc)).num_bank_profiles = ((num_tcl_banks) as u8);
    (*(be_soc)).bank_profiles = ((__qdf_mem_malloc(((((num_tcl_banks) as u64)).wrapping_mul((12u64))), ((b"dp_tx_init_bank_profiles\0".as_ptr()) as *const u8), (((1887 as i32)) as u32))) as *mut dp_tx_bank_profile);
    if (!(!((*(be_soc)).bank_profiles).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate memory for DP TX Profiles!\0".as_ptr()) as *const u8), ((b"dp_tx_init_bank_profiles\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    qdf_mutex_create((((&raw mut (*(be_soc)).tx_bank_lock)) as *mut qdf_lock_s), ((b"dp_tx_init_bank_profiles\0".as_ptr()) as *const u8), (1893 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_tcl_banks))) { break '__kf_loop_1; }
            ((*((*(be_soc)).bank_profiles).wrapping_offset((i) as isize))).is_configured = (0 as u8);
            qdf_atomic_init((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((i) as isize))).ref_count)) as *mut atomic_t));
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: initialized %u bank profiles\0".as_ptr()) as *const u8), ((b"dp_tx_init_bank_profiles\0".as_ptr()) as *const u8), (((*(be_soc)).num_bank_profiles) as i32));
    dp_tx_init_ipa_bank_profile(be_soc);
    return (0 as u32);
}

// source line 1906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_deinit_bank_profiles(mut be_soc: *mut dp_soc_be) {
    __qdf_mem_free((((*(be_soc)).bank_profiles) as *mut core::ffi::c_void));
    qdf_mutex_destroy((((&raw mut (*(be_soc)).tx_bank_lock)) as *mut qdf_lock_s));
}

// source line 1913
unsafe extern "C" fn dp_tx_get_vdev_bank_config(mut be_vdev: *mut dp_vdev_be, mut bank_config: *mut hal_tx_bank_config) {
    let mut vdev: *mut dp_vdev = (((&raw mut (*(be_vdev)).vdev)) as *mut dp_vdev);
    hal_tx_bank_config::__bf_set_epd(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
    hal_tx_bank_config::__bf_set_encap_type(((bank_config) as *mut hal_tx_bank_config), (*(vdev)).tx_encap_type);
    if (((*(vdev)).tx_encap_type) == ((0 as u32))) {
        hal_tx_bank_config::__bf_set_encrypt_type(((bank_config) as *mut hal_tx_bank_config), (((*((((&raw mut (sec_type_map))) as *mut u8)).wrapping_offset(((*(vdev)).sec_type) as isize))) as u32));
    } else {
        hal_tx_bank_config::__bf_set_encrypt_type(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
    }
    hal_tx_bank_config::__bf_set_src_buffer_swap(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
    hal_tx_bank_config::__bf_set_link_meta_swap(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
    if (((((((*(vdev)).search_type) as i32)) == ((1 as i32)))) && ((((((*(vdev)).opmode) == ((((3 as i32)) as u32)))) || ((((*(vdev)).opmode) == ((((7 as i32)) as u32))))))) {
        hal_tx_bank_config::__bf_set_index_lookup_enable(((bank_config) as *mut hal_tx_bank_config), (((1 as i32)) as u32));
        hal_tx_bank_config::__bf_set_mcast_pkt_ctrl(((bank_config) as *mut hal_tx_bank_config), (((2 as i32)) as u32));
        hal_tx_bank_config::__bf_set_addrx_en(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
        hal_tx_bank_config::__bf_set_addry_en(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
    } else {
        hal_tx_bank_config::__bf_set_index_lookup_enable(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
        hal_tx_bank_config::__bf_set_mcast_pkt_ctrl(((bank_config) as *mut hal_tx_bank_config), (0 as u32));
        hal_tx_bank_config::__bf_set_addrx_en(((bank_config) as *mut hal_tx_bank_config), (((if ((((((*(vdev)).hal_desc_addr_search_flags) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
        hal_tx_bank_config::__bf_set_addry_en(((bank_config) as *mut hal_tx_bank_config), (((if ((((((*(vdev)).hal_desc_addr_search_flags) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    }
    hal_tx_bank_config::__bf_set_mesh_enable(((bank_config) as *mut hal_tx_bank_config), (((if ((*(vdev)).mesh_vdev) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    hal_tx_bank_config::__bf_set_dscp_tid_map_id(((bank_config) as *mut hal_tx_bank_config), (((*(vdev)).dscp_tid_map_id) as u32));
    hal_tx_bank_config::__bf_set_vdev_id_check_en(((bank_config) as *mut hal_tx_bank_config), (((*(be_vdev)).vdev_id_check_en) as u32));
    hal_tx_bank_config::__bf_set_pmac_id(((bank_config) as *mut hal_tx_bank_config), (((*(vdev)).lmac_id) as u32));
}

// source line 1960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_get_bank_profile(mut be_soc: *mut dp_soc_be, mut be_vdev: *mut dp_vdev_be) -> i32 {
    let mut temp_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut found_match: bool = false;
    let mut bank_id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut unconfigured_slot: i32 = 0 as i32;
    let mut zero_ref_count_slot: i32 = 0 as i32;
    let mut vdev_config: hal_tx_bank_config = core::mem::zeroed::<hal_tx_bank_config>();
    '__lbl_inc_ref_and_return: {
        '__lbl_configure_and_return: {
            temp_str = ((b"\0".as_ptr()) as *mut u8);
            found_match = ((0 as i32)) != 0;
            bank_id = ((1 as i32)).wrapping_neg();
            unconfigured_slot = ((1 as i32)).wrapping_neg();
            zero_ref_count_slot = ((1 as i32)).wrapping_neg();
            vdev_config = { let mut __init: hal_tx_bank_config = core::mem::zeroed();
hal_tx_bank_config::__bf_set_epd(&raw mut __init, (0 as u32));
__init };
            dp_tx_get_vdev_bank_config(be_vdev, (((&raw mut (vdev_config))) as *mut hal_tx_bank_config));
            qdf_mutex_acquire((((&raw mut (*(be_soc)).tx_bank_lock)) as *mut qdf_lock_s));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(be_soc)).num_bank_profiles) as i32)))) { break '__kf_loop_1; }
                    if (((((((*((*(be_soc)).bank_profiles).wrapping_offset((i) as isize))).is_configured) as i32)) != 0) && ((((((((*((*(be_soc)).bank_profiles).wrapping_offset((i) as isize))).bank_config).val) ^ ((vdev_config).val))) == ((0 as u32))))) {
                        found_match = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                    if ((((unconfigured_slot) == (((1 as i32)).wrapping_neg()))) && ((!((((*((*(be_soc)).bank_profiles).wrapping_offset((i) as isize))).is_configured) != 0)))) {
                        unconfigured_slot = i;
                    } else {
                        if ((((zero_ref_count_slot) == (((1 as i32)).wrapping_neg()))) && ((!((qdf_atomic_read((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((i) as isize))).ref_count)) as *mut atomic_t))) != 0)))) {
                            zero_ref_count_slot = i;
                        }
                    }
                }
            }
            if found_match {
                temp_str = ((b"matching\0".as_ptr()) as *mut u8);
                bank_id = i;
                break '__lbl_inc_ref_and_return;
            }
            if ((unconfigured_slot) != (((1 as i32)).wrapping_neg())) {
                temp_str = ((b"unconfigured\0".as_ptr()) as *mut u8);
                bank_id = unconfigured_slot;
                break '__lbl_configure_and_return;
            }
            if ((zero_ref_count_slot) != (((1 as i32)).wrapping_neg())) {
                temp_str = ((b"zero_ref_count\0".as_ptr()) as *mut u8);
                bank_id = zero_ref_count_slot;
            }
            if ((bank_id) == (((1 as i32)).wrapping_neg())) {
                qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to find TX bank!\0".as_ptr()) as *const u8), ((b"dp_tx_get_bank_profile\0".as_ptr()) as *const u8));
                {
                    {
                    }
                }
                return bank_id;
            }
        } // label: configure_and_return
        ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).is_configured = (((1 as i32)) as u8);
        (((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config).val = (vdev_config).val;
        hal_tx_populate_bank_register(((*(be_soc)).soc).hal_soc, (((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *mut hal_tx_bank_config), ((bank_id) as u8));
    } // label: inc_ref_and_return
    qdf_atomic_inc((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).ref_count)) as *mut atomic_t));
    qdf_mutex_release((((&raw mut (*(be_soc)).tx_bank_lock)) as *mut qdf_lock_s));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: found %s slot at index %d, input:0x%x match:0x%x ref_count %u\0".as_ptr()) as *const u8), ((b"dp_tx_get_bank_profile\0".as_ptr()) as *const u8), temp_str, bank_id, (vdev_config).val, (((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config).val, qdf_atomic_read((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).ref_count)) as *mut atomic_t)));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: epd:%x encap:%x encryp:%x src_buf_swap:%x link_meta_swap:%x addrx_en:%x addry_en:%x mesh_en:%x vdev_id_check:%x pmac_id:%x mcast_pkt_ctrl:%x\0".as_ptr()) as *const u8), ((b"dp_tx_get_bank_profile\0".as_ptr()) as *const u8), ((hal_tx_bank_config::__bf_get_epd((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_encap_type((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_encrypt_type((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_src_buffer_swap((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_link_meta_swap((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_addrx_en((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_addry_en((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_mesh_enable((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_vdev_id_check_en((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_pmac_id((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32), ((hal_tx_bank_config::__bf_get_mcast_pkt_ctrl((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset((bank_id) as isize))).bank_config)) as *const hal_tx_bank_config))) as i32));
    return bank_id;
    0 as i32
}

// source line 2043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_put_bank_profile(mut be_soc: *mut dp_soc_be, mut be_vdev: *mut dp_vdev_be) {
    qdf_mutex_acquire((((&raw mut (*(be_soc)).tx_bank_lock)) as *mut qdf_lock_s));
    qdf_atomic_dec((((&raw mut ((*((*(be_soc)).bank_profiles).wrapping_offset(((*(be_vdev)).bank_id) as isize))).ref_count)) as *mut atomic_t));
    qdf_mutex_release((((&raw mut (*(be_soc)).tx_bank_lock)) as *mut qdf_lock_s));
}

// source line 2051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_update_bank_profile(mut be_soc: *mut dp_soc_be, mut be_vdev: *mut dp_vdev_be) {
    dp_tx_put_bank_profile(be_soc, be_vdev);
    (*(be_vdev)).bank_id = ((dp_tx_get_bank_profile(be_soc, be_vdev)) as i8);
    ((*(be_vdev)).vdev).bank_id = (((*(be_vdev)).bank_id) as u8);
}

// source line 2059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_init_be(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8, mut spcl_tx_desc: bool) -> u32 {
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut cc_ctx: *mut dp_hw_cookie_conversion_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hw_cookie_conversion_t);
    let mut page_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut ppt_idx: u32 = (0 as u32);
    let mut avail_entry_index: u32 = (0 as u32);
    if (!((num_elem) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: desc_num 0 !!\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_init_be\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if spcl_tx_desc {
        tx_desc_pool = dp_get_spcl_tx_desc_pool(soc, pool_id);
        cc_ctx = dp_get_spcl_tx_cookie_t(soc, pool_id);
    } else {
        tx_desc_pool = dp_get_tx_desc_pool(soc, pool_id);
        cc_ctx = dp_get_tx_cookie_t(soc, pool_id);
    }
    tx_desc = (*(tx_desc_pool)).freelist;
    page_desc = (((((*(cc_ctx)).page_desc_base).wrapping_offset(((0 as i32)) as isize))) as *mut dp_spt_page_desc);
    '__kf_loop_1: while !(tx_desc).is_null() {
        if ((avail_entry_index) == ((0 as u32))) {
            if ((ppt_idx) >= ((*(cc_ctx)).total_page_num)) {
                qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: insufficient secondary page tables\0".as_ptr()) as *const u8), ((b"dp_tx_desc_pool_init_be\0".as_ptr()) as *const u8));
                {
                    {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_tx_desc_pool_init_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_tx.c\0".as_ptr()) as *mut u8), (2089 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
            }
            page_desc = (((((*(cc_ctx)).page_desc_base).wrapping_offset(({ let __old = ppt_idx; let __nv = (__old).wrapping_add(1); ppt_idx = __nv; __old }) as isize))) as *mut dp_spt_page_desc);
        }
        {
            (*(((((*(page_desc)).page_v_addr).wrapping_offset((((avail_entry_index).wrapping_mul((((8 as i32)) as u32)))) as isize)) as *mut u64))) = ((tx_desc) as u64);
        }
        (*(tx_desc)).id = dp_cc_desc_id_generate((*(page_desc)).ppt_index, ((avail_entry_index) as u16));
        (*(tx_desc)).pool_id = pool_id;
        dp_tx_desc_set_magic(tx_desc, (3735928559 as u32));
        tx_desc = (*(tx_desc)).next;
        avail_entry_index = ((((avail_entry_index).wrapping_add((((1 as i32)) as u32)))) & ((((511 as i32)) as u32)));
    }
    return (0 as u32);
}

// source line 2113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_deinit_be(mut soc: *mut dp_soc, mut tx_desc_pool: *mut dp_tx_desc_pool_s, mut pool_id: u8, mut spcl_tx_desc: bool) {
    let mut page_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut i: i32 = (0 as i32);
    let mut cc_ctx: *mut dp_hw_cookie_conversion_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hw_cookie_conversion_t);
    if spcl_tx_desc {
        cc_ctx = dp_get_spcl_tx_cookie_t(soc, pool_id);
    } else {
        cc_ctx = dp_get_tx_cookie_t(soc, pool_id);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cc_ctx)).total_page_num))) { break '__kf_loop_1; }
            page_desc = (((((*(cc_ctx)).page_desc_base).wrapping_offset((i) as isize))) as *mut dp_spt_page_desc);
            qdf_mem_zero((((*(page_desc)).page_v_addr) as *mut core::ffi::c_void), (((4096 as u64)) as u32));
        }
    }
}

// source line 2212
#[inline(always)]
unsafe extern "C" fn dp_mlo_compute_hw_delay_us(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut ts: *mut hal_tx_completion_status, mut delay_us: *mut u32) -> u32 {
    return (0 as u32);
}

// source line 2221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_compute_tx_delay_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut ts: *mut hal_tx_completion_status, mut delay_us: *mut u32) -> u32 {
    return dp_mlo_compute_hw_delay_us(soc, vdev, ts, delay_us);
}

// source line 2416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_alloc_be(mut soc: *mut dp_soc, mut num_elem: u32, mut pool_id: u8) -> u32 {
    return (0 as u32);
}

// source line 2422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_pool_free_be(mut soc: *mut dp_soc, mut pool_id: u8) {
}

// source line 2447
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_proto_stats_update(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut ring_id: u8) {
}

// source line 2453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_handler_be(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut ring_id: u8, mut quota: u32) -> u32 {
    let mut tx_comp_hal_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut last_prefetched_hw_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut last_hw_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut last_prefetched_sw_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut buffer_src: u8 = 0 as u8;
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut head_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut tail_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut fast_head_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut fast_tail_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut num_processed: u32 = 0 as u32;
    let mut fast_desc_count: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut num_avail_for_reap: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut h: sk_buff_head = core::mem::zeroed::<sk_buff_head>();
    let mut status: u32 = 0 as u32;
    let mut comp_index: u16 = 0 as u16;
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut htt_tx_status: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                last_prefetched_hw_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                last_hw_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                last_prefetched_sw_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                tx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                head_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                tail_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                fast_head_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                fast_tail_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                num_processed = (0 as u32);
                fast_desc_count = (0 as u32);
                num_avail_for_reap = (0 as u32);
                comp_index = (0 as u16);
                tx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
                num_entries = hal_srng_get_num_entries((*(soc)).hal_soc, hal_ring_hdl);
                dp_tx_nbuf_queue_head_init((((&raw mut (h))) as *mut sk_buff_head));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: more_data
            1 => {
                hal_soc = (*(soc)).hal_soc;
                head_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                tail_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                count = (0 as u32);
                if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, hal_ring_hdl)) != 0) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HAL RING Access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), hal_ring_hdl);
                    return (0 as u32);
                }
                if (!((num_avail_for_reap) != 0)) {
                    num_avail_for_reap = hal_srng_dst_num_valid(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl, (0 as i32));
                }
                if ((num_avail_for_reap) >= (quota)) {
                    num_avail_for_reap = quota;
                }
                last_hw_desc = dp_srng_dst_inv_cached_descs(soc, hal_ring_hdl, num_avail_for_reap);
                last_prefetched_hw_desc = dp_srng_dst_prefetch_32_byte_desc(hal_soc, hal_ring_hdl, num_avail_for_reap);
                tx_desc_pool = dp_get_tx_desc_pool_wrapper(soc);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            2 => {
                if (!(core::hint::likely(({ let __old = num_avail_for_reap; let __nv = (__old).wrapping_sub(1); num_avail_for_reap = __nv; __old }) != 0))) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                tx_comp_hal_desc = dp_srng_dst_get_next(soc, hal_ring_hdl);
                if core::hint::unlikely((!(!(tx_comp_hal_desc).is_null()))) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                buffer_src = (((((*((((tx_comp_hal_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((7 as i32)) as u32)))) as u8);
                dp_update_wbm_rsm_stats(soc, ring_id, buffer_src);
                status = dp_tx_comp_get_params_from_hal_desc_be(soc, tx_comp_hal_desc, (((&raw mut (tx_desc))) as *mut *mut dp_tx_desc_s));
                if core::hint::unlikely((!(!(tx_desc).is_null()))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to retrieve tx_desc!\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8));
                    hal_dump_comp_desc(tx_comp_hal_desc);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).invalid_tx_comp_desc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        {
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                dp_tx_comp_proto_stats_update(soc, tx_desc, ring_id);
                dp_tx_desc_s::__bf_set_buffer_src(((tx_desc) as *mut dp_tx_desc_s), buffer_src);
                if (!(core::hint::unlikely(((((buffer_src) as i32)) == ((3 as i32)))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                {
                    hal_tx_comp_get_htt_desc(tx_comp_hal_desc, (((&raw mut (htt_tx_status))) as *mut u8));
                    hal_tx_comp_desc_sync_wrapper(tx_comp_hal_desc, tx_desc_pool, tx_desc, buffer_src, comp_index, ((1 as i32)) != 0);
                    if core::hint::unlikely((!(!((*(tx_desc)).pdev).is_null()))) {
                        dp_tx_dump_tx_desc(tx_desc);
                    }
                    dp_tx_process_htt_completion_be(soc, tx_desc, (((&raw mut (htt_tx_status))) as *mut u8), ring_id);
                }
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_1
            3 => {
                (*(tx_desc)).tx_status = hal_tx_comp_get_tx_status(tx_comp_hal_desc);
                dp_update_tqm_rsn_cnt(soc, ring_id, (*(tx_desc)).tx_status, buffer_src);
                if ((((((*(tx_desc)).flags) & ((((65536 as i32)) as u32)))) != 0) || (((((*(tx_desc)).flags) & ((((131072 as i32)) as u32)))) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if core::hint::likely(((((*(tx_desc)).flags) & ((((4 as i32)) as u32)))) != 0) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if core::hint::unlikely((((((((*(tx_desc)).vdev_id) as i32)) == ((255 as i32)))) && ((!(((*(tx_desc)).flags) != 0))))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Descriptor freed in vdev_detach %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_comp_exception)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    dp_tx_desc_check_corruption(tx_desc);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely((!(!((*(tx_desc)).pdev).is_null()))) {
                    qdf_trace_msg((((135 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: The pdev is NULL in TX desc, ignored.\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8));
                    dp_tx_dump_tx_desc(tx_desc);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_comp_exception)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely((*((*(tx_desc)).pdev)).is_pdev_down) {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pdev in down state %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
                    dp_tx_comp_free_buf(soc, tx_desc, ((0 as i32)) != 0);
                    dp_tx_desc_release(soc, tx_desc, (*(tx_desc)).pool_id);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((!(((((*(tx_desc)).flags) & ((((512 as i32)) as u32)))) != 0))) || ((!(((((*(tx_desc)).flags) & ((((32 as i32)) as u32)))) != 0)))) {
                    qdf_trace_msg((((135 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Txdesc invalid, flgs = %x,id = %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), (*(tx_desc)).flags, (*(tx_desc)).id);
                    {
                        {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_tx.c\0".as_ptr()) as *mut u8), (2606 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                }
                if core::hint::unlikely(((((*(tx_desc)).flags) & ((((4194304 as i32)) as u32)))) != 0) {
                    qdf_trace_msg((((135 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Txdesc duplicate entry, flags = %x,id = %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), (*(tx_desc)).flags, (*(tx_desc)).id);
                    {
                        {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_tx_comp_handler_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_tx.c\0".as_ptr()) as *mut u8), (2613 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                }
                { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4194304 as i32)) as u32))); *__lp = __nv; __nv };
                hal_tx_comp_desc_sync_wrapper(tx_comp_hal_desc, tx_desc_pool, tx_desc, buffer_src, comp_index, ((1 as i32)) != 0);
                { let __old = comp_index; let __nv = (__old).wrapping_add(1); comp_index = __nv; __old };
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: add_to_pool2
            4 => {
                if ((((((*(tx_desc)).flags) & ((((65536 as i32)) as u32)))) != 0) || (((((*(tx_desc)).flags) & ((((131072 as i32)) as u32)))) != 0)) {
                    dp_tx_nbuf_dev_queue_free((((&raw mut (h))) as *mut sk_buff_head), tx_desc);
                    { let __old = fast_desc_count; let __nv = (__old).wrapping_add(1); fast_desc_count = __nv; __old };
                    if (!(!(fast_head_desc).is_null())) {
                        fast_head_desc = tx_desc;
                        fast_tail_desc = tx_desc;
                    }
                    (*(fast_tail_desc)).next = tx_desc;
                    fast_tail_desc = tx_desc;
                    dp_tx_desc_clear(tx_desc);
                } else {
                    if (!(!(head_desc).is_null())) {
                        head_desc = tx_desc;
                        tail_desc = tx_desc;
                    }
                    (*(tail_desc)).next = tx_desc;
                    (*(tx_desc)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
                    tail_desc = tx_desc;
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: next_desc
            6 => {
                { let __old = num_processed; let __nv = __old.wrapping_add((((!((((count) & ((0 as u32)))) != 0))) as u32)); num_processed = __nv; __nv };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                dp_tx_prefetch_hw_sw_nbuf_desc(soc, hal_soc, num_avail_for_reap, hal_ring_hdl, (((&raw mut (last_prefetched_hw_desc))) as *mut *mut core::ffi::c_void), (((&raw mut (last_prefetched_sw_desc))) as *mut *mut dp_tx_desc_s), last_hw_desc);
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            7 => {
                dp_srng_access_end(int_ctx, soc, hal_ring_hdl);
                if !(head_desc).is_null() {
                    dp_tx_comp_process_desc_list(soc, head_desc, ring_id);
                }
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((((((&raw mut (((*(soc)).stats).tx).tx_comp)) as *mut u32)).wrapping_offset((ring_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(count); *__lp = __nv; __nv };
                    }
                }
                num_avail_for_reap = dp_tx_check_if_more_desc_available(num_processed, quota, hal_ring_hdl, hal_soc);
                if (num_avail_for_reap) != 0 {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if !(fast_head_desc).is_null() {
                    dp_tx_comp_process_desc_list_fast(soc, fast_head_desc, fast_tail_desc, ring_id, fast_desc_count);
                    dp_tx_nbuf_dev_kfree_list((((&raw mut (h))) as *mut sk_buff_head));
                }
                return num_processed;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 2934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_tx_pool_map_be(mut soc: *mut dp_soc, mut vdev_id: u8, mut mod_id: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_tx_pool_unmap_be(mut soc: *mut dp_soc, mut vdev_id: u8, mut new_id: *mut u8, mut mod_id: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_override_flow_pool_id_be(mut vdev: *mut dp_vdev, mut queue: *mut dp_tx_queue) {
}

