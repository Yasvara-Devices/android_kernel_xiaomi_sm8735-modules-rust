// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_tid
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_tid.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 121
#[inline(always)]
unsafe extern "C" fn dp_set_ssn_valid_flag(mut params: *mut hal_reo_cmd_params, mut valid: u8) {
    hal_reo_cmd_update_queue_params::__bf_set_update_svld((((&raw mut ((*(params)).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_svld((((&raw mut ((*(params)).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), ((valid) as u32));
    __qdf_trace_noop((((129 as i32)) as u32), ((b"Setting SSN valid bit to %d\0".as_ptr()) as *const u8), ((valid) as i32));
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tid_stats_cb(mut soc: *mut dp_soc, mut cb_ctxt: *mut core::ffi::c_void, mut reo_status: *mut hal_reo_status) {
    let mut rx_tid: *mut dp_rx_tid = ((cb_ctxt) as *mut dp_rx_tid);
    let mut queue_status: *mut hal_reo_queue_status = (((&raw mut (*(reo_status)).queue_status)) as *mut hal_reo_queue_status);
    if ((((*(queue_status)).header).status) == ((((255 as i32)) as u32))) {
        return;
    }
    if ((((*(queue_status)).header).status) != ((0 as u32))) {
        DP_PRINT_STATS(((b"REO stats failure %d for TID %d\0".as_ptr()) as *const u8), ((*(queue_status)).header).status, (*(rx_tid)).tid);
        return;
    }
    DP_PRINT_STATS(((b"REO queue stats (TID: %d):\nssn: %d\ncurr_idx  : %d\npn_31_0   : %08x\npn_63_32  : %08x\npn_95_64  : %08x\npn_127_96 : %08x\nlast_rx_enq_tstamp : %08x\nlast_rx_deq_tstamp : %08x\nrx_bitmap_31_0     : %08x\nrx_bitmap_63_32    : %08x\nrx_bitmap_95_64    : %08x\nrx_bitmap_127_96   : %08x\nrx_bitmap_159_128  : %08x\nrx_bitmap_191_160  : %08x\nrx_bitmap_223_192  : %08x\nrx_bitmap_255_224  : %08x\n\0".as_ptr()) as *const u8), (*(rx_tid)).tid, (((*(queue_status)).ssn) as i32), (((*(queue_status)).curr_idx) as i32), (*(queue_status)).pn_31_0, (*(queue_status)).pn_63_32, (*(queue_status)).pn_95_64, (*(queue_status)).pn_127_96, (*(queue_status)).last_rx_enq_tstamp, (*(queue_status)).last_rx_deq_tstamp, (*(queue_status)).rx_bitmap_31_0, (*(queue_status)).rx_bitmap_63_32, (*(queue_status)).rx_bitmap_95_64, (*(queue_status)).rx_bitmap_127_96, (*(queue_status)).rx_bitmap_159_128, (*(queue_status)).rx_bitmap_191_160, (*(queue_status)).rx_bitmap_223_192, (*(queue_status)).rx_bitmap_255_224);
    DP_PRINT_STATS(((b"curr_mpdu_cnt      : %d\ncurr_msdu_cnt      : %d\nfwd_timeout_cnt    : %d\nfwd_bar_cnt        : %d\ndup_cnt            : %d\nfrms_in_order_cnt  : %d\nbar_rcvd_cnt       : %d\nmpdu_frms_cnt      : %d\nmsdu_frms_cnt      : %d\ntotal_byte_cnt     : %d\nlate_recv_mpdu_cnt : %d\nwin_jump_2k        : %d\nhole_cnt           : %d\n\0".as_ptr()) as *const u8), (((*(queue_status)).curr_mpdu_cnt) as i32), (((*(queue_status)).curr_msdu_cnt) as i32), (((*(queue_status)).fwd_timeout_cnt) as i32), (((*(queue_status)).fwd_bar_cnt) as i32), (((*(queue_status)).dup_cnt) as i32), (*(queue_status)).frms_in_order_cnt, (((*(queue_status)).bar_rcvd_cnt) as i32), (*(queue_status)).mpdu_frms_cnt, (*(queue_status)).msdu_frms_cnt, (*(queue_status)).total_cnt, (((*(queue_status)).late_recv_mpdu_cnt) as i32), (((*(queue_status)).win_jump_2k) as i32), (((*(queue_status)).hole_cnt) as i32));
    DP_PRINT_STATS(((b"Addba Req          : %d\nAddba Resp         : %d\nAddba Resp success : %d\nAddba Resp failed  : %d\nDelba Req received : %d\nDelba Tx success   : %d\nDelba Tx Fail      : %d\nBA window size     : %d\nPn size            : %d\n\0".as_ptr()) as *const u8), (*(rx_tid)).num_of_addba_req, (*(rx_tid)).num_of_addba_resp, (*(rx_tid)).num_addba_rsp_success, (*(rx_tid)).num_addba_rsp_failed, (*(rx_tid)).num_of_delba_req, (*(rx_tid)).delba_tx_success_cnt, (*(rx_tid)).delba_tx_fail_cnt, (((*(rx_tid)).ba_win_size) as i32), (((*(rx_tid)).pn_size) as i32));
}

// source line 262
unsafe extern "C" fn dp_rx_tid_update_cb(mut soc: *mut dp_soc, mut cb_ctxt: *mut core::ffi::c_void, mut reo_status: *mut hal_reo_status) {
    let mut rx_tid: *mut dp_rx_tid = ((cb_ctxt) as *mut dp_rx_tid);
    if (((((((*(reo_status)).rx_queue_status).header).status) != ((0 as u32)))) && ((((((*(reo_status)).rx_queue_status).header).status) != ((((255 as i32)) as u32))))) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx tid HW desc update failed(%d): tid %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_update_cb\0".as_ptr()) as *const u8), soc, (((*(reo_status)).rx_queue_status).header).status, (*(rx_tid)).tid);
    }
}

// source line 280
#[inline(always)]
unsafe extern "C" fn dp_get_vdev_id(mut soc_hdl: *mut cdp_soc_t, mut peer: *mut dp_peer, mut vdev_id: *mut u8) -> u32 {
    return dp_get_vdevid(soc_hdl, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (*(peer)).peer_type, vdev_id);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_peer_vdev_roaming_in_progress(mut peer: *mut dp_peer) -> bool {
    let mut ol_ops: *mut ol_if_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_if_ops);
    let mut is_roaming: bool = ((0 as i32)) != 0;
    let mut vdev_id: u8 = ((((1 as i32)).wrapping_neg()) as u8);
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer is NULL. No roaming possible\0".as_ptr()) as *const u8), ((b"dp_get_peer_vdev_roaming_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    soc = dp_soc_to_cdp_soc_t((*((*((*(peer)).vdev)).pdev)).soc);
    ol_ops = ((*((*((*((*(peer)).vdev)).pdev)).soc)).cdp_soc).ol_ops;
    if ((!(ol_ops).is_null()) && (((*(ol_ops)).is_roam_inprogress).is_some())) {
        dp_get_vdev_id(soc, peer, (((&raw mut (vdev_id))) as *mut u8));
        is_roaming = (((*(ol_ops)).is_roam_inprogress).unwrap_unchecked())(((vdev_id) as u32));
    }
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer: %pM, vdev_id: %d, is_roaming: %d\0".as_ptr()) as *const u8), ((b"dp_get_peer_vdev_roaming_in_progress\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((vdev_id) as i32), ((is_roaming) as i32));
    return is_roaming;
}

// source line 331
#[inline(always)]
unsafe extern "C" fn dp_rx_tid_setup_allow(mut peer: *mut dp_peer) -> bool {
    if (((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null()))) && ((!((dp_peer::__bf_get_first_link(((peer) as *const dp_peer))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 346
#[inline(always)]
unsafe extern "C" fn dp_rx_tid_update_allow(mut peer: *mut dp_peer) -> bool {
    if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tid_update_wifi3(mut peer: *mut dp_peer, mut tid: i32, mut ba_window_size: u32, mut start_seq: u32, mut bar_update: bool) -> u32 {
    let mut rx_tid: *mut dp_rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    let mut params: hal_reo_cmd_params = core::mem::zeroed::<hal_reo_cmd_params>();
    if (!(dp_rx_tid_update_allow(peer))) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skip tid update for peer:%pM\0".as_ptr()) as *const u8), ((b"dp_rx_tid_update_wifi3\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
    ((params).std).need_status = ((1 as i32)) != 0;
    ((params).std).addr_lo = (((((*(rx_tid)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
    ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
    hal_reo_cmd_update_queue_params::__bf_set_update_ba_window_size((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_ba_window_size((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), ba_window_size);
    if ((start_seq) < ((((4096 as i32)) as u32))) {
        hal_reo_cmd_update_queue_params::__bf_set_update_ssn((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
        hal_reo_cmd_update_queue_params::__bf_set_ssn((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), start_seq);
    } else {
        dp_set_ssn_valid_flag((((&raw mut (params))) as *mut hal_reo_cmd_params), (0 as u8));
    }
    if (dp_reo_send_cmd(soc, (((5 as i32)) as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), ((dp_rx_tid_update_cb as *const ()) as *mut core::ffi::c_void), ((rx_tid) as *mut core::ffi::c_void))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: failed to send reo cmd CMD_UPDATE_RX_REO_QUEUE\0".as_ptr()) as *const u8), ((b"dp_rx_tid_update_wifi3\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_cmd_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    (*(rx_tid)).ba_win_size = ((ba_window_size) as u16);
    if dp_get_peer_vdev_roaming_in_progress(peer) {
        return (((12 as i32)) as u32);
    }
    if (!(bar_update)) {
        dp_peer_rx_reorder_queue_setup(soc, peer, (((((1 as u64)) << ((tid) as u32))) as u32), ba_window_size);
    }
    return (0 as u32);
}

// source line 426
unsafe extern "C" fn dp_reo_desc_defer_free_enqueue(mut soc: *mut dp_soc, mut freedesc: *mut reo_desc_list_node) -> bool {
    let mut desc: *mut reo_desc_deferred_freelist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_desc_deferred_freelist_node);
    if (!((qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t))) != 0)) {
        return ((0 as i32)) != 0;
    }
    desc = ((__qdf_mem_malloc((48u64), ((b"dp_reo_desc_defer_free_enqueue\0".as_ptr()) as *const u8), (((434 as i32)) as u32))) as *mut reo_desc_deferred_freelist_node);
    if (!(!(desc).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(desc)).hw_qdesc_paddr = ((*(freedesc)).rx_tid).hw_qdesc_paddr;
    (*(desc)).hw_qdesc_alloc_size = ((*(freedesc)).rx_tid).hw_qdesc_alloc_size;
    (*(desc)).hw_qdesc_vaddr_unaligned = ((*(freedesc)).rx_tid).hw_qdesc_vaddr_unaligned;
    (*(desc)).free_ts = qdf_get_system_timestamp();
    qdf_spin_lock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock), ((b"dp_reo_desc_defer_free_enqueue\0".as_ptr()) as *const u8));
    if (!((*(soc)).reo_desc_deferred_freelist_init)) {
        __qdf_mem_free(((desc) as *mut core::ffi::c_void));
        qdf_spin_unlock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock));
        return ((0 as i32)) != 0;
    }
    qdf_list_insert_back((((&raw mut (*(soc)).reo_desc_deferred_freelist)) as *mut qdf_list_s), ((desc) as *mut list_head));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock));
    return ((1 as i32)) != 0;
}

// source line 465
unsafe extern "C" fn dp_reo_desc_defer_free(mut soc: *mut dp_soc) {
    let mut desc: *mut reo_desc_deferred_freelist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_desc_deferred_freelist_node);
    let mut curr_ts: u64 = qdf_get_system_timestamp();
    qdf_spin_lock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock), ((b"dp_reo_desc_defer_free\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((((qdf_list_peek_front((((&raw mut (*(soc)).reo_desc_deferred_freelist)) as *mut qdf_list_s), (((((&raw mut (desc))) as *mut *mut reo_desc_deferred_freelist_node)) as *mut *mut list_head))) == ((0 as u32)))) && (((curr_ts) > ((((*(desc)).free_ts).wrapping_add((((30000 as i32)) as u64))))))) {
        qdf_list_remove_front((((&raw mut (*(soc)).reo_desc_deferred_freelist)) as *mut qdf_list_s), (((((&raw mut (desc))) as *mut *mut reo_desc_deferred_freelist_node)) as *mut *mut list_head));
        qdf_mem_unmap_nbytes_single((*(soc)).osdev, (*(desc)).hw_qdesc_paddr, (0 as u32), (((*(desc)).hw_qdesc_alloc_size) as i32));
        __qdf_mem_free((*(desc)).hw_qdesc_vaddr_unaligned);
        __qdf_mem_free(((desc) as *mut core::ffi::c_void));
        curr_ts = qdf_get_system_timestamp();
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).reo_desc_deferred_freelist_lock)) as *mut qdf_spinlock));
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_free_list_for_invalid_flush(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    let mut addr_deref_val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut curr_ts: u64 = qdf_get_system_timestamp();
    let mut max_list_size: u32 = (((*((*(soc)).wlan_cfg_ctx)).qref_control_size) as u32);
    if ((max_list_size) == ((0 as u32))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((*(soc)).free_addr_list_idx))) { break '__kf_loop_1; }
            addr_deref_val = ((((*((*(soc)).list_qdesc_addr_free).wrapping_offset((i) as isize))).hw_qdesc_vaddr_unalign) as *mut u32);
            if (((((((((*(addr_deref_val))) == ((3720277892 as u32)))) || ((((*(addr_deref_val))) == ((2914971524 as u32)))))) || ((((*(addr_deref_val))) == ((3183406980 as u32)))))) || ((((*(addr_deref_val))) == ((3451842436 as u32))))) {
                if ((((*((*(soc)).list_qdesc_addr_free).wrapping_offset((i) as isize))).ts_hw_flush_back) == ((0 as u64))) {
                    ((*((*(soc)).list_qdesc_addr_free).wrapping_offset((i) as isize))).ts_hw_flush_back = curr_ts;
                }
            }
        }
    }
}

// source line 540
unsafe extern "C" fn dp_reo_desc_free(mut soc: *mut dp_soc, mut cb_ctxt: *mut core::ffi::c_void, mut reo_status: *mut hal_reo_status) {
    let mut freedesc: *mut reo_desc_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_desc_list_node);
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut curr_ts: u64 = 0 as u64;
    '__lbl_out: {
        freedesc = ((cb_ctxt) as *mut reo_desc_list_node);
        rx_tid = (((&raw mut (*(freedesc)).rx_tid)) as *mut dp_rx_tid);
        curr_ts = qdf_get_system_timestamp();
        if (((((((*(reo_status)).fl_cache_status).header).status) != ((0 as u32)))) && ((((((*(reo_status)).fl_cache_status).header).status) != ((((255 as i32)) as u32))))) {
            qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx tid HW desc flush failed(%d): tid %d\0".as_ptr()) as *const u8), ((b"dp_reo_desc_free\0".as_ptr()) as *const u8), soc, (((*(reo_status)).rx_queue_status).header).status, ((*(freedesc)).rx_tid).tid);
        }
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: %lu hw_qdesc_paddr: %pK, tid:%d\0".as_ptr()) as *const u8), ((b"dp_reo_desc_free\0".as_ptr()) as *const u8), soc, curr_ts, (((*(rx_tid)).hw_qdesc_paddr) as *mut core::ffi::c_void), (*(rx_tid)).tid);
        if dp_reo_desc_defer_free_enqueue(soc, freedesc) {
            break '__lbl_out;
        }
        add_entry_free_list(soc, rx_tid);
        hal_reo_shared_qaddr_cache_clear((*(soc)).hal_soc);
        qdf_mem_unmap_nbytes_single((*(soc)).osdev, (*(rx_tid)).hw_qdesc_paddr, (0 as u32), (((*(rx_tid)).hw_qdesc_alloc_size) as i32));
        check_free_list_for_invalid_flush(soc);
        (*((((*(rx_tid)).hw_qdesc_vaddr_unaligned) as *mut u32))) = (0 as u32);
        __qdf_mem_free((*(rx_tid)).hw_qdesc_vaddr_unaligned);
    } // label: out
    __qdf_mem_free(((freedesc) as *mut core::ffi::c_void));
}

// source line 592
#[inline(always)]
unsafe extern "C" fn dp_reo_desc_addr_chk(mut dma_addr: u64) -> i32 {
    return (0 as i32);
}

// source line 599
#[inline(always)]
unsafe extern "C" fn dp_rx_tid_setup_error_process(mut tid_bitmap: u32, mut peer: *mut dp_peer) {
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut tid: i32 = 0 as i32;
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    {
        tid = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
            if (!(((((((1 as u64)) << ((tid) as u32))) & (((tid_bitmap) as u64)))) != 0)) {
                continue '__kf_loop_1;
            }
            rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            if (!(!((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null())) {
                continue '__kf_loop_1;
            }
            if ((dp_reo_desc_addr_chk((*(rx_tid)).hw_qdesc_paddr)) == ((0 as i32))) {
                qdf_mem_unmap_nbytes_single((*(soc)).osdev, (*(rx_tid)).hw_qdesc_paddr, (0 as u32), (((*(rx_tid)).hw_qdesc_alloc_size) as i32));
            }
            __qdf_mem_free((*(rx_tid)).hw_qdesc_vaddr_unaligned);
            (*(rx_tid)).hw_qdesc_vaddr_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(rx_tid)).hw_qdesc_paddr = (0 as u64);
        }
    }
}

// source line 627
unsafe extern "C" fn dp_single_rx_tid_setup(mut peer: *mut dp_peer, mut tid: i32, mut ba_window_size: u32, mut start_seq: u32) -> u32 {
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut hw_qdesc_size: u32 = 0 as u32;
    let mut hw_qdesc_align: u32 = 0 as u32;
    let mut hal_pn_type: i32 = 0 as i32;
    let mut hw_qdesc_vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut alloc_tries: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
                vdev = (*(peer)).vdev;
                soc = (*((*(vdev)).pdev)).soc;
                alloc_tries = (0 as u32);
                status = (0 as u32);
                (*(rx_tid)).delba_tx_status = (0 as u8);
                (*(rx_tid)).ppdu_id_2k = (0 as u32);
                (*(rx_tid)).num_of_addba_req = (0 as u32);
                (*(rx_tid)).num_of_delba_req = (0 as u32);
                (*(rx_tid)).num_of_addba_resp = (0 as u32);
                (*(rx_tid)).num_addba_rsp_failed = (0 as u32);
                (*(rx_tid)).num_addba_rsp_success = (0 as u32);
                (*(rx_tid)).delba_tx_success_cnt = (0 as u32);
                (*(rx_tid)).delba_tx_fail_cnt = (0 as u32);
                (*(rx_tid)).statuscode = (0 as u16);
                hw_qdesc_size = hal_get_reo_qdesc_size((*(soc)).hal_soc, ba_window_size, tid);
                hw_qdesc_align = hal_get_reo_qdesc_align((*(soc)).hal_soc);
                (*(rx_tid)).hw_qdesc_alloc_size = hw_qdesc_size;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: try_desc_alloc
            1 => {
                (*(rx_tid)).hw_qdesc_vaddr_unaligned = __qdf_mem_malloc((((*(rx_tid)).hw_qdesc_alloc_size) as u64), ((b"dp_single_rx_tid_setup\0".as_ptr()) as *const u8), (((671 as i32)) as u32));
                if (!(!((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null())) {
                    qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx tid HW desc alloc failed: tid %d\0".as_ptr()) as *const u8), ((b"dp_single_rx_tid_setup\0".as_ptr()) as *const u8), soc, tid);
                    return (((2 as i32)) as u32);
                }
                if ({ let __a: u64 = (((*(rx_tid)).hw_qdesc_vaddr_unaligned) as u64); let __b: u64 = ((hw_qdesc_align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                    __qdf_mem_free((*(rx_tid)).hw_qdesc_vaddr_unaligned);
                    (*(rx_tid)).hw_qdesc_vaddr_unaligned = __qdf_mem_malloc((((((((*(rx_tid)).hw_qdesc_alloc_size).wrapping_add(hw_qdesc_align))).wrapping_sub((((1 as i32)) as u32)))) as u64), ((b"dp_single_rx_tid_setup\0".as_ptr()) as *const u8), (((687 as i32)) as u32));
                    if (!(!((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null())) {
                        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx tid HW desc alloc failed: tid %d\0".as_ptr()) as *const u8), ((b"dp_single_rx_tid_setup\0".as_ptr()) as *const u8), soc, tid);
                        return (((2 as i32)) as u32);
                    }
                    hw_qdesc_vaddr = (((((((((*(rx_tid)).hw_qdesc_vaddr_unaligned) as u64)).wrapping_add(((((hw_qdesc_align) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((hw_qdesc_align) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as *mut core::ffi::c_void);
                    __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Total Size %d Aligned Addr %pK\0".as_ptr()) as *const u8), soc, (*(rx_tid)).hw_qdesc_alloc_size, hw_qdesc_vaddr);
                } else {
                    hw_qdesc_vaddr = (*(rx_tid)).hw_qdesc_vaddr_unaligned;
                }
                (*(rx_tid)).hw_qdesc_vaddr_aligned = hw_qdesc_vaddr;
                txrx_peer = dp_get_txrx_peer(peer);
                match ((((*((((&raw mut (*(txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset(((1 as i32)) as isize))).sec_type) as i128) {
                    5 | 6 | 8 | 9 | 10 => '__kf_sw_1: {
                        hal_pn_type = (1 as i32);
                        break '__kf_sw_1;
                    },
                    7 => '__kf_sw_1: {
                        if (((*(vdev)).opmode) == ((((1 as i32)) as u32))) {
                            hal_pn_type = (2 as i32);
                        } else {
                            hal_pn_type = (3 as i32);
                        }
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        hal_pn_type = (0 as i32);
                        break '__kf_sw_1;
                    },
                }
                hal_reo_qdesc_setup((*(soc)).hal_soc, tid, ba_window_size, start_seq, hw_qdesc_vaddr, (*(rx_tid)).hw_qdesc_paddr, hal_pn_type, (*(vdev)).vdev_stats_id);
                ret = qdf_mem_map_nbytes_single((*(soc)).osdev, hw_qdesc_vaddr, (0 as u32), (((*(rx_tid)).hw_qdesc_alloc_size) as i32), (((&raw mut (*(rx_tid)).hw_qdesc_paddr)) as *mut u64));
                if (!((ret) != 0)) {
                    add_entry_alloc_list(soc, rx_tid, peer, hw_qdesc_vaddr);
                }
                if ((((dp_reo_desc_addr_chk((*(rx_tid)).hw_qdesc_paddr)) != ((0 as i32)))) || ((ret) != 0)) {
                    __qdf_mem_free((*(rx_tid)).hw_qdesc_vaddr_unaligned);
                    (*(rx_tid)).hw_qdesc_vaddr_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    if (({ let __old = alloc_tries; let __nv = (__old).wrapping_add(1); alloc_tries = __nv; __old }) < ((((10 as i32)) as u32))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx tid %d desc alloc fail (lowmem)\0".as_ptr()) as *const u8), ((b"dp_single_rx_tid_setup\0".as_ptr()) as *const u8), soc, tid);
                        status = (((2 as i32)) as u32);
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                return (0 as u32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: error
            2 => {
                dp_rx_tid_setup_error_process((((((1 as i32)) << ((tid) as u32))) as u32), peer);
                return status;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tid_setup_wifi3(mut peer: *mut dp_peer, mut tid_bitmap: u32, mut ba_window_size: u32, mut start_seq: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tid: i32 = 0 as i32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut setup_fail_cnt: u8 = 0 as u8;
    '__lbl_error: {
        '__lbl_send_wmi_reo_cmd: {
            vdev = (*(peer)).vdev;
            soc = (*((*(vdev)).pdev)).soc;
            setup_fail_cnt = (0 as u8);
            if (!((qdf_atomic_read((((&raw mut (*(peer)).is_default_route_set)) as *mut atomic_t))) != 0)) {
                return (((16 as i32)) as u32);
            }
            if (!(dp_rx_tid_setup_allow(peer))) {
                qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: skip rx tid setup for peer%pM\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
                break '__lbl_send_wmi_reo_cmd;
            }
            qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tid_bitmap 0x%x, ba_window_size %d, start_seq %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), tid_bitmap, ba_window_size, start_seq);
            {
                tid = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
                    if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
                    if (!(((((((1 as u64)) << ((tid) as u32))) & (((tid_bitmap) as u64)))) != 0)) {
                        continue '__kf_loop_1;
                    }
                    rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
                    (*(rx_tid)).ba_win_size = ((ba_window_size) as u16);
                    if !((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null() {
                        status = dp_rx_tid_update_wifi3(peer, tid, ba_window_size, start_seq, ((0 as i32)) != 0);
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Update tid %d fail\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), tid);
                            return status;
                        }
                        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Update tid %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), tid);
                        { let __old = tid_bitmap; let __nv = (__old & ((((!((((1 as u64)) << ((tid) as u32))))) as u32))); tid_bitmap = __nv; __nv };
                        continue '__kf_loop_1;
                    }
                    status = dp_single_rx_tid_setup(peer, tid, ba_window_size, start_seq);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set up tid %d fail, status=%d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), tid, status);
                        { let __old = tid_bitmap; let __nv = (__old & ((((!((((1 as u64)) << ((tid) as u32))))) as u32))); tid_bitmap = __nv; __nv };
                        { let __old = setup_fail_cnt; let __nv = (__old).wrapping_add(1); setup_fail_cnt = __nv; __old };
                        continue '__kf_loop_1;
                    }
                }
            }
            if (!((tid_bitmap) != 0)) {
                qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tid_bitmap=0, no tid setup, setup_fail_cnt %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), ((setup_fail_cnt) as i32));
                if (!((setup_fail_cnt) != 0)) {
                    return (0 as u32);
                } else {
                    return (((16 as i32)) as u32);
                }
            }
        } // label: send_wmi_reo_cmd
        if dp_get_peer_vdev_roaming_in_progress(peer) {
            status = (((12 as i32)) as u32);
            break '__lbl_error;
        }
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pK, tids 0x%x, multi_reo %d, s_seq %d, w_size %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_setup_wifi3\0".as_ptr()) as *const u8), peer, tid_bitmap, ((((*(soc)).features).multi_rx_reorder_q_setup_support) as i32), start_seq, ba_window_size);
        status = dp_peer_rx_reorder_queue_setup(soc, peer, tid_bitmap, ba_window_size);
        if (((0 as u32)) == (status)) {
            return status;
        }
    } // label: error
    dp_rx_tid_setup_error_process(tid_bitmap, peer);
    return status;
    0 as u32
}

// source line 892
unsafe extern "C" fn dp_reo_desc_clean_up(mut soc: *mut dp_soc, mut desc: *mut reo_desc_list_node, mut reo_status: *mut hal_reo_status) {
    (*(desc)).free_ts = qdf_get_system_timestamp();
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_cmd_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    qdf_list_insert_back((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), ((desc) as *mut list_head));
}

// source line 908
#[inline(always)]
unsafe extern "C" fn dp_reo_limit_clean_batch_sz(mut list_size: *mut u32) {
    let mut curr_ts: u64 = qdf_get_system_timestamp();
    if (((*(list_size))) > ((((64 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %lu:freedesc number %d in freelist\0".as_ptr()) as *const u8), ((b"dp_reo_limit_clean_batch_sz\0".as_ptr()) as *const u8), curr_ts, (*(list_size)));
        (*(list_size)) = (((64 as i32)) as u32);
    }
}

// source line 962
unsafe extern "C" fn dp_resend_update_reo_cmd(mut soc: *mut dp_soc, mut desc: *mut reo_desc_list_node, mut rx_tid: *mut dp_rx_tid) -> u32 {
    let mut params: hal_reo_cmd_params = core::mem::zeroed::<hal_reo_cmd_params>();
    qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
    ((params).std).need_status = ((1 as i32)) != 0;
    ((params).std).addr_lo = (((((*(rx_tid)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
    ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
    hal_reo_cmd_update_queue_params::__bf_set_update_vld((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_vld((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (0 as u32));
    (*(desc)).resend_update_reo_cmd = ((0 as i32)) != 0;
    if ((dp_reo_send_cmd(soc, (((5 as i32)) as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), ((dp_rx_tid_delete_cb as *const ()) as *mut core::ffi::c_void), ((desc) as *mut core::ffi::c_void))) != ((0 as u32))) {
        (*(desc)).resend_update_reo_cmd = ((1 as i32)) != 0;
        (*(desc)).free_ts = qdf_get_system_timestamp();
        qdf_list_insert_back((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), ((desc) as *mut list_head));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: failed to send reo cmd CMD_UPDATE_RX_REO_QUEUE\0".as_ptr()) as *const u8), ((b"dp_resend_update_reo_cmd\0".as_ptr()) as *const u8));
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_cmd_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tid_delete_cb(mut soc: *mut dp_soc, mut cb_ctxt: *mut core::ffi::c_void, mut reo_status: *mut hal_reo_status) {
    let mut freedesc: *mut reo_desc_list_node = ((cb_ctxt) as *mut reo_desc_list_node);
    let mut list_size: u32 = 0 as u32;
    let mut desc: *mut reo_desc_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reo_desc_list_node);
    let mut curr_ts: u64 = qdf_get_system_timestamp();
    let mut desc_size: u32 = 0 as u32;
    let mut tot_desc_size: u32 = 0 as u32;
    let mut params: hal_reo_cmd_params = core::mem::zeroed::<hal_reo_cmd_params>();
    let mut flush_failure: bool = ((0 as i32)) != 0;
    if (((((*(reo_status)).rx_queue_status).header).status) == ((((255 as i32)) as u32))) {
        qdf_mem_zero(((reo_status) as *mut core::ffi::c_void), (((108u64)) as u32));
        (((*(reo_status)).fl_cache_status).header).status = (((255 as i32)) as u32);
        dp_reo_desc_free(soc, ((freedesc) as *mut core::ffi::c_void), reo_status);
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_cmd_send_drain)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return;
    } else {
        if (((((*(reo_status)).rx_queue_status).header).status) != ((0 as u32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx tid HW desc deletion failed(%d): tid %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_delete_cb\0".as_ptr()) as *const u8), (((*(reo_status)).rx_queue_status).header).status, ((*(freedesc)).rx_tid).tid);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
    }
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: rx_tid: %d status: %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_delete_cb\0".as_ptr()) as *const u8), soc, ((*(freedesc)).rx_tid).tid, (((*(reo_status)).rx_queue_status).header).status);
    qdf_spin_lock_bh((((&raw mut (*(soc)).reo_desc_freelist_lock)) as *mut qdf_spinlock), ((b"dp_rx_tid_delete_cb\0".as_ptr()) as *const u8));
    (*(freedesc)).free_ts = curr_ts;
    qdf_list_insert_back_size((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), ((freedesc) as *mut list_head), (((&raw mut (list_size))) as *mut u32));
    dp_reo_limit_clean_batch_sz((((&raw mut (list_size))) as *mut u32));
    '__kf_loop_1: while ((((qdf_list_peek_front((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), (((((&raw mut (desc))) as *mut *mut reo_desc_list_node)) as *mut *mut list_head))) == ((0 as u32)))) && (((((((list_size) >= ((((64 as i32)) as u32)))) || (((curr_ts) > ((((*(desc)).free_ts).wrapping_add((((1000 as i32)) as u64)))))))) || (((((((*(desc)).resend_update_reo_cmd) as i32)) != 0) && ((list_size) != 0)))))) {
        let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
        qdf_list_remove_front((((&raw mut (*(soc)).reo_desc_freelist)) as *mut qdf_list_s), (((((&raw mut (desc))) as *mut *mut reo_desc_list_node)) as *mut *mut list_head));
        { let __old = list_size; let __nv = (__old).wrapping_sub(1); list_size = __nv; __old };
        rx_tid = (((&raw mut (*(desc)).rx_tid)) as *mut dp_rx_tid);
        if (*(desc)).resend_update_reo_cmd {
            if ((dp_resend_update_reo_cmd(soc, desc, rx_tid)) != ((0 as u32))) {
                break '__kf_loop_1;
            } else {
                continue '__kf_loop_1;
            }
        }
        if ((*(desc)).pending_ext_desc_size) != 0 {
            tot_desc_size = (*(desc)).pending_ext_desc_size;
        } else {
            tot_desc_size = (*(rx_tid)).hw_qdesc_alloc_size;
        }
        desc_size = hal_get_reo_qdesc_size((*(soc)).hal_soc, (0 as u32), (16 as i32));
        '__kf_loop_2: while (({ let __old = tot_desc_size; let __nv = __old.wrapping_sub(desc_size); tot_desc_size = __nv; __nv }) > ((0 as u32))) {
            qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
            ((params).std).addr_lo = (((((((*(rx_tid)).hw_qdesc_paddr).wrapping_add(((tot_desc_size) as u64)))) & ((((4294967295 as u32)) as u64)))) as u32);
            ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
            if (((0 as u32)) != (dp_reo_send_cmd(soc, (((2 as i32)) as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fail to send CMD_CACHE_FLUSH:tid %d desc %pK\0".as_ptr()) as *const u8), ((b"dp_rx_tid_delete_cb\0".as_ptr()) as *const u8), (*(rx_tid)).tid, (((*(rx_tid)).hw_qdesc_paddr) as *mut core::ffi::c_void));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                (*(desc)).pending_ext_desc_size = ((tot_desc_size).wrapping_add(desc_size));
                dp_reo_desc_clean_up(soc, desc, reo_status);
                flush_failure = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
        }
        if flush_failure {
            break '__kf_loop_1;
        }
        (*(desc)).pending_ext_desc_size = desc_size;
        qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
        ((params).std).need_status = ((1 as i32)) != 0;
        ((params).std).addr_lo = (((((*(rx_tid)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
        ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
        if (((((*(rx_tid)).ba_win_size) as i32)) > ((256 as i32))) {
            (((params).u).fl_cache_params).flush_q_1k_desc = ((1 as i32)) != 0;
        }
        (((params).u).fl_cache_params).fwd_mpdus_in_queue = ((1 as i32)) != 0;
        if (((0 as u32)) != (dp_reo_send_cmd(soc, (((2 as i32)) as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), ((dp_reo_desc_free as *const ()) as *mut core::ffi::c_void), ((desc) as *mut core::ffi::c_void)))) {
            let mut reo_status: hal_reo_status = core::mem::zeroed::<hal_reo_status>();
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fail to send REO cmd to flush cache: tid %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_delete_cb\0".as_ptr()) as *const u8), (*(rx_tid)).tid);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            dp_reo_desc_clean_up(soc, desc, (((&raw mut (reo_status))) as *mut hal_reo_status));
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_cmd_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__kf_loop_1;
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).reo_desc_freelist_lock)) as *mut qdf_spinlock));
    dp_reo_desc_defer_free(soc);
}

// source line 1149
unsafe extern "C" fn dp_rx_tid_delete_wifi3(mut peer: *mut dp_peer, mut tid: i32) -> i32 {
    let mut rx_tid: *mut dp_rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    let mut reo_status: hal_reo_status = core::mem::zeroed::<hal_reo_status>();
    let mut params: hal_reo_cmd_params = core::mem::zeroed::<hal_reo_cmd_params>();
    let mut freedesc: *mut reo_desc_list_node = ((__qdf_mem_malloc((160u64), ((b"dp_rx_tid_delete_wifi3\0".as_ptr()) as *const u8), (((1156 as i32)) as u32))) as *mut reo_desc_list_node);
    if (!(!(freedesc).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: malloc failed for freedesc: tid %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_delete_wifi3\0".as_ptr()) as *const u8), soc, tid);
        return ((12 as i32)).wrapping_neg();
    }
    (*(freedesc)).rx_tid = (*(rx_tid));
    (*(freedesc)).resend_update_reo_cmd = ((0 as i32)) != 0;
    qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
    (((reo_status).rx_queue_status).header).status = (0 as u32);
    dp_rx_tid_delete_cb(soc, ((freedesc) as *mut core::ffi::c_void), (((&raw mut (reo_status))) as *mut hal_reo_status));
    (*(rx_tid)).hw_qdesc_vaddr_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rx_tid)).hw_qdesc_alloc_size = (0 as u32);
    (*(rx_tid)).hw_qdesc_paddr = (0 as u64);
    return (0 as i32);
}

// source line 1183
unsafe extern "C" fn dp_peer_setup_remaining_tids(mut peer: *mut dp_peer) {
    let mut tid: i32 = 0 as i32;
    let mut tid_bitmap: u32 = (0 as u32);
    {
        tid = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((16 as i32)))) { break '__kf_loop_1; }
            { let __old = tid_bitmap; let __nv = (__old | ((((((1 as u64)) << ((tid) as u32))) as u32))); tid_bitmap = __nv; __nv };
        }
    }
    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Sett up tid_bitmap 0x%x for peer %pK peer->local_id %d\0".as_ptr()) as *const u8), ((b"dp_peer_setup_remaining_tids\0".as_ptr()) as *const u8), tid_bitmap, peer, (((*(peer)).local_id) as i32));
    dp_rx_tid_setup_wifi3(peer, tid_bitmap, (((1 as i32)) as u32), (0 as u32));
}

// source line 1207
unsafe extern "C" fn dp_peer_rx_tids_init(mut peer: *mut dp_peer) {
    let mut tid: i32 = 0 as i32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut rx_tid_defrag: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        {
            tid = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
                if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
                rx_tid_defrag = (((((((&raw mut (*((*(peer)).txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
                (*(rx_tid_defrag)).array = (((&raw mut (*(rx_tid_defrag)).base)) as *mut dp_rx_reorder_array_elem);
                (*(rx_tid_defrag)).defrag_timeout_ms = (0 as u32);
                ((*(rx_tid_defrag)).defrag_waitlist_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
                ((*(rx_tid_defrag)).defrag_waitlist_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_rx_tid_defrag);
                ((*(rx_tid_defrag)).base).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                ((*(rx_tid_defrag)).base).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                (*(rx_tid_defrag)).tid = tid;
                (*(rx_tid_defrag)).defrag_peer = (*(peer)).txrx_peer;
            }
        }
    }
    if (((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null()))) && ((!((dp_peer::__bf_get_first_link(((peer) as *const dp_peer))) != 0)))) {
        return;
    }
    {
        tid = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((17 as i32)))) { break '__kf_loop_2; }
            rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            (*(rx_tid)).tid = tid;
            (*(rx_tid)).ba_win_size = (0 as u16);
            (*(rx_tid)).ba_status = (0 as i32);
        }
    }
}

// source line 1268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rx_tid_setup(mut peer: *mut dp_peer) {
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    let mut txrx_peer: *mut dp_txrx_peer = dp_get_txrx_peer(peer);
    let mut vdev: *mut dp_vdev = (*(peer)).vdev;
    dp_peer_rx_tids_init(peer);
    dp_rx_tid_setup_wifi3(peer, (((65536 as u64)) as u32), (((1 as i32)) as u32), (0 as u32));
    if ((core::hint::unlikely(((*(vdev)).mesh_vdev) != 0)) || (core::hint::unlikely((dp_txrx_peer::__bf_get_nawds_enabled(((txrx_peer) as *const dp_txrx_peer))) != 0))) {
        dp_rx_tid_setup_wifi3(peer, (((1 as u64)) as u32), ((hal_get_rx_max_ba_window((*(soc)).hal_soc, (0 as i32))) as u32), (0 as u32));
    } else {
        dp_rx_tid_setup_wifi3(peer, (((1 as u64)) as u32), (((1 as i32)) as u32), (0 as u32));
    }
    dp_peer_setup_remaining_tids(peer);
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rx_cleanup(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
    let mut tid: i32 = 0 as i32;
    let mut tid_delete_mask: u32 = (0 as u32);
    if (!(!((*(peer)).txrx_peer).is_null())) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Remove tids for peer: %pK\0".as_ptr()) as *const u8), ((b"dp_peer_rx_cleanup\0".as_ptr()) as *const u8), peer);
    {
        tid = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
            let mut rx_tid: *mut dp_rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            let mut defrag_rx_tid: *mut dp_rx_tid_defrag = (((((((&raw mut (*((*(peer)).txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
            qdf_spin_lock_bh((((&raw mut (*(defrag_rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock), ((b"dp_peer_rx_cleanup\0".as_ptr()) as *const u8));
            if (((!((dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) != 0))) || ((((*((*(peer)).vdev)).opmode) == ((((3 as i32)) as u32))))) {
                dp_rx_defrag_waitlist_remove((*(peer)).txrx_peer, ((tid) as u32));
                dp_rx_reorder_flush_frag((*(peer)).txrx_peer, ((tid) as u32));
            }
            qdf_spin_unlock_bh((((&raw mut (*(defrag_rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
            qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_peer_rx_cleanup\0".as_ptr()) as *const u8));
            if !(((*((*(peer)).rx_tid).wrapping_offset((tid) as isize))).hw_qdesc_vaddr_unaligned).is_null() {
                dp_rx_tid_delete_wifi3(peer, tid);
                { let __old = tid_delete_mask; let __nv = (__old | ((((((1 as i32)) << ((tid) as u32))) as u32))); tid_delete_mask = __nv; __nv };
            }
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
        }
    }
}

// source line 1356
unsafe extern "C" fn dp_teardown_256_ba_sessions(mut peer: *mut dp_peer) {
    let mut delba_rcode: u8 = (0 as u8);
    let mut tid: i32 = 0 as i32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    tid = (((*((*((*((*(peer)).vdev)).pdev)).soc)).per_tid_basize_max_tid) as i32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
            rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_teardown_256_ba_sessions\0".as_ptr()) as *const u8));
            if (((((*(rx_tid)).ba_win_size) as i32)) <= ((64 as i32))) {
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                continue '__kf_loop_1;
            } else {
                if (((((*(rx_tid)).ba_status) == ((1 as i32)))) || ((((*(rx_tid)).ba_status) == ((2 as i32))))) {
                    if (!(((*(rx_tid)).delba_tx_status) != 0)) {
                        { let __lp = ((&raw mut (*(rx_tid)).delba_tx_retry)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        (*(rx_tid)).delba_tx_status = (((1 as i32)) as u8);
                        (*(rx_tid)).delba_rcode = (((38 as i32)) as u8);
                        delba_rcode = (*(rx_tid)).delba_rcode;
                        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                        if ((*(((*((*((*((*(peer)).vdev)).pdev)).soc)).cdp_soc).ol_ops)).send_delba).is_some() {
                            (((*(((*((*((*((*(peer)).vdev)).pdev)).soc)).cdp_soc).ol_ops)).send_delba).unwrap_unchecked())((*((*((*((*(peer)).vdev)).pdev)).soc)).ctrl_psoc, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((tid) as u8), delba_rcode, (0 as u8));
                        }
                    } else {
                        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                    }
                } else {
                    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                }
            }
        }
    }
}

// source line 1399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_addba_resp_tx_completion_wifi3(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut tid: u8, mut status: i32) -> i32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    '__lbl_fail: {
        '__lbl_success: {
            peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
            rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
            if (!(!(peer).is_null())) {
                __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
                break '__lbl_fail;
            }
            rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_addba_resp_tx_completion_wifi3\0".as_ptr()) as *const u8));
            if (status) != 0 {
                { let __lp = ((&raw mut (*(rx_tid)).num_addba_rsp_failed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if !((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null() {
                    dp_rx_tid_update_wifi3(peer, ((tid) as i32), (((1 as i32)) as u32), (((4096 as i32)) as u32), ((0 as i32)) != 0);
                }
                (*(rx_tid)).ba_status = (0 as i32);
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RxTid- %d addba rsp tx completion failed\0".as_ptr()) as *const u8), ((b"dp_addba_resp_tx_completion_wifi3\0".as_ptr()) as *const u8), ((tid) as i32));
                break '__lbl_success;
            }
            { let __lp = ((&raw mut (*(rx_tid)).num_addba_rsp_success)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(rx_tid)).ba_status) == ((0 as i32))) {
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Rx Tid- %d hw qdesc is not in IN_PROGRESS\0".as_ptr()) as *const u8), ((b"dp_addba_resp_tx_completion_wifi3\0".as_ptr()) as *const u8), cdp_soc, ((tid) as i32));
                break '__lbl_fail;
            }
            if (!((qdf_atomic_read((((&raw mut (*(peer)).is_default_route_set)) as *mut atomic_t))) != 0)) {
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: default route is not set for peer: %pM\0".as_ptr()) as *const u8), cdp_soc, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
                break '__lbl_fail;
            }
            if (dp_rx_tid_update_wifi3(peer, ((tid) as i32), (((*(rx_tid)).ba_win_size) as u32), (((*(rx_tid)).startseqnum) as u32), ((0 as i32)) != 0)) != 0 {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed update REO SSN\0".as_ptr()) as *const u8), ((b"dp_addba_resp_tx_completion_wifi3\0".as_ptr()) as *const u8));
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tid %u window_size %u start_seq_num %u\0".as_ptr()) as *const u8), ((b"dp_addba_resp_tx_completion_wifi3\0".as_ptr()) as *const u8), ((tid) as i32), (((*(rx_tid)).ba_win_size) as i32), (((*(rx_tid)).startseqnum) as i32));
            if (((((*(peer)).active_ba_session_cnt) as i32)) == ((0 as i32))) {
                if (((((((*(rx_tid)).ba_win_size) as i32)) > ((64 as i32)))) && ((((((*(rx_tid)).ba_win_size) as i32)) <= ((256 as i32))))) {
                    (*(peer)).hw_buffer_size = (((256 as i32)) as u16);
                } else {
                    if (((((((*(rx_tid)).ba_win_size) as i32)) <= ((1024 as i32)))) && ((((((*(rx_tid)).ba_win_size) as i32)) > ((256 as i32))))) {
                        (*(peer)).hw_buffer_size = (((1024 as i32)) as u16);
                    } else {
                        (*(peer)).hw_buffer_size = (((64 as i32)) as u16);
                    }
                }
            }
            (*(rx_tid)).ba_status = (1 as i32);
            { let __lp = ((&raw mut (*(peer)).active_ba_session_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            if ((*(peer)).kill_256_sessions) != 0 {
                dp_teardown_256_ba_sessions(peer);
                (*(peer)).kill_256_sessions = (0 as u8);
            }
        } // label: success
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (0 as i32);
    } // label: fail
    if !(peer).is_null() {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    }
    return (16 as i32);
    0 as i32
}

// source line 1492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_addba_responsesetup_wifi3(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut tid: u8, mut dialogtoken: *mut u8, mut statuscode: *mut u16, mut buffersize: *mut u16, mut batimeout: *mut u16) -> u32 {
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut status: u32 = (0 as u32);
    let mut peer: *mut dp_peer = dp_peer_find_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
        return (((16 as i32)) as u32);
    }
    rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_addba_responsesetup_wifi3\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(rx_tid)).num_of_addba_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(dialogtoken)) = (((*(rx_tid)).dialogtoken) as u8);
    (*(statuscode)) = (*(rx_tid)).statuscode;
    (*(buffersize)) = (*(rx_tid)).ba_win_size;
    (*(batimeout)) = (0 as u16);
    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return status;
}

// source line 1532
unsafe extern "C" fn dp_check_ba_buffersize(mut peer: *mut dp_peer, mut tid: u16, mut buffersize: u16) {
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut max_ba_window: u16 = 0 as u16;
    '__lbl_out: {
        rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
        soc = (*((*((*(peer)).vdev)).pdev)).soc;
        max_ba_window = hal_get_rx_max_ba_window((*(soc)).hal_soc, ((tid) as i32));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Input buffersize %d, max dp allowed %d\0".as_ptr()) as *const u8), ((b"dp_check_ba_buffersize\0".as_ptr()) as *const u8), ((buffersize) as i32), ((max_ba_window) as i32));
        buffersize = (((if ((((buffersize) as i32)) < (((max_ba_window) as i32))) { ((buffersize) as i32) } else { ((max_ba_window) as i32) })) as u16);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pM per_tid_basize_max_tid %d tid %d buffersize %d hw_buffer_size %d\0".as_ptr()) as *const u8), ((b"dp_check_ba_buffersize\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((*(soc)).per_tid_basize_max_tid) as i32), ((tid) as i32), ((buffersize) as i32), (((*(peer)).hw_buffer_size) as i32));
        rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
        if ((((((*(soc)).per_tid_basize_max_tid) as i32)) != 0) && (((((tid) as i32)) < ((((*(soc)).per_tid_basize_max_tid) as i32))))) {
            (*(rx_tid)).ba_win_size = buffersize;
            break '__lbl_out;
        } else {
            if (((((*(peer)).active_ba_session_cnt) as i32)) == ((0 as i32))) {
                (*(rx_tid)).ba_win_size = buffersize;
            } else {
                if (((((*(peer)).hw_buffer_size) as i32)) == ((64 as i32))) {
                    if ((((buffersize) as i32)) <= ((64 as i32))) {
                        (*(rx_tid)).ba_win_size = buffersize;
                    } else {
                        (*(rx_tid)).ba_win_size = (*(peer)).hw_buffer_size;
                    }
                } else {
                    if (((((*(peer)).hw_buffer_size) as i32)) == ((256 as i32))) {
                        if ((((buffersize) as i32)) > ((64 as i32))) {
                            (*(rx_tid)).ba_win_size = buffersize;
                        } else {
                            (*(rx_tid)).ba_win_size = buffersize;
                            (*(peer)).hw_buffer_size = (((64 as i32)) as u16);
                            (*(peer)).kill_256_sessions = (((1 as i32)) as u8);
                        }
                    } else {
                        if ((((buffersize) as i32)) <= ((1024 as i32))) {
                            (*(rx_tid)).ba_win_size = buffersize;
                        } else {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid buffer size %d\0".as_ptr()) as *const u8), ((b"dp_check_ba_buffersize\0".as_ptr()) as *const u8), ((buffersize) as i32));
                            {
                                {
                                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_check_ba_buffersize\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_tid.c\0".as_ptr()) as *mut u8), (1581 as i32)) };
                                    dump_stack();
                                    {
                                        {
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } // label: out
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rx_tid->ba_win_size %d peer->hw_buffer_size %d peer->kill_256_sessions %d\0".as_ptr()) as *const u8), ((b"dp_check_ba_buffersize\0".as_ptr()) as *const u8), (((*(rx_tid)).ba_win_size) as i32), (((*(peer)).hw_buffer_size) as i32), (((*(peer)).kill_256_sessions) as i32));
}

// source line 1593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tid_update_ba_win_size(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut tid: u8, mut buffersize: u16) -> u32 {
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
        return (((16 as i32)) as u32);
    }
    rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_rx_tid_update_ba_win_size\0".as_ptr()) as *const u8));
    (*(rx_tid)).ba_win_size = buffersize;
    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer %pM, tid %d, update BA win size to %d\0".as_ptr()) as *const u8), ((b"dp_rx_tid_update_ba_win_size\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((tid) as i32), ((buffersize) as i32));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 1624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_addba_requestprocess_wifi3(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut dialogtoken: u8, mut tid: u16, mut batimeout: u16, mut buffersize: u16, mut startseqnum: u16) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_fail: {
        status = (0 as u32);
        rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
        peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
            return (16 as i32);
        }
        rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
        qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_addba_requestprocess_wifi3\0".as_ptr()) as *const u8));
        { let __lp = ((&raw mut (*(rx_tid)).num_of_addba_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*(rx_tid)).ba_status) == ((1 as i32)))) && (!((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null())) {
            dp_rx_tid_update_wifi3(peer, ((tid) as i32), (((1 as i32)) as u32), (((4096 as i32)) as u32), ((0 as i32)) != 0);
            (*(rx_tid)).ba_status = (0 as i32);
            { let __lp = ((&raw mut (*(peer)).active_ba_session_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Rx Tid- %d hw qdesc is already setup\0".as_ptr()) as *const u8), cdp_soc, ((tid) as i32));
        }
        if (((*(rx_tid)).ba_status) == ((2 as i32))) {
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            status = (((16 as i32)) as u32);
            break '__lbl_fail;
        }
        if (((((*(rx_tid)).rx_ba_win_size_override) as i32)) == ((1 as i32))) {
            qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: disable BA session\0".as_ptr()) as *const u8), ((b"dp_addba_requestprocess_wifi3\0".as_ptr()) as *const u8), cdp_soc);
            buffersize = (((1 as i32)) as u16);
        } else {
            if ((*(rx_tid)).rx_ba_win_size_override) != 0 {
                qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: override BA win to %d\0".as_ptr()) as *const u8), ((b"dp_addba_requestprocess_wifi3\0".as_ptr()) as *const u8), cdp_soc, (((*(rx_tid)).rx_ba_win_size_override) as i32));
                buffersize = (*(rx_tid)).rx_ba_win_size_override;
            } else {
                qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: restore BA win %d based on addba req\0".as_ptr()) as *const u8), ((b"dp_addba_requestprocess_wifi3\0".as_ptr()) as *const u8), cdp_soc, ((buffersize) as i32));
            }
        }
        dp_check_ba_buffersize(peer, tid, buffersize);
        if (dp_rx_tid_setup_wifi3(peer, (((((1 as u64)) << ((((tid) as i32)) as u32))) as u32), (((*(rx_tid)).ba_win_size) as u32), ((startseqnum) as u32))) != 0 {
            (*(rx_tid)).ba_status = (0 as i32);
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            status = (((16 as i32)) as u32);
            break '__lbl_fail;
        }
        (*(rx_tid)).ba_status = (2 as i32);
        (*(rx_tid)).dialogtoken = ((dialogtoken) as u16);
        (*(rx_tid)).startseqnum = startseqnum;
        if (((((*(rx_tid)).userstatuscode) as i32)) != ((0 as i32))) {
            (*(rx_tid)).statuscode = (*(rx_tid)).userstatuscode;
        } else {
            (*(rx_tid)).statuscode = (0 as u16);
        }
        if (((((*(rx_tid)).rx_ba_win_size_override) as i32)) == ((1 as i32))) {
            (*(rx_tid)).statuscode = (((37 as i32)) as u16);
        }
        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
    } // label: fail
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ((status) as i32);
    0 as i32
}

// source line 1709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_addba_response(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut tid: u8, mut statuscode: u16) -> u32 {
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
        return (((16 as i32)) as u32);
    }
    rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_set_addba_response\0".as_ptr()) as *const u8));
    (*(rx_tid)).userstatuscode = statuscode;
    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 1732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_delba_process_wifi3(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut tid: i32, mut reasoncode: u16) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_fail: {
        status = (0 as u32);
        peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
            return (16 as i32);
        }
        rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
        qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_delba_process_wifi3\0".as_ptr()) as *const u8));
        if (((((*(rx_tid)).ba_status) == ((0 as i32)))) || ((((*(rx_tid)).ba_status) == ((2 as i32))))) {
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            status = (((16 as i32)) as u32);
            break '__lbl_fail;
        }
        (*(rx_tid)).delba_rcode = ((reasoncode) as u8);
        { let __lp = ((&raw mut (*(rx_tid)).num_of_delba_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        dp_rx_tid_update_wifi3(peer, tid, (((1 as i32)) as u32), (((4096 as i32)) as u32), ((0 as i32)) != 0);
        (*(rx_tid)).ba_status = (0 as i32);
        { let __lp = ((&raw mut (*(peer)).active_ba_session_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
    } // label: fail
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ((status) as i32);
    0 as i32
}

// source line 1771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_delba_tx_completion_wifi3(mut cdp_soc: *mut cdp_soc_t, mut peer_mac: *mut u8, mut vdev_id: u16, mut tid: u8, mut status: i32) -> i32 {
    let mut ret: u32 = 0 as u32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    '__lbl_end: {
        ret = (0 as u32);
        rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
        peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), ((vdev_id) as u8), (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), cdp_soc);
            return (16 as i32);
        }
        rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
        qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_delba_tx_completion_wifi3\0".as_ptr()) as *const u8));
        if (status) != 0 {
            { let __lp = ((&raw mut (*(rx_tid)).delba_tx_fail_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*(rx_tid)).delba_tx_retry) as i32)) >= ((3 as i32))) {
                (*(rx_tid)).delba_tx_retry = (0 as u8);
                (*(rx_tid)).delba_tx_status = (0 as u8);
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            } else {
                { let __lp = ((&raw mut (*(rx_tid)).delba_tx_retry)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(rx_tid)).delba_tx_status = (((1 as i32)) as u8);
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                if ((*(((*((*((*((*(peer)).vdev)).pdev)).soc)).cdp_soc).ol_ops)).send_delba).is_some() {
                    (((*(((*((*((*((*(peer)).vdev)).pdev)).soc)).cdp_soc).ol_ops)).send_delba).unwrap_unchecked())((*((*((*((*(peer)).vdev)).pdev)).soc)).ctrl_psoc, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), tid, (*(rx_tid)).delba_rcode, (0 as u8));
                }
            }
            break '__lbl_end;
        } else {
            { let __lp = ((&raw mut (*(rx_tid)).delba_tx_success_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(rx_tid)).delba_tx_retry = (0 as u8);
            (*(rx_tid)).delba_tx_status = (0 as u8);
        }
        if (((*(rx_tid)).ba_status) == ((1 as i32))) {
            dp_rx_tid_update_wifi3(peer, ((tid) as i32), (((1 as i32)) as u32), (((4096 as i32)) as u32), ((0 as i32)) != 0);
            (*(rx_tid)).ba_status = (0 as i32);
            { let __lp = ((&raw mut (*(peer)).active_ba_session_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if (((*(rx_tid)).ba_status) == ((2 as i32))) {
            dp_rx_tid_update_wifi3(peer, ((tid) as i32), (((1 as i32)) as u32), (((4096 as i32)) as u32), ((0 as i32)) != 0);
            (*(rx_tid)).ba_status = (0 as i32);
        }
        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
    } // label: end
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ((ret) as i32);
    0 as i32
}

// source line 1830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_pn_check_wifi3(mut soc_t: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut sec_type: u32, mut rx_pn: *mut u32) -> u32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut i: i32 = 0 as i32;
    let mut pn_size: u8 = 0 as u8;
    let mut params: hal_reo_cmd_params = core::mem::zeroed::<hal_reo_cmd_params>();
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    peer = dp_peer_get_tgt_peer_hash_find(((soc_t) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    vdev = (*(peer)).vdev;
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: VDEV is NULL!\0".as_ptr()) as *const u8), soc);
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    pdev = (*(vdev)).pdev;
    soc = (*(pdev)).soc;
    qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
    ((params).std).need_status = ((1 as i32)) != 0;
    hal_reo_cmd_update_queue_params::__bf_set_update_pn_valid((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_update_pn_size((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_update_pn((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_update_pn_check_needed((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_update_svld((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
    hal_reo_cmd_update_queue_params::__bf_set_svld((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (0 as u32));
    match ((sec_type) as i128) {
        5 | 6 | 8 | 9 | 10 => '__kf_sw_1: {
            hal_reo_cmd_update_queue_params::__bf_set_pn_check_needed((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
            hal_reo_cmd_update_queue_params::__bf_set_pn_size((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
            pn_size = (((48 as i32)) as u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            hal_reo_cmd_update_queue_params::__bf_set_pn_check_needed((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
            hal_reo_cmd_update_queue_params::__bf_set_pn_size((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((2 as i32)) as u32));
            pn_size = (((128 as i32)) as u8);
            if (((*(vdev)).opmode) == ((((1 as i32)) as u32))) {
                hal_reo_cmd_update_queue_params::__bf_set_pn_even((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
                hal_reo_cmd_update_queue_params::__bf_set_update_pn_even((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
            } else {
                hal_reo_cmd_update_queue_params::__bf_set_pn_uneven((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
                hal_reo_cmd_update_queue_params::__bf_set_update_pn_uneven((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            hal_reo_cmd_update_queue_params::__bf_set_pn_check_needed((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (0 as u32));
            pn_size = (0 as u8);
            break '__kf_sw_1;
        },
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_2; }
            let mut rx_tid: *mut dp_rx_tid = (((((*(peer)).rx_tid).wrapping_offset((i) as isize))) as *mut dp_rx_tid);
            qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_set_pn_check_wifi3\0".as_ptr()) as *const u8));
            if !((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null() {
                ((params).std).addr_lo = (((((*(rx_tid)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
                ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
                if (pn_size) != 0 {
                    qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: PN set for TID:%d pn:%x:%x:%x:%x\0".as_ptr()) as *const u8), ((b"dp_set_pn_check_wifi3\0".as_ptr()) as *const u8), soc, i, (*(rx_pn).wrapping_offset(((3 as i32)) as isize)), (*(rx_pn).wrapping_offset(((2 as i32)) as isize)), (*(rx_pn).wrapping_offset(((1 as i32)) as isize)), (*(rx_pn).wrapping_offset(((0 as i32)) as isize)));
                    hal_reo_cmd_update_queue_params::__bf_set_update_pn_valid((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (((1 as i32)) as u32));
                    hal_reo_cmd_update_queue_params::__bf_set_pn_31_0((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (*(rx_pn).wrapping_offset(((0 as i32)) as isize)));
                    hal_reo_cmd_update_queue_params::__bf_set_pn_63_32((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (*(rx_pn).wrapping_offset(((1 as i32)) as isize)));
                    hal_reo_cmd_update_queue_params::__bf_set_pn_95_64((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (*(rx_pn).wrapping_offset(((2 as i32)) as isize)));
                    hal_reo_cmd_update_queue_params::__bf_set_pn_127_96((((&raw mut ((params).u).upd_queue_params)) as *mut hal_reo_cmd_update_queue_params), (*(rx_pn).wrapping_offset(((3 as i32)) as isize)));
                }
                (*(rx_tid)).pn_size = pn_size;
                if (dp_reo_send_cmd(soc, (((5 as i32)) as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), ((dp_rx_tid_update_cb as *const ()) as *mut core::ffi::c_void), ((rx_tid) as *mut core::ffi::c_void))) != 0 {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fail to send CMD_UPDATE_RX_REO_QUEUEtid %d desc %pK\0".as_ptr()) as *const u8), ((b"dp_set_pn_check_wifi3\0".as_ptr()) as *const u8), (*(rx_tid)).tid, (((*(rx_tid)).hw_qdesc_paddr) as *mut core::ffi::c_void));
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_cmd_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
            } else {
                qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: PN Check not setup for TID :%d \0".as_ptr()) as *const u8), ((b"dp_set_pn_check_wifi3\0".as_ptr()) as *const u8), soc, i);
            }
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
        }
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 1942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_delba_ind_handler(mut soc_handle: *mut core::ffi::c_void, mut peer_id: u16, mut tid: u8, mut win_sz: u16) -> u32 {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut status: u32 = (0 as u32);
    peer = dp_peer_get_ref_by_id(soc, peer_id, (((13 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Couldn't find peer from ID %d\0".as_ptr()) as *const u8), ((b"dp_rx_delba_ind_handler\0".as_ptr()) as *const u8), soc, ((peer_id) as i32));
        return (((16 as i32)) as u32);
    }
    {
        if core::hint::unlikely((!(((((tid) as i32)) < ((17 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"tid < 17\0".as_ptr()) as *mut u8), ((b"dp_rx_delba_ind_handler\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_tid.c\0".as_ptr()) as *mut u8), (1958 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
    if !((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null() {
        if (!(((*(rx_tid)).delba_tx_status) != 0)) {
            qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: PEER_ID: %d TID: %d, BA win: %d \0".as_ptr()) as *const u8), ((b"dp_rx_delba_ind_handler\0".as_ptr()) as *const u8), soc, ((peer_id) as i32), ((tid) as i32), ((win_sz) as i32));
            qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_rx_delba_ind_handler\0".as_ptr()) as *const u8));
            (*(rx_tid)).delba_tx_status = (((1 as i32)) as u8);
            (*(rx_tid)).rx_ba_win_size_override = (({ let mut __UNIQUE_ID_x__1206: u16 = (((63 as i32)) as u16);
let mut __UNIQUE_ID_y__1207: u16 = win_sz;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__1206) as i32)) < (((__UNIQUE_ID_y__1207) as i32))) { ((__UNIQUE_ID_x__1206) as i32) } else { ((__UNIQUE_ID_y__1207) as i32) }) }) as u16);
            (*(rx_tid)).delba_rcode = (((38 as i32)) as u8);
            qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            if ((*(((*(soc)).cdp_soc).ol_ops)).send_delba).is_some() {
                (((*(((*(soc)).cdp_soc).ol_ops)).send_delba).unwrap_unchecked())((*((*((*((*(peer)).vdev)).pdev)).soc)).ctrl_psoc, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), tid, (*(rx_tid)).delba_rcode, (0 as u8));
            }
        }
    } else {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: BA session is not setup for TID:%d \0".as_ptr()) as *const u8), ((b"dp_rx_delba_ind_handler\0".as_ptr()) as *const u8), soc, ((tid) as i32));
        status = (((16 as i32)) as u32);
    }
    dp_peer_unref_delete(peer, (((13 as i32)) as u32));
    return status;
}

// source line 2057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rxtid_stats(mut peer: *mut dp_peer, mut dp_stats_cmd_cb: Option<unsafe extern "C" fn(*mut dp_soc, *mut core::ffi::c_void, *mut hal_reo_status)>, mut cb_ctxt: *mut core::ffi::c_void) -> i32 {
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    let mut params: hal_reo_cmd_params = core::mem::zeroed::<hal_reo_cmd_params>();
    let mut i: i32 = 0 as i32;
    let mut stats_cmd_sent_cnt: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    if (!((dp_stats_cmd_cb).is_some())) {
        return stats_cmd_sent_cnt;
    }
    qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
            if ((((i) >= ((8 as i32)))) && (((i) != ((16 as i32))))) {
                continue '__kf_loop_1;
            }
            rx_tid = (((((*(peer)).rx_tid).wrapping_offset((i) as isize))) as *mut dp_rx_tid);
            if ((!(rx_tid).is_null()) && (!((*(rx_tid)).hw_qdesc_vaddr_unaligned).is_null())) {
                ((params).std).need_status = ((1 as i32)) != 0;
                ((params).std).addr_lo = (((((*(rx_tid)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
                ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
                if !(cb_ctxt).is_null() {
                    status = dp_reo_send_cmd(soc, (0 as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), ((match (dp_stats_cmd_cb) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void), cb_ctxt);
                } else {
                    status = dp_reo_send_cmd(soc, (0 as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), ((match (dp_stats_cmd_cb) { Some(__f) => __f as usize, None => 0usize }) as *mut core::ffi::c_void), ((rx_tid) as *mut core::ffi::c_void));
                }
                if (((0 as u32)) == (status)) {
                    { let __old = stats_cmd_sent_cnt; let __nv = (__old).wrapping_add(1); stats_cmd_sent_cnt = __nv; __old };
                }
                qdf_mem_zero((((((&raw mut (params))) as *mut hal_reo_cmd_params)) as *mut core::ffi::c_void), (((40u64)) as u32));
                ((params).std).need_status = ((0 as i32)) != 0;
                ((params).std).addr_lo = (((((*(rx_tid)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
                ((params).std).addr_hi = (((((*(rx_tid)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u8);
                (((params).u).fl_cache_params).flush_no_inval = ((1 as i32)) != 0;
                dp_reo_send_cmd(soc, (((2 as i32)) as u32), (((&raw mut (params))) as *mut hal_reo_cmd_params), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
    }
    return stats_cmd_sent_cnt;
}

// source line 2117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rx_tids_create(mut peer: *mut dp_peer) -> u32 {
    let mut i: u8 = 0 as u8;
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: skip for mld peer\0".as_ptr()) as *const u8), ((b"dp_peer_rx_tids_create\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if !((*(peer)).rx_tid).is_null() {
        {
            {
            }
        }
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer rx_tid mem already exist\0".as_ptr()) as *const u8), ((b"dp_peer_rx_tids_create\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(peer)).rx_tid = ((__qdf_mem_malloc((2176 as u64), ((b"dp_peer_rx_tids_create\0".as_ptr()) as *const u8), (((2133 as i32)) as u32))) as *mut dp_rx_tid);
    if (!(!((*(peer)).rx_tid).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to alloc tid for peer%pM\0".as_ptr()) as *const u8), ((b"dp_peer_rx_tids_create\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero((((*(peer)).rx_tid) as *mut core::ffi::c_void), (((2176 as u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_1; }
            qdf_spinlock_create((((&raw mut ((*((*(peer)).rx_tid).wrapping_offset((i) as isize))).tid_lock)) as *mut qdf_spinlock), ((b"dp_peer_rx_tids_create\0".as_ptr()) as *const u8), (2143 as i32));
        }
    }
    return (0 as u32);
}

// source line 2148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_rx_tids_destroy(mut peer: *mut dp_peer) {
    let mut i: u8 = 0 as u8;
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_1; }
                qdf_spinlock_destroy((((&raw mut ((*((*(peer)).rx_tid).wrapping_offset((i) as isize))).tid_lock)) as *mut qdf_spinlock));
            }
        }
        __qdf_mem_free((((*(peer)).rx_tid) as *mut core::ffi::c_void));
    }
    (*(peer)).rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
}

