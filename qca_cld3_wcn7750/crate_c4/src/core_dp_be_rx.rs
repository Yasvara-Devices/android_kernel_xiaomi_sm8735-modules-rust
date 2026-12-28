// ===========================================================================
// LAYER 1: Module Core Logic — dp_be_rx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/be/dp_be_rx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 135
#[inline(always)]
unsafe extern "C" fn dp_rx_update_flow_info(mut pdev: *mut dp_pdev, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut tid: i32) {
}

// source line 165
#[inline(always)]
unsafe extern "C" fn dp_rx_msdu_done_fail_event_record(mut soc: *mut dp_soc, mut rx_desc: *mut dp_rx_desc, mut nbuf: *mut sk_buff) {
}

// source line 174
unsafe extern "C" fn dp_rx_wds_learn(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut rx_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff) {
    let mut msdu_metadata: hal_rx_msdu_metadata = core::mem::zeroed::<hal_rx_msdu_metadata>();
    hal_rx_msdu_packet_metadata_get_generic_be(rx_tlv_hdr, (((((&raw mut (msdu_metadata))) as *mut hal_rx_msdu_metadata)) as *mut core::ffi::c_void));
    if core::hint::likely((*(vdev)).wds_enabled) {
        dp_rx_wds_srcport_learn(soc, rx_tlv_hdr, txrx_peer, nbuf, msdu_metadata);
    }
}

// source line 334
#[inline(always)]
unsafe extern "C" fn dp_rx_war_peek_msdu_done(mut soc: *mut dp_soc, mut rx_desc: *mut dp_rx_desc) -> i32 {
    return (1 as i32);
}

// source line 341
#[inline(always)]
unsafe extern "C" fn dp_rx_war_store_msdu_done_fail_desc(mut soc: *mut dp_soc, mut rx_desc: *mut dp_rx_desc, mut reo_ring_num: u8) -> *mut dp_rx_desc {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
}

// source line 364
#[inline(always)]
unsafe extern "C" fn dp_rx_update_protocol_stats_wrapper(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut link_id: u8, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut level: u8) {
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_process_be(mut int_ctx: *mut dp_intr, mut hal_ring_hdl: *mut hal_ring_handle, mut reo_ring_num: u8, mut quota: u32) -> u32 {
    let mut ring_desc: *mut hal_ring_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc);
    let mut last_prefetched_hw_desc: *mut hal_ring_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut last_prefetched_sw_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut near_full: bool = false;
    let mut head: [[*mut dp_rx_desc_list_elem_t; 1]; 1] = core::mem::zeroed::<[[*mut dp_rx_desc_list_elem_t; 1]; 1]>();
    let mut tail: [[*mut dp_rx_desc_list_elem_t; 1]; 1] = core::mem::zeroed::<[[*mut dp_rx_desc_list_elem_t; 1]; 1]>();
    let mut num_pending: u32 = 0 as u32;
    let mut rx_bufs_used: u32 = 0 as u32;
    let mut rx_buf_cookie: u32 = 0 as u32;
    let mut msdu_len: u16 = 0 as u16;
    let mut peer_id: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut pkt_len: u32 = 0 as u32;
    let mut error: u32 = 0 as u32;
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_bufs_reaped: [[u32; 1]; 1] = core::mem::zeroed::<[[u32; 1]; 1]>();
    let mut mac_id: u8 = 0 as u8;
    let mut rx_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut enh_flag: u8 = 0 as u8;
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut tid_stats: *mut cdp_tid_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_rx_stats);
    let mut nbuf_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut deliver_list_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut deliver_list_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut num_rx_bufs_reaped: u32 = 0 as u32;
    let mut intr_id: u32 = 0 as u32;
    let mut scn: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut tid: i32 = 0 as i32;
    let mut is_prev_msdu_last: bool = false;
    let mut num_entries_avail: u32 = 0 as u32;
    let mut rx_ol_pkt_cnt: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ebuf_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ebuf_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pkt_capture_offload: u8 = 0 as u8;
    let mut rx_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut max_reap_limit: i32 = 0 as i32;
    let mut ring_near_full: i32 = 0 as i32;
    let mut replenish_soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut chip_id: u8 = 0 as u8;
    let mut current_time: u64 = 0 as u64;
    let mut old_tid: u32 = 0 as u32;
    let mut peer_ext_stats: u32 = 0 as u32;
    let mut dsf: u32 = 0 as u32;
    let mut l3_pad: u32 = 0 as u32;
    let mut link_id: u8 = 0 as u8;
    let mut buf_size: u16 = 0 as u16;
    let mut is_ctrl_refill: u8 = 0 as u8;
    let mut num_of_packets: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut old_rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut is_mcbc: bool = false;
    let mut is_sa_vld: bool = false;
    let mut is_da_vld: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut is_eapol: bool = false;
    let mut hist_stats: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
                last_prefetched_sw_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
                num_pending = (0 as u32);
                rx_bufs_used = (0 as u32);
                msdu_len = (0 as u16);
                txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
                txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                pkt_len = (0 as u32);
                mac_id = (0 as u8);
                soc = (*(int_ctx)).soc;
                num_rx_bufs_reaped = (0 as u32);
                tid = (0 as i32);
                is_prev_msdu_last = ((1 as i32)) != 0;
                num_entries_avail = (0 as u32);
                rx_ol_pkt_cnt = (0 as u32);
                num_entries = (0 as u32);
                pkt_capture_offload = (0 as u8);
                rx_ring = (((((((&raw mut (*(soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((reo_ring_num) as isize))) as *mut dp_srng);
                current_time = (0 as u64);
                link_id = (0 as u8);
                is_ctrl_refill = (0 as u8);
                num_of_packets = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
                if (((!(!(soc).is_null()))) || ((!(!(hal_ring_hdl).is_null())))) {
                    return (0 as u32);
                }
                hal_soc = (*(soc)).hal_soc;
                if (!(!(hal_soc).is_null())) {
                    return (0 as u32);
                }
                scn = (*(soc)).hif_handle;
                intr_id = (((*(int_ctx)).dp_intr_id) as u32);
                num_entries = hal_srng_get_num_entries(hal_soc, hal_ring_hdl);
                dp_runtime_pm_mark_last_busy(soc);
                buf_size = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: more_data
            1 => {
                if core::hint::likely(!(txrx_peer).is_null()) {
                    dp_txrx_peer_unref_delete(txrx_ref_handle, (((2 as i32)) as u32));
                }
                nbuf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                nbuf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                deliver_list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                deliver_list_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
                vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
                num_rx_bufs_reaped = (0 as u32);
                ebuf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                ebuf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                ring_near_full = (0 as i32);
                max_reap_limit = dp_rx_get_loop_pkt_limit(soc);
                qdf_mem_zero((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])) as *mut core::ffi::c_void), (((4u64)) as u32));
                qdf_mem_zero((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])) as *mut core::ffi::c_void), (((8u64)) as u32));
                qdf_mem_zero((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])) as *mut core::ffi::c_void), (((8u64)) as u32));
                old_tid = (((255 as i32)) as u32);
                dsf = (0 as u32);
                peer_ext_stats = (0 as u32);
                rx_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
                tid_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tid_rx_stats);
                dp_pkt_get_timestamp((((&raw mut (current_time))) as *mut u64));
                ring_near_full = _dp_srng_test_and_update_nf_params(soc, rx_ring, (((&raw mut (max_reap_limit))) as *mut i32));
                peer_ext_stats = ((wlan_cfg_is_peer_ext_stats_enabled((*(soc)).wlan_cfg_ctx)) as u32);
                if core::hint::unlikely((dp_rx_srng_access_start(int_ctx, soc, hal_ring_hdl)) != 0) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_ring_access_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HAL RING Access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), hal_ring_hdl);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                hal_srng_update_ring_usage_wm_no_lock((*(soc)).hal_soc, hal_ring_hdl);
                if (!((num_pending) != 0)) {
                    num_pending = hal_srng_dst_num_valid(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl, (0 as i32));
                }
                if ((num_pending) > (quota)) {
                    num_pending = quota;
                }
                dp_srng_dst_inv_cached_descs(soc, hal_ring_hdl, num_pending);
                last_prefetched_hw_desc = ((dp_srng_dst_prefetch_32_byte_desc(hal_soc, hal_ring_hdl, num_pending)) as *mut hal_ring_desc);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            2 => {
                if (!(core::hint::likely((num_pending) != 0))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                ring_desc = ((dp_srng_dst_get_next(soc, hal_ring_hdl)) as *mut hal_ring_desc);
                if core::hint::unlikely((!(!(ring_desc).is_null()))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                error = (((((*((((ring_desc) as *mut u32)).wrapping_offset(((7 as i32)) as isize)))) & ((((6 as i32)) as u32)))) >> (((1 as i32)) as u32));
                if core::hint::unlikely(((error) == ((0 as u32)))) {
                    qdf_trace_msg((((126 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: HAL RING 0x%pK:error %d\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), soc, hal_ring_hdl, error);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).hal_reo_error)) as *mut u32)).wrapping_offset((reo_ring_num) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
                dp_rx_ring_record_entry(soc, reo_ring_num, ring_desc);
                rx_buf_cookie = (((((*(((((((&raw mut (*(((ring_desc) as *mut reo_destination_ring))).buf_or_link_desc_addr_info)) as *mut buffer_addr_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((4294963200 as u32)))) >> (((12 as i32)) as u32));
                status = dp_rx_cookie_check_and_invalidate(ring_desc);
                if core::hint::unlikely((((0 as u32)) != (status))) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).stale_cookie)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rx_desc = ((hal_rx_get_reo_desc_va(((ring_desc) as *mut core::ffi::c_void))) as *mut dp_rx_desc);
                dp_rx_desc_sw_cc_check(soc, rx_buf_cookie, (((&raw mut (rx_desc))) as *mut *mut dp_rx_desc));
                status = dp_rx_desc_sanity(soc, hal_soc, hal_ring_hdl, ring_desc, rx_desc);
                if (((0 as u32)) != (status)) {
                    if core::hint::unlikely(((!(rx_desc).is_null()) && (!((*(rx_desc)).nbuf).is_null()))) {
                        {
                            if core::hint::unlikely((!((!((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0))))) {
                                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"!rx_desc->unmapped\0".as_ptr()) as *mut u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (541 as i32)) };
                                dump_stack();
                                {
                                    {
                                    }
                                }
                            }
                        }
                        dp_rx_nbuf_unmap(soc, rx_desc, reo_ring_num);
                        dp_rx_buffer_pool_nbuf_free(soc, (*(rx_desc)).nbuf, (*(rx_desc)).pool_id);
                        __dp_rx_add_to_free_desc_list((((((((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), (((((((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_process_be\0".as_ptr()) as *const u8));
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_reo_dest_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reaping rx_desc not in use!\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    dp_rx_dump_info_and_assert(soc, hal_ring_hdl, ring_desc, rx_desc);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = dp_rx_desc_nbuf_sanity_check(soc, ring_desc, rx_desc);
                if core::hint::unlikely((((0 as u32)) != (status))) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).nbuf_sanity_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Nbuf sanity check failure!\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    dp_rx_dump_info_and_assert(soc, hal_ring_hdl, ring_desc, rx_desc);
                    dp_rx_desc::__bf_set_in_err_state(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely((!(dp_rx_desc_check_magic(rx_desc)))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rx_desc cookie=%d\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), rx_buf_cookie);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rx_desc_invalid_magic)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    dp_rx_dump_info_and_assert(soc, hal_ring_hdl, ring_desc, rx_desc);
                }
                pkt_capture_offload = dp_rx_copy_desc_info_in_nbuf_cb(soc, ring_desc, (*(rx_desc)).nbuf, reo_ring_num, (((&raw mut (is_ctrl_refill))) as *mut u8));
                if (is_ctrl_refill) != 0 {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if core::hint::unlikely((qdf_nbuf_is_rx_chfrag_cont((*(rx_desc)).nbuf)) != 0) {
                    qdf_nbuf_set_rx_chfrag_end((*(rx_desc)).nbuf, (0 as u8));
                    if is_prev_msdu_last {
                        num_entries_avail = hal_srng_dst_num_valid(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl, (1 as i32));
                        if (!(dp_rx_can_reap_all_frags(soc, hal_ring_hdl, num_pending, num_entries_avail))) {
                            {
                                if core::hint::likely(!(soc).is_null()) {
                                    { let __lp = ((&raw mut (((*(soc)).stats).rx).msdu_scatter_wait_break)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                            dp_rx_cookie_reset_invalid_bit(ring_desc);
                            hal_srng_dst_dec_tp(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                        is_prev_msdu_last = ((0 as i32)) != 0;
                    }
                } else {
                    if core::hint::unlikely((!((dp_rx_war_peek_msdu_done(soc, rx_desc)) != 0))) {
                        old_rx_desc = dp_rx_war_store_msdu_done_fail_desc(soc, rx_desc, reo_ring_num);
                        if core::hint::likely(!(old_rx_desc).is_null()) {
                            if ((dp_rx_add_to_ipa_desc_free_list(soc, old_rx_desc, is_ctrl_refill)) != ((0 as u32))) {
                                { let __lp = ((((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut u32)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                __dp_rx_add_to_free_desc_list((((((((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), (((((((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), old_rx_desc, ((b"dp_rx_process_be\0".as_ptr()) as *const u8));
                            }
                            { let __old = quota; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); quota = __nv; __nv };
                            { let __old = num_pending; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); num_pending = __nv; __nv };
                            { let __old = num_rx_bufs_reaped; let __nv = (__old).wrapping_add(1); num_rx_bufs_reaped = __nv; __old };
                        }
                        dp_rx_desc::__bf_set_msdu_done_fail(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).msdu_done_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MSDU DONE failure %d\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).msdu_done_fail);
                        dp_rx_msdu_done_fail_event_record(soc, rx_desc, (*(rx_desc)).nbuf);
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                if (((!(is_prev_msdu_last))) && ((!((qdf_nbuf_is_rx_chfrag_cont((*(rx_desc)).nbuf)) != 0)))) {
                    is_prev_msdu_last = ((1 as i32)) != 0;
                }
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        if (!(((*((((&raw mut (*(soc)).rx_buff_pool)) as *mut rx_buff_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))).is_initialized)) {
                            {
                                if (!(!(nbuf_head).is_null())) {
                                    nbuf_head = (*(rx_desc)).nbuf;
                                    __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                                } else {
                                    qdf_nbuf_set_next(nbuf_tail, (*(rx_desc)).nbuf);
                                    { let __bp = (((&raw mut ((*((((((&raw mut (*(nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                                }
                                nbuf_tail = (*(rx_desc)).nbuf;
                                qdf_nbuf_set_next(nbuf_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                            }
                            break '__kf_loop_1;
                        }
                        {
                            if (!(!(ebuf_head).is_null())) {
                                ebuf_head = (*(rx_desc)).nbuf;
                                __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(ebuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                            } else {
                                qdf_nbuf_set_next(ebuf_tail, (*(rx_desc)).nbuf);
                                { let __bp = (((&raw mut ((*((((((&raw mut (*(ebuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                            }
                            ebuf_tail = (*(rx_desc)).nbuf;
                            qdf_nbuf_set_next(ebuf_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                        }
                        if (!((qdf_nbuf_is_rx_chfrag_cont((*(rx_desc)).nbuf)) != 0)) {
                            if (!(dp_rx_buffer_pool_refill(soc, ebuf_head, (*(rx_desc)).pool_id))) {
                                if (!(!(nbuf_head).is_null())) {
                                    nbuf_head = ebuf_head;
                                } else {
                                    qdf_nbuf_set_next(nbuf_tail, ebuf_head);
                                    { let __bp = (((&raw mut ((*((((((&raw mut (*(nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = __old.wrapping_add(((((__anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(ebuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) as u32)); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __nv };
                                }
                                nbuf_tail = ebuf_tail;
                                qdf_nbuf_set_next(nbuf_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                            }
                            ebuf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                            ebuf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        }
                    }
                    if !(((0 as i32)) != 0) { break '__kf_loop_1; }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: refill_opt_dp_ctrl
            3 => {
                dp_rx_nbuf_unmap(soc, rx_desc, reo_ring_num);
                { let __old = quota; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); quota = __nv; __nv };
                { let __old = num_pending; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); num_pending = __nv; __nv };
                if ((dp_rx_add_to_ipa_desc_free_list(soc, rx_desc, is_ctrl_refill)) != ((0 as u32))) {
                    { let __lp = ((((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut u32)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    __dp_rx_add_to_free_desc_list((((((((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), (((((((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_process_be\0".as_ptr()) as *const u8));
                }
                { let __old = num_rx_bufs_reaped; let __nv = (__old).wrapping_add(1); num_rx_bufs_reaped = __nv; __old };
                dp_rx_prefetch_hw_sw_nbuf_32_byte_desc(soc, hal_soc, num_pending, hal_ring_hdl, (((&raw mut (last_prefetched_hw_desc))) as *mut *mut hal_ring_desc), (((&raw mut (last_prefetched_sw_desc))) as *mut *mut dp_rx_desc));
                if (((((is_prev_msdu_last) as i32)) != 0) && ((((dp_rx_reap_loop_pkt_limit_hit(soc, ((num_rx_bufs_reaped) as i32), max_reap_limit)) as i32)) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: done
            5 => {
                dp_rx_srng_access_end(int_ctx, soc, hal_ring_hdl);
                qdf_dsb();
                dp_rx_per_core_stats_update(soc, reo_ring_num, num_rx_bufs_reaped);
                {
                    chip_id = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chip_id; let __nv = (__old).wrapping_add(1); chip_id = __nv; __old }; }
                        if !(((((chip_id) as i32)) < ((1 as i32)))) { break '__kf_loop_2; }
                        {
                            mac_id = (0 as u8);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                                if !(((((mac_id) as i32)) < ((1 as i32)))) { break '__kf_loop_3; }
                                if (!(((*((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset((chip_id) as isize))) as *mut u32)).wrapping_offset((mac_id) as isize))) != 0)) {
                                    continue '__kf_loop_3;
                                }
                                replenish_soc = dp_rx_replenish_soc_get(soc, chip_id);
                                dp_rxdma_srng = (((((((&raw mut (*(replenish_soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
                                rx_desc_pool = (((((((&raw mut (*(replenish_soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
                                dp_rx_buffers_replenish_simple(replenish_soc, ((mac_id) as u32), dp_rxdma_srng, rx_desc_pool, (*((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset((chip_id) as isize))) as *mut u32)).wrapping_offset((mac_id) as isize)), (((((((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset((chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset((mac_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), (((((((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset((chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset((mac_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t));
                            }
                        }
                    }
                }
                if core::hint::likely(!(txrx_peer).is_null()) {
                    vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
                }
                nbuf = nbuf_head;
                '__kf_loop_4: while !(nbuf).is_null() {
                    next = (*(nbuf)).next;
                    dp_rx_prefetch_nbuf_data_be(nbuf, next);
                    rx_tlv_hdr = qdf_nbuf_data(nbuf);
                    vdev_id = ((__anon_rec_32cab81bb447::__bf_get_vdev_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
                    peer_id = dp_rx_get_peer_id_be(nbuf);
                    dp_rx_set_mpdu_seq_number_be(nbuf, rx_tlv_hdr);
                    if dp_rx_is_list_ready(deliver_list_head, vdev, txrx_peer, peer_id, vdev_id) {
                        dp_rx_deliver_to_stack(soc, vdev, txrx_peer, deliver_list_head, deliver_list_tail);
                        deliver_list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        deliver_list_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    }
                    tid = ((qdf_nbuf_get_tid_val(nbuf)) as i32);
                    if core::hint::unlikely(((tid) >= ((9 as i32)))) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rx_invalid_tid_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        __qdf_trace_noop((((69 as i32)) as u32), ((b"drop invalid tid\0".as_ptr()) as *const u8));
                        dp_rx_nbuf_free(nbuf);
                        nbuf = next;
                        continue '__kf_loop_4;
                    }
                    if core::hint::unlikely((!(!(txrx_peer).is_null()))) {
                        txrx_peer = dp_rx_get_txrx_peer_and_vdev(soc, nbuf, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (pkt_capture_offload) != 0, (((&raw mut (vdev))) as *mut *mut dp_vdev), (((&raw mut (rx_pdev))) as *mut *mut dp_pdev), (((&raw mut (dsf))) as *mut u32), (((&raw mut (old_tid))) as *mut u32));
                        if ((core::hint::unlikely((!(!(txrx_peer).is_null())))) || (core::hint::unlikely((!(!(vdev).is_null()))))) {
                            __qdf_trace_noop((((69 as i32)) as u32), ((b"drop no peer frame\0".as_ptr()) as *const u8));
                            nbuf = next;
                            continue '__kf_loop_4;
                        }
                        enh_flag = dp_pdev::__bf_get_enhanced_stats_en(((rx_pdev) as *const dp_pdev));
                    } else {
                        if ((!(txrx_peer).is_null()) && ((((((*(txrx_peer)).peer_id) as i32)) != (((peer_id) as i32))))) {
                            dp_txrx_peer_unref_delete(txrx_ref_handle, (((2 as i32)) as u32));
                            txrx_peer = dp_rx_get_txrx_peer_and_vdev(soc, nbuf, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (pkt_capture_offload) != 0, (((&raw mut (vdev))) as *mut *mut dp_vdev), (((&raw mut (rx_pdev))) as *mut *mut dp_pdev), (((&raw mut (dsf))) as *mut u32), (((&raw mut (old_tid))) as *mut u32));
                            if ((core::hint::unlikely((!(!(txrx_peer).is_null())))) || (core::hint::unlikely((!(!(vdev).is_null()))))) {
                                __qdf_trace_noop((((69 as i32)) as u32), ((b"drop by unmatch peer_id\0".as_ptr()) as *const u8));
                                nbuf = next;
                                continue '__kf_loop_4;
                            }
                            enh_flag = dp_pdev::__bf_get_enhanced_stats_en(((rx_pdev) as *const dp_pdev));
                        }
                    }
                    if !(txrx_peer).is_null() {
                        __anon_rec_a55ed686e158::__bf_set_print((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (0 as u8));
                        qdf_dp_trace_set_track(nbuf, (((1 as i32)) as u32));
                        __anon_rec_b673140b87f0::__bf_set_dp_trace((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).trace)) as *mut __anon_rec_b673140b87f0), (((1 as i32)) as u8));
                        __anon_rec_b673140b87f0::__bf_set_packet_track((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).trace)) as *mut __anon_rec_b673140b87f0), (((3 as i32)) as u8));
                    }
                    { let __old = rx_bufs_used; let __nv = (__old).wrapping_add(1); rx_bufs_used = __nv; __old };
                    if (((((dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0) && ((((dp_pdev::__bf_get_link_peer_stats(((rx_pdev) as *const dp_pdev))) as i32)) != 0)) {
                        link_id = dp_rx_get_stats_arr_idx_from_link_id(nbuf, txrx_peer);
                    } else {
                        link_id = (0 as u8);
                    }
                    dp_rx_set_nbuf_band(nbuf, txrx_peer, link_id);
                    if core::hint::unlikely(((((((*(vdev)).skip_sw_tid_classification) as i32)) & ((2 as i32)))) != 0) {
                        qdf_nbuf_set_priority(nbuf, ((tid) as u32));
                    }
                    if ((((core::hint::unlikely((dsf) != 0)) || (core::hint::unlikely((peer_ext_stats) != 0)))) || ((((dp_rx_pkt_tracepoints_enabled()) as i32)) != 0)) {
                        qdf_nbuf_set_timestamp(nbuf);
                    }
                    if core::hint::likely(((old_tid) != (((tid) as u32)))) {
                        tid_stats = (((((((((((&raw mut (((*(rx_pdev)).stats).tid_stats).tid_rx_stats)) as *mut [cdp_tid_rx_stats; 9])).wrapping_offset((reo_ring_num) as isize))) as *mut cdp_tid_rx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_rx_stats);
                        old_tid = ((tid) as u32);
                    }
                    if core::hint::unlikely(dp_rx_is_raw_frame_dropped(vdev, nbuf)) {
                        nbuf = next;
                        __qdf_trace_noop((((69 as i32)) as u32), ((b"drop raw frame\0".as_ptr()) as *const u8));
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).raw_frm_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        continue '__kf_loop_4;
                    }
                    if core::hint::unlikely((((!((qdf_nbuf_is_rx_chfrag_cont(nbuf)) != 0))) && ((!((hal_rx_tlv_msdu_done_get_be(rx_tlv_hdr)) != 0))))) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).msdu_done_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MSDU DONE failure %d\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).msdu_done_fail);
                        hal_rx_dump_pkt_tlvs(hal_soc, rx_tlv_hdr, (((4 as i32)) as u8));
                        dp_rx_msdu_done_fail_event_record(soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc), nbuf);
                        { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        dp_rx_nbuf_free(nbuf);
                        nbuf = next;
                        continue '__kf_loop_4;
                    }
                    {
                        { let __lp = ((((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset(((*((*(vdev)).pdev)).pdev_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    }
                    if core::hint::unlikely((qdf_nbuf_is_frag(nbuf)) != 0) {
                        is_mcbc = (hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0;
                        is_sa_vld = (hal_rx_msdu_end_sa_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0;
                        is_da_vld = (hal_rx_msdu_end_da_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0;
                        qdf_nbuf_set_da_mcbc(nbuf, ((is_mcbc) as u8));
                        qdf_nbuf_set_da_valid(nbuf, ((is_da_vld) as u8));
                        qdf_nbuf_set_sa_valid(nbuf, ((is_sa_vld) as u8));
                        qdf_nbuf_pull_head(nbuf, (((*(soc)).rx_pkt_tlv_size) as u64));
                    } else {
                        if (qdf_nbuf_is_rx_chfrag_cont(nbuf)) != 0 {
                            msdu_len = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
                            nbuf = dp_rx_sg_create(soc, nbuf, ((1 as i32)) != 0);
                            next = (*(nbuf)).next;
                            if (qdf_nbuf_is_raw_frame(nbuf)) != 0 {
                                {
                                    if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                        { let __lp = ((&raw mut ((*((*(vdev)).pdev)).stats).rx_raw_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                                {
                                    {
                                        {
                                            if core::hint::likely(!(txrx_peer).is_null()) {
                                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                                            }
                                        }
                                    }
                                    {
                                        {
                                            if core::hint::likely(!(txrx_peer).is_null()) {
                                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((msdu_len) as u64)); *__lp = __nv; __nv };
                                            }
                                        }
                                    }
                                }
                            } else {
                                {
                                    if core::hint::likely(!(soc).is_null()) {
                                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).scatter_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                                if (!(dp_rx_is_sg_supported())) {
                                    dp_rx_nbuf_free(nbuf);
                                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: sg msdu len %d, dropped\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), ((msdu_len) as i32));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                                    nbuf = next;
                                    continue '__kf_loop_4;
                                }
                            }
                        } else {
                            l3_pad = ((hal_rx_get_l3_pad_bytes_be(nbuf, rx_tlv_hdr)) as u32);
                            msdu_len = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
                            pkt_len = ((((((msdu_len) as u32)).wrapping_add(l3_pad))).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32)));
                            qdf_nbuf_set_pktlen(nbuf, pkt_len);
                            dp_rx_skip_tlvs(soc, nbuf, l3_pad);
                            dp_rx_update_protocol_stats_wrapper(soc, txrx_peer, link_id, nbuf, rx_tlv_hdr, (0 as u8));
                        }
                    }
                    if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
                        if !(next).is_null() {
                            qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                        }
                        dp_rx_deliver_raw_passthru(soc, vdev, txrx_peer, nbuf, rx_tlv_hdr);
                        nbuf = next;
                        continue '__kf_loop_4;
                    }
                    dp_rx_send_pktlog(soc, rx_pdev, nbuf, (((1 as i32)) as u32));
                    if (!((dp_wds_rx_policy_check(rx_tlv_hdr, vdev, txrx_peer)) != 0)) {
                        qdf_trace_msg((((126 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Policy Check Drop pkt\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), soc);
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        dp_rx_nbuf_free(nbuf);
                        nbuf = next;
                        continue '__kf_loop_4;
                    }
                    if ((((core::hint::likely(!(txrx_peer).is_null())) && (core::hint::unlikely((!((dp_txrx_peer::__bf_get_authorize(((txrx_peer) as *const dp_txrx_peer))) != 0)))))) && ((!((qdf_nbuf_is_raw_frame(nbuf)) != 0)))) {
                        is_eapol = (((((qdf_nbuf_is_ipv4_eapol_pkt(nbuf)) as i32)) != 0) || ((((qdf_nbuf_is_ipv4_wapi_pkt(nbuf)) as i32)) != 0));
                        if (!(is_eapol)) {
                            {
                                {
                                    if core::hint::likely(!(txrx_peer).is_null()) {
                                        { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).peer_unauth_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                            }
                            __qdf_trace_noop((((69 as i32)) as u32), ((b"drop by unauthorized peer\0".as_ptr()) as *const u8));
                            dp_rx_nbuf_free(nbuf);
                            nbuf = next;
                            continue '__kf_loop_4;
                        }
                    }
                    dp_rx_cksum_offload((*(vdev)).pdev, nbuf, rx_tlv_hdr);
                    dp_rx_update_flow_info((*(vdev)).pdev, nbuf, rx_tlv_hdr, tid);
                    if core::hint::unlikely((!((*(rx_pdev)).rx_fast_flag))) {
                        if core::hint::unlikely((*(vdev)).multipass_en) {
                            if ((((dp_rx_multipass_process(txrx_peer, nbuf, ((tid) as u8))) as i32)) == ((0 as i32))) {
                                {
                                    {
                                        if core::hint::likely(!(txrx_peer).is_null()) {
                                            { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                        }
                                    }
                                }
                                __qdf_trace_noop((((69 as i32)) as u32), ((b"drop multi pass\0".as_ptr()) as *const u8));
                                dp_rx_nbuf_free(nbuf);
                                nbuf = next;
                                continue '__kf_loop_4;
                            }
                        }
                        if core::hint::unlikely(((((((!(txrx_peer).is_null()) && ((((dp_txrx_peer::__bf_get_nawds_enabled(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0))) && ((qdf_nbuf_is_da_mcbc(nbuf)) != 0))) && (((((hal_rx_get_mpdu_mac_ad4_valid_be(rx_tlv_hdr)) as i32)) == ((0 as i32)))))) {
                            { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((5 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            {
                                {
                                    if core::hint::likely(!(txrx_peer).is_null()) {
                                        { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                            }
                            __qdf_trace_noop((((69 as i32)) as u32), ((b"drop nawds\0".as_ptr()) as *const u8));
                            dp_rx_nbuf_free(nbuf);
                            nbuf = next;
                            continue '__kf_loop_4;
                        }
                        dp_rx_update_protocol_tag(soc, vdev, nbuf, rx_tlv_hdr, ((reo_ring_num) as u16), ((0 as i32)) != 0, ((1 as i32)) != 0);
                        dp_rx_update_flow_tag(soc, vdev, nbuf, rx_tlv_hdr, ((1 as i32)) != 0);
                        if core::hint::unlikely(((*(vdev)).mesh_vdev) != 0) {
                            if ((dp_rx_filter_mesh_packets(vdev, nbuf, rx_tlv_hdr)) == ((0 as u32))) {
                                qdf_trace_msg((((126 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: mesh pkt filtered\0".as_ptr()) as *const u8), ((b"dp_rx_process_be\0".as_ptr()) as *const u8), soc);
                                { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((6 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                {
                                    if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                        { let __lp = ((&raw mut (((*((*(vdev)).pdev)).stats).dropped).mesh_filter)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                                dp_rx_nbuf_free(nbuf);
                                nbuf = next;
                                continue '__kf_loop_4;
                            }
                            dp_rx_fill_mesh_stats(vdev, nbuf, rx_tlv_hdr, txrx_peer);
                        }
                    }
                    if ((core::hint::likely((((*(vdev)).rx_decap_type) == ((((2 as i32)) as u32))))) && (core::hint::likely((!(((*(vdev)).mesh_vdev) != 0))))) {
                        dp_rx_wds_learn(soc, vdev, rx_tlv_hdr, txrx_peer, nbuf);
                    }
                    dp_rx_msdu_stats_update(soc, nbuf, rx_tlv_hdr, txrx_peer, reo_ring_num, tid_stats, link_id);
                    if ((core::hint::likely((((*(vdev)).rx_decap_type) == ((((2 as i32)) as u32))))) && (core::hint::likely((!(((*(vdev)).mesh_vdev) != 0))))) {
                        if dp_rx_check_ap_bridge(vdev) {
                            if dp_rx_intrabss_fwd_be(soc, txrx_peer, rx_tlv_hdr, nbuf, link_id) {
                                nbuf = next;
                                { let __lp = ((&raw mut (*(tid_stats)).intrabss_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                continue '__kf_loop_4;
                            }
                        }
                    }
                    dp_rx_fill_gro_info(soc, rx_tlv_hdr, nbuf, (((&raw mut (rx_ol_pkt_cnt))) as *mut u32));
                    dp_rx_mark_first_packet_after_wow_wakeup((*(vdev)).pdev, rx_tlv_hdr, nbuf);
                    dp_rx_update_stats(soc, nbuf);
                    {
                        if (!(!(deliver_list_head).is_null())) {
                            deliver_list_head = nbuf;
                            __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(deliver_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                        } else {
                            qdf_nbuf_set_next(deliver_list_tail, nbuf);
                            { let __bp = (((&raw mut ((*((((((&raw mut (*(deliver_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                        }
                        deliver_list_tail = nbuf;
                        qdf_nbuf_set_next(deliver_list_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u64)); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    if core::hint::unlikely((dp_txrx_peer::__bf_get_in_twt(((txrx_peer) as *const dp_txrx_peer))) != 0) {
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).to_stack_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).to_stack_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u64)); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    { let __lp = ((&raw mut (*(tid_stats)).delivered_to_stack)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    dp_rx_update_protocol_stats_wrapper(soc, txrx_peer, link_id, nbuf, rx_tlv_hdr, (((1 as i32)) as u8));
                    nbuf = next;
                }
                dp_rx_nbuf_list_deliver(soc, vdev, txrx_peer, peer_id, pkt_capture_offload, deliver_list_head, deliver_list_tail);
                if (((ring_near_full) != 0) && ((quota) != 0)) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((((dp_rx_enable_eol_data_check(soc)) as i32)) != 0) && ((rx_bufs_used) != 0)) {
                    if (quota) != 0 {
                        num_pending = dp_rx_srng_get_num_pending(hal_soc, hal_ring_hdl, num_entries, (((&raw mut (near_full))) as *mut bool));
                        if (num_pending) != 0 {
                            {
                                if core::hint::likely(!(soc).is_null()) {
                                    { let __lp = ((&raw mut (((*(soc)).stats).rx).hp_oos2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                            if (!(hif_exec_should_yield(scn, intr_id))) {
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            if core::hint::unlikely(near_full) {
                                {
                                    if core::hint::likely(!(soc).is_null()) {
                                        { let __lp = ((&raw mut (((*(soc)).stats).rx).near_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                        }
                    }
                    if ((!(vdev).is_null()) && (((*(vdev)).osif_fisa_flush).is_some())) {
                        (((*(vdev)).osif_fisa_flush).unwrap_unchecked())(((soc) as *mut core::ffi::c_void), ((reo_ring_num) as i32));
                    }
                    if ((((!(vdev).is_null()) && (((*(vdev)).osif_gro_flush).is_some()))) && ((rx_ol_pkt_cnt) != 0)) {
                        (((*(vdev)).osif_gro_flush).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), ((reo_ring_num) as i32));
                    }
                }
                if core::hint::likely(!(txrx_peer).is_null()) {
                    dp_txrx_peer_unref_delete(txrx_ref_handle, (((2 as i32)) as u32));
                }
                {
                    hist_stats = (0 as u8);
                    {
                        hist_stats = (0 as u8);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = hist_stats; let __nv = (__old).wrapping_add(1); hist_stats = __nv; __old }; }
                            if !(((((hist_stats) as i32)) < ((((*(soc)).pdev_count) as i32)))) { break '__kf_loop_5; }
                            {
                                if (((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) == ((((1 as i32)) as u32))) {
                                    {
                                        if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                            { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                        }
                                    }
                                } else {
                                    if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((1 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((20 as i32)) as u32))))) {
                                        {
                                            if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_2_20)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                            }
                                        }
                                    } else {
                                        if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((20 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((40 as i32)) as u32))))) {
                                            {
                                                if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                    { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_21_40)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                }
                                            }
                                        } else {
                                            if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((40 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((60 as i32)) as u32))))) {
                                                {
                                                    if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                        { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_41_60)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                    }
                                                }
                                            } else {
                                                if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((60 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((80 as i32)) as u32))))) {
                                                    {
                                                        if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                            { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_61_80)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                        }
                                                    }
                                                } else {
                                                    if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((80 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((100 as i32)) as u32))))) {
                                                        {
                                                            if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                                { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_81_100)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                            }
                                                        }
                                                    } else {
                                                        if (((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((100 as i32)) as u32)))) && ((((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) <= ((((200 as i32)) as u32))))) {
                                                            {
                                                                if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                                    { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_101_200)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                                                }
                                                            }
                                                        } else {
                                                            if (((*((((&raw mut (num_of_packets))) as *mut u32)).wrapping_offset((hist_stats) as isize))) > ((((200 as i32)) as u32))) {
                                                                {
                                                                    if core::hint::likely(!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize))).is_null()) {
                                                                        { let __lp = ((&raw mut (((*((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((hist_stats) as isize)))).stats).rx_ind_histogram).pkts_201_plus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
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
                return rx_bufs_used;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 1191
unsafe extern "C" fn dp_rx_desc_pool_init_be_cc(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) -> u32 {
    let mut cc_ctx: *mut dp_hw_cookie_conversion_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hw_cookie_conversion_t);
    let mut be_soc: *mut dp_soc_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_be);
    let mut rx_desc_elem: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut page_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut ppt_idx: u32 = (0 as u32);
    let mut avail_entry_index: u32 = (0 as u32);
    if (!(((*(rx_desc_pool)).pool_size) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: desc_num 0 !!\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_init_be_cc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    be_soc = dp_get_be_soc_from_dp_soc(soc);
    cc_ctx = (((((((&raw mut (*(be_soc)).rx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((pool_id) as isize))) as *mut dp_hw_cookie_conversion_t);
    page_desc = (((((*(cc_ctx)).page_desc_base).wrapping_offset(((0 as i32)) as isize))) as *mut dp_spt_page_desc);
    rx_desc_elem = (*(rx_desc_pool)).freelist;
    '__kf_loop_1: while !(rx_desc_elem).is_null() {
        if ((avail_entry_index) == ((0 as u32))) {
            if ((ppt_idx) >= ((*(cc_ctx)).total_page_num)) {
                qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: insufficient secondary page tables\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_init_be_cc\0".as_ptr()) as *const u8));
                {
                    {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_desc_pool_init_be_cc\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (1216 as i32)) };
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
            (*(((((*(page_desc)).page_v_addr).wrapping_offset((((avail_entry_index).wrapping_mul((((8 as i32)) as u32)))) as isize)) as *mut u64))) = (((((&raw mut (*(rx_desc_elem)).rx_desc)) as *mut dp_rx_desc)) as u64);
        }
        ((*(rx_desc_elem)).rx_desc).cookie = dp_cc_desc_id_generate((*(page_desc)).ppt_index, ((avail_entry_index) as u16));
        ((*(rx_desc_elem)).rx_desc).chip_id = dp_mlo_get_chip_id(soc);
        ((*(rx_desc_elem)).rx_desc).pool_id = ((pool_id) as u8);
        dp_rx_desc::__bf_set_in_use((((&raw mut (*(rx_desc_elem)).rx_desc)) as *mut dp_rx_desc), (0 as u8));
        rx_desc_elem = (*(rx_desc_elem)).next;
        avail_entry_index = ((((avail_entry_index).wrapping_add((((1 as i32)) as u32)))) & ((((511 as i32)) as u32)));
    }
    return (0 as u32);
}

// source line 1300
unsafe extern "C" fn dp_rx_desc_pool_deinit_be_cc(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) {
    let mut page_desc: *mut dp_spt_page_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_spt_page_desc);
    let mut be_soc: *mut dp_soc_be = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_be);
    let mut i: i32 = (0 as i32);
    let mut cc_ctx: *mut dp_hw_cookie_conversion_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hw_cookie_conversion_t);
    be_soc = dp_get_be_soc_from_dp_soc(soc);
    cc_ctx = (((((((&raw mut (*(be_soc)).rx_cc_ctx)) as *mut dp_hw_cookie_conversion_t)).wrapping_offset((pool_id) as isize))) as *mut dp_hw_cookie_conversion_t);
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

// source line 1318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_init_be(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((*(rx_desc_pool)).desc_type) == ((((7 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rx_desc_buf pool init\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_init_be\0".as_ptr()) as *const u8));
        status = dp_rx_desc_pool_init_be_cc(soc, rx_desc_pool, pool_id);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: non_rx_desc_buf_pool init\0".as_ptr()) as *const u8), ((b"dp_rx_desc_pool_init_be\0".as_ptr()) as *const u8));
        status = dp_rx_desc_pool_init_generic(soc, rx_desc_pool, pool_id);
    }
    return status;
}

// source line 1339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_pool_deinit_be(mut soc: *mut dp_soc, mut rx_desc_pool: *mut rx_desc_pool, mut pool_id: u32) {
    if (((*(rx_desc_pool)).desc_type) == ((((7 as i32)) as u32))) {
        dp_rx_desc_pool_deinit_be_cc(soc, rx_desc_pool, pool_id);
    }
}

// source line 1349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wbm_get_rx_desc_from_hal_desc_be(mut soc: *mut dp_soc, mut ring_desc: *mut core::ffi::c_void, mut r_rx_desc: *mut *mut dp_rx_desc) -> u32 {
    if (hal_rx_wbm_get_cookie_convert_done(ring_desc)) != 0 {
        (*(r_rx_desc)) = ((hal_rx_wbm_get_desc_va(ring_desc)) as *mut dp_rx_desc);
    } else {
        let mut cookie: u32 = (((((*((((ring_desc) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((4294963200 as u32)))) >> (((12 as i32)) as u32));
        (*(r_rx_desc)) = ((dp_cc_desc_find(soc, cookie)) as *mut dp_rx_desc);
    }
    return (0 as u32);
}

// source line 1378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_ppeds_cookie_2_va(mut soc: *mut dp_soc, mut cookie: u64) -> *mut dp_rx_desc {
    return ((cookie) as *mut dp_rx_desc);
}

// source line 1408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_desc_cookie_2_va_be(mut soc: *mut dp_soc, mut cookie: u32) -> *mut dp_rx_desc {
    return ((dp_cc_desc_find(soc, cookie)) as *mut dp_rx_desc);
}

// source line 1549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mlo_igmp_handler(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut link_id: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1591
#[inline(always)]
unsafe extern "C" fn dp_rx_intrabss_fwd_mlo_allow(mut ta_peer: *mut dp_txrx_peer, mut da_peer: *mut dp_txrx_peer) -> bool {
    if (dp_peer_find_mac_addr_cmp((((&raw mut (*((*(ta_peer)).vdev)).mld_mac_addr)) as *mut dp_align_mac_addr), (((&raw mut (*((*(da_peer)).vdev)).mld_mac_addr)) as *mut dp_align_mac_addr))) != 0 {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1834
unsafe extern "C" fn dp_rx_intrabss_ucast_check_be(mut nbuf: *mut sk_buff, mut ta_peer: *mut dp_txrx_peer, mut rx_tlv_hdr: *mut u8, mut msdu_metadata: *mut hal_rx_msdu_metadata, mut params: *mut dp_be_intrabss_params) -> bool {
    let mut da_peer_id: u16 = 0 as u16;
    let mut da_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut ret: bool = false;
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_rel_da_peer: {
        ret = ((0 as i32)) != 0;
        txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (((!((qdf_nbuf_is_da_valid(nbuf)) != 0))) || ((qdf_nbuf_is_da_mcbc(nbuf)) != 0)) {
            return ((0 as i32)) != 0;
        }
        da_peer_id = dp_rx_peer_metadata_peer_id_get_be((*(params)).dest_soc, hal_rx_msdu_metadata::__bf_get_da_idx(((msdu_metadata) as *const hal_rx_msdu_metadata)));
        da_peer = dp_tgt_txrx_peer_get_ref_by_id((*(params)).dest_soc, da_peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((2 as i32)) as u32));
        if (!(!(da_peer).is_null())) {
            return ((0 as i32)) != 0;
        }
        (*(params)).tx_vdev_id = (*((*(da_peer)).vdev)).vdev_id;
        if (((((dp_txrx_peer::__bf_get_isolation(((ta_peer) as *const dp_txrx_peer))) as i32)) != 0) || ((((dp_txrx_peer::__bf_get_isolation(((da_peer) as *const dp_txrx_peer))) as i32)) != 0)) {
            break '__lbl_rel_da_peer;
        }
        if (((((dp_txrx_peer::__bf_get_bss_peer(((da_peer) as *const dp_txrx_peer))) as i32)) != 0) || (((da_peer) == (ta_peer)))) {
            break '__lbl_rel_da_peer;
        }
        if (((*(da_peer)).vdev) == ((*(ta_peer)).vdev)) {
            ret = ((1 as i32)) != 0;
            break '__lbl_rel_da_peer;
        }
        if dp_rx_intrabss_fwd_mlo_allow(ta_peer, da_peer) {
            ret = ((1 as i32)) != 0;
            break '__lbl_rel_da_peer;
        }
    } // label: rel_da_peer
    dp_txrx_peer_unref_delete(txrx_ref_handle, (((2 as i32)) as u32));
    return ret;
    false
}

// source line 1886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_get_params_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut ta_peer: *mut dp_txrx_peer, mut params_in: dp_be_intrabss_in_params, mut params_out: *mut dp_be_intrabss_params) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_word_mask_subscribe_be(mut soc: *mut dp_soc, mut msg_word: *mut u32, mut rx_filter: *mut core::ffi::c_void) {
    let mut tlv_filter: *mut htt_rx_ring_tlv_filter = ((rx_filter) as *mut htt_rx_ring_tlv_filter);
    if (((!(!(msg_word).is_null()))) || ((!(!(tlv_filter).is_null())))) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: enable %d, rx_mpdu_start_wmask 0x%x, rx_msdu_end_wmask 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_word_mask_subscribe_be\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_enable(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32), (*(tlv_filter)).rx_mpdu_start_wmask, (*(tlv_filter)).rx_msdu_end_wmask);
    if (htt_rx_ring_tlv_filter::__bf_get_enable(((tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
        return;
    }
    if (!((((((*(tlv_filter)).rx_mpdu_start_wmask) > ((0 as u32)))) && ((((*(tlv_filter)).rx_msdu_end_wmask) > ((0 as u32))))))) {
        return;
    }
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8388608 as i32)) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = __old.wrapping_offset(((3 as i32)) as isize); msg_word = __nv; __nv };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!(((((*(tlv_filter)).rx_mpdu_start_wmask) & ((((!((65535 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (1928 as i32), ((b"!((tlv_filter->rx_mpdu_start_wmask) & ~((HTT_RX_RING_SELECTION_CFG_RX_MPDU_START_WORD_MASK_M) >> (HTT_RX_RING_SELECTION_CFG_RX_MPDU_START_WORD_MASK_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(tlv_filter)).rx_mpdu_start_wmask)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!(((((*(tlv_filter)).rx_msdu_end_wmask) & ((((!((131071 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (1935 as i32), ((b"!((tlv_filter->rx_msdu_end_wmask) & ~((HTT_RX_RING_SELECTION_CFG_RX_MSDU_END_WORD_MASK_M) >> (HTT_RX_RING_SELECTION_CFG_RX_MSDU_END_WORD_MASK_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(tlv_filter)).rx_msdu_end_wmask)); *__lp = __nv; __nv };
    }
}

// source line 2098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_mlo_mcbc_fwd_be(mut params: dp_be_intrabss_params, mut nbuf_copy: *mut sk_buff, mut link_id: u8, mut len: u16, mut ta_txrx_peer: *mut dp_txrx_peer, mut tid_stats: *mut cdp_tid_rx_stats) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_get_mcbc_params_be(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut params: *mut dp_be_intrabss_params) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_mcast_handler_be(mut soc: *mut dp_soc, mut ta_txrx_peer: *mut dp_txrx_peer, mut nbuf_copy: *mut sk_buff, mut tid_stats: *mut cdp_tid_rx_stats, mut link_id: u8) -> bool {
    let mut len: u16 = (((((((*((((((&raw mut (*(nbuf_copy)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
    let mut params: dp_be_intrabss_params = { let mut __init: dp_be_intrabss_params = core::mem::zeroed();
__init.dest_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
__init };
    if core::hint::unlikely((*((*(ta_txrx_peer)).vdev)).nawds_enabled) {
        let mut tx_exc_metadata: cdp_tx_exception_metadata = { let mut __init: cdp_tx_exception_metadata = core::mem::zeroed();
__init.peer_id = (0 as u16);
__init };
        (tx_exc_metadata).peer_id = (*(ta_txrx_peer)).peer_id;
        cdp_tx_exception_metadata::__bf_set_is_intrabss_fwd((((&raw mut (tx_exc_metadata))) as *mut cdp_tx_exception_metadata), (((1 as i32)) as u8));
        (tx_exc_metadata).tid = (((31 as i32)) as u8);
        if !(dp_tx_send_exception(((soc) as *mut cdp_soc_t), (*((*(ta_txrx_peer)).vdev)).vdev_id, nbuf_copy, (((&raw mut (tx_exc_metadata))) as *mut cdp_tx_exception_metadata))).is_null() {
            {
                {
                    {
                        if core::hint::likely(!(ta_txrx_peer).is_null()) {
                            { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(ta_txrx_peer).is_null()) {
                            { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            { let __lp = ((((((&raw mut (*(tid_stats)).fail_cnt)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            qdf_nbuf_free(nbuf_copy);
        } else {
            {
                {
                    {
                        if core::hint::likely(!(ta_txrx_peer).is_null()) {
                            { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(ta_txrx_peer).is_null()) {
                            { let __lp = ((&raw mut ((((((*((((&raw mut (*(ta_txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            { let __lp = ((&raw mut (*(tid_stats)).intrabss_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        return ((1 as i32)) != 0;
    }
    if dp_rx_intrabss_get_mcbc_params_be(soc, (*(ta_txrx_peer)).vdev, (((&raw mut (params))) as *mut dp_be_intrabss_params)) {
        dp_rx_intrabss_mlo_mcbc_fwd_be(params, nbuf_copy, link_id, len, ta_txrx_peer, tid_stats);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_intrabss_fwd_be(mut soc: *mut dp_soc, mut ta_peer: *mut dp_txrx_peer, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff, mut link_id: u8) -> bool {
    let mut tid: u8 = qdf_nbuf_get_tid_val(nbuf);
    let mut ring_id: u8 = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    let mut tid_stats: *mut cdp_tid_rx_stats = (((((((((((&raw mut (((*((*((*(ta_peer)).vdev)).pdev)).stats).tid_stats).tid_rx_stats)) as *mut [cdp_tid_rx_stats; 9])).wrapping_offset((ring_id) as isize))) as *mut cdp_tid_rx_stats)).wrapping_offset((tid) as isize))) as *mut cdp_tid_rx_stats);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut params: dp_be_intrabss_params = core::mem::zeroed::<dp_be_intrabss_params>();
    let mut msdu_metadata: hal_rx_msdu_metadata = core::mem::zeroed::<hal_rx_msdu_metadata>();
    if (((qdf_nbuf_is_da_mcbc(nbuf)) != 0) && ((!((dp_txrx_peer::__bf_get_bss_peer(((ta_peer) as *const dp_txrx_peer))) != 0)))) {
        return dp_rx_intrabss_mcbc_fwd(soc, ta_peer, rx_tlv_hdr, nbuf, tid_stats, link_id);
    }
    if dp_rx_intrabss_eapol_drop_check(soc, ta_peer, rx_tlv_hdr, nbuf) {
        return ((1 as i32)) != 0;
    }
    hal_rx_msdu_packet_metadata_get_generic_be(rx_tlv_hdr, (((((&raw mut (msdu_metadata))) as *mut hal_rx_msdu_metadata)) as *mut core::ffi::c_void));
    (params).dest_soc = soc;
    if dp_rx_intrabss_ucast_check_be(nbuf, ta_peer, rx_tlv_hdr, (((&raw mut (msdu_metadata))) as *mut hal_rx_msdu_metadata), (((&raw mut (params))) as *mut dp_be_intrabss_params)) {
        ret = dp_rx_intrabss_ucast_fwd((params).dest_soc, ta_peer, (params).tx_vdev_id, rx_tlv_hdr, nbuf, tid_stats, link_id);
    }
    return ret;
}

// source line 2214
unsafe extern "C" fn dp_rx_chain_msdus_be(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut mac_id: u8) -> bool {
    let mut mpdu_done: bool = ((0 as i32)) != 0;
    let mut curr_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tmp_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dp_pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
    if (!(!(dp_pdev).is_null())) {
        __qdf_trace_noop((((126 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, ((mac_id) as i32));
        return mpdu_done;
    }
    if (((!((*(dp_pdev)).first_nbuf))) || (((!((*(dp_pdev)).invalid_peer_head_msdu).is_null()) && (((((__anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*((*(dp_pdev)).invalid_peer_head_msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) >= ((10 as i32))))))) {
        qdf_nbuf_set_rx_chfrag_start(nbuf, (((1 as i32)) as u8));
        (*(dp_pdev)).first_nbuf = ((1 as i32)) != 0;
        curr_nbuf = (*(dp_pdev)).invalid_peer_head_msdu;
        '__kf_loop_1: while !(curr_nbuf).is_null() {
            tmp_nbuf = (*(curr_nbuf)).next;
            dp_rx_nbuf_free(curr_nbuf);
            curr_nbuf = tmp_nbuf;
        }
        (*(dp_pdev)).invalid_peer_head_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        (*(dp_pdev)).invalid_peer_tail_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        dp_monitor_get_mpdu_status(dp_pdev, soc, rx_tlv_hdr, mac_id);
    }
    if (((qdf_nbuf_is_rx_chfrag_end(nbuf)) != 0) && ((hal_rx_attn_msdu_done_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0)) {
        {
            if core::hint::unlikely((!((*(dp_pdev)).first_nbuf))) {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"dp_pdev->first_nbuf\0".as_ptr()) as *mut u8), ((b"dp_rx_chain_msdus_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (2264 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        (*(dp_pdev)).first_nbuf = ((0 as i32)) != 0;
        mpdu_done = ((1 as i32)) != 0;
    }
    {
        {
            if core::hint::unlikely((!((!(!((*(dp_pdev)).invalid_peer_head_msdu).is_null()))))) {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"!(dp_pdev->invalid_peer_head_msdu)\0".as_ptr()) as *mut u8), ((b"dp_rx_chain_msdus_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (2275 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        {
            if core::hint::unlikely((!((!(!((*(dp_pdev)).invalid_peer_tail_msdu).is_null()))))) {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"!(dp_pdev->invalid_peer_tail_msdu)\0".as_ptr()) as *mut u8), ((b"dp_rx_chain_msdus_be\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/be/dp_be_rx.c\0".as_ptr()) as *mut u8), (2275 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
    }
    {
        if (!(!((*(dp_pdev)).invalid_peer_head_msdu).is_null())) {
            (*(dp_pdev)).invalid_peer_head_msdu = nbuf;
            __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*((*(dp_pdev)).invalid_peer_head_msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
        } else {
            qdf_nbuf_set_next((*(dp_pdev)).invalid_peer_tail_msdu, nbuf);
            { let __bp = (((&raw mut ((*((((((&raw mut (*((*(dp_pdev)).invalid_peer_head_msdu)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
        }
        (*(dp_pdev)).invalid_peer_tail_msdu = nbuf;
        qdf_nbuf_set_next((*(dp_pdev)).invalid_peer_tail_msdu, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    }
    return mpdu_done;
}

// source line 2291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_wbm_err_reap_desc_be(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut quota: u32, mut rx_bufs_used: *mut u32) -> *mut sk_buff {
    let mut ring_desc: *mut hal_ring_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut head: [[*mut dp_rx_desc_list_elem_t; 1]; 1] = core::mem::zeroed::<[[*mut dp_rx_desc_list_elem_t; 1]; 1]>();
    let mut tail: [[*mut dp_rx_desc_list_elem_t; 1]; 1] = core::mem::zeroed::<[[*mut dp_rx_desc_list_elem_t; 1]; 1]>();
    let mut rx_bufs_reaped: [[u32; 1]; 1] = core::mem::zeroed::<[[u32; 1]; 1]>();
    let mut mac_id: u8 = 0 as u8;
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut nbuf_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_continuation: u8 = 0 as u8;
    let mut process_sg_buf: bool = false;
    let mut status: u32 = 0 as u32;
    let mut replenish_soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut chip_id: u8 = 0 as u8;
    let mut wbm_err: hal_wbm_err_info_u = core::mem::zeroed::<hal_wbm_err_info_u>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_done: {
        head = { let mut __init: [[*mut dp_rx_desc_list_elem_t; 1]; 1] = core::mem::zeroed();
__init[0][0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
__init };
        tail = { let mut __init: [[*mut dp_rx_desc_list_elem_t; 1]; 1] = core::mem::zeroed();
__init[0][0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
__init };
        rx_bufs_reaped = { let mut __init: [[u32; 1]; 1] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init };
        nbuf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        nbuf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        msdu_continuation = (0 as u8);
        process_sg_buf = ((0 as i32)) != 0;
        wbm_err = { let mut __init: hal_wbm_err_info_u = core::mem::zeroed();
__init };
        hal_soc = (*(soc)).hal_soc;
        if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, hal_ring_hdl)) != 0) {
            qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: HAL RING Access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_reap_desc_be\0".as_ptr()) as *const u8), soc, hal_ring_hdl);
            break '__lbl_done;
        }
        '__kf_loop_1: while core::hint::likely((quota) != 0) {
            ring_desc = ((hal_srng_dst_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl)) as *mut hal_ring_desc);
            if core::hint::unlikely((!(!(ring_desc).is_null()))) {
                break '__kf_loop_1;
            }
            if (dp_wbm_get_rx_desc_from_hal_desc_be(soc, ((ring_desc) as *mut core::ffi::c_void), (((&raw mut (rx_desc))) as *mut *mut dp_rx_desc))) != 0 {
                qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get rx sw desc from hal_desc failed\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_reap_desc_be\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            if __dp_assert_always_internal(!(rx_desc).is_null()) {
                continue '__kf_loop_1;
            }
            if (!(dp_rx_desc_check_magic(rx_desc))) {
                qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid rx_desc %pK\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_reap_desc_be\0".as_ptr()) as *const u8), soc, rx_desc);
                continue '__kf_loop_1;
            }
            if core::hint::unlikely((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))) {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_wbm_rel_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                dp_rx_dump_info_and_assert(soc, hal_ring_hdl, ring_desc, rx_desc);
                continue '__kf_loop_1;
            }
            status = dp_rx_wbm_desc_nbuf_sanity_check(soc, hal_ring_hdl, ring_desc, rx_desc);
            if core::hint::unlikely((((0 as u32)) != (status))) {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).nbuf_sanity_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx error Nbuf %pK sanity check failure!\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_reap_desc_be\0".as_ptr()) as *const u8), (*(rx_desc)).nbuf);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                dp_rx_desc::__bf_set_in_err_state(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                continue '__kf_loop_1;
            }
            nbuf = (*(rx_desc)).nbuf;
            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
            dp_rx_buf_smmu_mapping_lock(soc);
            dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, nbuf);
            dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
            dp_rx_buf_smmu_mapping_unlock(soc);
            (wbm_err).info = dp_rx_wbm_err_copy_desc_info_in_nbuf(soc, ring_desc, nbuf, (*(rx_desc)).pool_id);
            if __dp_assert_always_internal(((((hal_wbm_err_desc_info::__bf_get_buffer_or_desc_type((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((0 as i32)))) {
                continue '__kf_loop_1;
            }
            if core::hint::unlikely(((((((*(soc)).wbm_release_desc_rx_sg_support) as i32)) != 0) && ((((dp_rx_is_sg_formation_required((((&raw mut (wbm_err).info_bit)) as *mut hal_wbm_err_desc_info))) as i32)) != 0))) {
                msdu_continuation = dp_rx_wbm_err_msdu_continuation_get(soc, ring_desc, nbuf);
                if (((((msdu_continuation) as i32)) != 0) && ((!(((*(soc)).wbm_sg_param).wbm_is_first_msdu_in_sg)))) {
                    ((*(soc)).wbm_sg_param).wbm_sg_desc_msdu_len = hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, qdf_nbuf_data(nbuf));
                    ((*(soc)).wbm_sg_param).wbm_is_first_msdu_in_sg = ((1 as i32)) != 0;
                }
                if (msdu_continuation) != 0 {
                    qdf_nbuf_set_rx_chfrag_cont(nbuf, (((1 as i32)) as u8));
                    (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = ((((*(soc)).wbm_sg_param).wbm_sg_desc_msdu_len) as u16);
                } else {
                    qdf_nbuf_set_rx_chfrag_start(nbuf, (((1 as i32)) as u8));
                    qdf_nbuf_set_rx_chfrag_end(nbuf, (((1 as i32)) as u8));
                    (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = ((((*(soc)).wbm_sg_param).wbm_sg_desc_msdu_len) as u16);
                    process_sg_buf = ((1 as i32)) != 0;
                }
            } else {
                qdf_nbuf_set_rx_chfrag_cont(nbuf, (0 as u8));
            }
            { let __lp = ((((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut u32)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((qdf_nbuf_is_rx_chfrag_cont(nbuf)) != 0) || ((((process_sg_buf) as i32)) != 0)) {
                {
                    if (!(!(((*(soc)).wbm_sg_param).wbm_sg_nbuf_head).is_null())) {
                        ((*(soc)).wbm_sg_param).wbm_sg_nbuf_head = nbuf;
                        __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(((*(soc)).wbm_sg_param).wbm_sg_nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                    } else {
                        qdf_nbuf_set_next(((*(soc)).wbm_sg_param).wbm_sg_nbuf_tail, nbuf);
                        { let __bp = (((&raw mut ((*((((((&raw mut (*(((*(soc)).wbm_sg_param).wbm_sg_nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                    }
                    ((*(soc)).wbm_sg_param).wbm_sg_nbuf_tail = nbuf;
                    qdf_nbuf_set_next(((*(soc)).wbm_sg_param).wbm_sg_nbuf_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                }
                if process_sg_buf {
                    if (!(dp_rx_buffer_pool_refill(soc, ((*(soc)).wbm_sg_param).wbm_sg_nbuf_head, (*(rx_desc)).pool_id))) {
                        if (!(!(nbuf_head).is_null())) {
                            nbuf_head = ((*(soc)).wbm_sg_param).wbm_sg_nbuf_head;
                        } else {
                            qdf_nbuf_set_next(nbuf_tail, ((*(soc)).wbm_sg_param).wbm_sg_nbuf_head);
                            { let __bp = (((&raw mut ((*((((((&raw mut (*(nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = __old.wrapping_add(((((__anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(((*(soc)).wbm_sg_param).wbm_sg_nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) as u32)); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __nv };
                        }
                        nbuf_tail = ((*(soc)).wbm_sg_param).wbm_sg_nbuf_tail;
                        qdf_nbuf_set_next(nbuf_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    }
                    dp_rx_wbm_sg_list_last_msdu_war(soc);
                    dp_rx_wbm_sg_list_reset(soc);
                    process_sg_buf = ((0 as i32)) != 0;
                }
            } else {
                if (!(dp_rx_buffer_pool_refill(soc, nbuf, (*(rx_desc)).pool_id))) {
                    {
                        if (!(!(nbuf_head).is_null())) {
                            nbuf_head = nbuf;
                            __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                        } else {
                            qdf_nbuf_set_next(nbuf_tail, nbuf);
                            { let __bp = (((&raw mut ((*((((((&raw mut (*(nbuf_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                        }
                        nbuf_tail = nbuf;
                        qdf_nbuf_set_next(nbuf_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    }
                }
            }
            __dp_rx_add_to_free_desc_list((((((((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), (((((((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset(((*(rx_desc)).chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_wbm_err_reap_desc_be\0".as_ptr()) as *const u8));
            if core::hint::likely((!((msdu_continuation) != 0))) {
                { let __old = quota; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); quota = __nv; __nv };
            }
        }
    } // label: done
    dp_srng_access_end(int_ctx, soc, hal_ring_hdl);
    {
        chip_id = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chip_id; let __nv = (__old).wrapping_add(1); chip_id = __nv; __old }; }
            if !(((((chip_id) as i32)) < ((1 as i32)))) { break '__kf_loop_2; }
            {
                mac_id = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                    if !(((((mac_id) as i32)) < ((1 as i32)))) { break '__kf_loop_3; }
                    if (!(((*((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset((chip_id) as isize))) as *mut u32)).wrapping_offset((mac_id) as isize))) != 0)) {
                        continue '__kf_loop_3;
                    }
                    replenish_soc = dp_rx_replenish_soc_get(soc, chip_id);
                    dp_rxdma_srng = (((((((&raw mut (*(replenish_soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
                    rx_desc_pool = (((((((&raw mut (*(replenish_soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
                    dp_rx_buffers_replenish_simple(replenish_soc, ((mac_id) as u32), dp_rxdma_srng, rx_desc_pool, (*((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset((chip_id) as isize))) as *mut u32)).wrapping_offset((mac_id) as isize)), (((((((((((&raw mut (head))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset((chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset((mac_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t), (((((((((((&raw mut (tail))) as *mut [*mut dp_rx_desc_list_elem_t; 1])).wrapping_offset((chip_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t)).wrapping_offset((mac_id) as isize))) as *mut *mut dp_rx_desc_list_elem_t));
                    { let __lp = (rx_bufs_used) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((((((&raw mut (rx_bufs_reaped))) as *mut [u32; 1])).wrapping_offset((chip_id) as isize))) as *mut u32)).wrapping_offset((mac_id) as isize))); *__lp = __nv; __nv };
                }
            }
        }
    }
    return nbuf_head;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 2524
unsafe extern "C" fn check_extap_multicast_loopback(mut vdev: *mut dp_vdev, mut addr: *mut u8) -> bool {
    if (!((qdf_mem_cmp(((addr) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (!((qdf_mem_cmp(((addr) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mld_mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_null_q_desc_handle_be(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut pool_id: u8, mut txrx_peer: *mut dp_txrx_peer, mut is_reo_exception: bool, mut link_id: u8) -> u32 {
    let mut pkt_len: u32 = 0 as u32;
    let mut msdu_len: u16 = 0 as u16;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut tid: u8 = 0 as u8;
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut msdu_metadata: hal_rx_msdu_metadata = core::mem::zeroed::<hal_rx_msdu_metadata>();
    let mut sa_idx: u16 = 0 as u16;
    let mut is_eapol: bool = false;
    let mut enh_flag: bool = false;
    let mut buf_size: u16 = 0 as u16;
    let mut __UNIQUE_ID_x__1212: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__1213: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut mpdu_done: bool = false;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    '__lbl_drop_nbuf: {
        sa_idx = (0 as u16);
        is_eapol = ((0 as i32)) != 0;
        buf_size = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
        qdf_nbuf_set_rx_chfrag_start(nbuf, hal_rx_msdu_end_first_msdu_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_rx_chfrag_end(nbuf, hal_rx_msdu_end_last_msdu_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_da_mcbc(nbuf, hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_da_valid(nbuf, hal_rx_msdu_end_da_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_sa_valid(nbuf, hal_rx_msdu_end_sa_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr));
        tid = ((hal_rx_tid_get((*(soc)).hal_soc, rx_tlv_hdr)) as u8);
        hal_rx_msdu_metadata_get((*(soc)).hal_soc, rx_tlv_hdr, (((&raw mut (msdu_metadata))) as *mut hal_rx_msdu_metadata));
        msdu_len = ((hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, rx_tlv_hdr)) as u16);
        pkt_len = ((((((((msdu_len) as i32)).wrapping_add(((hal_rx_msdu_metadata::__bf_get_l3_hdr_pad((((&raw mut (msdu_metadata))) as *const hal_rx_msdu_metadata))) as i32)))).wrapping_add((((*(soc)).rx_pkt_tlv_size) as i32)))) as u32);
        if core::hint::likely((!((qdf_nbuf_is_frag(nbuf)) != 0))) {
            if dp_rx_check_pkt_len(soc, pkt_len) {
                break '__lbl_drop_nbuf;
            }
            qdf_nbuf_set_pktlen(nbuf, { let mut __UNIQUE_ID_x__1212: u32 = pkt_len;
let mut __UNIQUE_ID_y__1213: u32 = ((buf_size) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1212) < (__UNIQUE_ID_y__1213)) { __UNIQUE_ID_x__1212 } else { __UNIQUE_ID_y__1213 }) });
        }
        if (!((hal_rx_attn_msdu_done_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MSDU DONE failure\0".as_ptr()) as *const u8), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            hal_rx_dump_pkt_tlvs((*(soc)).hal_soc, rx_tlv_hdr, (((4 as i32)) as u8));
        }
        if (((!(!(txrx_peer).is_null()))) && ((((dp_rx_null_q_handle_invalid_peer_id_exception(soc, pool_id, rx_tlv_hdr, nbuf)) as i32)) != 0)) {
            return (((16 as i32)) as u32);
        }
        if (!(!(txrx_peer).is_null())) {
            mpdu_done = ((0 as i32)) != 0;
            pdev = dp_get_pdev_for_lmac_id(soc, ((pool_id) as u32));
            if (!(!(pdev).is_null())) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null for pool_id = %d\0".as_ptr()) as *const u8), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8), ((pool_id) as i32));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                return (((16 as i32)) as u32);
            }
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txrx_peer is NULL\0".as_ptr()) as *const u8), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                    }
                }
            }
            if core::hint::unlikely((*(soc)).wbm_release_desc_rx_sg_support) {
                mpdu_done = ((1 as i32)) != 0;
                (*(nbuf)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                dp_rx_process_invalid_peer_wrapper(soc, nbuf, mpdu_done, pool_id);
            } else {
                mpdu_done = dp_rx_chain_msdus_be(soc, nbuf, rx_tlv_hdr, pool_id);
                dp_rx_process_invalid_peer_wrapper(soc, (*(pdev)).invalid_peer_head_msdu, mpdu_done, pool_id);
            }
            if mpdu_done {
                (*(pdev)).invalid_peer_head_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                (*(pdev)).invalid_peer_tail_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
            return (((16 as i32)) as u32);
        }
        vdev = (*(txrx_peer)).vdev;
        if (!(!(vdev).is_null())) {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev!\0".as_ptr()) as *const u8), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_vdev)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__lbl_drop_nbuf;
        }
        if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
            dp_rx_skip_tlvs(soc, nbuf, hal_rx_msdu_end_l3_hdr_padding_get((*(soc)).hal_soc, rx_tlv_hdr));
            dp_rx_deliver_raw_passthru(soc, vdev, txrx_peer, nbuf, rx_tlv_hdr);
            return (0 as u32);
        }
        if (qdf_nbuf_is_frag(nbuf)) != 0 {
            qdf_nbuf_pull_head(nbuf, (((*(soc)).rx_pkt_tlv_size) as u64));
        } else {
            qdf_nbuf_pull_head(nbuf, ((((((hal_rx_msdu_metadata::__bf_get_l3_hdr_pad((((&raw mut (msdu_metadata))) as *const hal_rx_msdu_metadata))) as i32)).wrapping_add((((*(soc)).rx_pkt_tlv_size) as i32)))) as u64));
        }
        {
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*(vdev)).stats).rx_i).null_q_desc_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(vdev).is_null()) {
                    { let __lp = ((&raw mut ((((*(vdev)).stats).rx_i).null_q_desc_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                }
            }
        }
        if dp_rx_err_drop_3addr_mcast(vdev, rx_tlv_hdr) {
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mcast_3addr_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            break '__lbl_drop_nbuf;
        }
        if (hal_rx_msdu_end_sa_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0 {
            sa_idx = hal_rx_msdu_end_sa_idx_get((*(soc)).hal_soc, rx_tlv_hdr);
            if ((((((sa_idx) as i32)) < ((0 as i32)))) || (((((sa_idx) as i32)) >= (wlan_cfg_get_max_ast_idx((*(soc)).wlan_cfg_ctx))))) {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_sa_da_idx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                break '__lbl_drop_nbuf;
            }
        }
        if (((!((dp_soc::__bf_get_mec_fw_offload(((soc) as *const dp_soc))) != 0))) && ((((dp_rx_mcast_echo_check(soc, txrx_peer, rx_tlv_hdr, nbuf)) as i32)) != 0)) {
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            break '__lbl_drop_nbuf;
        }
        if check_qwrap_multicast_loopback(vdev, nbuf) {
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            break '__lbl_drop_nbuf;
        }
        if core::hint::unlikely((((((((dp_txrx_peer::__bf_get_nawds_enabled(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0) && ((((hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr)) as i32)) != 0))) && (((((hal_rx_get_mpdu_mac_ad4_valid((*(soc)).hal_soc, rx_tlv_hdr)) as i32)) == ((0 as i32)))))) {
            { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: free buffer for multicast packet\0".as_ptr()) as *const u8), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            break '__lbl_drop_nbuf;
        }
        if (!((dp_wds_rx_policy_check(rx_tlv_hdr, vdev, txrx_peer)) != 0)) {
            { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mcast Policy Check Drop pkt\0".as_ptr()) as *const u8), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
            break '__lbl_drop_nbuf;
        }
        if (((!((*(soc)).ast_offload_support))) && (core::hint::likely((((((*(vdev)).rx_decap_type) == ((((2 as i32)) as u32)))) && (((((*(vdev)).wds_enabled) as i32)) != 0))))) {
            dp_rx_wds_srcport_learn(soc, rx_tlv_hdr, txrx_peer, nbuf, msdu_metadata);
        }
        if hal_rx_is_unicast((*(soc)).hal_soc, rx_tlv_hdr) {
            peer = dp_peer_get_ref_by_id(soc, (*(txrx_peer)).peer_id, (((4 as i32)) as u32));
            if !(peer).is_null() {
                rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
                qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_rx_null_q_desc_handle_be\0".as_ptr()) as *const u8));
                if (!(!(((*((*(peer)).rx_tid).wrapping_offset((tid) as isize))).hw_qdesc_vaddr_unaligned).is_null())) {
                    if ((core::hint::unlikely(((*(vdev)).mesh_vdev) != 0)) || (core::hint::unlikely((dp_txrx_peer::__bf_get_nawds_enabled(((txrx_peer) as *const dp_txrx_peer))) != 0))) {
                        dp_rx_tid_setup_wifi3(peer, (((((1 as u64)) << ((((tid) as i32)) as u32))) as u32), ((hal_get_rx_max_ba_window((*(soc)).hal_soc, ((tid) as i32))) as u32), (((4096 as i32)) as u32));
                    } else {
                        dp_rx_tid_setup_wifi3(peer, (((((1 as u64)) << ((((tid) as i32)) as u32))) as u32), (((1 as i32)) as u32), (((4096 as i32)) as u32));
                    }
                }
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                dp_peer_unref_delete(peer, (((4 as i32)) as u32));
            }
        }
        eh = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
        if (!((dp_txrx_peer::__bf_get_authorize(((txrx_peer) as *const dp_txrx_peer))) != 0)) {
            is_eapol = qdf_nbuf_is_ipv4_eapol_pkt(nbuf);
            if (((((is_eapol) as i32)) != 0) || ((((qdf_nbuf_is_ipv4_wapi_pkt(nbuf)) as i32)) != 0)) {
                if (!((dp_rx_err_match_dhost(eh, vdev, (dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) != 0)) != 0)) {
                    break '__lbl_drop_nbuf;
                }
            } else {
                break '__lbl_drop_nbuf;
            }
        }
        if core::hint::unlikely(dp_rx_err_cce_drop(soc, vdev, nbuf, rx_tlv_hdr, (dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) != 0)) {
            break '__lbl_drop_nbuf;
        }
        if core::hint::unlikely(check_extap_multicast_loopback(vdev, (((&raw mut (*(eh)).ether_shost)) as *mut u8))) {
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            break '__lbl_drop_nbuf;
        }
        if core::hint::unlikely((((*(vdev)).rx_decap_type) == ((0 as u32)))) {
            qdf_nbuf_set_raw_frame(nbuf, (((1 as i32)) as u8));
            qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            dp_rx_deliver_raw(vdev, nbuf, txrx_peer, link_id, rx_tlv_hdr);
        } else {
            enh_flag = (dp_pdev::__bf_get_enhanced_stats_en((((*(vdev)).pdev) as *const dp_pdev))) != 0;
            qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            {
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
                {
                    if core::hint::likely(!(txrx_peer).is_null()) {
                        { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    {
                        if core::hint::likely(!(txrx_peer).is_null()) {
                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).rx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            dp_rx_update_protocol_tag(soc, vdev, nbuf, rx_tlv_hdr, (0 as u16), ((1 as i32)) != 0, ((1 as i32)) != 0);
            dp_rx_update_flow_tag(soc, vdev, nbuf, rx_tlv_hdr, ((1 as i32)) != 0);
            if core::hint::unlikely((((((hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr)) as i32)) != 0) && ((((*(vdev)).rx_decap_type) == ((((2 as i32)) as u32)))))) {
                {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                if (((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            } else {
                {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
            qdf_nbuf_set_exc_frame(nbuf, (((1 as i32)) as u8));
            if core::hint::unlikely((*(vdev)).multipass_en) {
                if ((((dp_rx_multipass_process(txrx_peer, nbuf, tid)) as i32)) == ((0 as i32))) {
                    {
                        {
                            if core::hint::likely(!(txrx_peer).is_null()) {
                                { let __lp = ((&raw mut ((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                    }
                    break '__lbl_drop_nbuf;
                }
            }
            dp_rx_deliver_to_osif_stack(soc, vdev, txrx_peer, nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), is_eapol);
        }
        return (0 as u32);
    } // label: drop_nbuf
    dp_rx_nbuf_free(nbuf);
    return (((16 as i32)) as u32);
    0 as u32
}

