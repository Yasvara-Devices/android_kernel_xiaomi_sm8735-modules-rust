// ===========================================================================
// LAYER 1: Module Core Logic — dp_tx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_t50_dp_tx_desc_alloc"]
    fn dp_tx_desc_alloc(soc: *mut dp_soc, desc_pool_id: u8) -> *mut dp_tx_desc_s;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_t50_dp_tx_desc_free"]
    fn dp_tx_desc_free(soc: *mut dp_soc, tx_desc: *mut dp_tx_desc_s, desc_pool_id: u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut sec_type_map: [u8; 12] = unsafe { { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (((7 as i32)) as u8);
__init[1] = (((3 as i32)) as u8);
__init[2] = (((1 as i32)) as u8);
__init[3] = (0 as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((5 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init } };
    pub static hal_2_dp_pkt_type_map: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init[4] = (((4 as i32)) as u32);
__init[5] = (((6 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[7] = (((6 as i32)) as u32);
__init[8] = (((6 as i32)) as u32);
__init } };
}
pub use __globals::sec_type_map;
use __globals::hal_2_dp_pkt_type_map;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sec_type_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sec_type_map ; .previous");

// source line 287
#[inline(always)]
unsafe extern "C" fn dp_tx_is_page_pool_enabled(mut soc: *mut dp_soc) -> bool {
    return ((0 as i32)) != 0;
}

// source line 292
#[inline(always)]
unsafe extern "C" fn dp_tx_pp_orig_nbuf_free(mut tx_desc: *mut dp_tx_desc_s) {
}

// source line 297
#[inline(always)]
unsafe extern "C" fn dp_tx_page_pool_handle_nbuf_single(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut tx_desc: *mut dp_tx_desc_s) -> *mut sk_buff {
    return nbuf;
}

// source line 304
#[inline(always)]
unsafe extern "C" fn dp_tx_release_pp_nbuf(mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff) -> *mut sk_buff {
    return nbuf;
}

// source line 412
#[inline(always)]
unsafe extern "C" fn dp_tx_get_event_type(mut flags: u32) -> u32 {
    return (0 as u32);
}

// source line 418
#[inline(always)]
unsafe extern "C" fn dp_tx_desc_history_add(mut soc: *mut dp_soc, mut paddr: u64, mut skb: *mut sk_buff, mut sw_cookie: u32, mut r#type: u32) {
}

// source line 425
#[inline(always)]
unsafe extern "C" fn dp_tx_tso_seg_history_add(mut soc: *mut dp_soc, mut tso_seg: *mut qdf_tso_seg_elem_t, mut skb: *mut sk_buff, mut sw_cookie: u32, mut r#type: u32) {
}

// source line 433
#[inline(always)]
unsafe extern "C" fn dp_tx_tso_history_add(mut soc: *mut dp_soc, mut tso_info: qdf_tso_info_t, mut skb: *mut sk_buff, mut sw_cookie: u32, mut r#type: u32) {
}

// source line 448
#[inline(always)]
unsafe extern "C" fn dp_is_tput_high(mut soc: *mut dp_soc) -> i32 {
    return dp_get_rtpm_tput_policy_requirement(soc);
}

// source line 461
unsafe extern "C" fn dp_tx_tso_unmap_segment(mut soc: *mut dp_soc, mut seg_desc: *mut qdf_tso_seg_elem_t, mut num_seg_desc: *mut qdf_tso_num_seg_elem_t) {
    if core::hint::unlikely((!(!(seg_desc).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s %d TSO desc is NULL!\0".as_ptr()) as *const u8), ((b"dp_tx_tso_unmap_segment\0".as_ptr()) as *const u8), (469 as i32));
    } else {
        if core::hint::unlikely((!(!(num_seg_desc).is_null()))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s %d TSO num desc is NULL!\0".as_ptr()) as *const u8), ((b"dp_tx_tso_unmap_segment\0".as_ptr()) as *const u8), (473 as i32));
        } else {
            let mut is_last_seg: bool = false;
            if ((((*(num_seg_desc)).num_seg).tso_cmn_num_seg) < ((((1 as i32)) as u32))) {
                return;
            }
            is_last_seg = ((if ((((*(num_seg_desc)).num_seg).tso_cmn_num_seg) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            qdf_nbuf_unmap_tso_segment((*(soc)).osdev, seg_desc, is_last_seg);
            { let __lp = ((&raw mut ((*(num_seg_desc)).num_seg).tso_cmn_num_seg)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
}

// source line 496
unsafe extern "C" fn dp_tx_tso_desc_release(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s) {
    if core::hint::unlikely((!(!((*((*(tx_desc)).msdu_ext_desc)).tso_desc).is_null()))) {
        qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SO desc is NULL!\0".as_ptr()) as *const u8), ((b"dp_tx_tso_desc_release\0".as_ptr()) as *const u8));
    } else {
        if core::hint::unlikely((!(!((*((*(tx_desc)).msdu_ext_desc)).tso_num_desc).is_null()))) {
            qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO num desc is NULL!\0".as_ptr()) as *const u8), ((b"dp_tx_tso_desc_release\0".as_ptr()) as *const u8));
        } else {
            let mut tso_num_desc: *mut qdf_tso_num_seg_elem_t = (*((*(tx_desc)).msdu_ext_desc)).tso_num_desc;
            if ((((*(tso_num_desc)).num_seg).tso_cmn_num_seg) == ((0 as u32))) {
                dp_tso_num_seg_free(soc, (*(tx_desc)).pool_id, (*((*(tx_desc)).msdu_ext_desc)).tso_num_desc);
                (*((*(tx_desc)).msdu_ext_desc)).tso_num_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_num_seg_elem_t);
                {
                    if core::hint::likely(!((*(tx_desc)).pdev).is_null()) {
                        { let __lp = ((&raw mut (((*((*(tx_desc)).pdev)).stats).tso_stats).tso_comp)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            dp_tx_tso_desc_free(soc, (*(tx_desc)).pool_id, (*((*(tx_desc)).msdu_ext_desc)).tso_desc);
            (*((*(tx_desc)).msdu_ext_desc)).tso_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
        }
    }
}

// source line 567
#[inline(always)]
unsafe extern "C" fn dp_tx_release_ds_tx_desc(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut desc_pool_id: u8) -> i32 {
    return (0 as i32);
}

// source line 574
#[inline(always)]
unsafe extern "C" fn dp_tx_update_ppeds_tx_comp_stats(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut ts: *mut hal_tx_completion_status, mut desc: *mut dp_tx_desc_s, mut ring_id: u8, mut comp_index: u16) {
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_release(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut desc_pool_id: u8) {
    let mut pdev: *mut dp_pdev = (*(tx_desc)).pdev;
    let mut comp_status: u8 = (0 as u8);
    dp_tx_pp_orig_nbuf_free(tx_desc);
    if (dp_tx_release_ds_tx_desc(soc, tx_desc, desc_pool_id)) != 0 {
        return;
    }
    soc = (*(pdev)).soc;
    dp_tx_outstanding_dec(pdev);
    if !((*(tx_desc)).msdu_ext_desc).is_null() {
        if (((((*(tx_desc)).frm_type) as i32)) == ((1 as i32))) {
            dp_tx_tso_desc_release(soc, tx_desc);
        }
        if ((((*(tx_desc)).flags) & ((((128 as i32)) as u32)))) != 0 {
            dp_tx_me_free_buf((*(tx_desc)).pdev, (*((*(tx_desc)).msdu_ext_desc)).me_buffer);
        }
        dp_tx_ext_desc_free(soc, (*(tx_desc)).msdu_ext_desc, desc_pool_id);
        (*(tx_desc)).msdu_ext_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
    }
    if ((((*(tx_desc)).flags) & ((((2 as i32)) as u32)))) != 0 {
        qdf_atomic_dec((((&raw mut (*(soc)).num_tx_exception)) as *mut atomic_t));
    }
    if (((0 as i32)) == (((dp_tx_desc_s::__bf_get_buffer_src(((tx_desc) as *const dp_tx_desc_s))) as i32))) {
        comp_status = (*(tx_desc)).tx_status;
    } else {
        comp_status = (((99 as i32)) as u8);
    }
    if (*(soc)).dp_debug_log_en {
        __qdf_trace_noop((((125 as i32)) as u32), ((b"Tx Completion Release desc %d status %d outstanding %d\0".as_ptr()) as *const u8), (*(tx_desc)).id, ((comp_status) as i32), qdf_atomic_read((((&raw mut (*(pdev)).num_tx_outstanding)) as *mut atomic_t)));
    }
    if ((((*(tx_desc)).flags) & ((((524288 as i32)) as u32)))) != 0 {
        dp_tx_spcl_desc_free(soc, tx_desc, desc_pool_id);
    } else {
        dp_tx_desc_free(soc, tx_desc, desc_pool_id);
    }
    return;
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_update_eapol_comp_status_stats(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8, mut tx_status: u8, mut pairwise: bool) {
    if ((((tx_status) as i32)) >= ((7 as i32))) {
        qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Tx status Received\0".as_ptr()) as *const u8), ((b"dp_tx_update_eapol_comp_status_stats\0".as_ptr()) as *const u8));
        return;
    }
    if ((*(((*(soc)).cdp_soc).ol_ops)).notify_eapol_tx_compl_status).is_some() {
        (((*(((*(soc)).cdp_soc).ol_ops)).notify_eapol_tx_compl_status).unwrap_unchecked())((*(soc)).ctrl_psoc, nbuf, (*(vdev)).vdev_id, tx_status);
    }
    if pairwise {
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((tx_status) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    } else {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((tx_status) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 688
unsafe extern "C" fn dp_tx_opt_dp_wifi_ctrl_process(mut msdu_info: *mut dp_tx_msdu_info_s, mut htt_tcl_metadata: *mut u16) {
}

// source line 693
unsafe extern "C" fn is_msdu_opt_dp_ctrl(mut msdu_info: *mut dp_tx_msdu_info_s) -> bool {
    return ((0 as i32)) != 0;
}

// source line 715
unsafe extern "C" fn dp_tx_prepare_htt_metadata(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> u8 {
    let mut meta_data: *mut u32 = (((&raw mut (*(msdu_info)).meta_data)) as *mut u32);
    let mut desc_ext: *mut htt_tx_msdu_desc_ext2_t = ((meta_data) as *mut htt_tx_msdu_desc_ext2_t);
    let mut htt_desc_size: u8 = 0 as u8;
    let mut htt_desc_size_aligned: u8 = 0 as u8;
    let mut hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    htt_desc_size = (((36u64)) as u8);
    htt_desc_size_aligned = ((((((((htt_desc_size) as i32)).wrapping_add((7 as i32)))) & ((!((7 as i32)))))) as u8);
    if ((((((((*(vdev)).mesh_vdev) != 0) || (((((*(msdu_info)).is_tx_sniffer) as i32)) != 0))) || (((((((*((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((512 as i32)) as u32)))) >> (((9 as i32)) as u32))) != 0))) || (((((*(msdu_info)).exception_fw) as i32)) != 0)) {
        if core::hint::unlikely(((qdf_nbuf_headroom(nbuf)) < (((htt_desc_size_aligned) as u32)))) {
            nbuf = qdf_nbuf_realloc_headroom(nbuf, ((htt_desc_size_aligned) as u32));
            if (!(!(nbuf).is_null())) {
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).dropped).headroom_insufficient)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  %s[%d] skb_realloc_headroom failed\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_htt_metadata\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_htt_metadata\0".as_ptr()) as *const u8), (753 as i32));
                return (0 as u8);
            }
        }
        hdr = qdf_nbuf_push_head(nbuf, ((htt_desc_size_aligned) as u64));
        if (!(!(hdr).is_null())) {
            qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in filling HTT metadata\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_htt_metadata\0".as_ptr()) as *const u8));
            return (0 as u8);
        }
        qdf_mem_copy(((hdr) as *mut core::ffi::c_void), ((desc_ext) as *const core::ffi::c_void), ((htt_desc_size) as u32));
    } else {
        if (((*(vdev)).opmode) == ((((5 as i32)) as u32))) {
        }
    }
    return htt_desc_size_aligned;
}

// source line 782
unsafe extern "C" fn dp_tx_prepare_tso_ext_desc(mut soc: *mut dp_soc, mut tso_seg: *mut qdf_tso_seg_t, mut ext_desc: *mut core::ffi::c_void) {
    let mut num_frag: u8 = 0 as u8;
    let mut tso_flags: u32 = (*((((((&raw mut (*(tso_seg)).tso_flags)) as *mut qdf_tso_flags_t)) as *mut u32)));
    hal_tx_ext_desc_set_tso_flags(ext_desc, tso_flags);
    hal_tx_ext_desc_set_msdu_length(ext_desc, ((qdf_tso_flags_t::__bf_get_l2_len((((&raw mut (*(tso_seg)).tso_flags)) as *const qdf_tso_flags_t))) as u16), ((qdf_tso_flags_t::__bf_get_ip_len((((&raw mut (*(tso_seg)).tso_flags)) as *const qdf_tso_flags_t))) as u16));
    hal_tx_ext_desc_set_tcp_seq(ext_desc, ((*(tso_seg)).tso_flags).tcp_seq_num);
    hal_tx_ext_desc_set_ip_id(ext_desc, ((qdf_tso_flags_t::__bf_get_ip_id((((&raw mut (*(tso_seg)).tso_flags)) as *const qdf_tso_flags_t))) as u16));
    {
        num_frag = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = num_frag; let __nv = (__old).wrapping_add(1); num_frag = __nv; __old }; }
            if !(((((num_frag) as u32)) < ((*(tso_seg)).num_frags))) { break '__kf_loop_1; }
            let mut lo: u32 = (0 as u32);
            let mut hi: u32 = (0 as u32);
            if __dp_assert_always_internal((((((*((((&raw mut (*(tso_seg)).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frag) as isize))).paddr) != 0) && ((((((*((((&raw mut (*(tso_seg)).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frag) as isize))).length) as i32)) != 0))) {
                break '__kf_loop_1;
            }
            qdf_dmaaddr_to_32s(((*((((&raw mut (*(tso_seg)).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frag) as isize))).paddr, (((&raw mut (lo))) as *mut u32), (((&raw mut (hi))) as *mut u32));
            hal_tx_ext_desc_set_buffer(ext_desc, num_frag, lo, ((hi) as u16), ((*((((&raw mut (*(tso_seg)).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frag) as isize))).length);
        }
    }
    return;
}

// source line 843
unsafe extern "C" fn dp_tx_free_tso_seg_list(mut soc: *mut dp_soc, mut free_seg: *mut qdf_tso_seg_elem_t, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut next_seg: *mut qdf_tso_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
    '__kf_loop_1: while !(free_seg).is_null() {
        next_seg = (*(free_seg)).next;
        dp_tx_tso_desc_free(soc, ((*(msdu_info)).tx_queue).desc_pool_id, free_seg);
        free_seg = next_seg;
    }
}

// source line 868
unsafe extern "C" fn dp_tx_free_tso_num_seg_list(mut soc: *mut dp_soc, mut free_num_seg: *mut qdf_tso_num_seg_elem_t, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut next_num_seg: *mut qdf_tso_num_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_num_seg_elem_t);
    '__kf_loop_1: while !(free_num_seg).is_null() {
        next_num_seg = (*(free_num_seg)).next;
        dp_tso_num_seg_free(soc, ((*(msdu_info)).tx_queue).desc_pool_id, free_num_seg);
        free_num_seg = next_num_seg;
    }
}

// source line 893
unsafe extern "C" fn dp_tx_unmap_tso_seg_list(mut soc: *mut dp_soc, mut free_seg: *mut qdf_tso_seg_elem_t, mut num_seg_desc: *mut qdf_tso_num_seg_elem_t) {
    let mut next_seg: *mut qdf_tso_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
    if core::hint::unlikely((!(!(num_seg_desc).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"TSO number seg desc is NULL!\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while !(free_seg).is_null() {
        next_seg = (*(free_seg)).next;
        dp_tx_tso_unmap_segment(soc, free_seg, num_seg_desc);
        free_seg = next_seg;
    }
}

// source line 928
unsafe extern "C" fn dp_tso_get_stats_idx(mut pdev: *mut dp_pdev) -> i32 {
    return (0 as i32);
}

// source line 944
unsafe extern "C" fn dp_tx_free_remaining_tso_desc(mut soc: *mut dp_soc, mut msdu_info: *mut dp_tx_msdu_info_s, mut tso_seg_unmap: bool) {
    let mut tso_info: *mut qdf_tso_info_t = (((&raw mut ((*(msdu_info)).u).tso_info)) as *mut qdf_tso_info_t);
    let mut free_seg: *mut qdf_tso_seg_elem_t = (*(tso_info)).tso_seg_list;
    let mut tso_num_desc: *mut qdf_tso_num_seg_elem_t = (*(tso_info)).tso_num_seg_list;
    if tso_seg_unmap {
        dp_tx_unmap_tso_seg_list(soc, free_seg, tso_num_desc);
    }
    dp_tx_free_tso_num_seg_list(soc, tso_num_desc, msdu_info);
    dp_tx_free_tso_seg_list(soc, free_seg, msdu_info);
}

// source line 972
unsafe extern "C" fn dp_tx_prepare_tso(mut vdev: *mut dp_vdev, mut msdu: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> u32 {
    let mut tso_seg: *mut qdf_tso_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
    let mut num_seg: i32 = ((qdf_nbuf_get_tso_num_seg(msdu)) as i32);
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut tso_info: *mut qdf_tso_info_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_info_t);
    let mut tso_num_seg: *mut qdf_tso_num_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_num_seg_elem_t);
    tso_info = (((&raw mut ((*(msdu_info)).u).tso_info)) as *mut qdf_tso_info_t);
    (*(tso_info)).curr_seg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
    (*(tso_info)).tso_seg_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
    (*(tso_info)).num_segs = ((num_seg) as u32);
    (*(msdu_info)).frm_type = (((1 as i32)) as u32);
    (*(tso_info)).tso_num_seg_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_num_seg_elem_t);
    '__kf_loop_1: while (num_seg) != 0 {
        tso_seg = dp_tx_tso_desc_alloc(soc, ((*(msdu_info)).tx_queue).desc_pool_id);
        if !(tso_seg).is_null() {
            (*(tso_seg)).next = (*(tso_info)).tso_seg_list;
            (*(tso_info)).tso_seg_list = tso_seg;
            { let __old = num_seg; let __nv = (__old).wrapping_sub(1); num_seg = __nv; __old };
        } else {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc tso seg desc\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_tso\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            {
                {
                    if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                        { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).tso_no_mem_dropped).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
                {
                    if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                        { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).tso_no_mem_dropped).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(msdu)); *__lp = __nv; __nv };
                    }
                }
            }
            dp_tx_free_remaining_tso_desc(soc, msdu_info, ((0 as i32)) != 0);
            return (((2 as i32)) as u32);
        }
    }
    tso_num_seg = dp_tso_num_seg_alloc(soc, ((*(msdu_info)).tx_queue).desc_pool_id);
    if !(tso_num_seg).is_null() {
        (*(tso_num_seg)).next = (*(tso_info)).tso_num_seg_list;
        (*(tso_info)).tso_num_seg_list = tso_num_seg;
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc - Number of segs desc\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_tso\0".as_ptr()) as *const u8));
        dp_tx_free_remaining_tso_desc(soc, msdu_info, ((0 as i32)) != 0);
        return (((2 as i32)) as u32);
    }
    (*(msdu_info)).num_seg = qdf_nbuf_get_tso_info((*(soc)).osdev, msdu, tso_info);
    if (!(((*(msdu_info)).num_seg) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tso info\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_tso\0".as_ptr()) as *const u8));
        dp_tx_free_remaining_tso_desc(soc, msdu_info, ((1 as i32)) != 0);
        return (((4 as i32)) as u32);
    }
    dp_tx_tso_history_add(soc, ((*(msdu_info)).u).tso_info, msdu, (0 as u32), (((1 as i32)) as u32));
    (*(tso_info)).curr_seg = (*(tso_info)).tso_seg_list;
    (*(tso_info)).msdu_stats_idx = ((dp_tso_get_stats_idx(pdev)) as u32);
    dp_tso_packet_update(pdev, (*(tso_info)).msdu_stats_idx, msdu, (((*(msdu_info)).num_seg) as u16));
    dp_tso_segment_stats_update(pdev, (*(tso_info)).tso_seg_list, (*(tso_info)).msdu_stats_idx);
    dp_stats_tso_segment_histogram_update(pdev, (((*(msdu_info)).num_seg) as u8));
    return (0 as u32);
}

// source line 1074
unsafe extern "C" fn dp_tx_prepare_ext_desc(mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s, mut desc_pool_id: u8) -> *mut dp_tx_ext_desc_elem_s {
    let mut i: u8 = 0 as u8;
    let mut cached_ext_desc: [u8; 136] = core::mem::zeroed::<[u8; 136]>();
    let mut seg_info: *mut dp_tx_seg_info_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_seg_info_s);
    let mut msdu_ext_desc: *mut dp_tx_ext_desc_elem_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    msdu_ext_desc = dp_tx_ext_desc_alloc(soc, desc_pool_id);
    qdf_mem_zero((((((((((&raw mut (cached_ext_desc))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((136 as i32)) as u32));
    if (!(!(msdu_ext_desc).is_null())) {
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).dropped).desc_na).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
    }
    if ((((((*(msdu_info)).exception_fw) as i32)) != 0) && (core::hint::unlikely(((*(vdev)).mesh_vdev) != 0))) {
        qdf_mem_copy((((((((((&raw mut (cached_ext_desc))) as *mut u8)).wrapping_offset(((72 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((36u64)) as u32));
        qdf_atomic_inc((((&raw mut (*(soc)).num_tx_exception)) as *mut atomic_t));
        { let __lp = ((&raw mut (*(msdu_ext_desc)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    }
    match (((*(msdu_info)).frm_type) as i128) {
        2 | 4 | 5 => '__kf_sw_1: {
            seg_info = (((*(msdu_info)).u).sg_info).curr_seg;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((*(seg_info)).frag_cnt) as i32)))) { break '__kf_loop_2; }
                    hal_tx_ext_desc_set_buffer((((((((((&raw mut (cached_ext_desc))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), i, ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).paddr_lo, ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).paddr_hi, ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).len);
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dp_tx_prepare_tso_ext_desc(soc, (((&raw mut (*((((*(msdu_info)).u).tso_info).curr_seg)).seg)) as *mut qdf_tso_seg_t), (((((((((&raw mut (cached_ext_desc))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    qdf_trace_hex_dump((((69 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (cached_ext_desc))) as *mut u8)) as *mut core::ffi::c_void), (136 as i32));
    hal_tx_ext_desc_sync((((((((&raw mut (cached_ext_desc))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((*(msdu_ext_desc)).vaddr) as *mut u8));
    return msdu_ext_desc;
}

// source line 1154
unsafe extern "C" fn dp_tx_trace_pkt(mut soc: *mut dp_soc, mut skb: *mut sk_buff, mut msdu_id: u16, mut vdev_id: u8, mut op_mode: u32) {
    if (dp_is_tput_high(soc)) != 0 {
        return;
    }
    __anon_rec_a55ed686e158::__bf_set_packet_track((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    __anon_rec_a55ed686e158::__bf_set_dp_trace((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    qdf_dp_trace_log_pkt(vdev_id, skb, (0 as u32), (((255 as i32)) as u8), op_mode);
}

// source line 1190
#[inline(always)]
unsafe extern "C" fn dp_tx_is_nbuf_marked_exception(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) -> i32 {
    return ((__anon_rec_a55ed686e158::__bf_get_to_fw((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32);
}

// source line 1215
#[inline(always)]
unsafe extern "C" fn dp_tx_get_traffic_end_indication_pkt(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) -> *mut sk_buff {
    let mut end_nbuf_len: u8 = 0 as u8;
    let mut htt_desc_size_aligned: u8 = 0 as u8;
    let mut htt_desc_size: u8 = 0 as u8;
    let mut end_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_out: {
        end_nbuf_len = (((64 as i32)) as u8);
        if core::hint::unlikely(((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) == ((8 as i32)))) {
            htt_desc_size = (((36u64)) as u8);
            htt_desc_size_aligned = ((((((((htt_desc_size) as i32)).wrapping_add((7 as i32)))) & ((!((7 as i32)))))) as u8);
            end_nbuf = qdf_nbuf_queue_remove((((&raw mut (*(vdev)).end_ind_pkt_q)) as *mut __qdf_nbuf_qhead));
            if (!(!(end_nbuf).is_null())) {
                end_nbuf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), ((((((htt_desc_size_aligned) as i32)).wrapping_add(((end_nbuf_len) as i32)))) as u64), ((htt_desc_size_aligned) as i32), (8 as i32), (0 as i32), ((b"dp_tx_get_traffic_end_indication_pkt\0".as_ptr()) as *const u8), (((1235 as i32)) as u32));
                if (!(!(end_nbuf).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Packet allocation failed\0".as_ptr()) as *const u8), ((b"dp_tx_get_traffic_end_indication_pkt\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
            } else {
                qdf_nbuf_reset(end_nbuf, ((htt_desc_size_aligned) as i32), (8 as i32));
            }
            qdf_mem_copy(((qdf_nbuf_data(end_nbuf)) as *mut core::ffi::c_void), ((qdf_nbuf_data(nbuf)) as *const core::ffi::c_void), ((end_nbuf_len) as u32));
            qdf_nbuf_set_pktlen(end_nbuf, ((end_nbuf_len) as u32));
            return end_nbuf;
        }
    } // label: out
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 1264
#[inline(always)]
unsafe extern "C" fn dp_tx_send_traffic_end_indication_pkt(mut vdev: *mut dp_vdev, mut end_nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s, mut peer_id: u16) {
    let mut e_msdu_info: dp_tx_msdu_info_s = { let mut __init: dp_tx_msdu_info_s = core::mem::zeroed();
__init.frm_type = (0 as u32);
__init };
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut desc_ext: *mut htt_tx_msdu_desc_ext2_t = (((((&raw mut (e_msdu_info).meta_data)) as *mut u32)) as *mut htt_tx_msdu_desc_ext2_t);
    (e_msdu_info).tx_queue = (*(msdu_info)).tx_queue;
    (e_msdu_info).tid = (*(msdu_info)).tid;
    (e_msdu_info).exception_fw = (((1 as i32)) as u8);
    (e_msdu_info).xmit_type = (*(msdu_info)).xmit_type;
    htt_tx_msdu_desc_ext2_t::__bf_set_host_tx_desc_pool(((desc_ext) as *mut htt_tx_msdu_desc_ext2_t), (((1 as i32)) as u32));
    htt_tx_msdu_desc_ext2_t::__bf_set_traffic_end_indication(((desc_ext) as *mut htt_tx_msdu_desc_ext2_t), (((1 as i32)) as u32));
    nbuf = dp_tx_send_msdu_single(vdev, end_nbuf, (((&raw mut (e_msdu_info))) as *mut dp_tx_msdu_info_s), peer_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_exception_metadata));
    if !(nbuf).is_null() {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Traffic end indication packet tx failed\0".as_ptr()) as *const u8), ((b"dp_tx_send_traffic_end_indication_pkt\0".as_ptr()) as *const u8));
        qdf_nbuf_free(nbuf);
    }
}

// source line 1297
#[inline(always)]
unsafe extern "C" fn dp_tx_traffic_end_indication_set_desc_flag(mut tx_desc: *mut dp_tx_desc_s, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut desc_ext: *mut htt_tx_msdu_desc_ext2_t = (((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)) as *mut htt_tx_msdu_desc_ext2_t);
    if core::hint::unlikely((htt_tx_msdu_desc_ext2_t::__bf_get_traffic_end_indication(((desc_ext) as *const htt_tx_msdu_desc_ext2_t))) != 0) {
        { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 1319
unsafe extern "C" fn dp_tx_traffic_end_indication_enq_ind_pkt(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff) -> bool {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    if core::hint::unlikely((((((*(desc)).flags) & ((((16384 as i32)) as u32)))) != ((0 as u32)))) {
        vdev = dp_vdev_get_ref_by_id(soc, (*(desc)).vdev_id, (((1 as i32)) as u32));
        if !(vdev).is_null() {
            qdf_nbuf_queue_add((((&raw mut (*(vdev)).end_ind_pkt_q)) as *mut __qdf_nbuf_qhead), nbuf);
            dp_vdev_unref_delete(soc, vdev, (((1 as i32)) as u32));
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1346
#[inline(always)]
unsafe extern "C" fn dp_tx_traffic_end_indication_is_enabled(mut vdev: *mut dp_vdev) -> bool {
    return core::hint::unlikely((*(vdev)).traffic_end_ind_en);
}

// source line 1352
#[inline(always)]
unsafe extern "C" fn dp_tx_send_msdu_single_wrapper(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s, mut peer_id: u16, mut end_nbuf: *mut sk_buff) -> *mut sk_buff {
    if dp_tx_traffic_end_indication_is_enabled(vdev) {
        end_nbuf = dp_tx_get_traffic_end_indication_pkt(vdev, nbuf);
    }
    nbuf = dp_tx_send_msdu_single(vdev, nbuf, msdu_info, peer_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_exception_metadata));
    if core::hint::unlikely(!(end_nbuf).is_null()) {
        dp_tx_send_traffic_end_indication_pkt(vdev, end_nbuf, msdu_info, peer_id);
    }
    return nbuf;
}

// source line 1422
unsafe extern "C" fn dp_tx_is_wds_ast_override_en(mut soc: *mut dp_soc, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1443
unsafe extern "C" fn dp_tx_prepare_desc_single(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut desc_pool_id: u8, mut msdu_info: *mut dp_tx_msdu_info_s, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> *mut dp_tx_desc_s {
    let mut align_pad: u8 = 0 as u8;
    let mut is_exception: u8 = 0 as u8;
    let mut htt_hdr_size: u8 = 0 as u8;
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut xmit_type: u8 = 0 as u8;
    '__lbl_failure: {
        is_exception = (0 as u8);
        pdev = (*(vdev)).pdev;
        soc = (*(pdev)).soc;
        xmit_type = (*(msdu_info)).xmit_type;
        if dp_tx_limit_check(vdev, nbuf) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
        }
        if (((((*(nbuf)).protocol) as i32)) == ((34958 as i32))) {
            tx_desc = dp_tx_spcl_desc_alloc(soc, desc_pool_id);
        } else {
            tx_desc = dp_tx_desc_alloc(soc, desc_pool_id);
        }
        if core::hint::unlikely((!(!(tx_desc).is_null()))) {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).desc_na).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).desc_na_exc_alloc_fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
        }
        dp_tx_outstanding_inc(pdev);
        (*(tx_desc)).nbuf = nbuf;
        (*(tx_desc)).frm_type = (((if (((((7 as i32)) as u32)) == ((*(vdev)).opmode)) { (5 as i32) } else { (0 as i32) })) as u8);
        dp_tx_desc_s::__bf_set_tx_encap_type(((tx_desc) as *mut dp_tx_desc_s), (((if ((!(tx_exc_metadata).is_null()) && ((((((*(tx_exc_metadata)).tx_encap_type) as i32)) != ((6 as i32))))) { (((*(tx_exc_metadata)).tx_encap_type) as u32) } else { (*(vdev)).tx_encap_type })) as u8));
        (*(tx_desc)).vdev_id = (*(vdev)).vdev_id;
        (*(tx_desc)).pdev = pdev;
        (*(tx_desc)).msdu_ext_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
        (*(tx_desc)).pkt_offset = (0 as u8);
        (*(tx_desc)).length = ((qdf_nbuf_headlen(nbuf)) as u16);
        dp_tx_trace_pkt(soc, nbuf, (((*(tx_desc)).id) as u16), (*(vdev)).vdev_id, (*(vdev)).qdf_opmode);
        if core::hint::unlikely((*(vdev)).multipass_en) {
            if (!(dp_tx_multipass_process(soc, vdev, nbuf, msdu_info))) {
                break '__lbl_failure;
            }
        }
        if (dp_tx_is_nbuf_marked_exception(soc, nbuf)) != 0 {
            is_exception = (((1 as i32)) as u8);
        }
        if dp_tx_is_wds_ast_override_en(soc, tx_exc_metadata) {
            return tx_desc;
        }
        if ((((core::hint::unlikely(((*(msdu_info)).exception_fw) != 0)) || ((((*(vdev)).opmode) == ((((5 as i32)) as u32)))))) || (((!(tx_exc_metadata).is_null()) && ((((cdp_tx_exception_metadata::__bf_get_is_tx_sniffer(((tx_exc_metadata) as *const cdp_tx_exception_metadata))) as i32)) != 0)))) {
            align_pad = ((((((qdf_nbuf_data(nbuf)) as u64)) & ((((7 as i32)) as u64)))) as u8);
            if core::hint::unlikely(((qdf_nbuf_headroom(nbuf)) < (((align_pad) as u32)))) {
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).headroom_insufficient)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                break '__lbl_failure;
            }
            if ((qdf_nbuf_push_head(nbuf, ((align_pad) as u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_nbuf_push_head failed\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_desc_single\0".as_ptr()) as *const u8));
                break '__lbl_failure;
            }
            htt_hdr_size = dp_tx_prepare_htt_metadata(vdev, nbuf, msdu_info);
            if ((((htt_hdr_size) as i32)) == ((0 as i32))) {
                break '__lbl_failure;
            }
            (*(tx_desc)).length = ((qdf_nbuf_headlen(nbuf)) as u16);
            (*(tx_desc)).pkt_offset = ((((((align_pad) as i32)).wrapping_add(((htt_hdr_size) as i32)))) as u8);
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            dp_tx_traffic_end_indication_set_desc_flag(tx_desc, msdu_info);
            is_exception = (((1 as i32)) as u8);
            { let __lp = ((&raw mut (*(tx_desc)).length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub((((((*(tx_desc)).pkt_offset) as i32)) as u16)); *__lp = __nv; __nv };
        }
        if core::hint::unlikely(is_msdu_opt_dp_ctrl(msdu_info)) {
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2097152 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (((((is_exception) as i32)) != 0) || (!(tx_exc_metadata).is_null())) {
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            qdf_atomic_inc((((&raw mut (*(soc)).num_tx_exception)) as *mut atomic_t));
        }
        return tx_desc;
    } // label: failure
    dp_tx_desc_release(soc, tx_desc, desc_pool_id);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s)
}

// source line 1604
unsafe extern "C" fn dp_tx_prepare_desc(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s, mut desc_pool_id: u8) -> *mut dp_tx_desc_s {
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut msdu_ext_desc: *mut dp_tx_ext_desc_elem_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_ext_desc_elem_s);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    '__lbl_failure: {
        pdev = (*(vdev)).pdev;
        soc = (*(pdev)).soc;
        if dp_tx_limit_check(vdev, nbuf) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
        }
        if (((((*(nbuf)).protocol) as i32)) == ((34958 as i32))) {
            tx_desc = dp_tx_spcl_desc_alloc(soc, desc_pool_id);
        } else {
            tx_desc = dp_tx_desc_alloc(soc, desc_pool_id);
        }
        if (!(!(tx_desc).is_null())) {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).dropped).desc_na).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
        }
        dp_tx_tso_seg_history_add(soc, (((*(msdu_info)).u).tso_info).curr_seg, nbuf, (*(tx_desc)).id, (((2 as i32)) as u32));
        dp_tx_outstanding_inc(pdev);
        (*(tx_desc)).nbuf = nbuf;
        (*(tx_desc)).frm_type = (((*(msdu_info)).frm_type) as u8);
        dp_tx_desc_s::__bf_set_tx_encap_type(((tx_desc) as *mut dp_tx_desc_s), (((*(vdev)).tx_encap_type) as u8));
        (*(tx_desc)).vdev_id = (*(vdev)).vdev_id;
        (*(tx_desc)).pdev = pdev;
        (*(tx_desc)).pkt_offset = (0 as u8);
        dp_tx_trace_pkt(soc, nbuf, (((*(tx_desc)).id) as u16), (*(vdev)).vdev_id, (*(vdev)).qdf_opmode);
        msdu_ext_desc = dp_tx_prepare_ext_desc(vdev, msdu_info, desc_pool_id);
        if (!(!(msdu_ext_desc).is_null())) {
            qdf_trace_msg((((125 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Tx Extension Descriptor Alloc Fail\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_desc\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        if ((core::hint::unlikely(((*(msdu_info)).exception_fw) != 0)) || ((dp_tx_is_nbuf_marked_exception(soc, nbuf)) != 0)) {
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            qdf_atomic_inc((((&raw mut (*(soc)).num_tx_exception)) as *mut atomic_t));
        }
        (*(tx_desc)).msdu_ext_desc = msdu_ext_desc;
        { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        (*(msdu_ext_desc)).tso_desc = (((*(msdu_info)).u).tso_info).curr_seg;
        (*(msdu_ext_desc)).tso_num_desc = (((*(msdu_info)).u).tso_info).tso_num_seg_list;
        (*(tx_desc)).dma_addr = (*(msdu_ext_desc)).paddr;
        if ((((((*(msdu_ext_desc)).flags) as i32)) & ((1 as i32)))) != 0 {
            (*(tx_desc)).length = (((136 as i32)) as u16);
        } else {
            (*(tx_desc)).length = (((72 as i32)) as u16);
        }
        return tx_desc;
    } // label: failure
    dp_tx_desc_release(soc, tx_desc, desc_pool_id);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s)
}

// source line 1691
unsafe extern "C" fn dp_tx_prepare_raw(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut seg_info: *mut dp_tx_seg_info_s, mut msdu_info: *mut dp_tx_msdu_info_s) -> *mut sk_buff {
    let mut curr_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut total_len: u16 = 0 as u16;
    let mut paddr: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut mapped_buf_num: i32 = 0 as i32;
    let mut sg_info: *mut dp_tx_sg_info_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_sg_info_s);
    let mut qos_wh: *mut qdf_dot3_qosframe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_dot3_qosframe_t);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_error: {
        curr_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        total_len = (0 as u16);
        mapped_buf_num = (0 as i32);
        sg_info = (((&raw mut ((*(msdu_info)).u).sg_info)) as *mut dp_tx_sg_info_s);
        qos_wh = (((*(nbuf)).data) as *mut qdf_dot3_qosframe_t);
        {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).raw).raw_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).raw).raw_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                }
            }
        }
        if (!((((((((*((((&raw mut (*(qos_wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) == ((8 as i32))))) {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).raw).invalid_raw_pkt_datatype)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            __qdf_trace_noop((((125 as i32)) as u32), ((b"Pkt. recd is of not data type\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if ((((((((*(vdev)).raw_mode_war) as i32)) != 0) && (((((((*((((&raw mut (*(qos_wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0))) && (((((((*((((&raw mut (*(qos_wh)).i_qos)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0)) {
            { let __lp = ((((((&raw mut (*(qos_wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
        }
        {
            { { let __v: *mut sk_buff = nbuf; curr_nbuf = __v; __v }; { let __v: i32 = (0 as i32); i = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sk_buff = qdf_nbuf_next(curr_nbuf); curr_nbuf = __v; __v }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                if !(!(curr_nbuf).is_null()) { break '__kf_loop_1; }
                if ((i) >= ((6 as i32))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf cnt exceeds the max number of segs\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_raw\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).raw).num_frags_overflow_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_error;
                }
                if (((0 as u32)) != (qdf_nbuf_map_nbytes_single((*(vdev)).osdev, curr_nbuf, (((1 as i32)) as u32), (((*(curr_nbuf)).len) as i32)))) {
                    qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s dma map error \0".as_ptr()) as *const u8), ((b"dp_tx_prepare_raw\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_raw\0".as_ptr()) as *const u8));
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).raw).dma_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_error;
                }
                { let __old = mapped_buf_num; let __nv = (__old).wrapping_add(1); mapped_buf_num = __nv; __old };
                paddr = qdf_nbuf_get_frag_paddr(curr_nbuf, (0 as u32));
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).paddr_lo = ((paddr) as u32);
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).paddr_hi = ((((paddr) >> (((32 as i32)) as u32))) as u16);
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).len = ((qdf_nbuf_len(curr_nbuf)) as u16);
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).vaddr = ((((curr_nbuf) as *mut core::ffi::c_void)) as *mut u8);
                { let __old = total_len; let __nv = __old.wrapping_add(((qdf_nbuf_len(curr_nbuf)) as u16)); total_len = __nv; __nv };
            }
        }
        (*(seg_info)).frag_cnt = ((i) as u16);
        (*(seg_info)).total_len = total_len;
        (*(seg_info)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_seg_info_s);
        (*(sg_info)).curr_seg = seg_info;
        (*(msdu_info)).frm_type = (((5 as i32)) as u32);
        (*(msdu_info)).num_seg = (((1 as i32)) as u32);
        return nbuf;
    } // label: error
    i = (0 as i32);
    '__kf_loop_2: while !(nbuf).is_null() {
        curr_nbuf = nbuf;
        if ((i) < (mapped_buf_num)) {
            qdf_nbuf_unmap_nbytes_single((*(vdev)).osdev, curr_nbuf, (((1 as i32)) as u32), (((*(curr_nbuf)).len) as i32));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        nbuf = qdf_nbuf_next(nbuf);
        qdf_nbuf_free(curr_nbuf);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 1791
unsafe extern "C" fn dp_tx_raw_prepare_unset(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) {
    let mut cur_nbuf: *mut sk_buff = nbuf;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, cur_nbuf, (((1 as i32)) as u32), (((*(cur_nbuf)).len) as i32));
            cur_nbuf = qdf_nbuf_next(cur_nbuf);
        }
        if !(!(cur_nbuf).is_null()) { break '__kf_loop_1; }
    }
}

// source line 1845
#[inline(always)]
unsafe extern "C" fn dp_is_lapb_ring_id(mut soc: *mut dp_soc, mut ring_id: i8) -> bool {
    let mut lapb: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    if (((!((*(lapb)).is_init))) || ((((((*(lapb)).ring_id) as i32)) != (((ring_id) as i32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1856
#[inline(always)]
unsafe extern "C" fn dp_tx_attempt_coalescing_lapb(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut tid: u8, mut msdu_info: *mut dp_tx_msdu_info_s, mut ring_id: u8) -> i32 {
    let mut coalesce: i32 = (0 as i32);
    (((*(((*(soc)).lapb).ops)).wlan_dp_lapb_handle_frame).unwrap_unchecked())(soc, (*(tx_desc)).nbuf, (((&raw mut (coalesce))) as *mut i32), msdu_info);
    return coalesce;
}

// source line 1872
#[inline(always)]
unsafe extern "C" fn dp_tx_attempt_coalescing_swlm(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut tid: u8, mut msdu_info: *mut dp_tx_msdu_info_s, mut ring_id: u8) -> i32 {
    let mut swlm: *mut dp_swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
    let mut swlm_query_data: swlm_data = core::mem::zeroed::<swlm_data>();
    let mut tcl_data: dp_swlm_tcl_data = core::mem::zeroed::<dp_swlm_tcl_data>();
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!((dp_swlm::__bf_get_is_enabled(((swlm) as *const dp_swlm))) != 0)) {
        return (((*(msdu_info)).skip_hp_update) as i32);
    }
    (tcl_data).nbuf = (*(tx_desc)).nbuf;
    (tcl_data).tid = tid;
    (tcl_data).ring_id = ring_id;
    (tcl_data).pkt_len = dp_tx_get_pkt_len(tx_desc);
    (tcl_data).num_ll_connections = (*(vdev)).num_latency_critical_conn;
    (swlm_query_data).tcl_data = (((&raw mut (tcl_data))) as *mut dp_swlm_tcl_data);
    status = dp_swlm_tcl_pre_check(soc, (((&raw mut (tcl_data))) as *mut dp_swlm_tcl_data));
    if (((0 as u32)) != (status)) {
        dp_swlm_tcl_reset_session_data(soc, ring_id);
        {
            if core::hint::likely(!(swlm).is_null()) {
                { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((ring_id) as isize))).coalesce_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return (0 as i32);
    }
    ret = dp_swlm_query_policy(soc, (5 as i32), swlm_query_data);
    if (ret) != 0 {
        {
            if core::hint::likely(!(swlm).is_null()) {
                { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((ring_id) as isize))).coalesce_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    } else {
        {
            if core::hint::likely(!(swlm).is_null()) {
                { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((ring_id) as isize))).coalesce_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    return ret;
}

// source line 1914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_attempt_coalescing(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut tid: u8, mut msdu_info: *mut dp_tx_msdu_info_s, mut ring_id: u8) -> i32 {
    if core::hint::unlikely(dp_is_lapb_ring_id(soc, ((ring_id) as i8))) {
        return dp_tx_attempt_coalescing_lapb(soc, vdev, tx_desc, tid, msdu_info, ring_id);
    }
    return dp_tx_attempt_coalescing_swlm(soc, vdev, tx_desc, tid, msdu_info, ring_id);
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_update_stats(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut ring_id: u8) {
    let mut stats_len: u32 = dp_tx_get_pkt_len(tx_desc);
    {
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset((ring_id) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset((ring_id) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((stats_len) as u64)); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ring_access_end(mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut coalesce: i32) {
    if (coalesce) != 0 {
        dp_tx_hal_ring_access_end_reap(soc, hal_ring_hdl);
    } else {
        dp_tx_hal_ring_access_end(soc, hal_ring_hdl);
    }
}

// source line 1974
#[inline(always)]
unsafe extern "C" fn dp_tx_is_hp_update_required(mut i: u32, mut msdu_info: *mut dp_tx_msdu_info_s) {
    if ((((i).wrapping_add((((1 as i32)) as u32)))) < ((*(msdu_info)).num_seg)) {
        (*(msdu_info)).skip_hp_update = (((1 as i32)) as u8);
    } else {
        (*(msdu_info)).skip_hp_update = (0 as u8);
    }
}

// source line 1983
#[inline(always)]
unsafe extern "C" fn dp_flush_tcp_hp(mut soc: *mut dp_soc, mut ring_id: u8) {
    let mut hal_ring_hdl: *mut hal_ring_handle = dp_tx_get_hal_ring_hdl(soc, ring_id);
    if (dp_tx_hal_ring_access_start(soc, hal_ring_hdl)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fillmore: SRNG access start failed\0".as_ptr()) as *const u8), ((b"dp_flush_tcp_hp\0".as_ptr()) as *const u8));
        return;
    }
    dp_tx_ring_access_end_wrapper(soc, hal_ring_hdl, (0 as i32));
}

// source line 1997
#[inline(always)]
unsafe extern "C" fn dp_tx_check_and_flush_hp(mut soc: *mut dp_soc, mut status: u32, mut msdu_info: *mut dp_tx_msdu_info_s) {
    if (((((0 as u32)) != (status))) && ((!(((*(msdu_info)).skip_hp_update) != 0)))) {
        dp_flush_tcp_hp(soc, ((((((((*(msdu_info)).tx_queue).ring_id) as i32)) & ((3 as i32)))) as u8));
    }
}

// source line 2022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_ring_access_end_wrapper(mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut coalesce: i32) {
    let mut ret: i32 = 0 as i32;
    if (dp_get_rtpm_tput_policy_requirement(soc)) != 0 {
        dp_tx_ring_access_end(soc, hal_ring_hdl, coalesce);
        return;
    }
    ret = ((hif_rtpm_get((0 as u8), (((4 as i32)) as u32))) as i32);
    if (((0 as i32)) == (ret)) {
        if (hif_system_pm_state_check((*(soc)).hif_handle)) != 0 {
            dp_tx_hal_ring_access_end_reap(soc, hal_ring_hdl);
            hal_srng_set_event(hal_ring_hdl, (((1 as u64)) as i32));
            hal_srng_inc_flush_cnt(hal_ring_hdl);
        } else {
            dp_tx_ring_access_end(soc, hal_ring_hdl, coalesce);
        }
        hif_rtpm_put((((4 as i32)) as u8), (((4 as i32)) as u32));
    } else {
        dp_runtime_get(soc);
        dp_tx_hal_ring_access_end_reap(soc, hal_ring_hdl);
        hal_srng_set_event(hal_ring_hdl, (((1 as u64)) as i32));
        qdf_atomic_inc((((&raw mut (*(soc)).tx_pending_rtpm)) as *mut atomic_t));
        hal_srng_inc_flush_cnt(hal_ring_hdl);
        dp_runtime_put(soc);
    }
}

// source line 2149
unsafe extern "C" fn dp_tx_get_tid(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut tos: u8 = (0 as u8);
    let mut dscp_tid_override: u8 = (0 as u8);
    let mut hdr_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut L3datap: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_mcast: u8 = (0 as u8);
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut evh: *mut qdf_ethervlan_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ethervlan_header_t);
    let mut ether_type: u16 = 0 as u16;
    let mut llcHdr: *mut qdf_llc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_llc_t);
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    (*(msdu_info)).tid = ((qdf_nbuf_get_priority(nbuf)) as u8);
    if core::hint::likely((((*(vdev)).tx_encap_type) != ((0 as u32)))) {
        eh = (((*(nbuf)).data) as *mut qdf_ether_header_t);
        hdr_ptr = (((&raw mut (*(eh)).ether_dhost)) as *mut u8);
        L3datap = (hdr_ptr).wrapping_offset(((14u64)) as isize);
    } else {
        let mut qos_wh: *mut qdf_dot3_qosframe_t = (((*(nbuf)).data) as *mut qdf_dot3_qosframe_t);
        (*(msdu_info)).tid = (((if ((((((*((((&raw mut (*(qos_wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 { (((((*((((&raw mut (*(qos_wh)).i_qos)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32))) } else { (0 as i32) })) as u8);
        return;
    }
    is_mcast = (((((((*(hdr_ptr))) as i32)) & ((1 as i32)))) as u8);
    ether_type = (*(eh)).ether_type;
    llcHdr = ((((*(nbuf)).data).wrapping_offset(((14u64)) as isize)) as *mut qdf_llc_t);
    if ((((((ether_type) as i32)) >= ((1536 as i32)))) && ((((((((((*(llcHdr)).llc_dsap) as i32)) == ((170 as i32)))) && ((((((*(llcHdr)).llc_ssap) as i32)) == ((170 as i32)))))) && (((((core::ptr::read_unaligned(((&raw mut (((*(llcHdr)).llc_un).type_snap).control)) as *const u8)) as i32)) == ((3 as i32))))))) {
        ether_type = (((*((((*(nbuf)).data).wrapping_offset(((12 as i32)) as isize)).wrapping_offset(((8u64)) as isize)))) as u16);
        if ((((ether_type) as i32)) == ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))) {
            L3datap = ((hdr_ptr).wrapping_offset(((18u64)) as isize)).wrapping_offset(((8u64)) as isize);
            ether_type = (((*(((((*(nbuf)).data).wrapping_offset(((12 as i32)) as isize)).wrapping_offset(((8u64)) as isize)).wrapping_offset(((4u64)) as isize)))) as u16);
        } else {
            L3datap = ((hdr_ptr).wrapping_offset(((14u64)) as isize)).wrapping_offset(((8u64)) as isize);
        }
    } else {
        if ((((ether_type) as i32)) == ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))) {
            evh = ((eh) as *mut qdf_ethervlan_header_t);
            ether_type = (*(evh)).ether_type;
            L3datap = (hdr_ptr).wrapping_offset(((18u64)) as isize);
        }
    }
    if qdf_nbuf_is_ipv4_pkt(nbuf) {
        let mut ip: *mut qdf_net_iphdr_t = ((L3datap) as *mut qdf_net_iphdr_t);
        if qdf_nbuf_is_ipv4_dhcp_pkt(nbuf) {
            if (!((is_mcast) != 0)) {
                (*(msdu_info)).tid = (((6 as i32)) as u8);
            }
        } else {
            tos = (*(ip)).ip_tos;
            dscp_tid_override = (((1 as i32)) as u8);
        }
    } else {
        if qdf_nbuf_is_ipv6_pkt(nbuf) {
            let mut ver_pri_flowlabel: u64 = 0 as u64;
            let mut pri: u64 = 0 as u64;
            ver_pri_flowlabel = (*(((L3datap) as *mut u64)));
            pri = ((((((__fswab32(((ver_pri_flowlabel) as u32))) & ((((267386880 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u64);
            tos = ((pri) as u8);
            dscp_tid_override = (((1 as i32)) as u8);
        } else {
            if qdf_nbuf_is_ipv4_eapol_pkt(nbuf) {
                (*(msdu_info)).tid = (((6 as i32)) as u8);
            } else {
                if qdf_nbuf_is_ipv4_arp_pkt(nbuf) {
                    if (!((is_mcast) != 0)) {
                        (*(msdu_info)).tid = (((6 as i32)) as u8);
                    }
                }
            }
        }
    }
    if core::hint::unlikely((((*(vdev)).tx_encap_type) != ((0 as u32)))) {
        if (is_mcast) != 0 {
            tos = (0 as u8);
            dscp_tid_override = (((1 as i32)) as u8);
        }
    }
    if ((((dscp_tid_override) as i32)) == ((1 as i32))) {
        tos = ((((((((tos) as i32)) >> (((2 as i32)) as u32))) & ((63 as i32)))) as u8);
        (*(msdu_info)).tid = (*((((((((&raw mut (*(pdev)).dscp_tid_map)) as *mut [u8; 70])).wrapping_offset(((*(vdev)).dscp_tid_map_id) as isize))) as *mut u8)).wrapping_offset((tos) as isize));
    }
    if (((((*(msdu_info)).tid) as i32)) >= ((9 as i32))) {
        (*(msdu_info)).tid = (((8 as i32)) as u8);
    }
    return;
}

// source line 2278
#[inline(always)]
unsafe extern "C" fn dp_tx_classify_tid(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) {
    (*(msdu_info)).tid = ((qdf_nbuf_get_priority(nbuf)) as u8);
    {
        let mut tid: u8 = (0 as u8);
        if core::hint::unlikely(wlan_dp_fpm_is_tid_override(nbuf, (((&raw mut (tid))) as *mut u8))) {
            (*(msdu_info)).tid = tid;
        }
    }
    if core::hint::likely(((*(vdev)).skip_sw_tid_classification) != 0) {
        if core::hint::unlikely(((((((*(vdev)).skip_sw_tid_classification) as i32)) & ((2 as i32)))) != 0) {
            let mut tid: u32 = qdf_nbuf_get_priority(nbuf);
            if ((tid) == ((((15 as i32)) as u32))) {
                return;
            }
            (*(msdu_info)).tid = ((tid) as u8);
            return;
        }
        return;
    }
    dp_tx_get_tid(vdev, nbuf, msdu_info);
}

// source line 2317
unsafe extern "C" fn dp_tx_update_tdls_flags(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s) {
    if !(vdev).is_null() {
        if (*(vdev)).is_tdls_frame {
            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
            (*(vdev)).is_tdls_frame = ((0 as i32)) != 0;
        }
    }
}

// source line 2329
unsafe extern "C" fn dp_htt_tx_comp_get_status(mut soc: *mut dp_soc, mut htt_desc: *mut u8) -> u8 {
    let mut tx_status: u8 = (((7 as i32)) as u8);
    match (((((*(soc)).arch_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            tx_status = (((((((((*(htt_desc).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((7680 as i32)))) >> (((9 as i32)) as u32))) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            tx_status = (((((((((*(htt_desc).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((122880 as i32)))) >> (((13 as i32)) as u32))) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                let mut msg_word: *mut u32 = ((htt_desc) as *mut u32);
                tx_status = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((15 as i32)) as u32)))) as u8);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect CDP_ARCH %d\0".as_ptr()) as *const u8), ((b"dp_htt_tx_comp_get_status\0".as_ptr()) as *const u8), (((*(soc)).arch_id) as i32));
            {
                {
                }
            }
        },
    }
    return tx_status;
}

// source line 2365
unsafe extern "C" fn dp_non_std_htt_tx_comp_free_buff(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s) {
    let mut tx_status: u8 = 0 as u8;
    let mut htt_tx_status: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_error: {
        tx_status = (0 as u8);
        nbuf = (*(tx_desc)).nbuf;
        vdev = dp_vdev_get_ref_by_id(soc, (*(tx_desc)).vdev_id, (((20 as i32)) as u32));
        if core::hint::unlikely((!(!(vdev).is_null()))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null!\0".as_ptr()) as *const u8), ((b"dp_non_std_htt_tx_comp_free_buff\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_error;
        }
        hal_tx_comp_get_htt_desc((((((&raw mut (*(tx_desc)).comp)) as *mut hal_tx_desc_comp_s)) as *mut core::ffi::c_void), (((&raw mut (htt_tx_status))) as *mut u8));
        tx_status = dp_htt_tx_comp_get_status(soc, (((&raw mut (htt_tx_status))) as *mut u8));
        __qdf_trace_noop((((69 as i32)) as u32), ((b"vdev_id: %d tx_status: %d\0".as_ptr()) as *const u8), (((*(tx_desc)).vdev_id) as i32), ((tx_status) as i32));
        if (((*(vdev)).tx_non_std_data_callback).func).is_some() {
            qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            ((((*(vdev)).tx_non_std_data_callback).func).unwrap_unchecked())(((*(vdev)).tx_non_std_data_callback).ctxt, nbuf, ((tx_status) as i32));
            dp_vdev_unref_delete(soc, vdev, (((20 as i32)) as u32));
            return;
        } else {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback func is null\0".as_ptr()) as *const u8), ((b"dp_non_std_htt_tx_comp_free_buff\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
        }
        dp_vdev_unref_delete(soc, vdev, (((20 as i32)) as u32));
    } // label: error
    qdf_nbuf_unmap_single((*(soc)).osdev, nbuf, (((1 as i32)) as u32));
    qdf_nbuf_free(nbuf);
}

// source line 2412
#[inline(always)]
unsafe extern "C" fn dp_tx_msdu_single_map(mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff) -> u32 {
    if core::hint::likely((!(((((*(tx_desc)).flags) & ((((256 as i32)) as u32)))) != 0))) {
        return qdf_nbuf_map_nbytes_single((*(vdev)).osdev, nbuf, (((1 as i32)) as u32), (((*(nbuf)).len) as i32));
    } else {
        return qdf_nbuf_map_single((*(vdev)).osdev, nbuf, (((1 as i32)) as u32));
    }
    0 as u32
}

// source line 2449
#[inline(always)]
unsafe extern "C" fn dp_tx_nbuf_map_regular(mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff) -> u64 {
    let mut ret: u32 = (((16 as i32)) as u32);
    ret = dp_tx_msdu_single_map(vdev, tx_desc, nbuf);
    if core::hint::unlikely((((0 as u32)) != (ret))) {
        return (0 as u64);
    }
    return qdf_nbuf_mapped_paddr_get(nbuf);
}

// source line 2463
#[inline(always)]
unsafe extern "C" fn dp_tx_nbuf_unmap_regular(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s) {
    qdf_nbuf_unmap_nbytes_single_paddr((*(soc)).osdev, (*(desc)).nbuf, (*(desc)).dma_addr, (((1 as i32)) as u32), (((*(desc)).length) as i32));
}

// source line 2529
#[inline(always)]
unsafe extern "C" fn is_nbuf_frm_rmnet(mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2535
#[inline(always)]
unsafe extern "C" fn dp_tx_rmnet_nbuf_map(mut msdu_info: *mut dp_tx_msdu_info_s, mut tx_desc: *mut dp_tx_desc_s) -> u64 {
    return (0 as u64);
}

// source line 2568
#[inline(always)]
unsafe extern "C" fn dp_tx_nbuf_map(mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff) -> u64 {
    return dp_tx_nbuf_map_regular(vdev, tx_desc, nbuf);
}

// source line 2576
#[inline(always)]
unsafe extern "C" fn dp_tx_nbuf_unmap(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s) {
    dp_tx_nbuf_unmap_regular(soc, desc);
    return;
}

// source line 2600
#[inline(always)]
unsafe extern "C" fn dp_tx_enh_unmap(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s) {
}

// source line 2604
#[inline(always)]
unsafe extern "C" fn dp_tx_unmap(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s) {
    dp_tx_nbuf_unmap(soc, desc);
}

// source line 2670
#[inline(always)]
unsafe extern "C" fn dp_tx_update_mesh_flags(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s) {
}

// source line 2676
#[inline(always)]
unsafe extern "C" fn dp_mesh_tx_comp_free_buff(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut delayed_free: bool) -> *mut sk_buff {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
}

// source line 2684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_frame_is_drop(mut vdev: *mut dp_vdev, mut srcmac: *mut u8, mut dstmac: *mut u8) -> i32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut src_ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut dst_ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    pdev = (*(vdev)).pdev;
    soc = (*(pdev)).soc;
    dst_ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, dstmac, (*((*(vdev)).pdev)).pdev_id);
    src_ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, srcmac, (*((*(vdev)).pdev)).pdev_id);
    if ((!(dst_ast_entry).is_null()) && (!(src_ast_entry).is_null())) {
        if (((((*(dst_ast_entry)).peer_id) as i32)) == ((((*(src_ast_entry)).peer_id) as i32))) {
            return (1 as i32);
        }
    }
    return (0 as i32);
}

// source line 2721
#[inline(always)]
unsafe extern "C" fn dp_tx_wds_ext_check(mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2784
#[inline(always)]
unsafe extern "C" fn dp_tx_bypass_reinjection(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) {
}

// source line 2790
#[inline(always)]
unsafe extern "C" fn dp_tx_update_mcast_param(mut peer_id: u16, mut htt_tcl_metadata: *mut u16, mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s) {
}

// source line 2836
unsafe extern "C" fn tx_sw_drop_stats_inc(mut pdev: *mut dp_pdev, mut nbuf: *mut sk_buff, mut drop_code: u32, mut enable: bool) {
}

// source line 3445
#[inline(always)]
unsafe extern "C" fn dp_tx_get_driver_ingress_ts(mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s, mut nbuf: *mut sk_buff) {
}

// source line 3452
#[inline(always)]
unsafe extern "C" fn dp_tx_update_ts_on_enqueued(mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s, mut tx_desc: *mut dp_tx_desc_s) {
}

// source line 3459
#[inline(always)]
unsafe extern "C" fn dp_tx_latency_stats_update(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut link_id: u8) {
}

// source line 3469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send_msdu_single(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s, mut peer_id: u16, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> *mut sk_buff {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut status: u32 = 0 as u32;
    let mut tx_q: *mut dp_tx_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_queue);
    let mut htt_tcl_metadata: u16 = 0 as u16;
    let mut drop_code: u32 = 0 as u32;
    let mut tid: u8 = 0 as u8;
    let mut tid_stats: *mut cdp_tid_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
    let mut paddr: u64 = 0 as u64;
    let mut enable_eapol_drop_stats: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    '__lbl_fail_return: {
        '__lbl_release_desc: {
            pdev = (*(vdev)).pdev;
            soc = (*(pdev)).soc;
            tx_q = (((&raw mut (*(msdu_info)).tx_queue)) as *mut dp_tx_queue);
            htt_tcl_metadata = (0 as u16);
            drop_code = (((5 as i32)) as u32);
            tid = (*(msdu_info)).tid;
            tid_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
            enable_eapol_drop_stats = (*(vdev)).dp_eapol_stats;
            tx_desc = dp_tx_prepare_desc_single(vdev, nbuf, (*(tx_q)).desc_pool_id, msdu_info, tx_exc_metadata);
            if (!(!(tx_desc).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx_desc prepare Fail vdev_id %d vdev %pK queue %d\0".as_ptr()) as *const u8), ((b"dp_tx_send_msdu_single\0".as_ptr()) as *const u8), (((*(vdev)).vdev_id) as i32), vdev, (((*(tx_q)).desc_pool_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                drop_code = (0 as u32);
                break '__lbl_fail_return;
            }
            dp_tx_update_tdls_flags(soc, vdev, tx_desc);
            nbuf = dp_tx_page_pool_handle_nbuf_single(vdev, nbuf, tx_desc);
            if core::hint::unlikely(((((peer_id) as i32)) == ((65534 as i32)))) {
                htt_tcl_metadata = (*(vdev)).htt_tcl_metadata;
                {
                    { let __old = htt_tcl_metadata; let __nv = (__old | ((((4096 as i32)) as u16))); htt_tcl_metadata = __nv; __nv };
                }
            } else {
                if core::hint::unlikely(((((peer_id) as i32)) != ((65535 as i32)))) {
                    {
                        { let __old = htt_tcl_metadata; let __nv = (__old | ((0 as u16))); htt_tcl_metadata = __nv; __nv };
                    }
                    {
                        if (!((!((((((peer_id) as i32)) & ((!((16383 as i32)))))) != 0)))) {
                            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (3506 as i32), ((b"!((peer_id) & ~((HTT_TX_TCL_METADATA_PEER_ID_M) >> (HTT_TX_TCL_METADATA_PEER_ID_S)))\0".as_ptr()) as *mut u8)) };
                        }
                        { let __old = htt_tcl_metadata; let __nv = (__old | (((((((peer_id) as i32)) << (((2 as i32)) as u32))) as u16))); htt_tcl_metadata = __nv; __nv };
                    }
                    dp_tx_bypass_reinjection(soc, tx_desc, tx_exc_metadata);
                } else {
                    htt_tcl_metadata = (*(vdev)).htt_tcl_metadata;
                }
            }
            dp_tx_opt_dp_wifi_ctrl_process(msdu_info, (((&raw mut (htt_tcl_metadata))) as *mut u16));
            if ((*(msdu_info)).exception_fw) != 0 {
                { let __old = htt_tcl_metadata; let __nv = (__old | ((((2 as i32)) as u16))); htt_tcl_metadata = __nv; __nv };
            }
            dp_tx_desc_update_fast_comp_flag(soc, tx_desc, (((!((dp_pdev::__bf_get_enhanced_stats_en(((pdev) as *const dp_pdev))) != 0))) as u8));
            dp_tx_desc_update_bcast_flag(soc, tx_desc, nbuf);
            dp_tx_update_mesh_flags(soc, vdev, tx_desc);
            if core::hint::unlikely((((*(msdu_info)).frm_type) == ((((6 as i32)) as u32)))) {
                paddr = dp_tx_rmnet_nbuf_map(msdu_info, tx_desc);
            } else {
                paddr = dp_tx_nbuf_map(vdev, tx_desc, nbuf);
            }
            if (!((paddr) != 0)) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_nbuf_map failed\0".as_ptr()) as *const u8), ((b"dp_tx_send_msdu_single\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset(((*(msdu_info)).xmit_type) as isize))).dropped).dma_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                drop_code = (((2 as i32)) as u32);
                break '__lbl_release_desc;
            }
            (*(tx_desc)).dma_addr = paddr;
            dp_tx_desc_history_add(soc, (*(tx_desc)).dma_addr, nbuf, (*(tx_desc)).id, (((1 as i32)) as u32));
            dp_tx_update_mcast_param(peer_id, (((&raw mut (htt_tcl_metadata))) as *mut u16), vdev, msdu_info);
            status = ((((*(soc)).arch_ops).tx_hw_enqueue).unwrap_unchecked())(soc, vdev, tx_desc, htt_tcl_metadata, tx_exc_metadata, msdu_info);
            if ((status) != ((0 as u32))) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx_hw_enqueue Fail tx_desc %pK queue %d\0".as_ptr()) as *const u8), ((b"dp_tx_send_msdu_single\0".as_ptr()) as *const u8), tx_desc, (((*(tx_q)).ring_id) as i32));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                dp_tx_desc_history_add(soc, (*(tx_desc)).dma_addr, nbuf, (*(tx_desc)).id, (((4 as i32)) as u32));
                dp_tx_nbuf_unmap(soc, tx_desc);
                drop_code = (((3 as i32)) as u32);
                break '__lbl_release_desc;
            }
            dp_tx_update_ts_on_enqueued(vdev, msdu_info, tx_desc);
            tx_sw_drop_stats_inc(pdev, nbuf, drop_code, enable_eapol_drop_stats);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        } // label: release_desc
        nbuf = dp_tx_release_pp_nbuf(tx_desc, nbuf);
        dp_tx_desc_release(soc, tx_desc, (*(tx_q)).desc_pool_id);
    } // label: fail_return
    dp_tx_get_tid(vdev, nbuf, msdu_info);
    tx_sw_drop_stats_inc(pdev, nbuf, drop_code, enable_eapol_drop_stats);
    tid_stats = (((((((((((&raw mut (((*(pdev)).stats).tid_stats).tid_tx_stats)) as *mut [cdp_tid_tx_stats; 9])).wrapping_offset(((*(tx_q)).ring_id) as isize))) as *mut cdp_tid_tx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_tx_stats);
    { let __lp = ((((((&raw mut (*(tid_stats)).swdrop_cnt)) as *mut u64)).wrapping_offset((drop_code) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return nbuf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 3583
#[inline(always)]
unsafe extern "C" fn dp_tdls_tx_comp_free_buff(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s) -> i32 {
    if ((((*(desc)).flags) & ((((256 as i32)) as u32)))) != 0 {
        dp_non_std_htt_tx_comp_free_buff(soc, desc);
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 3600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_free_buf(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s, mut delayed_free: bool) -> *mut sk_buff {
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut r#type: u32 = 0 as u32;
    let mut msdu_ext_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut iova: u64 = 0 as u64;
    let mut frag_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_nbuf_free: {
        nbuf = (*(desc)).nbuf;
        r#type = dp_tx_get_event_type((*(desc)).flags);
        if (!(!(nbuf).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        if (!((dp_tdls_tx_comp_free_buff(soc, desc)) != 0)) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        if !((*(desc)).msdu_ext_desc).is_null() {
            if (hal_tx_ext_desc_get_tso_enable((*((*(desc)).msdu_ext_desc)).vaddr)) != 0 {
                dp_tx_desc_history_add(soc, (*(desc)).dma_addr, (*(desc)).nbuf, (*(desc)).id, (((7 as i32)) as u32));
                dp_tx_tso_seg_history_add(soc, (*((*(desc)).msdu_ext_desc)).tso_desc, (*(desc)).nbuf, (*(desc)).id, r#type);
                dp_tx_tso_unmap_segment(soc, (*((*(desc)).msdu_ext_desc)).tso_desc, (*((*(desc)).msdu_ext_desc)).tso_num_desc);
                break '__lbl_nbuf_free;
            }
            if core::hint::unlikely((((((*(desc)).frm_type) as i32)) == ((2 as i32)))) {
                msdu_ext_desc = (*((*(desc)).msdu_ext_desc)).vaddr;
                qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, nbuf, (((1 as i32)) as u32), ((qdf_nbuf_headlen(nbuf)) as i32));
                {
                    i = (((1 as i32)) as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                        hal_tx_ext_desc_get_frag_info(msdu_ext_desc, ((i) as u8), (((&raw mut (iova))) as *mut u64), (((&raw mut (frag_len))) as *mut u32));
                        if (((!((iova) != 0))) || ((!((frag_len) != 0)))) {
                            break '__kf_loop_1;
                        }
                        qdf_mem_unmap_page((*(soc)).osdev, iova, ((frag_len) as u64), (((1 as i32)) as u32));
                    }
                }
                break '__lbl_nbuf_free;
            }
        }
        if ((((((*(desc)).flags) & ((((128 as i32)) as u32)))) != 0) && ((((qdf_nbuf_is_cloned(nbuf)) as i32)) != 0)) {
            break '__lbl_nbuf_free;
        }
        dp_tx_desc_history_add(soc, (*(desc)).dma_addr, (*(desc)).nbuf, (*(desc)).id, r#type);
        dp_tx_unmap(soc, desc);
        if ((((*(desc)).flags) & ((((1024 as i32)) as u32)))) != 0 {
            return dp_mesh_tx_comp_free_buff(soc, desc, delayed_free);
        }
        if dp_tx_traffic_end_indication_enq_ind_pkt(soc, desc, nbuf) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
    } // label: nbuf_free
    if delayed_free {
        return nbuf;
    }
    qdf_nbuf_free(nbuf);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 3686
#[inline(always)]
unsafe extern "C" fn dp_tx_sg_unmap_buf(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut cur_idx: u32 = 0 as u32;
    let mut seg: *mut dp_tx_seg_info_s = (((*(msdu_info)).u).sg_info).curr_seg;
    qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, nbuf, (((1 as i32)) as u32), ((qdf_nbuf_headlen(nbuf)) as i32));
    {
        cur_idx = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cur_idx; let __nv = (__old).wrapping_add(1); cur_idx = __nv; __old }; }
            if !(((cur_idx) < ((((*(seg)).frag_cnt) as u32)))) { break '__kf_loop_1; }
            qdf_mem_unmap_page((*(soc)).osdev, ((((((*((((&raw mut (*(seg)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((cur_idx) as isize))).paddr_lo) as u64)) | (((((((*((((&raw mut (*(seg)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((cur_idx) as isize))).paddr_hi) as u64)) << (((32 as i32)) as u32)))), ((((*((((&raw mut (*(seg)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((cur_idx) as isize))).len) as u64), (((1 as i32)) as u32));
        }
    }
}

// source line 3707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send_msdu_multiple(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> *mut sk_buff {
    let mut i: u32 = 0 as u32;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut is_cce_classified: bool = false;
    let mut status: u32 = 0 as u32;
    let mut htt_tcl_metadata: u16 = 0 as u16;
    let mut tx_q: *mut dp_tx_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_queue);
    let mut tid_stats: *mut cdp_tid_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
    let mut prep_desc_fail: u8 = 0 as u8;
    let mut hw_enq_fail: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_done: {
        pdev = (*(vdev)).pdev;
        soc = (*(pdev)).soc;
        is_cce_classified = ((0 as i32)) != 0;
        htt_tcl_metadata = (0 as u16);
        tx_q = (((&raw mut (*(msdu_info)).tx_queue)) as *mut dp_tx_queue);
        tid_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
        prep_desc_fail = (0 as u8);
        hw_enq_fail = (0 as u8);
        if (((*(msdu_info)).frm_type) == ((((4 as i32)) as u32))) {
            nbuf = (*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf;
        }
        i = (0 as u32);
        '__kf_loop_1: while ((i) < ((*(msdu_info)).num_seg)) {
            tx_desc = dp_tx_prepare_desc(vdev, nbuf, msdu_info, (*(tx_q)).desc_pool_id);
            if (!(!(tx_desc).is_null())) {
                if (((*(msdu_info)).frm_type) == ((((4 as i32)) as u32))) {
                    { let __old = prep_desc_fail; let __nv = (__old).wrapping_add(1); prep_desc_fail = __nv; __old };
                    dp_tx_me_free_buf(pdev, ((((((*((((&raw mut (*((((*(msdu_info)).u).sg_info).curr_seg)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).vaddr) as *mut core::ffi::c_void)) as *mut dp_tx_me_buf_t));
                    if ((((prep_desc_fail) as u32)) == ((*(msdu_info)).num_seg)) {
                        qdf_nbuf_unmap((*(soc)).osdev, (*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf, (((1 as i32)) as u32));
                    }
                    qdf_nbuf_free((*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf);
                    if !((*((((*(msdu_info)).u).sg_info).curr_seg)).next).is_null() {
                        (((*(msdu_info)).u).sg_info).curr_seg = (*((((*(msdu_info)).u).sg_info).curr_seg)).next;
                        nbuf = (*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf;
                    }
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    continue '__kf_loop_1;
                }
                if (((*(msdu_info)).frm_type) == ((((1 as i32)) as u32))) {
                    dp_tx_tso_seg_history_add(soc, (((*(msdu_info)).u).tso_info).curr_seg, nbuf, (0 as u32), (((4 as i32)) as u32));
                    dp_tx_tso_unmap_segment(soc, (((*(msdu_info)).u).tso_info).curr_seg, (((*(msdu_info)).u).tso_info).tso_num_seg_list);
                    if !((*((((*(msdu_info)).u).tso_info).curr_seg)).next).is_null() {
                        (((*(msdu_info)).u).tso_info).curr_seg = (*((((*(msdu_info)).u).tso_info).curr_seg)).next;
                        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                        continue '__kf_loop_1;
                    }
                }
                if (((*(msdu_info)).frm_type) == ((((2 as i32)) as u32))) {
                    dp_tx_sg_unmap_buf(soc, nbuf, msdu_info);
                }
                break '__lbl_done;
            }
            if (((*(msdu_info)).frm_type) == ((((4 as i32)) as u32))) {
                (*((*(tx_desc)).msdu_ext_desc)).me_buffer = ((((*((((&raw mut (*((((*(msdu_info)).u).sg_info).curr_seg)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).vaddr) as *mut dp_tx_me_buf_t);
                { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
            }
            if is_cce_classified {
                { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            }
            htt_tcl_metadata = (*(vdev)).htt_tcl_metadata;
            if ((*(msdu_info)).exception_fw) != 0 {
                {
                    { let __old = htt_tcl_metadata; let __nv = (__old | ((((2 as i32)) as u16))); htt_tcl_metadata = __nv; __nv };
                }
            }
            dp_tx_is_hp_update_required(i, msdu_info);
            if (((*(msdu_info)).frm_type) == ((((1 as i32)) as u32))) {
                if !((*((((*(msdu_info)).u).tso_info).curr_seg)).next).is_null() {
                    (((*(msdu_info)).u).tso_info).curr_seg = (*((((*(msdu_info)).u).tso_info).curr_seg)).next;
                    qdf_nbuf_inc_users(nbuf);
                }
            }
            dp_tx_update_mcast_param((((65534 as i32)) as u16), (((&raw mut (htt_tcl_metadata))) as *mut u16), vdev, msdu_info);
            status = ((((*(soc)).arch_ops).tx_hw_enqueue).unwrap_unchecked())(soc, vdev, tx_desc, htt_tcl_metadata, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_exception_metadata), msdu_info);
            dp_tx_check_and_flush_hp(soc, status, msdu_info);
            if ((status) != ((0 as u32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Tx_hw_enqueue Fail tx_desc %pK queue %d\0".as_ptr()) as *const u8), ((b"dp_tx_send_msdu_multiple\0".as_ptr()) as *const u8), tx_desc, (((*(tx_q)).ring_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                dp_tx_get_tid(vdev, nbuf, msdu_info);
                tid_stats = (((((((((((&raw mut (((*(pdev)).stats).tid_stats).tid_tx_stats)) as *mut [cdp_tid_tx_stats; 9])).wrapping_offset(((*(tx_q)).ring_id) as isize))) as *mut cdp_tid_tx_stats)).wrapping_offset(((*(msdu_info)).tid) as isize))) as *mut cdp_tid_tx_stats);
                { let __lp = ((((((&raw mut (*(tid_stats)).swdrop_cnt)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*(msdu_info)).frm_type) == ((((4 as i32)) as u32))) {
                    { let __old = hw_enq_fail; let __nv = (__old).wrapping_add(1); hw_enq_fail = __nv; __old };
                    if ((((hw_enq_fail) as u32)) == ((*(msdu_info)).num_seg)) {
                        qdf_nbuf_unmap((*(soc)).osdev, (*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf, (((1 as i32)) as u32));
                    }
                    qdf_nbuf_free((*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf);
                    dp_tx_desc_release(soc, tx_desc, (*(tx_q)).desc_pool_id);
                    if !((*((((*(msdu_info)).u).sg_info).curr_seg)).next).is_null() {
                        (((*(msdu_info)).u).sg_info).curr_seg = (*((((*(msdu_info)).u).sg_info).curr_seg)).next;
                        nbuf = (*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf;
                    } else {
                        break '__kf_loop_1;
                    }
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    continue '__kf_loop_1;
                }
                if (((((*(msdu_info)).frm_type) == ((((1 as i32)) as u32)))) && (!((((*(msdu_info)).u).tso_info).curr_seg).is_null())) {
                    dp_tx_comp_free_buf(soc, tx_desc, ((0 as i32)) != 0);
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    dp_tx_desc_release(soc, tx_desc, (*(tx_q)).desc_pool_id);
                    continue '__kf_loop_1;
                }
                if (((*(msdu_info)).frm_type) == ((((2 as i32)) as u32))) {
                    dp_tx_sg_unmap_buf(soc, nbuf, msdu_info);
                }
                dp_tx_desc_release(soc, tx_desc, (*(tx_q)).desc_pool_id);
                break '__lbl_done;
            }
            dp_tx_update_ts_on_enqueued(vdev, msdu_info, tx_desc);
            if (((((*(msdu_info)).frm_type) == ((((2 as i32)) as u32)))) || ((((*(msdu_info)).frm_type) == ((((4 as i32)) as u32))))) {
                if !((*((((*(msdu_info)).u).sg_info).curr_seg)).next).is_null() {
                    (((*(msdu_info)).u).sg_info).curr_seg = (*((((*(msdu_info)).u).sg_info).curr_seg)).next;
                    nbuf = (*((((*(msdu_info)).u).sg_info).curr_seg)).nbuf;
                } else {
                    break '__kf_loop_1;
                }
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    } // label: done
    return nbuf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 3963
unsafe extern "C" fn dp_tx_prepare_sg(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut seg_info: *mut dp_tx_seg_info_s, mut msdu_info: *mut dp_tx_msdu_info_s) -> *mut sk_buff {
    let mut cur_frag: u32 = 0 as u32;
    let mut nr_frags: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut paddr: u64 = 0 as u64;
    let mut sg_info: *mut dp_tx_sg_info_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_sg_info_s);
    let mut xmit_type: u8 = 0 as u8;
    '__lbl_map_err: {
        xmit_type = (*(msdu_info)).xmit_type;
        sg_info = (((&raw mut ((*(msdu_info)).u).sg_info)) as *mut dp_tx_sg_info_s);
        nr_frags = qdf_nbuf_get_nr_frags(nbuf);
        if (((0 as u32)) != (qdf_nbuf_map_nbytes_single((*(vdev)).osdev, nbuf, (((1 as i32)) as u32), ((qdf_nbuf_headlen(nbuf)) as i32)))) {
            qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dma map error\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_sg\0".as_ptr()) as *const u8));
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sg).dma_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            qdf_nbuf_free(nbuf);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        paddr = qdf_nbuf_mapped_paddr_get(nbuf);
        ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).paddr_lo = ((paddr) as u32);
        ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).paddr_hi = ((((paddr) >> (((32 as i32)) as u32))) as u16);
        ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).len = ((qdf_nbuf_headlen(nbuf)) as u16);
        ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).vaddr = ((((nbuf) as *mut core::ffi::c_void)) as *mut u8);
        {
            cur_frag = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cur_frag; let __nv = (__old).wrapping_add(1); cur_frag = __nv; __old }; }
                if !(((cur_frag) < (nr_frags))) { break '__kf_loop_1; }
                if (((0 as u32)) != (qdf_nbuf_frag_map((*(vdev)).osdev, nbuf, (0 as i32), (((1 as i32)) as u32), ((cur_frag) as i32)))) {
                    qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frag dma map error\0".as_ptr()) as *const u8), ((b"dp_tx_prepare_sg\0".as_ptr()) as *const u8));
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sg).dma_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_map_err;
                }
                paddr = qdf_nbuf_get_tx_frag_paddr(nbuf);
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((((cur_frag).wrapping_add((((1 as i32)) as u32)))) as isize))).paddr_lo = ((paddr) as u32);
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((((cur_frag).wrapping_add((((1 as i32)) as u32)))) as isize))).paddr_hi = ((((paddr) >> (((32 as i32)) as u32))) as u16);
                ((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((((cur_frag).wrapping_add((((1 as i32)) as u32)))) as isize))).len = ((qdf_nbuf_get_frag_size(nbuf, cur_frag)) as u16);
            }
        }
        (*(seg_info)).frag_cnt = ((((cur_frag).wrapping_add((((1 as i32)) as u32)))) as u16);
        (*(seg_info)).total_len = ((qdf_nbuf_len(nbuf)) as u16);
        (*(seg_info)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_seg_info_s);
        (*(sg_info)).curr_seg = seg_info;
        (*(msdu_info)).frm_type = (((2 as i32)) as u32);
        (*(msdu_info)).num_seg = (((1 as i32)) as u32);
        return nbuf;
    } // label: map_err
    qdf_nbuf_mapped_paddr_set(nbuf, ((((((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).paddr_lo) as u64)) | (((((((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).paddr_hi) as u64)) << (((32 as i32)) as u32)))));
    qdf_nbuf_unmap_nbytes_single((*(vdev)).osdev, nbuf, (((1 as i32)) as u32), ((((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset(((0 as i32)) as isize))).len) as i32));
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (cur_frag))) { break '__kf_loop_2; }
            qdf_mem_unmap_page((*(vdev)).osdev, ((((((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).paddr_lo) as u64)) | (((((((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).paddr_hi) as u64)) << (((32 as i32)) as u32)))), ((((*((((&raw mut (*(seg_info)).frags)) as *mut dp_tx_frag_info_s)).wrapping_offset((i) as isize))).len) as u64), (((1 as i32)) as u32));
        }
    }
    qdf_nbuf_free(nbuf);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 4051
unsafe extern "C" fn dp_tx_add_tx_sniffer_meta_data(mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s, mut ppdu_cookie: u16) {
    let mut meta_data: *mut htt_tx_msdu_desc_ext2_t = (((((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut htt_tx_msdu_desc_ext2_t);
    qdf_mem_zero(((meta_data) as *mut core::ffi::c_void), (((36u64)) as u32));
    {
        { let __lp = ((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((((ppdu_cookie) as i32)) & ((!((65535 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (4065 as i32), ((b"!((ppdu_cookie) & ~((HTT_TX_MSDU_EXT2_DESC_HOST_OPAQUE_COOKIE_M) >> (HTT_TX_MSDU_EXT2_DESC_HOST_OPAQUE_COOKIE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = ((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ppdu_cookie) as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(msdu_info)).exception_fw = (((1 as i32)) as u8);
    (*(msdu_info)).is_tx_sniffer = (((1 as i32)) as u8);
}

// source line 4156
unsafe extern "C" fn dp_tx_extract_mesh_meta_data(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> *mut sk_buff {
    return nbuf;
}

// source line 4171
unsafe extern "C" fn dp_check_exc_metadata(mut tx_exc: *mut cdp_tx_exception_metadata) -> bool {
    let mut invalid_tid: bool = (((((((*(tx_exc)).tid) as i32)) >= ((17 as i32)))) && ((((((*(tx_exc)).tid) as i32)) != ((31 as i32)))));
    let mut invalid_encap_type: bool = (((((((*(tx_exc)).tx_encap_type) as i32)) > ((5 as i32)))) && ((((((*(tx_exc)).tx_encap_type) as i32)) != ((6 as i32)))));
    let mut invalid_sec_type: bool = (((((*(tx_exc)).sec_type) > ((((11 as i32)) as u32)))) && ((((*(tx_exc)).sec_type) != ((((12 as i32)) as u32)))));
    let mut invalid_cookie: bool = ((((((cdp_tx_exception_metadata::__bf_get_is_tx_sniffer(((tx_exc) as *const cdp_tx_exception_metadata))) as i32)) == ((1 as i32)))) && ((((((*(tx_exc)).ppdu_cookie) as i32)) == ((0 as i32)))));
    if (cdp_tx_exception_metadata::__bf_get_is_intrabss_fwd(((tx_exc) as *const cdp_tx_exception_metadata))) != 0 {
        return ((1 as i32)) != 0;
    }
    if (((((((((invalid_tid) as i32)) != 0) || ((((invalid_encap_type) as i32)) != 0))) || ((((invalid_sec_type) as i32)) != 0))) || ((((invalid_cookie) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_mcast_enhance(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) -> bool {
    return ((1 as i32)) != 0;
}

// source line 4259
#[inline(always)]
unsafe extern "C" fn dp_tx_mcast_drop(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4276
#[inline(always)]
unsafe extern "C" fn dp_tx_per_pkt_vdev_id_check(mut nbuf: *mut sk_buff, mut vdev: *mut dp_vdev) -> u32 {
    let mut dst_ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut eh: *mut qdf_ether_header_t = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
    if ((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0) || ((((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*((*((*(vdev)).pdev)).soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_tx_per_pkt_vdev_id_check\0".as_ptr()) as *const u8));
    dst_ast_entry = dp_peer_ast_hash_find_by_vdevid((*((*(vdev)).pdev)).soc, (((&raw mut (*(eh)).ether_dhost)) as *mut u8), (*(vdev)).vdev_id);
    if core::hint::unlikely((!(!(dst_ast_entry).is_null()))) {
        qdf_spin_unlock_bh((((&raw mut (*((*((*(vdev)).pdev)).soc)).ast_lock)) as *mut qdf_spinlock));
        return (((16 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*((*((*(vdev)).pdev)).soc)).ast_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 4315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_nawds_handler(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s, mut nbuf: *mut sk_buff, mut sa_peer_id: u16) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut nbuf_clone: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut peer_id: u16 = (((65534 as i32)) as u16);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut link_id: u8 = (0 as u8);
    if ((((sa_peer_id) as i32)) == ((65535 as i32))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_tx_nawds_handler\0".as_ptr()) as *const u8));
    {
        peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            txrx_peer = dp_get_txrx_peer(peer);
            if (!(!(txrx_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((!((dp_txrx_peer::__bf_get_bss_peer(((txrx_peer) as *const dp_txrx_peer))) != 0))) && ((((dp_txrx_peer::__bf_get_nawds_enabled(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0)) {
                peer_id = (*(peer)).peer_id;
                if (!(dp_peer_is_primary_link_peer(peer))) {
                    continue '__kf_loop_1;
                }
                if dp_peer_is_wds_ext_peer(txrx_peer) {
                    continue '__kf_loop_1;
                }
                if ((((sa_peer_id) as i32)) == ((((*(txrx_peer)).peer_id) as i32))) {
                    __qdf_trace_noop((((125 as i32)) as u32), ((b"multicast packet\0".as_ptr()) as *const u8));
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    continue '__kf_loop_1;
                }
                nbuf_clone = qdf_nbuf_clone(nbuf);
                if (!(!(nbuf_clone).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf clone failed\0".as_ptr()) as *const u8), ((b"dp_tx_nawds_handler\0".as_ptr()) as *const u8));
                    break '__kf_loop_1;
                }
                nbuf_clone = dp_tx_send_msdu_single(vdev, nbuf_clone, msdu_info, peer_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_exception_metadata));
                if !(nbuf_clone).is_null() {
                    __qdf_trace_noop((((125 as i32)) as u32), ((b"pkt send failed\0".as_ptr()) as *const u8));
                    qdf_nbuf_free(nbuf_clone);
                } else {
                    if ((((peer_id) as i32)) != ((65534 as i32))) {
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
}

// source line 4400
#[inline(always)]
unsafe extern "C" fn dp_tx_check_mesh_vdev(mut vdev: *mut dp_vdev, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> bool {
    if core::hint::unlikely(((*(vdev)).mesh_vdev) != 0) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send_exception(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut nbuf: *mut sk_buff, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> *mut sk_buff {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut msdu_info: dp_tx_msdu_info_s = core::mem::zeroed::<dp_tx_msdu_info_s>();
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut xmit_type: u8 = 0 as u8;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut seg_info: dp_tx_seg_info_s = core::mem::zeroed::<dp_tx_seg_info_s>();
    '__lbl_fail: {
        '__lbl_send_multiple: {
            soc = cdp_soc_t_to_dp_soc(soc_hdl);
            vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((19 as i32)) as u32));
            xmit_type = qdf_nbuf_get_vdev_xmit_type(nbuf);
            if core::hint::unlikely((!(!(vdev).is_null()))) {
                break '__lbl_fail;
            }
            pdev = (*(vdev)).pdev;
            if (!(!(pdev).is_null())) {
                break '__lbl_fail;
            }
            qdf_mem_zero((((((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s)) as *mut core::ffi::c_void), (((96u64)) as u32));
            if (!(!(tx_exc_metadata).is_null())) {
                break '__lbl_fail;
            }
            if core::hint::unlikely((((((dp_tx_wds_ext_check(tx_exc_metadata)) as i32)) != 0) && (((((*(pdev)).hmmc_tid_override_en) as i32)) != 0))) {
                eh = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
                if (!((((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
                    (msdu_info).tid = (*(pdev)).hmmc_tid;
                }
            } else {
                (msdu_info).tid = (*(tx_exc_metadata)).tid;
            }
            (msdu_info).xmit_type = xmit_type;
            __qdf_trace_noop((((69 as i32)) as u32), ((b"skb %pM\0".as_ptr()) as *const u8), (*(nbuf)).data);
            {
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                    }
                }
            }
            dp_tx_get_queue(vdev, nbuf, (((&raw mut (msdu_info).tx_queue)) as *mut dp_tx_queue));
            dp_tx_override_flow_pool_id(soc, vdev, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
            dp_tx_update_proto_stats(vdev, nbuf, ((msdu_info).tx_queue).desc_pool_id, (((5 as i32)) as u8));
            if core::hint::unlikely((!(dp_check_exc_metadata(tx_exc_metadata)))) {
                qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters in exception path\0".as_ptr()) as *const u8), ((b"dp_tx_send_exception\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            if (((((*(tx_exc_metadata)).peer_id) as i32)) != ((65535 as i32))) {
                peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                peer = dp_peer_get_ref_by_id((*((*(vdev)).pdev)).soc, (*(tx_exc_metadata)).peer_id, (((19 as i32)) as u32));
                if core::hint::unlikely((!(!(peer).is_null()))) {
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).invalid_peer_id_in_exc_path)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_fail;
                }
                dp_peer_unref_delete(peer, (((19 as i32)) as u32));
            }
            if dp_tx_check_mesh_vdev(vdev, tx_exc_metadata) {
                qdf_trace_msg((((125 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mesh mode is not supported in exception path\0".as_ptr()) as *const u8), ((b"dp_tx_send_exception\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            if (qdf_nbuf_is_tso(nbuf)) != 0 {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"TSO frame %pK\0".as_ptr()) as *const u8), vdev);
                {
                    {
                        if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                            { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).num_tso_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                            { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).num_tso_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
                if (dp_tx_prepare_tso(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s))) != 0 {
                    {
                        {
                            if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).dropped_host).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).dropped_host).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    break '__lbl_fail;
                }
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((msdu_info).num_seg).wrapping_sub((((1 as i32)) as u32)))) as u64)); *__lp = __nv; __nv };
                    }
                }
                break '__lbl_send_multiple;
            }
            if core::hint::unlikely(qdf_nbuf_is_nonlinear(nbuf)) {
                seg_info = { let mut __init: dp_tx_seg_info_s = core::mem::zeroed();
__init.nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
__init };
                nbuf = dp_tx_prepare_sg(vdev, nbuf, (((&raw mut (seg_info))) as *mut dp_tx_seg_info_s), (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
                if (!(!(nbuf).is_null())) {
                    break '__lbl_fail;
                }
                __qdf_trace_noop((((69 as i32)) as u32), ((b"non-TSO SG frame %pK\0".as_ptr()) as *const u8), vdev);
                {
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sg).sg_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sg).sg_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__lbl_send_multiple;
            }
            if core::hint::likely((cdp_tx_exception_metadata::__bf_get_is_tx_sniffer(((tx_exc_metadata) as *const cdp_tx_exception_metadata))) != 0) {
                {
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sniffer_rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sniffer_rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
                dp_tx_add_tx_sniffer_meta_data(vdev, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), (*(tx_exc_metadata)).ppdu_cookie);
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset((((msdu_info).tx_queue).desc_pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            if (((*(soc)).arch_ops).dp_tx_mlo_mcast_send).is_some() {
                nbuf = ((((*(soc)).arch_ops).dp_tx_mlo_mcast_send).unwrap_unchecked())(soc, vdev, nbuf, tx_exc_metadata);
                if (!(!(nbuf).is_null())) {
                    break '__lbl_fail;
                }
            }
            if core::hint::likely((cdp_tx_exception_metadata::__bf_get_is_intrabss_fwd(((tx_exc_metadata) as *const cdp_tx_exception_metadata))) != 0) {
                if core::hint::unlikely((*(vdev)).nawds_enabled) {
                    dp_tx_nawds_handler(soc, vdev, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), nbuf, (*(tx_exc_metadata)).peer_id);
                    {
                        {
                            if core::hint::likely(!(vdev).is_null()) {
                                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if core::hint::likely(!(vdev).is_null()) {
                                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                nbuf = dp_tx_send_msdu_single(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), (((65534 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_exception_metadata));
            } else {
                if dp_tx_exception_limit_check(vdev, xmit_type) {
                    break '__lbl_fail;
                }
                nbuf = dp_tx_send_msdu_single(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), (*(tx_exc_metadata)).peer_id, tx_exc_metadata);
            }
            dp_vdev_unref_delete(soc, vdev, (((19 as i32)) as u32));
            return nbuf;
        } // label: send_multiple
        nbuf = dp_tx_send_msdu_multiple(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
    } // label: fail
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((19 as i32)) as u32));
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"pkt send failed\0".as_ptr()) as *const u8));
    return nbuf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 4604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send_exception_vdev_id_check(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut nbuf: *mut sk_buff, mut tx_exc_metadata: *mut cdp_tx_exception_metadata) -> *mut sk_buff {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut xmit_type: u8 = 0 as u8;
    '__lbl_fail: {
        soc = cdp_soc_t_to_dp_soc(soc_hdl);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((19 as i32)) as u32));
        xmit_type = qdf_nbuf_get_vdev_xmit_type(nbuf);
        if core::hint::unlikely((!(!(vdev).is_null()))) {
            break '__lbl_fail;
        }
        if core::hint::unlikely(((dp_tx_per_pkt_vdev_id_check(nbuf, vdev)) == ((((16 as i32)) as u32)))) {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).fail_per_pkt_vdev_id_check)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__lbl_fail;
        }
        dp_vdev_unref_delete(soc, vdev, (((19 as i32)) as u32));
        return dp_tx_send_exception(soc_hdl, vdev_id, nbuf, tx_exc_metadata);
    } // label: fail
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((19 as i32)) as u32));
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"pkt send failed\0".as_ptr()) as *const u8));
    return nbuf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 4710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send_mesh(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut nbuf: *mut sk_buff) -> *mut sk_buff {
    return dp_tx_send(soc_hdl, vdev_id, nbuf);
}

// source line 4750
#[inline(always)]
unsafe extern "C" fn dp_vdev_tx_mark_to_fw(mut nbuf: *mut sk_buff, mut vdev: *mut dp_vdev) {
    if core::hint::unlikely((*(vdev)).to_fw) {
        __anon_rec_a55ed686e158::__bf_set_to_fw((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    }
}

// source line 4834
#[inline(always)]
unsafe extern "C" fn dp_tx_is_sw_tso_enable(mut soc: *mut dp_soc) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4840
#[inline(always)]
unsafe extern "C" fn dp_tx_sw_tso_handler(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 4848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut nbuf: *mut sk_buff) -> *mut sk_buff {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut peer_id: u16 = 0 as u16;
    let mut msdu_info: dp_tx_msdu_info_s = core::mem::zeroed::<dp_tx_msdu_info_s>();
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut end_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut xmit_type: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut nbuf_mesh: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut seg_info: dp_tx_seg_info_s = core::mem::zeroed::<dp_tx_seg_info_s>();
    let mut seg_info__1: dp_tx_seg_info_s = core::mem::zeroed::<dp_tx_seg_info_s>();
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut sa_peer_id: u16 = 0 as u16;
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    '__lbl_send_multiple: {
        '__lbl_send_single: {
            soc = cdp_soc_t_to_dp_soc(soc_hdl);
            peer_id = (((65535 as i32)) as u16);
            msdu_info = { let mut __init: dp_tx_msdu_info_s = core::mem::zeroed();
__init.frm_type = (0 as u32);
__init };
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
            end_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            if core::hint::unlikely(((((vdev_id) as i32)) >= ((6 as i32)))) {
                return nbuf;
            }
            vdev = (*((((&raw mut (*(soc)).vdev_id_map)) as *mut *mut dp_vdev)).wrapping_offset((vdev_id) as isize));
            if core::hint::unlikely((!(!(vdev).is_null()))) {
                return nbuf;
            }
            dp_tx_get_queue(vdev, nbuf, (((&raw mut (msdu_info).tx_queue)) as *mut dp_tx_queue));
            dp_tx_override_flow_pool_id(soc, vdev, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
            dp_tx_update_proto_stats(vdev, nbuf, ((msdu_info).tx_queue).desc_pool_id, (0 as u8));
            dp_tx_get_driver_ingress_ts(vdev, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), nbuf);
            dp_vdev_tx_mark_to_fw(nbuf, vdev);
            (msdu_info).tid = (((31 as i32)) as u8);
            xmit_type = qdf_nbuf_get_vdev_xmit_type(nbuf);
            (msdu_info).xmit_type = xmit_type;
            {
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                    }
                }
            }
            if core::hint::unlikely(((*(vdev)).mesh_vdev) != 0) {
                nbuf_mesh = dp_tx_extract_mesh_meta_data(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
                if (!(!(nbuf_mesh).is_null())) {
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"Extracting mesh metadata failed\0".as_ptr()) as *const u8));
                    return nbuf;
                }
                nbuf = nbuf_mesh;
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset((((msdu_info).tx_queue).desc_pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_tx_classify_tid(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
            if (qdf_nbuf_is_tso(nbuf)) != 0 {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"TSO frame %pK\0".as_ptr()) as *const u8), vdev);
                {
                    {
                        if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                            { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).num_tso_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                            { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).num_tso_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
                if dp_tx_is_sw_tso_enable(soc) {
                    status = dp_tx_sw_tso_handler(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
                    if ((status) == ((0 as u32))) {
                        qdf_nbuf_free(nbuf);
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    } else {
                        if ((status) != ((((2 as i32)) as u32))) {
                            {
                                if core::hint::likely(!(soc).is_null()) {
                                    { let __lp = ((&raw mut (((*(soc)).stats).tx).sw_tso_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                            return nbuf;
                        }
                    }
                }
                if (dp_tx_prepare_tso(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s))) != 0 {
                    {
                        {
                            if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).dropped_host).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                { let __lp = ((&raw mut ((((*((*(vdev)).pdev)).stats).tso_stats).dropped_host).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    return nbuf;
                }
                {
                    if core::hint::likely(!(vdev).is_null()) {
                        { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((msdu_info).num_seg).wrapping_sub((((1 as i32)) as u32)))) as u64)); *__lp = __nv; __nv };
                    }
                }
                break '__lbl_send_multiple;
            }
            if core::hint::unlikely(qdf_nbuf_is_nonlinear(nbuf)) {
                if ((((qdf_nbuf_get_nr_frags(nbuf)) > ((((5 as i32)) as u32)))) || ((((dp_tx_is_page_pool_enabled(soc)) as i32)) != 0)) {
                    if core::hint::unlikely((qdf_nbuf_linearize(nbuf)) != 0) {
                        return nbuf;
                    }
                } else {
                    seg_info = { let mut __init: dp_tx_seg_info_s = core::mem::zeroed();
__init.nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
__init };
                    if core::hint::unlikely(is_nbuf_frm_rmnet(nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s))) {
                        break '__lbl_send_single;
                    }
                    nbuf = dp_tx_prepare_sg(vdev, nbuf, (((&raw mut (seg_info))) as *mut dp_tx_seg_info_s), (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
                    if (!(!(nbuf).is_null())) {
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    }
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"non-TSO SG frame %pK\0".as_ptr()) as *const u8), vdev);
                    {
                        {
                            if core::hint::likely(!(vdev).is_null()) {
                                { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sg).sg_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if core::hint::likely(!(vdev).is_null()) {
                                { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).sg).sg_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    break '__lbl_send_multiple;
                }
            }
            if core::hint::unlikely((!(dp_tx_mcast_enhance(vdev, nbuf)))) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
            if core::hint::unlikely(dp_tx_mcast_drop(vdev, nbuf)) {
                return nbuf;
            }
            if core::hint::unlikely((((*(vdev)).tx_encap_type) == ((0 as u32)))) {
                seg_info__1 = { let mut __init: dp_tx_seg_info_s = core::mem::zeroed();
__init.nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
__init };
                nbuf = dp_tx_prepare_raw(vdev, nbuf, (((&raw mut (seg_info__1))) as *mut dp_tx_seg_info_s), (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
                if (!(!(nbuf).is_null())) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                }
                __qdf_trace_noop((((69 as i32)) as u32), ((b"Raw frame %pK\0".as_ptr()) as *const u8), vdev);
                break '__lbl_send_multiple;
            }
            if core::hint::unlikely((*(vdev)).nawds_enabled) {
                eh = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
                if ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0 {
                    sa_peer_id = (((65534 as i32)) as u16);
                    if (!((*(soc)).ast_offload_support)) {
                        ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
                        qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_tx_send\0".as_ptr()) as *const u8));
                        ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, (((&raw mut (*(eh)).ether_shost)) as *mut u8), (*((*(vdev)).pdev)).pdev_id);
                        if !(ast_entry).is_null() {
                            sa_peer_id = (*(ast_entry)).peer_id;
                        }
                        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
                    }
                    dp_tx_nawds_handler(soc, vdev, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), nbuf, sa_peer_id);
                }
                peer_id = (((65534 as i32)) as u16);
                {
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        } // label: send_single
        nbuf = dp_tx_send_msdu_single_wrapper(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), peer_id, end_nbuf);
        return nbuf;
    } // label: send_multiple
    nbuf = dp_tx_send_msdu_multiple(vdev, nbuf, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s));
    if core::hint::unlikely(((!(nbuf).is_null()) && ((((msdu_info).frm_type) == ((((5 as i32)) as u32)))))) {
        dp_tx_raw_prepare_unset((*((*(vdev)).pdev)).soc, nbuf);
    }
    return nbuf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 5064
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_send_vdev_id_check(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut nbuf: *mut sk_buff) -> *mut sk_buff {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut xmit_type: u8 = qdf_nbuf_get_vdev_xmit_type(nbuf);
    if core::hint::unlikely(((((vdev_id) as i32)) >= ((6 as i32)))) {
        return nbuf;
    }
    vdev = (*((((&raw mut (*(soc)).vdev_id_map)) as *mut *mut dp_vdev)).wrapping_offset((vdev_id) as isize));
    if core::hint::unlikely((!(!(vdev).is_null()))) {
        return nbuf;
    }
    if core::hint::unlikely(((dp_tx_per_pkt_vdev_id_check(nbuf, vdev)) == ((((16 as i32)) as u32)))) {
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).dropped).fail_per_pkt_vdev_id_check)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return nbuf;
    }
    return dp_tx_send(soc_hdl, vdev_id, nbuf);
}

// source line 5119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_proxy_arp(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) -> i32 {
    return (0 as i32);
}

// source line 5156
#[inline(always)]
unsafe extern "C" fn dp_tx_reinject_mlo_hdl(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff, mut reinject_reason: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 5189
#[inline(always)]
unsafe extern "C" fn dp_ipa_tx_opt_dp_ctrl_reinject(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff, mut reinject_reason: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 5198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_reinject_handler(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut status: *mut u8, mut reinject_reason: u8) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_id: u32 = (((65535 as i32)) as u32);
    let mut nbuf: *mut sk_buff = (*(tx_desc)).nbuf;
    let mut nbuf_copy: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_info: dp_tx_msdu_info_s = core::mem::zeroed::<dp_tx_msdu_info_s>();
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut xmit_type: u8 = qdf_nbuf_get_vdev_xmit_type(nbuf);
    __qdf_trace_noop((((125 as i32)) as u32), ((b"Tx reinject path\0".as_ptr()) as *const u8));
    {
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).reinject_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).reinject_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len((*(tx_desc)).nbuf)); *__lp = __nv; __nv };
            }
        }
    }
    if dp_tx_reinject_mlo_hdl(soc, vdev, tx_desc, nbuf, reinject_reason) {
        return;
    }
    if dp_ipa_tx_opt_dp_ctrl_reinject(soc, vdev, tx_desc, nbuf, reinject_reason) {
        return;
    }
    if core::hint::unlikely(((*(vdev)).mesh_vdev) != 0) {
        {
            qdf_nbuf_unmap((*((*((*(vdev)).pdev)).soc)).osdev, (*(tx_desc)).nbuf, (((1 as i32)) as u32));
            qdf_nbuf_free((*(tx_desc)).nbuf);
        }
    } else {
        qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_tx_reinject_handler\0".as_ptr()) as *const u8));
        {
            peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; peer = __v; __v }; }
                if !(!(peer).is_null()) { break '__kf_loop_1; }
                txrx_peer = dp_get_txrx_peer(peer);
                if (!(!(txrx_peer).is_null())) {
                    continue '__kf_loop_1;
                }
                if (((((((*(txrx_peer)).peer_id) as i32)) != ((65535 as i32)))) && ((((((dp_txrx_peer::__bf_get_bss_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0) && (((dp_tx_proxy_arp(vdev, nbuf)) == ((0 as i32))))))) {
                    peer_id = (((65534 as i32)) as u32);
                    nbuf_copy = qdf_nbuf_copy(nbuf);
                    if (!(!(nbuf_copy).is_null())) {
                        __qdf_trace_noop((((125 as i32)) as u32), ((b"nbuf copy failed\0".as_ptr()) as *const u8));
                        break '__kf_loop_1;
                    }
                    qdf_mem_zero((((((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s)) as *mut core::ffi::c_void), (((96u64)) as u32));
                    dp_tx_get_queue(vdev, nbuf, (((&raw mut (msdu_info).tx_queue)) as *mut dp_tx_queue));
                    (msdu_info).xmit_type = qdf_nbuf_get_vdev_xmit_type(nbuf);
                    nbuf_copy = dp_tx_send_msdu_single(vdev, nbuf_copy, (((&raw mut (msdu_info))) as *mut dp_tx_msdu_info_s), ((peer_id) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_exception_metadata));
                    if !(nbuf_copy).is_null() {
                        __qdf_trace_noop((((125 as i32)) as u32), ((b"pkt send failed\0".as_ptr()) as *const u8));
                        qdf_nbuf_free(nbuf_copy);
                    }
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        qdf_nbuf_unmap_nbytes_single((*(vdev)).osdev, nbuf, (((1 as i32)) as u32), (((*(nbuf)).len) as i32));
        qdf_nbuf_free(nbuf);
    }
    dp_tx_desc_release(soc, tx_desc, (*(tx_desc)).pool_id);
}

// source line 5324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_inspect_handler(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut status: *mut u8) {
    let mut xmit_type: u8 = qdf_nbuf_get_vdev_xmit_type((*(tx_desc)).nbuf);
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"%s Tx inspect path\0".as_ptr()) as *const u8), ((b"dp_tx_inspect_handler\0".as_ptr()) as *const u8));
    {
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).inspect_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).inspect_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len((*(tx_desc)).nbuf)); *__lp = __nv; __nv };
            }
        }
    }
    {
        qdf_nbuf_unmap((*(soc)).osdev, (*(tx_desc)).nbuf, (((1 as i32)) as u32));
        qdf_nbuf_free((*(tx_desc)).nbuf);
    }
    dp_tx_desc_release(soc, tx_desc, (*(tx_desc)).pool_id);
}

// source line 5367
unsafe extern "C" fn dp_tx_comp_fill_tx_completion_stats(mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status) {
}

// source line 5397
unsafe extern "C" fn dp_tx_update_peer_sawf_stats(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer, mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut tid: u8) {
}

// source line 5524
#[inline(always)]
unsafe extern "C" fn dp_tx_update_peer_delay_stats(mut txrx_peer: *mut dp_txrx_peer, mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut ring_id: u8) {
}

// source line 5709
unsafe extern "C" fn dp_tx_update_peer_jitter_stats(mut txrx_peer: *mut dp_txrx_peer, mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut ring_id: u8) {
}

// source line 5741
#[inline(always)]
unsafe extern "C" fn dp_update_tx_delay_stats(mut vdev: *mut dp_vdev, mut delay: u32, mut tid: u8, mut mode: u8, mut ring_id: u8, mut delay_in_us: bool) {
    let mut tstats: *mut cdp_tid_tx_stats = (((((((((((&raw mut (((*((*(vdev)).pdev)).stats).tid_stats).tid_tx_stats)) as *mut [cdp_tid_tx_stats; 9])).wrapping_offset((ring_id) as isize))) as *mut cdp_tid_tx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_tx_stats);
    dp_update_delay_stats(tstats, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_rx_stats), delay, tid, mode, ring_id, delay_in_us);
}

// source line 5809
#[inline(always)]
unsafe extern "C" fn dp_update_tx_delay_jitter_stats(mut vdev: *mut dp_vdev, mut tid: u8, mut ring_id: u8) {
}

// source line 5815
#[inline(always)]
unsafe extern "C" fn dp_tx_update_delay_hist(mut vdev: *mut dp_vdev, mut ul_delay: u32) {
}

// source line 5820
#[inline(always)]
unsafe extern "C" fn dp_tx_print_ul_delay_hist(mut vdev: *mut dp_vdev) {
}

// source line 5825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_compute_delay(mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut tid: u8, mut ring_id: u8) {
    let mut current_timestamp: i64 = 0 as i64;
    let mut timestamp_ingress: i64 = 0 as i64;
    let mut timestamp_hw_enqueue: i64 = 0 as i64;
    let mut sw_enqueue_delay: u32 = 0 as u32;
    let mut fwhw_transmit_delay: u32 = 0 as u32;
    let mut interframe_delay: u32 = 0 as u32;
    let mut fwhw_transmit_delay_us: u32 = 0 as u32;
    if ((core::hint::likely((!((*((*(vdev)).pdev)).delay_stats_flag)))) && (core::hint::likely((!((dp_is_vdev_tx_delay_stats_enabled(vdev)) != 0))))) {
        return;
    }
    if (dp_is_vdev_tx_delay_stats_enabled(vdev)) != 0 {
        fwhw_transmit_delay_us = ((((qdf_ktime_to_us(qdf_ktime_real_get())).wrapping_sub(qdf_ktime_to_us((*(tx_desc)).timestamp)))) as u32);
        dp_update_tx_delay_stats(vdev, fwhw_transmit_delay_us, tid, (((2 as i32)) as u8), ring_id, ((1 as i32)) != 0);
        return;
    }
    current_timestamp = qdf_ktime_to_ms(qdf_ktime_real_get());
    timestamp_hw_enqueue = qdf_ktime_to_ms((*(tx_desc)).timestamp);
    fwhw_transmit_delay = ((((current_timestamp).wrapping_sub(timestamp_hw_enqueue))) as u32);
    if (!((timestamp_hw_enqueue) != 0)) {
        return;
    }
    dp_update_tx_delay_stats(vdev, fwhw_transmit_delay, tid, (((2 as i32)) as u8), ring_id, ((0 as i32)) != 0);
    timestamp_ingress = ((qdf_nbuf_get_timestamp((*(tx_desc)).nbuf)) as i64);
    sw_enqueue_delay = ((((timestamp_hw_enqueue).wrapping_sub(timestamp_ingress))) as u32);
    interframe_delay = ((((((timestamp_ingress) as u64)).wrapping_sub((*(vdev)).prev_tx_enq_tstamp))) as u32);
    dp_update_tx_delay_stats(vdev, sw_enqueue_delay, tid, (0 as u8), ring_id, ((0 as i32)) != 0);
    dp_update_tx_delay_stats(vdev, interframe_delay, tid, (((1 as i32)) as u8), ring_id, ((0 as i32)) != 0);
    (*(vdev)).prev_tx_enq_tstamp = ((timestamp_ingress) as u64);
}

// source line 5901
#[inline(always)]
unsafe extern "C" fn dp_update_no_ack_stats(mut nbuf: *mut sk_buff, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8) {
    let mut subtype: u32 = (0 as u32);
    if ((subtype) != ((0 as u32))) {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).no_ack_count)) as *mut u32)).wrapping_offset((subtype) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 5916
#[inline(always)]
unsafe extern "C" fn dp_tx_get_mpdu_retry_threshold(mut txrx_peer: *mut dp_txrx_peer) -> u8 {
    return (*(txrx_peer)).mpdu_retry_threshold;
}

// source line 5959
unsafe extern "C" fn dp_update_tx_nss(mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8) {
}

// source line 5975
#[inline(always)]
unsafe extern "C" fn dp_tx_update_peer_extd_stats(mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8) {
    let mut mcs: u8 = 0 as u8;
    let mut pkt_type: u8 = 0 as u8;
    let mut dst_mcs_idx: u8 = 0 as u8;
    let mut retry_threshold: u8 = dp_tx_get_mpdu_retry_threshold(txrx_peer);
    mcs = ((hal_tx_completion_status::__bf_get_mcs(((ts) as *const hal_tx_completion_status))) as u8);
    pkt_type = ((hal_tx_completion_status::__bf_get_pkt_type(((ts) as *const hal_tx_completion_status))) as u8);
    pkt_type = (((if ((((pkt_type) as i32)) >= ((9 as i32))) { (((6 as i32)) as u32) } else { (*((((&raw const (hal_2_dp_pkt_type_map))) as *const u32)).wrapping_offset((pkt_type) as isize)) })) as u8);
    dst_mcs_idx = dp_get_mcs_array_index_by_pkt_type_mcs(((pkt_type) as u32), ((mcs) as u32));
    if (((17 as i32)) != (((dst_mcs_idx) as i32))) {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pkt_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((dst_mcs_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).sgi_count)) as *mut u32)).wrapping_offset((hal_tx_completion_status::__bf_get_sgi(((ts) as *const hal_tx_completion_status))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).bw)) as *mut u32)).wrapping_offset((hal_tx_completion_status::__bf_get_bw(((ts) as *const hal_tx_completion_status))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).last_ack_rssi = hal_tx_completion_status::__bf_get_ack_frame_rssi(((ts) as *const hal_tx_completion_status));
            }
        }
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((((((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((if ((((((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32)) == ((0 as i32)))) || (((((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32)) == ((3 as i32))))) { (0 as i32) } else { (if ((((((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32)) == ((1 as i32)))) || (((((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32)) == ((2 as i32))))) { (1 as i32) } else { (if ((((((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32)) == ((4 as i32)))) || (((((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32)) == ((5 as i32))))) { (2 as i32) } else { (3 as i32) }) }) })) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((((hal_tx_completion_status::__bf_get_stbc(((ts) as *const hal_tx_completion_status))) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).stbc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if (((((hal_tx_completion_status::__bf_get_ldpc(((ts) as *const hal_tx_completion_status))) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).ldpc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((1 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    dp_update_tx_nss(ts, txrx_peer, link_id);
    if (hal_tx_completion_status::__bf_get_first_msdu(((ts) as *const hal_tx_completion_status))) != 0 {
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((1 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).retries_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        if (!((retry_threshold) != 0)) {
            return;
        }
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > (((retry_threshold) as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).extd_stats).tx).mpdu_success_with_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((qdf_do_div(((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as u64), ((retry_threshold) as u32))) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 6031
#[inline(always)]
unsafe extern "C" fn dp_tx_get_link_id_from_ppdu_id(mut soc: *mut dp_soc, mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut vdev: *mut dp_vdev) -> u8 {
    let mut hw_link_id: u8 = (0 as u8);
    let mut ppdu_id: u32 = 0 as u32;
    let mut link_id_offset: u8 = 0 as u8;
    let mut link_id_bits: u8 = 0 as u8;
    if (((!((dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) != 0))) || ((!((dp_pdev::__bf_get_link_peer_stats((((*(vdev)).pdev) as *const dp_pdev))) != 0)))) {
        return (0 as u8);
    }
    link_id_offset = (*(soc)).link_id_offset;
    link_id_bits = (*(soc)).link_id_bits;
    ppdu_id = hal_tx_completion_status::__bf_get_ppdu_id(((ts) as *const hal_tx_completion_status));
    hw_link_id = ((((((((ppdu_id) >> ((((link_id_offset) as i32)) as u32))) & ((((((((1 as i32)) << ((((link_id_bits) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))).wrapping_add((((1 as i32)) as u32)))) as u8);
    if ((((hw_link_id) as i32)) > ((4 as i32))) {
        hw_link_id = (0 as u8);
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((hw_link_id) as isize))).per_pkt_stats).tx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    }
    return hw_link_id;
}

// source line 6077
#[inline(always)]
unsafe extern "C" fn dp_tx_check_broadcast_packet(mut tx_desc: *mut dp_tx_desc_s, mut nbuf: *mut sk_buff) -> bool {
    let mut eh: *mut qdf_ether_header_t = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
    return (((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))));
}

// source line 6098
#[inline(always)]
unsafe extern "C" fn dp_update_mcast_stats(mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8, mut length: u32, mut nbuf: *mut sk_buff) {
    if (__anon_rec_a55ed686e158::__bf_get_is_mcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) != 0 {
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 6126
#[inline(always)]
unsafe extern "C" fn dp_tx_update_peer_stats(mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut ring_id: u8, mut link_id: u8) {
    let mut pdev: *mut dp_pdev = (*((*(txrx_peer)).vdev)).pdev;
    let mut vdev: *mut dp_vdev = (*(txrx_peer)).vdev;
    let mut tid: u8 = ((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as u8);
    let mut length: u32 = 0 as u32;
    let mut tid_stats: *mut cdp_tid_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_tx_stats);
    if (!(!(pdev).is_null())) {
        return;
    }
    length = dp_tx_get_pkt_len(tx_desc);
    if core::hint::unlikely((((((dp_txrx_peer::__bf_get_bss_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0) && ((((*(vdev)).opmode) == ((((1 as i32)) as u32)))))) {
        if ((((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32)) != ((1 as i32))) {
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            if (((((*((*(txrx_peer)).vdev)).tx_encap_type) == ((((2 as i32)) as u32)))) && ((((dp_tx_check_broadcast_packet(tx_desc, (*(tx_desc)).nbuf)) as i32)) != 0)) {
                {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
        }
    } else {
        {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).ucast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).ucast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
        if ((((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32)) == ((0 as i32))) {
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).tx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).tx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            __qdf_trace_noop_ret((((69 as i32)) as u32), ((b"peer %d comp from link %d\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32), ((link_id) as i32));
            if core::hint::unlikely((dp_txrx_peer::__bf_get_in_twt(((txrx_peer) as *const dp_txrx_peer))) != 0) {
                {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).tx_success_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).tx_success_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
            dp_update_mcast_stats(txrx_peer, link_id, length, (*(tx_desc)).nbuf);
        }
    }
    if core::hint::unlikely(((((tid) as i32)) >= ((9 as i32)))) {
        tid = (((8 as i32)) as u8);
    }
    tid_stats = (((((((((((&raw mut (((*(pdev)).stats).tid_stats).tid_tx_stats)) as *mut [cdp_tid_tx_stats; 9])).wrapping_offset((ring_id) as isize))) as *mut cdp_tid_tx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_tx_stats);
    if ((((hal_tx_completion_status::__bf_get_release_src(((ts) as *const hal_tx_completion_status))) as i32)) != ((0 as i32))) {
        __qdf_trace_noop_ret((((69 as i32)) as u32), ((b"Release source:%d is not from TQM\0".as_ptr()) as *const u8), ((hal_tx_completion_status::__bf_get_release_src(((ts) as *const hal_tx_completion_status))) as i32));
        {
            {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).release_src_not_tqm)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        return;
    }
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((&raw mut ((*(txrx_peer)).comp_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((&raw mut ((*(txrx_peer)).comp_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
            }
        }
    }
    if ((core::hint::unlikely((*(pdev)).delay_stats_flag)) || (core::hint::unlikely((dp_is_vdev_tx_delay_stats_enabled((*(txrx_peer)).vdev)) != 0))) {
        dp_tx_compute_delay((*(txrx_peer)).vdev, tx_desc, tid, ring_id);
        dp_update_tx_delay_jitter_stats((*(txrx_peer)).vdev, tid, ring_id);
    }
    if ((((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32)) < ((15 as i32))) {
        { let __lp = ((((((&raw mut (*(tid_stats)).tqm_status_cnt)) as *mut u64)).wrapping_offset((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (hal_tx_completion_status::__bf_get_first_msdu(((ts) as *const hal_tx_completion_status))) != 0 {
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((1 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((1 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).total_mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)).wrapping_sub((1 as i32)))) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    }
    if core::hint::likely(((((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32)) == ((0 as i32)))) {
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((1 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((1 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).total_msdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)).wrapping_sub((1 as i32)))) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((2 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).multiple_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if (((((hal_tx_completion_status::__bf_get_ofdma(((ts) as *const hal_tx_completion_status))) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).ofdma)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if (((((hal_tx_completion_status::__bf_get_msdu_part_of_amsdu(((ts) as *const hal_tx_completion_status))) as i32)) != 0) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
                if (((!((hal_tx_completion_status::__bf_get_msdu_part_of_amsdu(((ts) as *const hal_tx_completion_status))) != 0))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
        ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).last_tx_ts = qdf_system_ticks();
        dp_tx_update_peer_extd_stats(ts, txrx_peer, link_id);
        return;
    }
    {
        if core::hint::likely(!(txrx_peer).is_null()) {
            { let __lp = ((&raw mut (*(txrx_peer)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    {
        {
            if ((((((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32)) > ((7 as i32)))) && (core::hint::likely(!(txrx_peer).is_null()))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).failed_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    dp_update_no_ack_stats((*(tx_desc)).nbuf, txrx_peer, link_id);
    match ((((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((((((&raw mut ((((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset(((0 as i32)) as isize))).per_pkt_stats).tx).tqm_rr_counter).tqm_rr_update).drop_stats)) as *mut u32)).wrapping_offset((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset(((0 as i32)) as isize))).per_pkt_stats).tx).tqm_rr_counter).tqm_rr_update).fw_rem_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((((((&raw mut ((((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).tqm_rr_counter).tqm_rr_update).drop_stats)) as *mut u32)).wrapping_offset((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).tx).tqm_rr_counter).tqm_rr_update).fw_rem_tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((((((&raw mut ((((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset(((0 as i32)) as isize))).per_pkt_stats).tx).tqm_rr_counter).tqm_rr_update).drop_stats)) as *mut u32)).wrapping_offset((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 6278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_get_link_id_from_ppdu_id_wrapper(mut soc: *mut dp_soc, mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut vdev: *mut dp_vdev) -> u8 {
    return dp_tx_get_link_id_from_ppdu_id(soc, ts, txrx_peer, vdev);
}

// source line 6288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_update_peer_stats_wrapper(mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut ring_id: u8, mut link_id: u8) {
    dp_tx_update_peer_stats(tx_desc, ts, txrx_peer, ring_id, link_id);
    return;
}

// source line 6360
#[inline(always)]
unsafe extern "C" fn dp_tx_notify_completion(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut netbuf: *mut sk_buff, mut status: u8) {
    let mut osif_dev: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tx_compl_cbk: Option<unsafe extern "C" fn(*mut sk_buff, *mut core::ffi::c_void, u16)> = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut core::ffi::c_void, u16)>::None);
    let mut flag: u16 = (((32 as u64)) as u16);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).osif_vdev).is_null())))) {
        return;
    }
    osif_dev = (((*(vdev)).osif_vdev) as *mut core::ffi::c_void);
    tx_compl_cbk = (*(vdev)).tx_comp;
    if ((((status) as i32)) == ((0 as i32))) {
        { let __old = flag; let __nv = (__old | ((((2 as u64)) as u16))); flag = __nv; __nv };
    }
    if (tx_compl_cbk).is_some() {
        ((tx_compl_cbk).unwrap_unchecked())(netbuf, osif_dev, flag);
    }
}

// source line 6476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_process_desc(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer) {
    let mut time_latency: u64 = (0 as u64);
    let mut peer_id: u16 = (((65535 as i32)) as u16);
    if core::hint::unlikely((!((!((*((*(desc)).pdev)).latency_capture_enable))))) {
        time_latency = ((((qdf_ktime_to_ms(qdf_ktime_real_get())).wrapping_sub(qdf_ktime_to_ms((*(desc)).timestamp)))) as u64);
    }
    dp_send_completion_to_pkt_capture(soc, desc, ts);
    if dp_tx_pkt_tracepoints_enabled() {
        qdf_trace_dp_packet((*(desc)).nbuf, (0 as u32), (if !((*(desc)).msdu_ext_desc).is_null() { (*((*(desc)).msdu_ext_desc)).tso_desc } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t) }), ((qdf_ktime_to_us((*(desc)).timestamp)) as u64), (*(desc)).tx_status);
    }
    if (((!(!((*(desc)).msdu_ext_desc).is_null()))) && ((!(((((*(desc)).flags) & ((((262144 as i32)) as u32)))) != 0)))) {
        dp_tx_enh_unmap(soc, desc);
        if !(txrx_peer).is_null() {
            peer_id = (*(txrx_peer)).peer_id;
        }
        if (((0 as u32)) == (dp_monitor_tx_add_to_comp_queue(soc, desc, ts, peer_id))) {
            return;
        }
        if (((0 as u32)) == (dp_get_completion_indication_for_stack(soc, (*(desc)).pdev, txrx_peer, ts, (*(desc)).nbuf, time_latency))) {
            return;
        }
    }
    { let __lp = ((&raw mut (*(desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 6544
#[inline(always)]
unsafe extern "C" fn dp_tx_update_connectivity_stats(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s, mut status: u8) {
    let mut osif_dev: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut stats_cbk: Option<unsafe extern "C" fn(*mut sk_buff, *mut core::ffi::c_void, u32, *mut u8)> = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut core::ffi::c_void, u32, *mut u8)>::None);
    let mut pkt_type: u8 = 0 as u8;
    if (((((((((!(!(vdev).is_null()))) || ((((*(vdev)).delete).pending) != 0))) || ((!(!((*(vdev)).osif_vdev).is_null()))))) || ((!(((*(vdev)).stats_cb).is_some()))))) || ((((*(vdev)).opmode) == ((((7 as i32)) as u32))))) {
        return;
    }
    osif_dev = (((*(vdev)).osif_vdev) as *mut core::ffi::c_void);
    stats_cbk = (*(vdev)).stats_cb;
    ((stats_cbk).unwrap_unchecked())((*(tx_desc)).nbuf, osif_dev, (((6 as i32)) as u32), (((&raw mut (pkt_type))) as *mut u8));
    if ((((status) as i32)) == ((0 as i32))) {
        ((stats_cbk).unwrap_unchecked())((*(tx_desc)).nbuf, osif_dev, (((7 as i32)) as u32), (((&raw mut (pkt_type))) as *mut u8));
    }
}

// source line 6588
#[inline(always)]
unsafe extern "C" fn dp_tx_adjust_enqueue_buffer_ts(mut ack_ts: u32, mut enqueue_ts: u32, mut base_delta_ts: u32) -> u32 {
    let mut ack_buffer_ts: u32 = 0 as u32;
    let mut ack_buffer_ts_bit29_31: u32 = 0 as u32;
    let mut adjusted_enqueue_ts: u32 = 0 as u32;
    ack_buffer_ts = ((ack_ts).wrapping_sub(base_delta_ts));
    ack_buffer_ts_bit29_31 = ((ack_buffer_ts) & ((3758096384 as u32)));
    adjusted_enqueue_ts = ((ack_buffer_ts_bit29_31) | (enqueue_ts));
    if core::hint::unlikely(((adjusted_enqueue_ts) > (ack_buffer_ts))) {
        { let __old = adjusted_enqueue_ts; let __nv = __old.wrapping_sub((((536870912 as u64)) as u32)); adjusted_enqueue_ts = __nv; __nv };
    }
    return adjusted_enqueue_ts;
}

// source line 6616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_compute_hw_delay_us(mut ts: *mut hal_tx_completion_status, mut delta_tsf: u32, mut delay_us: *mut u32) -> u32 {
    let mut buffer_ts: u32 = 0 as u32;
    let mut delay: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_end: {
        if (!(!(delay_us).is_null())) {
            return (((4 as i32)) as u32);
        }
        if (!((hal_tx_completion_status::__bf_get_valid(((ts) as *const hal_tx_completion_status))) != 0)) {
            return (((4 as i32)) as u32);
        }
        buffer_ts = ((((((hal_tx_completion_status::__bf_get_buffer_timestamp(((ts) as *const hal_tx_completion_status))) as i32)) << (((10 as i32)) as u32))) as u32);
        buffer_ts = dp_tx_adjust_enqueue_buffer_ts((*(ts)).tsf, buffer_ts, delta_tsf);
        delay = (((((*(ts)).tsf).wrapping_sub(buffer_ts))).wrapping_sub(delta_tsf));
        if core::hint::unlikely((((delay) & ((2147483648 as u32)))) != 0) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: delay = 0x%x (-ve)\nrelease_src = %d\nppdu_id = 0x%x\npeer_id = 0x%x\ntid = 0x%x\nrelease_reason = %d\ntsf = %u (0x%x)\nbuffer_timestamp = %u (0x%x)\ndelta_tsf = %u (0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_tx_compute_hw_delay_us\0".as_ptr()) as *const u8), delay, ((hal_tx_completion_status::__bf_get_release_src(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_ppdu_id(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_peer_id(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32), (*(ts)).tsf, (*(ts)).tsf, ((hal_tx_completion_status::__bf_get_buffer_timestamp(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_buffer_timestamp(((ts) as *const hal_tx_completion_status))) as i32), delta_tsf, delta_tsf);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            delay = (0 as u32);
            break '__lbl_end;
        }
        { let __old = delay; let __nv = (__old & ((((536870911 as i32)) as u32))); delay = __nv; __nv };
        if ((delay) > ((((16777216 as i32)) as u32))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ----------------------\nTx completion status:\n----------------------\nrelease_src = %d\nppdu_id = 0x%x\nrelease_reason = %d\ntsf = %u (0x%x)\nbuffer_timestamp = %u (0x%x)\ndelta_tsf = %u (0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_tx_compute_hw_delay_us\0".as_ptr()) as *const u8), ((hal_tx_completion_status::__bf_get_release_src(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_ppdu_id(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32), (*(ts)).tsf, (*(ts)).tsf, ((hal_tx_completion_status::__bf_get_buffer_timestamp(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_buffer_timestamp(((ts) as *const hal_tx_completion_status))) as i32), delta_tsf, delta_tsf);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            return (((16 as i32)) as u32);
        }
    } // label: end
    (*(delay_us)) = delay;
    return (0 as u32);
    0 as u32
}

// source line 6683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_delta_tsf(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut delta_tsf: u32) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d does not exist\0".as_ptr()) as *const u8), ((b"dp_set_delta_tsf\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    (*(vdev)).delta_tsf = delta_tsf;
    __qdf_trace_noop((((69 as i32)) as u32), ((b"vdev id %u delta_tsf %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), delta_tsf);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
}

// source line 6703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_tsf_ul_delay_report(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut enable: bool) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d does not exist\0".as_ptr()) as *const u8), ((b"dp_set_tsf_ul_delay_report\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    qdf_atomic_set((((&raw mut (*(vdev)).ul_delay_report)) as *mut atomic_t), ((enable) as i32));
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 6722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_uplink_delay(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut val: *mut u32) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut delay_accum: u32 = 0 as u32;
    let mut pkts_accum: u32 = 0 as u32;
    vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d does not exist\0".as_ptr()) as *const u8), ((b"dp_get_uplink_delay\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if (!((qdf_atomic_read((((&raw mut (*(vdev)).ul_delay_report)) as *mut atomic_t))) != 0)) {
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    delay_accum = ((qdf_atomic_read((((&raw mut (*(vdev)).ul_delay_accum)) as *mut atomic_t))) as u32);
    pkts_accum = ((qdf_atomic_read((((&raw mut (*(vdev)).ul_pkts_accum)) as *mut atomic_t))) as u32);
    (*(val)) = { let __a: u32 = delay_accum; let __b: u32 = pkts_accum; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    __qdf_trace_noop((((69 as i32)) as u32), ((b"uplink_delay %u delay_accum %u pkts_accum %u\0".as_ptr()) as *const u8), (*(val)), delay_accum, pkts_accum);
    dp_tx_print_ul_delay_hist(vdev);
    qdf_atomic_set((((&raw mut (*(vdev)).ul_delay_accum)) as *mut atomic_t), (0 as i32));
    qdf_atomic_set((((&raw mut (*(vdev)).ul_pkts_accum)) as *mut atomic_t), (0 as i32));
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 6760
unsafe extern "C" fn dp_tx_update_uplink_delay(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut ts: *mut hal_tx_completion_status, mut curr_ul_delay: *mut u32) {
    let mut ul_delay: u32 = 0 as u32;
    if core::hint::unlikely((!(!(vdev).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev is null or delete in progress\0".as_ptr()) as *const u8), ((b"dp_tx_update_uplink_delay\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if core::hint::unlikely((!(!(curr_ul_delay).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: delay pointer null\0".as_ptr()) as *const u8), ((b"dp_tx_update_uplink_delay\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(vdev)).ul_delay_report)) as *mut atomic_t))) != 0)) {
        return;
    }
    if (((0 as u32)) != (dp_tx_compute_hw_delay_us(ts, (*(vdev)).delta_tsf, (((&raw mut (ul_delay))) as *mut u32)))) {
        return;
    }
    { let __old = ul_delay; let __nv = { let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; ul_delay = __nv; __nv };
    qdf_atomic_add(((ul_delay) as i32), (((&raw mut (*(vdev)).ul_delay_accum)) as *mut atomic_t));
    qdf_atomic_inc((((&raw mut (*(vdev)).ul_pkts_accum)) as *mut atomic_t));
    (*(curr_ul_delay)) = ul_delay;
    dp_tx_update_delay_hist(vdev, ul_delay);
}

// source line 6836
#[inline(always)]
unsafe extern "C" fn dp_tx_update_uplink_jitter(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut ts: *mut hal_tx_completion_status, mut ul_delay: u32) {
}

// source line 6853
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_set_nbuf_band(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut ts: *mut hal_tx_completion_status) {
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut link_id: u8 = 0 as u8;
    if ((((((((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != ((1 as i32)))) && (((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != ((4 as i32)))))) && (((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != ((7 as i32)))))) || ((((__anon_rec_a55ed686e158::__bf_get_is_bcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != 0)) {
        return;
    }
    mac_addr = (((qdf_nbuf_data(nbuf)).wrapping_offset(((0 as i32)) as isize)) as *mut qdf_mac_addr);
    peer = dp_mld_peer_find_hash_find(soc, (((&raw mut (*(mac_addr)).bytes)) as *mut u8), (0 as i32), (((255 as i32)) as u8), (((1 as i32)) as u32));
    if core::hint::likely(!(peer).is_null()) {
        txrx_peer = dp_get_txrx_peer(peer);
        if core::hint::likely(!(txrx_peer).is_null()) {
            link_id = dp_tx_get_link_id_from_ppdu_id(soc, ts, txrx_peer, (*(txrx_peer)).vdev);
            qdf_nbuf_tx_set_band(nbuf, (*((((&raw mut (*(txrx_peer)).ll_band)) as *mut u8)).wrapping_offset((link_id) as isize)));
        }
        dp_peer_unref_delete(peer, (((1 as i32)) as u32));
    }
}

// source line 6895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_process_tx_status(mut soc: *mut dp_soc, mut tx_desc: *mut dp_tx_desc_s, mut ts: *mut hal_tx_completion_status, mut txrx_peer: *mut dp_txrx_peer, mut ring_id: u8) {
    let mut length: u32 = 0 as u32;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dp_status: u32 = 0 as u32;
    let mut link_id: u8 = 0 as u8;
    let mut op_mode: u32 = 0 as u32;
    let mut ul_delay: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_out: {
        '__lbl_out_log: {
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
            nbuf = (*(tx_desc)).nbuf;
            link_id = (0 as u8);
            op_mode = (((18 as i32)) as u32);
            if (!(!(nbuf).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: invalid tx descriptor. nbuf NULL\0".as_ptr()) as *const u8), ((b"dp_tx_comp_process_tx_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                break '__lbl_out;
            }
            length = dp_tx_get_pkt_len(tx_desc);
            dp_status = dp_tx_hw_to_qdf(((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as u16));
            if (*(soc)).dp_debug_log_en {
                __qdf_trace_noop((((135 as i32)) as u32), ((b"--------------------\nTx Completion Stats:\n--------------------\nack_frame_rssi = %d\nfirst_msdu = %d\nlast_msdu = %d\nmsdu_part_of_amsdu = %d\nrate_stats valid = %d\nbw = %d\npkt_type = %d\nstbc = %d\nldpc = %d\nsgi = %d\nmcs = %d\nofdma = %d\ntones_in_ru = %d\ntsf = %d\nppdu_id = %d\ntransmit_cnt = %d\ntid = %d\npeer_id = %d\ntx_status = %d\ntx_release_source = %d\n\0".as_ptr()) as *const u8), ((hal_tx_completion_status::__bf_get_ack_frame_rssi(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_first_msdu(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_last_msdu(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_msdu_part_of_amsdu(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_valid(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_bw(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_pkt_type(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_stbc(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_ldpc(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_sgi(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_mcs(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_ofdma(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_tones_in_ru(((ts) as *const hal_tx_completion_status))) as i32), (*(ts)).tsf, ((hal_tx_completion_status::__bf_get_ppdu_id(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_transmit_cnt(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_peer_id(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32), ((hal_tx_completion_status::__bf_get_release_src(((ts) as *const hal_tx_completion_status))) as i32));
            }
            {
                if ((((((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as i32)) == ((1 as i32)))) && (core::hint::likely(!(soc).is_null()))) {
                    { let __lp = ((&raw mut (((*(soc)).stats).tx).dropped_fw_removed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            if (!(!(txrx_peer).is_null())) {
                dp_tx_comp_set_nbuf_band(soc, nbuf, ts);
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer is null or deletion in progress\0".as_ptr()) as *const u8), ((b"dp_tx_comp_process_tx_status\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).tx).tx_invalid_peer).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).tx).tx_invalid_peer).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                vdev = dp_vdev_get_ref_by_id(soc, (*(tx_desc)).vdev_id, (((7 as i32)) as u32));
                if core::hint::likely(!(vdev).is_null()) {
                    op_mode = (*(vdev)).qdf_opmode;
                    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
                }
                break '__lbl_out_log;
            }
            vdev = (*(txrx_peer)).vdev;
            link_id = dp_tx_get_link_id_from_ppdu_id(soc, ts, txrx_peer, vdev);
            dp_tx_set_nbuf_band(nbuf, txrx_peer, link_id);
            op_mode = (*(vdev)).qdf_opmode;
            dp_tx_update_connectivity_stats(soc, vdev, tx_desc, ((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as u8));
            dp_tx_update_uplink_delay(soc, vdev, ts, (((&raw mut (ul_delay))) as *mut u32));
            dp_tx_update_uplink_jitter(soc, vdev, ts, ul_delay);
            if (qdf_nbuf_tx_notify_comp_get(nbuf)) != 0 {
                dp_tx_notify_completion(soc, vdev, tx_desc, nbuf, ((hal_tx_completion_status::__bf_get_status(((ts) as *const hal_tx_completion_status))) as u8));
            }
            if ((core::hint::unlikely(((*(vdev)).mesh_vdev) != 0)) && ((!(((((*(tx_desc)).flags) & ((((2 as i32)) as u32)))) != 0)))) {
                dp_tx_comp_fill_tx_completion_stats(tx_desc, ts);
            }
            dp_tx_update_peer_stats(tx_desc, ts, txrx_peer, ring_id, link_id);
            dp_tx_update_peer_delay_stats(txrx_peer, tx_desc, ts, ring_id);
            dp_tx_update_peer_jitter_stats(txrx_peer, tx_desc, ts, ring_id);
            dp_tx_update_peer_sawf_stats(soc, vdev, txrx_peer, tx_desc, ts, ((hal_tx_completion_status::__bf_get_tid(((ts) as *const hal_tx_completion_status))) as u8));
            dp_tx_send_pktlog(soc, (*(vdev)).pdev, tx_desc, nbuf, dp_status);
            dp_tx_latency_stats_update(soc, txrx_peer, tx_desc, ts, link_id);
        } // label: out_log
    } // label: out
    return;
}

// source line 7042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_update_peer_basic_stats(mut txrx_peer: *mut dp_txrx_peer, mut length: u32, mut tx_status: u8, mut update: bool) {
    {
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((&raw mut ((*(txrx_peer)).comp_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((&raw mut ((*(txrx_peer)).comp_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((length) as u64)); *__lp = __nv; __nv };
            }
        }
    }
    if ((((tx_status) as i32)) != ((0 as i32))) {
        if core::hint::likely(!(txrx_peer).is_null()) {
            { let __lp = ((&raw mut (*(txrx_peer)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 7072
#[inline(always)]
unsafe extern "C" fn dp_tx_prefetch_next_nbuf_data(mut next: *mut dp_tx_desc_s) {
}

// source line 7123
#[inline(always)]
unsafe extern "C" fn dp_tx_mcast_reinject_handler(mut soc: *mut dp_soc, mut desc: *mut dp_tx_desc_s) -> bool {
    return ((0 as i32)) != 0;
}

// source line 7130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_process_desc_list_fast(mut soc: *mut dp_soc, mut head_desc: *mut dp_tx_desc_s, mut tail_desc: *mut dp_tx_desc_s, mut ring_id: u8, mut fast_desc_count: u32) {
    let mut pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    pool = dp_get_tx_desc_pool(soc, (*(head_desc)).pool_id);
    dp_tx_outstanding_sub((*(head_desc)).pdev, fast_desc_count);
    dp_tx_desc_free_list(pool, head_desc, tail_desc, fast_desc_count);
}

// source line 7144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_process_desc_list(mut soc: *mut dp_soc, mut comp_head: *mut dp_tx_desc_s, mut ring_id: u8) {
    let mut desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut next: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut ts: hal_tx_completion_status = core::mem::zeroed::<hal_tx_completion_status>();
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut peer_id: u16 = (((65534 as i32)) as u16);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut h: sk_buff_head = core::mem::zeroed::<sk_buff_head>();
    let mut comp_index: u16 = (0 as u16);
    let mut ppeds_comp_index: u16 = (0 as u16);
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    desc = comp_head;
    dp_tx_nbuf_queue_head_init((((&raw mut (h))) as *mut sk_buff_head));
    tx_desc_pool = dp_get_tx_desc_pool_wrapper(soc);
    '__kf_loop_1: while !(desc).is_null() {
        next = (*(desc)).next;
        dp_tx_prefetch_next_nbuf_data(next);
        if ((((peer_id) as i32)) != ((((*(desc)).peer_id) as i32))) {
            if !(txrx_peer).is_null() {
                dp_txrx_peer_unref_delete(txrx_ref_handle, (((1 as i32)) as u32));
            }
            peer_id = (*(desc)).peer_id;
            txrx_peer = dp_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((1 as i32)) as u32));
        }
        if dp_tx_mcast_reinject_handler(soc, desc) {
            desc = next;
            continue '__kf_loop_1;
        }
        if ((((*(desc)).flags) & ((((131072 as i32)) as u32)))) != 0 {
            let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            if core::hint::likely(!(txrx_peer).is_null()) {
                if (!(((((*(desc)).flags) & ((((4 as i32)) as u32)))) != 0)) {
                    dp_tx_update_ppeds_tx_comp_stats(soc, txrx_peer, (((&raw mut (ts))) as *mut hal_tx_completion_status), desc, ring_id, ppeds_comp_index);
                } else {
                    dp_tx_update_peer_basic_stats(txrx_peer, (((*(desc)).length) as u32), (*(desc)).tx_status, ((0 as i32)) != 0);
                }
            }
            { let __old = ppeds_comp_index; let __nv = (__old).wrapping_add(1); ppeds_comp_index = __nv; __old };
            nbuf = dp_ppeds_tx_desc_free(soc, desc);
            dp_tx_nbuf_dev_queue_free_no_flag((((&raw mut (h))) as *mut sk_buff_head), nbuf);
            desc = next;
            continue '__kf_loop_1;
        }
        if core::hint::likely(((((*(desc)).flags) & ((((4 as i32)) as u32)))) != 0) {
            let mut pdev: *mut dp_pdev = (*(desc)).pdev;
            if core::hint::likely(!(txrx_peer).is_null()) {
                dp_tx_update_peer_basic_stats(txrx_peer, (((*(desc)).length) as u32), (*(desc)).tx_status, ((0 as i32)) != 0);
            }
            dp_tx_outstanding_dec(pdev);
            dp_tx_desc_history_add(soc, (*(desc)).dma_addr, (*(desc)).nbuf, (*(desc)).id, (((5 as i32)) as u32));
            dp_tx_nbuf_unmap(soc, desc);
            dp_tx_nbuf_dev_queue_free((((&raw mut (h))) as *mut sk_buff_head), desc);
            dp_tx_desc_free(soc, desc, (*(desc)).pool_id);
            desc = next;
            continue '__kf_loop_1;
        }
        hal_tx_comp_get_status_wrapper(soc, tx_desc_pool, desc, (((((&raw mut (ts))) as *mut hal_tx_completion_status)) as *mut core::ffi::c_void), comp_index);
        { let __old = comp_index; let __nv = (__old).wrapping_add(1); comp_index = __nv; __old };
        dp_tx_comp_process_tx_status_n_desc_wrapper(soc, (if !(txrx_peer).is_null() { (*(txrx_peer)).vdev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev) }), desc, (((&raw mut (ts))) as *mut hal_tx_completion_status), txrx_peer, ring_id);
        if core::hint::likely(((((*(desc)).flags) & ((((262144 as i32)) as u32)))) != 0) {
            dp_tx_nbuf_dev_queue_free((((&raw mut (h))) as *mut sk_buff_head), desc);
            dp_tx_desc_free(soc, desc, (*(desc)).pool_id);
        } else {
            if ((((*(desc)).flags) & ((((64 as i32)) as u32)))) != 0 {
                dp_tx_comp_free_buf(soc, desc, ((0 as i32)) != 0);
            }
            dp_tx_desc_release(soc, desc, (*(desc)).pool_id);
        }
        desc = next;
    }
    dp_tx_nbuf_dev_kfree_list((((&raw mut (h))) as *mut sk_buff_head));
    if !(txrx_peer).is_null() {
        dp_txrx_peer_unref_delete(txrx_ref_handle, (((1 as i32)) as u32));
    }
}

// source line 7258
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_loop_pkt_limit_hit(mut soc: *mut dp_soc, mut num_reaped: i32, mut max_reap_limit: i32) -> bool {
    let mut limit_hit: bool = ((0 as i32)) != 0;
    limit_hit = ((if ((num_reaped) >= (max_reap_limit)) { (1 as i32) } else { (0 as i32) })) != 0;
    if limit_hit {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_comp_loop_pkt_limit_hit)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    return limit_hit;
}

// source line 7272
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_enable_eol_data_check(mut soc: *mut dp_soc) -> bool {
    return (*((*(soc)).wlan_cfg_ctx)).tx_comp_enable_eol_data_check;
}

// source line 7277
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_get_loop_pkt_limit(mut soc: *mut dp_soc) -> i32 {
    let mut cfg: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    return (((*(cfg)).tx_comp_loop_pkt_limit) as i32);
}

// source line 7312
#[inline(always)]
unsafe extern "C" fn dp_srng_test_and_update_nf_params(mut soc: *mut dp_soc, mut dp_srng: *mut dp_srng, mut max_reap_limit: *mut i32) -> i32 {
    return (0 as i32);
}

// source line 7383
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_reset_stale_entry_detection(mut soc: *mut dp_soc, mut ring_num: u32) {
}

// source line 7388
#[inline(always)]
unsafe extern "C" fn dp_tx_comp_stale_entry_handle(mut soc: *mut dp_soc, mut ring_num: u32, mut status: u32) -> u32 {
    return (0 as u32);
}

// source line 7395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_comp_handler(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut ring_id: u8, mut quota: u32) -> u32 {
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
    let mut force_break: bool = false;
    let mut tx_comp_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut max_reap_limit: i32 = 0 as i32;
    let mut ring_near_full: i32 = 0 as i32;
    let mut num_entries: u32 = 0 as u32;
    let mut h: sk_buff_head = core::mem::zeroed::<sk_buff_head>();
    let mut status: u32 = 0 as u32;
    let mut comp_index: u16 = 0 as u16;
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut num_of_packets: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut wbm_internal_error: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut htt_tx_status: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut hist_stats: u8 = 0 as u8;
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
                force_break = ((0 as i32)) != 0;
                tx_comp_ring = (((((((&raw mut (*(soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((ring_id) as isize))) as *mut dp_srng);
                comp_index = (0 as u16);
                tx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
                num_of_packets = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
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
                max_reap_limit = dp_tx_comp_get_loop_pkt_limit(soc);
                ring_near_full = dp_srng_test_and_update_nf_params(soc, tx_comp_ring, (((&raw mut (max_reap_limit))) as *mut i32));
                if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, hal_ring_hdl)) != 0) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HAL RING Access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), hal_ring_hdl);
                    return (0 as u32);
                }
                hal_srng_update_ring_usage_wm_no_lock((*(soc)).hal_soc, hal_ring_hdl);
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
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                tx_comp_hal_desc = dp_srng_dst_get_next(soc, hal_ring_hdl);
                if core::hint::unlikely((!(!(tx_comp_hal_desc).is_null()))) {
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                buffer_src = ((hal_tx_comp_get_buffer_source(hal_soc, tx_comp_hal_desc)) as u8);
                dp_update_wbm_rsm_stats(soc, ring_id, buffer_src);
                if ((core::hint::unlikely(((((buffer_src) as i32)) != ((0 as i32))))) && (core::hint::unlikely(((((buffer_src) as i32)) != ((3 as i32)))))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx comp release_src != TQM | FW but from %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), ((buffer_src) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    hal_dump_comp_desc(tx_comp_hal_desc);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).invalid_release_source)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    wbm_internal_error = hal_get_wbm_internal_error(hal_soc, tx_comp_hal_desc);
                    if (wbm_internal_error) != 0 {
                        { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx comp wbm_internal_error!!\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        if (((2 as i32)) == (((buffer_src) as i32))) {
                            dp_handle_wbm_internal_error(soc, tx_comp_hal_desc, hal_tx_comp_get_buffer_type(tx_comp_hal_desc));
                        }
                    } else {
                        { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx comp wbm_internal_error false\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut (((*(soc)).stats).tx).non_wbm_internal_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = ((((*(soc)).arch_ops).tx_comp_get_params_from_hal_desc).unwrap_unchecked())(soc, tx_comp_hal_desc, (((&raw mut (tx_desc))) as *mut *mut dp_tx_desc_s));
                if core::hint::unlikely((!(!(tx_desc).is_null()))) {
                    if (((0 as u32)) == (dp_tx_comp_stale_entry_handle(soc, ((ring_id) as u32), status))) {
                        hal_srng_dst_dec_tp(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
                        __kforge_lbl = 8; continue '__kforge_sm;
                    }
                    { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tx comp cookie, dropping entry\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                    hal_dump_comp_desc(tx_comp_hal_desc);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).invalid_tx_comp_desc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                dp_tx_comp_reset_stale_entry_detection(soc, ((ring_id) as u32));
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
                    ((((*(soc)).arch_ops).dp_tx_process_htt_completion).unwrap_unchecked())(soc, tx_desc, (((&raw mut (htt_tx_status))) as *mut u8), ring_id);
                }
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_1
            3 => {
                (*(tx_desc)).tx_status = hal_tx_comp_get_tx_status(tx_comp_hal_desc);
                dp_update_tqm_rsn_cnt(soc, ring_id, (*(tx_desc)).tx_status, buffer_src);
                if ((((((*(tx_desc)).flags) & ((((65536 as i32)) as u32)))) != 0) || (((((*(tx_desc)).flags) & ((((131072 as i32)) as u32)))) != 0)) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                dp_tx_desc_s::__bf_set_buffer_src(((tx_desc) as *mut dp_tx_desc_s), buffer_src);
                if core::hint::likely(((((*(tx_desc)).flags) & ((((4 as i32)) as u32)))) != 0) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if core::hint::unlikely((((((((*(tx_desc)).vdev_id) as i32)) == ((255 as i32)))) && ((!(((*(tx_desc)).flags) != 0))))) {
                    { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Descriptor freed in vdev_detach %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_comp_exception)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    dp_tx_desc_check_corruption(tx_desc);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely((!(!((*(tx_desc)).pdev).is_null()))) {
                    qdf_trace_msg((((135 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: The pdev is NULL in TX desc, ignored.\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8));
                    dp_tx_dump_tx_desc(tx_desc);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_comp_exception)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely((*((*(tx_desc)).pdev)).is_pdev_down) {
                    { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((135 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pdev in down state %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), (*(tx_desc)).id);
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                    { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_desc_pdev_down)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    dp_tx_comp_free_buf(soc, tx_desc, ((0 as i32)) != 0);
                    dp_tx_desc_release(soc, tx_desc, (*(tx_desc)).pool_id);
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                if (((!(((((*(tx_desc)).flags) & ((((512 as i32)) as u32)))) != 0))) || ((!(((((*(tx_desc)).flags) & ((((32 as i32)) as u32)))) != 0)))) {
                    qdf_trace_msg((((135 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Txdesc invalid, flgs = %x,id = %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), (*(tx_desc)).flags, (*(tx_desc)).id);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_desc_unused)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (7614 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                }
                if core::hint::unlikely(((((*(tx_desc)).flags) & ((((4194304 as i32)) as u32)))) != 0) {
                    qdf_trace_msg((((135 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Txdesc duplicate entry, flags = %x,id = %d\0".as_ptr()) as *const u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), (*(tx_desc)).flags, (*(tx_desc)).id);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).tx).tx_desc_duplicate)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_tx_comp_handler\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (7622 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4194304 as i32)) as u32))); *__lp = __nv; __nv };
                hal_tx_comp_desc_sync_wrapper(tx_comp_hal_desc, tx_desc_pool, tx_desc, buffer_src, comp_index, ((1 as i32)) != 0);
                { let __old = comp_index; let __nv = (__old).wrapping_add(1); comp_index = __nv; __old };
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: add_to_pool
            4 => {
                {
                    { let __lp = ((((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset(((*((*(tx_desc)).pdev)).pdev_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: add_to_pool2
            5 => {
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
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            6 => {
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: next_desc
            7 => {
                { let __old = num_processed; let __nv = __old.wrapping_add((((!((((count) & ((0 as u32)))) != 0))) as u32)); num_processed = __nv; __nv };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                dp_tx_prefetch_hw_sw_nbuf_desc(soc, hal_soc, num_avail_for_reap, hal_ring_hdl, (((&raw mut (last_prefetched_hw_desc))) as *mut *mut core::ffi::c_void), (((&raw mut (last_prefetched_sw_desc))) as *mut *mut dp_tx_desc_s), last_hw_desc);
                if dp_tx_comp_loop_pkt_limit_hit(soc, ((count) as i32), max_reap_limit) {
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            8 => {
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
                if (ring_near_full) != 0 {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if dp_tx_comp_enable_eol_data_check(soc) {
                    if ((num_processed) >= (quota)) {
                        force_break = ((1 as i32)) != 0;
                    }
                    if (((!(force_break))) && (!(hal_srng_dst_peek_sync_locked((*(soc)).hal_soc, hal_ring_hdl)).is_null())) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut (((*(soc)).stats).tx).hp_oos2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        if (!(hif_exec_should_yield((*(soc)).hif_handle, (((*(int_ctx)).dp_intr_id) as u32)))) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        num_avail_for_reap = hal_srng_dst_num_valid_locked((*(soc)).hal_soc, hal_ring_hdl, (1 as i32));
                        if core::hint::unlikely((((num_entries) != 0) && (((num_avail_for_reap) >= (((num_entries) >> (((1 as i32)) as u32))))))) {
                            {
                                if core::hint::likely(!(soc).is_null()) {
                                    { let __lp = ((&raw mut (((*(soc)).stats).tx).near_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                {
                    hist_stats = (0 as u8);
                    {
                        hist_stats = (0 as u8);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hist_stats; let __nv = (__old).wrapping_add(1); hist_stats = __nv; __old }; }
                            if !(((((hist_stats) as i32)) < ((((*(soc)).pdev_count) as i32)))) { break '__kf_loop_1; }
                            {
                                if (((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) == ((((1 as i32)) as u32))) {
                                    {
                                        if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                            { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                        }
                                    }
                                } else {
                                    if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((1 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((20 as i32)) as u32))))) {
                                        {
                                            if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_2_20)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                            }
                                        }
                                    } else {
                                        if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((20 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((40 as i32)) as u32))))) {
                                            {
                                                if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                    { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_21_40)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                }
                                            }
                                        } else {
                                            if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((40 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((60 as i32)) as u32))))) {
                                                {
                                                    if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                        { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_41_60)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                    }
                                                }
                                            } else {
                                                if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((60 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((80 as i32)) as u32))))) {
                                                    {
                                                        if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                            { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_61_80)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                        }
                                                    }
                                                } else {
                                                    if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((80 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((100 as i32)) as u32))))) {
                                                        {
                                                            if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                                { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_81_100)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                            }
                                                        }
                                                    } else {
                                                        if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((100 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((200 as i32)) as u32))))) {
                                                            {
                                                                if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                                    { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_101_200)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                                }
                                                            }
                                                        } else {
                                                            if (((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((200 as i32)) as u32))) {
                                                                {
                                                                    if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                                        { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).tx_comp_histogram).pkts_201_plus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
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
                return num_processed;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 7751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_non_std(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut tx_spec: u32, mut msdu_list: *mut sk_buff) -> *mut sk_buff {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev handle for id %d is NULL\0".as_ptr()) as *const u8), ((b"dp_tx_non_std\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    if (((tx_spec) & ((((32 as i32)) as u32)))) != 0 {
        (*(vdev)).is_tdls_frame = ((1 as i32)) != 0;
    }
    dp_vdev_unref_delete(soc, vdev, (((20 as i32)) as u32));
    return dp_tx_send(soc_hdl, vdev_id, msdu_list);
}

// source line 7771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_vdev_attach(mut vdev: *mut dp_vdev) -> u32 {
    let mut pdev_id: i32 = 0 as i32;
    {
        { let __lp = ((&raw mut (*(vdev)).htt_tcl_metadata)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    }
    {
        if (!((!(((((((*(vdev)).vdev_id) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (7781 as i32), ((b"!((vdev->vdev_id) & ~((HTT_TX_TCL_METADATA_VDEV_ID_M) >> (HTT_TX_TCL_METADATA_VDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = ((&raw mut (*(vdev)).htt_tcl_metadata)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((*(vdev)).vdev_id) as i32)) << (((2 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    pdev_id = dp_get_target_pdev_id_for_host_pdev_id((*((*(vdev)).pdev)).soc, (((*((*(vdev)).pdev)).pdev_id) as u32));
    {
        if (!((!((((pdev_id) & ((!((3 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (7786 as i32), ((b"!((pdev_id) & ~((HTT_TX_TCL_METADATA_PDEV_ID_M) >> (HTT_TX_TCL_METADATA_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = ((&raw mut (*(vdev)).htt_tcl_metadata)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((pdev_id) << (((10 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(vdev)).htt_tcl_metadata)) as *mut u16; let __old = *__lp; let __nv = (__old | ((0 as u16))); *__lp = __nv; __nv };
    }
    dp_tx_vdev_update_search_flags(vdev);
    return (0 as u32);
}

// source line 7799
#[inline(always)]
unsafe extern "C" fn dp_tx_da_search_override(mut vdev: *mut dp_vdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 7805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_vdev_update_search_flags(mut vdev: *mut dp_vdev) {
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    if (((((*(vdev)).opmode) == ((((3 as i32)) as u32)))) && (((((*(vdev)).tdls_link_connected) as i32)) != 0)) {
        (*(vdev)).hal_desc_addr_search_flags = (((3 as i32)) as u8);
    } else {
        if (((((*(vdev)).opmode) == ((((3 as i32)) as u32)))) && ((!(dp_tx_da_search_override(vdev))))) {
            (*(vdev)).hal_desc_addr_search_flags = (((2 as i32)) as u8);
        } else {
            (*(vdev)).hal_desc_addr_search_flags = (((1 as i32)) as u8);
        }
    }
    if (((((*(vdev)).opmode) == ((((3 as i32)) as u32)))) && ((!((*(vdev)).tdls_link_connected)))) {
        (*(vdev)).search_type = (*(soc)).sta_mode_search_policy;
    } else {
        if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
            (*(vdev)).search_type = (((1 as i32)) as u8);
        } else {
            (*(vdev)).search_type = (0 as u8);
        }
    }
}

// source line 7858
#[inline(always)]
unsafe extern "C" fn dp_is_tx_desc_flush_match(mut pdev: *mut dp_pdev, mut vdev: *mut dp_vdev, mut tx_desc: *mut dp_tx_desc_s) -> bool {
    if (!(((!(tx_desc).is_null()) && (((((*(tx_desc)).flags) & ((((512 as i32)) as u32)))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return ((if !(vdev).is_null() { (((((((*(tx_desc)).vdev_id) as i32)) == ((((*(vdev)).vdev_id) as i32)))) as i32) } else { (((((*(tx_desc)).pdev) == (pdev))) as i32) })) != 0;
}

// source line 7876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_desc_flush(mut pdev: *mut dp_pdev, mut vdev: *mut dp_vdev, mut force_free: bool) {
    let mut i: u8 = 0 as u8;
    let mut j: u32 = 0 as u32;
    let mut num_desc: u32 = 0 as u32;
    let mut page_id: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut num_desc_per_page: u16 = 0 as u16;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut tx_desc: *mut dp_tx_desc_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_s);
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    if (((!(!(vdev).is_null()))) && ((!(force_free)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Reset TX desc vdev, Vdev param is required!\0".as_ptr()) as *const u8), ((b"dp_tx_desc_flush\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            tx_desc_pool = (((((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))) as *mut dp_tx_desc_pool_s);
            if (((((!(((*(tx_desc_pool)).pool_size) != 0))) || ((((*(tx_desc_pool)).status) == ((((6 as i32)) as u32)))))) || ((!(!(((*(tx_desc_pool)).desc_pages).cacheable_pages).is_null())))) {
                continue '__kf_loop_1;
            }
            if (!(force_free)) {
                qdf_spin_lock_bh((((&raw mut (*(tx_desc_pool)).flow_pool_lock)) as *mut qdf_spinlock), ((b"dp_tx_desc_flush\0".as_ptr()) as *const u8));
            }
            num_desc = (((*(tx_desc_pool)).pool_size) as u32);
            num_desc_per_page = ((*(tx_desc_pool)).desc_pages).num_element_per_page;
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (num_desc))) { break '__kf_loop_2; }
                    page_id = { let __a: u32 = j; let __b: u32 = ((num_desc_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    offset = { let __a: u32 = j; let __b: u32 = ((num_desc_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                    if core::hint::unlikely((!(!(((*(tx_desc_pool)).desc_pages).cacheable_pages).is_null()))) {
                        break '__kf_loop_2;
                    }
                    tx_desc = dp_tx_desc_find(soc, i, ((page_id) as u16), ((offset) as u16), ((0 as i32)) != 0);
                    if dp_is_tx_desc_flush_match(pdev, vdev, tx_desc) {
                        if force_free {
                            { let __lp = ((&raw mut (*(tx_desc)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u32))); *__lp = __nv; __nv };
                            dp_tx_comp_free_buf(soc, tx_desc, ((0 as i32)) != 0);
                            dp_tx_desc_release(soc, tx_desc, i);
                        } else {
                            (*(tx_desc)).vdev_id = (((255 as i32)) as u8);
                        }
                    }
                }
            }
            if (!(force_free)) {
                qdf_spin_unlock_bh((((&raw mut (*(tx_desc_pool)).flow_pool_lock)) as *mut qdf_spinlock));
            }
        }
    }
}

// source line 8024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_vdev_detach(mut vdev: *mut dp_vdev) -> u32 {
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    dp_tx_desc_flush(pdev, vdev, ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 8036
unsafe extern "C" fn dp_tx_alloc_static_pools(mut soc: *mut dp_soc, mut num_pool: i32) -> u32 {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_pool))) { break '__kf_loop_1; }
            qdf_spinlock_create((((&raw mut ((*((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))).flow_pool_lock)) as *mut qdf_spinlock), ((b"dp_tx_alloc_static_pools\0".as_ptr()) as *const u8), (8041 as i32));
            ((*((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))).status = (((6 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 8048
unsafe extern "C" fn dp_tx_spcl_alloc_static_pools(mut soc: *mut dp_soc, mut num_pool: i32, mut num_spcl_desc: i32) -> u32 {
    return (0 as u32);
}

// source line 8055
unsafe extern "C" fn dp_tx_init_static_pools(mut soc: *mut dp_soc, mut num_pool: i32) -> u32 {
    return (0 as u32);
}

// source line 8060
unsafe extern "C" fn dp_tx_spcl_init_static_pools(mut soc: *mut dp_soc, mut num_pool: i32, mut num_spcl_desc: u32) -> u32 {
    return (0 as u32);
}

// source line 8066
unsafe extern "C" fn dp_tx_deinit_static_pools(mut soc: *mut dp_soc, mut num_pool: i32) {
}

// source line 8070
unsafe extern "C" fn dp_tx_spcl_deinit_static_pools(mut soc: *mut dp_soc, mut num_pool: i32) {
}

// source line 8073
unsafe extern "C" fn dp_tx_delete_static_pools(mut soc: *mut dp_soc, mut num_pool: i32) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_pool))) { break '__kf_loop_1; }
            qdf_spinlock_destroy((((&raw mut ((*((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))).flow_pool_lock)) as *mut qdf_spinlock));
        }
    }
}

// source line 8081
unsafe extern "C" fn dp_tx_spcl_delete_static_pools(mut soc: *mut dp_soc, mut num_pool: i32) {
}

// source line 8270
unsafe extern "C" fn dp_tx_tso_cmn_desc_pool_deinit(mut soc: *mut dp_soc, mut num_pool: u8) {
    dp_tx_tso_desc_pool_deinit(soc, num_pool);
    dp_tx_tso_num_seg_pool_deinit(soc, num_pool);
}

// source line 8282
unsafe extern "C" fn dp_tx_tso_cmn_desc_pool_free(mut soc: *mut dp_soc, mut num_pool: u8) {
    dp_tx_tso_desc_pool_free(soc, num_pool);
    dp_tx_tso_num_seg_pool_free(soc, num_pool);
}

// source line 8289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_tx_desc_sw_pools_free(mut soc: *mut dp_soc) {
    let mut num_pool: u8 = 0 as u8;
    let mut num_ext_pool: u8 = 0 as u8;
    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
        return;
    }
    num_pool = ((wlan_cfg_get_num_tx_desc_pool((*(soc)).wlan_cfg_ctx)) as u8);
    num_ext_pool = dp_get_ext_tx_desc_pool_num(soc);
    dp_tx_tso_cmn_desc_pool_free(soc, num_pool);
    dp_tx_ext_desc_pool_free(soc, num_ext_pool);
    dp_tx_delete_static_pools(soc, ((num_pool) as i32));
    dp_tx_spcl_delete_static_pools(soc, ((num_pool) as i32));
}

// source line 8305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_tx_desc_sw_pools_deinit(mut soc: *mut dp_soc) {
    let mut num_pool: u8 = 0 as u8;
    let mut num_ext_pool: u8 = 0 as u8;
    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
        return;
    }
    num_pool = ((wlan_cfg_get_num_tx_desc_pool((*(soc)).wlan_cfg_ctx)) as u8);
    num_ext_pool = dp_get_ext_tx_desc_pool_num(soc);
    dp_tx_flow_control_deinit(soc);
    dp_tx_tso_cmn_desc_pool_deinit(soc, num_pool);
    dp_tx_ext_desc_pool_deinit(soc, num_ext_pool);
    dp_tx_deinit_static_pools(soc, ((num_pool) as i32));
    dp_tx_spcl_deinit_static_pools(soc, ((num_pool) as i32));
}

// source line 8361
unsafe extern "C" fn dp_tx_tso_cmn_desc_pool_alloc(mut soc: *mut dp_soc, mut num_pool: u8, mut num_desc: u32) -> u32 {
    if (dp_tx_tso_desc_pool_alloc(soc, num_pool, num_desc)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO Desc Pool alloc %d failed %pK\0".as_ptr()) as *const u8), ((b"dp_tx_tso_cmn_desc_pool_alloc\0".as_ptr()) as *const u8), ((num_pool) as i32), soc);
        return (((16 as i32)) as u32);
    }
    if (dp_tx_tso_num_seg_pool_alloc(soc, num_pool, num_desc)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO Num of seg Pool alloc %d failed %pK\0".as_ptr()) as *const u8), ((b"dp_tx_tso_cmn_desc_pool_alloc\0".as_ptr()) as *const u8), ((num_pool) as i32), soc);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8390
unsafe extern "C" fn dp_tx_tso_cmn_desc_pool_init(mut soc: *mut dp_soc, mut num_pool: u8, mut num_desc: u32) -> u32 {
    if (dp_tx_tso_desc_pool_init(soc, num_pool, num_desc)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO Desc Pool alloc %d failed %pK\0".as_ptr()) as *const u8), ((b"dp_tx_tso_cmn_desc_pool_init\0".as_ptr()) as *const u8), ((num_pool) as i32), soc);
        return (((16 as i32)) as u32);
    }
    if (dp_tx_tso_num_seg_pool_init(soc, num_pool, num_desc)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO Num of seg Pool alloc %d failed %pK\0".as_ptr()) as *const u8), ((b"dp_tx_tso_cmn_desc_pool_init\0".as_ptr()) as *const u8), ((num_pool) as i32), soc);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_tx_desc_sw_pools_alloc(mut soc: *mut dp_soc) -> u32 {
    let mut num_pool: u8 = 0 as u8;
    let mut num_ext_pool: u8 = 0 as u8;
    let mut num_spcl_desc: u32 = 0 as u32;
    let mut num_ext_desc: u32 = 0 as u32;
    '__lbl_fail1: {
        '__lbl_fail2: {
            '__lbl_fail3: {
                '__lbl_fail4: {
                    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
                        return (0 as u32);
                    }
                    num_pool = ((wlan_cfg_get_num_tx_desc_pool((*(soc)).wlan_cfg_ctx)) as u8);
                    num_ext_pool = dp_get_ext_tx_desc_pool_num(soc);
                    num_spcl_desc = ((wlan_cfg_get_num_tx_spl_desc((*(soc)).wlan_cfg_ctx)) as u32);
                    num_ext_desc = ((wlan_cfg_get_num_tx_ext_desc((*(soc)).wlan_cfg_ctx)) as u32);
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Tx Desc Alloc num_pool: %d \0".as_ptr()) as *const u8), ((b"dp_soc_tx_desc_sw_pools_alloc\0".as_ptr()) as *const u8), ((num_pool) as i32));
                    if ((((((((num_pool) as i32)) > ((6 as i32)))) || (((((num_ext_pool) as i32)) > ((6 as i32)))))) || (((num_spcl_desc) > ((((4096 as i32)) as u32))))) {
                        break '__lbl_fail1;
                    }
                    if (dp_tx_alloc_static_pools(soc, ((num_pool) as i32))) != 0 {
                        break '__lbl_fail1;
                    }
                    if (dp_tx_spcl_alloc_static_pools(soc, ((num_pool) as i32), ((num_spcl_desc) as i32))) != 0 {
                        break '__lbl_fail2;
                    }
                    if (dp_tx_ext_desc_pool_alloc(soc, num_ext_pool, num_ext_desc)) != 0 {
                        break '__lbl_fail3;
                    }
                    if wlan_cfg_is_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx) {
                        return (0 as u32);
                    }
                    if (dp_tx_tso_cmn_desc_pool_alloc(soc, num_ext_pool, num_ext_desc)) != 0 {
                        break '__lbl_fail4;
                    }
                    return (0 as u32);
                } // label: fail4
                dp_tx_ext_desc_pool_free(soc, num_ext_pool);
            } // label: fail3
            dp_tx_spcl_delete_static_pools(soc, ((num_pool) as i32));
        } // label: fail2
        dp_tx_delete_static_pools(soc, ((num_pool) as i32));
    } // label: fail1
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 8457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_tx_desc_sw_pools_init(mut soc: *mut dp_soc) -> u32 {
    let mut num_pool: u8 = 0 as u8;
    let mut num_ext_pool: u8 = 0 as u8;
    let mut num_spcl_desc: u32 = 0 as u32;
    let mut num_ext_desc: u32 = 0 as u32;
    '__lbl_fail1: {
        '__lbl_fail2: {
            '__lbl_fail3: {
                '__lbl_fail4: {
                    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
                        return (0 as u32);
                    }
                    num_pool = ((wlan_cfg_get_num_tx_desc_pool((*(soc)).wlan_cfg_ctx)) as u8);
                    num_ext_pool = dp_get_ext_tx_desc_pool_num(soc);
                    num_spcl_desc = ((wlan_cfg_get_num_tx_spl_desc((*(soc)).wlan_cfg_ctx)) as u32);
                    num_ext_desc = ((wlan_cfg_get_num_tx_ext_desc((*(soc)).wlan_cfg_ctx)) as u32);
                    if (dp_tx_init_static_pools(soc, ((num_pool) as i32))) != 0 {
                        break '__lbl_fail1;
                    }
                    if (dp_tx_spcl_init_static_pools(soc, ((num_pool) as i32), num_spcl_desc)) != 0 {
                        break '__lbl_fail2;
                    }
                    if (dp_tx_ext_desc_pool_init(soc, num_ext_pool, num_ext_desc)) != 0 {
                        break '__lbl_fail3;
                    }
                    if wlan_cfg_is_tso_desc_attach_defer((*(soc)).wlan_cfg_ctx) {
                        return (0 as u32);
                    }
                    if (dp_tx_tso_cmn_desc_pool_init(soc, num_ext_pool, num_ext_desc)) != 0 {
                        break '__lbl_fail4;
                    }
                    dp_tx_flow_control_init(soc);
                    (*(soc)).process_tx_status = ((1 as i32)) != 0;
                    return (0 as u32);
                } // label: fail4
                dp_tx_ext_desc_pool_deinit(soc, num_ext_pool);
            } // label: fail3
            dp_tx_spcl_deinit_static_pools(soc, ((num_pool) as i32));
        } // label: fail2
        dp_tx_deinit_static_pools(soc, ((num_pool) as i32));
    } // label: fail1
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 8559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tso_soc_attach(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    let mut num_ext_desc_pool: u8 = 0 as u8;
    let mut num_ext_desc: u32 = 0 as u32;
    num_ext_desc_pool = dp_get_ext_tx_desc_pool_num(soc);
    num_ext_desc = ((wlan_cfg_get_num_tx_ext_desc((*(soc)).wlan_cfg_ctx)) as u32);
    if (dp_tx_tso_cmn_desc_pool_alloc(soc, num_ext_desc_pool, num_ext_desc)) != 0 {
        return (((16 as i32)) as u32);
    }
    if (dp_tx_tso_cmn_desc_pool_init(soc, num_ext_desc_pool, num_ext_desc)) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tso_soc_detach(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    let mut num_ext_desc_pool: u8 = dp_get_ext_tx_desc_pool_num(soc);
    dp_tx_tso_cmn_desc_pool_deinit(soc, num_ext_desc_pool);
    dp_tx_tso_cmn_desc_pool_free(soc, num_ext_desc_pool);
    return (0 as u32);
}

// source line 8611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_add_groupkey_metadata(mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s, mut group_key: u16) {
    let mut meta_data: *mut htt_tx_msdu_desc_ext2_t = (((((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut htt_tx_msdu_desc_ext2_t);
    qdf_mem_zero(((meta_data) as *mut core::ffi::c_void), (((36u64)) as u32));
    {
        { let __lp = ((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((((group_key) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_tx.c\0".as_ptr()) as *mut u8), (8628 as i32), ((b"!((group_key) & ~((HTT_TX_MSDU_EXT2_DESC_KEY_FLAGS_M) >> (HTT_TX_MSDU_EXT2_DESC_KEY_FLAGS_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = ((((((&raw mut (*(msdu_info)).meta_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((group_key) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 8649
#[inline(always)]
unsafe extern "C" fn dp_tx_need_mcast_reinject(mut vdev: *mut dp_vdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 8665
unsafe extern "C" fn dp_tx_need_multipass_process(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut buf: *mut sk_buff, mut vlan_id: *mut u16) -> u8 {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut eh: *mut qdf_ether_header_t = ((qdf_nbuf_data(buf)) as *mut qdf_ether_header_t);
    let mut veh: *mut vlan_ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vlan_ethhdr);
    let mut not_vlan: bool = (((((*(vdev)).tx_encap_type) == ((0 as u32)))) || (((((((((__fswab16((*(eh)).ether_type)) as i32)) as u16)) as i32)) != ((33024 as i32)))));
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if core::hint::unlikely(not_vlan) {
        return (0 as u8);
    }
    veh = ((eh) as *mut vlan_ethhdr);
    (*(vlan_id)) = ((((((((((__fswab16((*(veh)).h_vlan_TCI)) as i32)) as u16)) as i32)) & ((4095 as i32)))) as u16);
    if core::hint::unlikely(((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0) {
        if dp_tx_need_mcast_reinject(vdev) {
            return (0 as u8);
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock), ((b"dp_tx_need_multipass_process\0".as_ptr()) as *const u8));
        {
            txrx_peer = (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_txrx_peer = ((*(txrx_peer)).mpass_peer_list_elem).tqe_next; txrx_peer = __v; __v }; }
                if !(!(txrx_peer).is_null()) { break '__kf_loop_1; }
                if (((((*(vlan_id))) as i32)) == ((((*(txrx_peer)).vlan_id) as i32))) {
                    qdf_spin_unlock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock));
                    return (((1 as i32)) as u8);
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock));
        return (0 as u8);
    }
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = (((255 as i32)) as u8);
    (*(_peer_info)).mac_addr = (((&raw mut (*(eh)).ether_dhost)) as *mut u8);
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((9 as i32)) as u32));
    if core::hint::unlikely((!(!(peer).is_null()))) {
        return (0 as u8);
    }
    txrx_peer = dp_get_txrx_peer(peer);
    if ((!(txrx_peer).is_null()) && ((((((*(vlan_id))) as i32)) == ((((*(txrx_peer)).vlan_id) as i32))))) {
        dp_peer_unref_delete(peer, (((9 as i32)) as u32));
        return (((2 as i32)) as u8);
    }
    dp_peer_unref_delete(peer, (((9 as i32)) as u32));
    return (0 as u8);
}

// source line 8761
#[inline(always)]
unsafe extern "C" fn dp_tx_multipass_send_pkt_to_repeater(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) {
}

// source line 8768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_multipass_process(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut msdu_info: *mut dp_tx_msdu_info_s) -> bool {
    let mut vlan_id: u16 = (0 as u16);
    let mut group_key: u16 = (0 as u16);
    let mut is_spcl_peer: u8 = (0 as u8);
    if ((qdf_nbuf_get_tx_ftype(nbuf)) == ((((12 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    is_spcl_peer = dp_tx_need_multipass_process(soc, vdev, nbuf, (((&raw mut (vlan_id))) as *mut u16));
    if ((((((is_spcl_peer) as i32)) != ((1 as i32)))) && (((((is_spcl_peer) as i32)) != ((2 as i32))))) {
        return ((1 as i32)) != 0;
    }
    if ((((is_spcl_peer) as i32)) == ((2 as i32))) {
        dp_tx_remove_vlan_tag(vdev, nbuf);
        return ((1 as i32)) != 0;
    }
    dp_tx_multipass_send_pkt_to_repeater(soc, vdev, nbuf, msdu_info);
    group_key = (*((*(vdev)).iv_vlan_map).wrapping_offset((vlan_id) as isize));
    if (!((group_key) != 0)) {
        return ((0 as i32)) != 0;
    }
    dp_tx_remove_vlan_tag(vdev, nbuf);
    dp_tx_add_groupkey_metadata(vdev, msdu_info, group_key);
    (*(msdu_info)).exception_fw = (((1 as i32)) as u8);
    return ((1 as i32)) != 0;
}

// source line 8815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_override_flow_pool_id(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut msdu_info: *mut dp_tx_msdu_info_s) {
}

// source line 8848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_tx_comp_desc_sync_wrapper(mut tx_comp_hal_desc: *mut core::ffi::c_void, mut tx_desc_pool: *mut dp_tx_desc_pool_s, mut tx_desc: *mut dp_tx_desc_s, mut buffer_src: u8, mut comp_index: u16, mut read_status: bool) {
    hal_tx_comp_desc_sync(tx_comp_hal_desc, (((&raw mut (*(tx_desc)).comp)) as *mut hal_tx_desc_comp_s), read_status);
}

// source line 8859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_tx_comp_get_status_wrapper(mut soc: *mut dp_soc, mut tx_desc_pool: *mut dp_tx_desc_pool_s, mut desc: *mut dp_tx_desc_s, mut ts: *mut core::ffi::c_void, mut comp_index: u16) {
    hal_tx_comp_get_status((((((&raw mut (*(desc)).comp)) as *mut hal_tx_desc_comp_s)) as *mut core::ffi::c_void), ts, (*(soc)).hal_soc);
}

