// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_mon_dest_1.0
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_dest_1.0.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 93
unsafe extern "C" fn dp_tx_capture_get_user_id(mut dp_pdev: *mut dp_pdev, mut rx_desc_tlv: *mut core::ffi::c_void) {
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_link_desc_return(mut dp_pdev: *mut dp_pdev, mut buf_addr_info: *mut hal_buff_addrinfo, mut mac_id: i32) -> u32 {
    let mut hal_ring_hdl: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut status: u32 = 0 as u32;
    let mut src_srng_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_done: {
        status = (((16 as i32)) as u32);
        hal_soc = (*((*(dp_pdev)).soc)).hal_soc;
        hal_ring_hdl = dp_monitor_get_link_desc_ring((*(dp_pdev)).soc, ((mac_id) as u32));
        if core::hint::unlikely((hal_srng_access_start(hal_soc, hal_ring_hdl)) != 0) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s %d : \t\t\tHAL RING Access For WBM Release SRNG Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_mon_link_desc_return\0".as_ptr()) as *const u8), (134 as i32), hal_ring_hdl);
            break '__lbl_done;
        }
        src_srng_desc = hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
        if core::hint::likely(!(src_srng_desc).is_null()) {
            hal_rx_mon_msdu_link_desc_set(hal_soc, src_srng_desc, buf_addr_info);
            status = (0 as u32);
        } else {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s %d -- Monitor Link Desc WBM Release Ring Full\0".as_ptr()) as *const u8), ((b"dp_rx_mon_link_desc_return\0".as_ptr()) as *const u8), (148 as i32));
        }
    } // label: done
    hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
    return status;
    0 as u32
}

// source line 172
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_mpdu_pop(mut soc: *mut dp_soc, mut mac_id: u32, mut rxdma_dst_ring_desc: *mut hal_rxdma_desc, mut head_msdu: *mut *mut sk_buff, mut tail_msdu: *mut *mut sk_buff, mut npackets: *mut u32, mut ppdu_id: *mut u32, mut head: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t) -> u32 {
    let mut dp_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut rx_desc_tlv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut first_rx_desc_tlv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_msdu_link_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut last: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut num_msdus: u16 = 0 as u16;
    let mut rx_buf_size: u32 = 0 as u32;
    let mut rx_pkt_offset: u32 = 0 as u32;
    let mut buf_info: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut rx_bufs_used: u32 = 0 as u32;
    let mut msdu_ppdu_id: u32 = 0 as u32;
    let mut msdu_cnt: u32 = 0 as u32;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut total_frag_len: u32 = 0 as u32;
    let mut frag_len: u32 = 0 as u32;
    let mut is_frag: bool = false;
    let mut is_first_msdu: bool = false;
    let mut drop_mpdu: bool = false;
    let mut is_frag_non_raw: bool = false;
    let mut bm_action: u8 = 0 as u8;
    let mut buf_paddr: u64 = 0 as u64;
    let mut rx_link_buf_info: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rs: *mut cdp_mon_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_mon_status);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut rxdma_err: u8 = 0 as u8;
    let mut l2_hdr_offset: u16 = 0 as u16;
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
                first_rx_desc_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                rx_bufs_used = (0 as u32);
                data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                total_frag_len = (0 as u32);
                frag_len = (0 as u32);
                drop_mpdu = ((0 as i32)) != 0;
                is_frag_non_raw = ((0 as i32)) != 0;
                bm_action = (0 as u8);
                buf_paddr = (0 as u64);
                if core::hint::unlikely((!(!(dp_pdev).is_null()))) {
                    __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, mac_id);
                    return rx_bufs_used;
                }
                mon_pdev = (*(dp_pdev)).monitor_pdev;
                mon_mac = dp_get_mon_mac(dp_pdev, ((mac_id) as u8));
                msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                last = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                hal_rx_reo_ent_buf_paddr_get((*(soc)).hal_soc, rxdma_dst_ring_desc, (((&raw mut (buf_info))) as *mut hal_buf_info), (((&raw mut (msdu_cnt))) as *mut u32));
                rs = (((&raw mut (*(mon_mac)).rx_mon_recv_status)) as *mut cdp_mon_status);
                (*(rs)).cdp_rs_rxdma_err = ((0 as i32)) != 0;
                if ((((hal_rx_reo_ent_rxdma_push_reason_get(rxdma_dst_ring_desc)) as i32)) == ((0 as i32))) {
                    rxdma_err = hal_rx_reo_ent_rxdma_error_code_get(rxdma_dst_ring_desc);
                    if core::hint::unlikely(((((((((((((rxdma_err) as i32)) == ((13 as i32)))) || (((((rxdma_err) as i32)) == ((1 as i32)))))) || (((((rxdma_err) as i32)) == ((0 as i32)))))) || (((((((rxdma_err) as i32)) == ((2 as i32)))) && (((*(mon_pdev)).mcopy_mode) != 0))))) || (((((((rxdma_err) as i32)) == ((2 as i32)))) && (((((*(mon_pdev)).rx_pktlog_cbf) as i32)) != 0))))) {
                        drop_mpdu = ((1 as i32)) != 0;
                        { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).dest_mpdu_drop)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    (*(rs)).cdp_rs_rxdma_err = ((1 as i32)) != 0;
                }
                is_frag = ((0 as i32)) != 0;
                is_first_msdu = ((1 as i32)) != 0;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_dbody_0
            1 => {
                if (!((msdu_cnt) != 0)) {
                    drop_mpdu = ((1 as i32)) != 0;
                    {
                        if core::hint::likely(!(dp_pdev).is_null()) {
                            { let __lp = ((&raw mut ((*(dp_pdev)).stats).invalid_msdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
                if core::hint::unlikely((((*(mon_mac)).mon_last_linkdesc_paddr) == ((buf_info).paddr))) {
                    { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).dup_mon_linkdesc_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    return rx_bufs_used;
                }
                rx_msdu_link_desc = dp_rx_cookie_2_mon_link_desc(dp_pdev, (((&raw mut (buf_info))) as *mut hal_buf_info), ((mac_id) as u8));
                {
                    if core::hint::unlikely((!(!(rx_msdu_link_desc).is_null()))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_msdu_link_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_mon_mpdu_pop\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_dest_1.0.c\0".as_ptr()) as *mut u8), (254 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                hal_rx_msdu_list_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (num_msdus))) as *mut u16));
                i = (0 as u32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            2 => {
                if (!(((i) < (((num_msdus) as u32))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
                rx_desc = dp_rx_get_mon_desc(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                {
                    if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_mon_mpdu_pop\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_dest_1.0.c\0".as_ptr()) as *mut u8), (267 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                msdu = (*(rx_desc)).nbuf;
                buf_paddr = dp_rx_mon_get_paddr_from_desc(rx_desc);
                if core::hint::unlikely((((((((((*(mon_mac)).mon_last_buf_cookie) == ((*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize))))) || ((!(!((*(rx_desc)).nbuf).is_null()))))) || ((((*((((&raw mut (msdu_list).paddr)) as *mut u64)).wrapping_offset((i) as isize))) != (buf_paddr))))) || ((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))))) {
                    drop_mpdu = ((1 as i32)) != 0;
                    { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).dup_mon_buf_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(mon_mac)).mon_last_linkdesc_paddr = (buf_info).paddr;
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) as i32)) == ((0 as i32))) {
                    rx_desc_pool = dp_rx_get_mon_desc_pool(soc, ((mac_id) as u8), (*(dp_pdev)).pdev_id);
                    dp_rx_mon_buffer_unmap(soc, rx_desc, (*(rx_desc_pool)).buf_size);
                    dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                }
                if dp_rx_buffer_pool_refill(soc, msdu, (*(rx_desc)).pool_id) {
                    drop_mpdu = ((1 as i32)) != 0;
                    msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    (*(mon_mac)).mon_last_linkdesc_paddr = (buf_info).paddr;
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if drop_mpdu {
                    (*(mon_mac)).mon_last_linkdesc_paddr = (buf_info).paddr;
                    dp_rx_mon_buffer_free(rx_desc);
                    msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                data = dp_rx_mon_get_buffer_data(rx_desc);
                rx_desc_tlv = ((HAL_RX_MON_DEST_GET_DESC(data)) as *mut core::ffi::c_void);
                __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: i=%d, ppdu_id=%x, num_msdus = %u\0".as_ptr()) as *const u8), soc, i, (*(ppdu_id)), ((num_msdus) as i32));
                if is_first_msdu {
                    if (!((hal_rx_mpdu_start_tlv_tag_valid((*(soc)).hal_soc, rx_desc_tlv)) != 0)) {
                        drop_mpdu = ((1 as i32)) != 0;
                        dp_rx_mon_buffer_free(rx_desc);
                        msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        (*(mon_mac)).mon_last_linkdesc_paddr = (buf_info).paddr;
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    msdu_ppdu_id = hal_rx_hw_desc_get_ppduid_get((*(soc)).hal_soc, rx_desc_tlv, ((rxdma_dst_ring_desc) as *mut core::ffi::c_void));
                    is_first_msdu = ((0 as i32)) != 0;
                    __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: msdu_ppdu_id=%x\0".as_ptr()) as *const u8), soc, msdu_ppdu_id);
                    if (((*(ppdu_id))) > (msdu_ppdu_id)) {
                        __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: ppdu_id=%d msdu_ppdu_id=%d\0".as_ptr()) as *const u8), soc, (*(ppdu_id)), msdu_ppdu_id);
                    }
                    if (((((*(ppdu_id))) < (msdu_ppdu_id))) && (((((msdu_ppdu_id).wrapping_sub((*(ppdu_id))))) < ((((20000 as i32)) as u32))))) {
                        (*(ppdu_id)) = msdu_ppdu_id;
                        return rx_bufs_used;
                    } else {
                        if (((((*(ppdu_id))) > (msdu_ppdu_id))) && ((((((*(ppdu_id))).wrapping_sub(msdu_ppdu_id))) > ((((20000 as i32)) as u32))))) {
                            (*(ppdu_id)) = msdu_ppdu_id;
                            return rx_bufs_used;
                        }
                    }
                    dp_tx_capture_get_user_id(dp_pdev, rx_desc_tlv);
                    if (((*(ppdu_id))) == (msdu_ppdu_id)) {
                        { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).ppdu_id_match)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).ppdu_id_mismatch)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    (*(mon_mac)).mon_last_linkdesc_paddr = (buf_info).paddr;
                    if ((dp_rx_mon_alloc_parent_buffer(head_msdu)) != ((0 as u32))) {
                        {
                            if core::hint::likely(!(dp_pdev).is_null()) {
                                { let __lp = ((&raw mut (((*(dp_pdev)).stats).replenish).nbuf_alloc_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        qdf_frag_free(rx_desc_tlv);
                        __qdf_trace_noop((((133 as i32)) as u32), ((b"failed to allocate parent buffer to hold all frag\0".as_ptr()) as *const u8));
                        drop_mpdu = ((1 as i32)) != 0;
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                if (hal_rx_desc_is_first_msdu((*(soc)).hal_soc, rx_desc_tlv)) != 0 {
                    hal_rx_mon_hw_desc_get_mpdu_status((*(soc)).hal_soc, rx_desc_tlv, (((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status));
                }
                dp_rx_mon_parse_desc_buffer(soc, (((((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))) as *mut hal_rx_msdu_desc_info), (((&raw mut (is_frag))) as *mut bool), (((&raw mut (total_frag_len))) as *mut u32), (((&raw mut (frag_len))) as *mut u32), (((&raw mut (l2_hdr_offset))) as *mut u16), rx_desc_tlv, (((&raw mut (first_rx_desc_tlv))) as *mut *mut core::ffi::c_void), (((&raw mut (is_frag_non_raw))) as *mut bool), ((data) as *mut core::ffi::c_void));
                if (((!(is_frag))) && ((msdu_cnt) != 0)) {
                    { let __old = msdu_cnt; let __nv = (__old).wrapping_sub(1); msdu_cnt = __nv; __old };
                }
                __qdf_trace_noop((((133 as i32)) as u32), ((b"total_len %u frag_len %u flags %u\0".as_ptr()) as *const u8), total_frag_len, frag_len, ((*((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))).msdu_flags);
                rx_pkt_offset = ((dp_rx_mon_get_rx_pkt_tlv_size(soc)) as u32);
                rx_buf_size = ((((rx_pkt_offset).wrapping_add(((l2_hdr_offset) as u32)))).wrapping_add(frag_len));
                dp_rx_mon_buffer_set_pktlen(msdu, rx_buf_size);
                __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: rx_pkt_offset=%d, l2_hdr_offset=%d, msdu_len=%d, frag_len %u\0".as_ptr()) as *const u8), soc, rx_pkt_offset, ((l2_hdr_offset) as i32), ((((*((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))).msdu_len) as i32), frag_len);
                if ((dp_rx_mon_add_msdu_to_list(soc, head_msdu, msdu, (((&raw mut (last))) as *mut *mut sk_buff), rx_desc_tlv, frag_len, ((l2_hdr_offset) as u32))) != ((0 as u32))) {
                    dp_rx_mon_add_msdu_to_list_failure_handler(rx_desc_tlv, dp_pdev, (((&raw mut (last))) as *mut *mut sk_buff), head_msdu, tail_msdu, ((b"dp_rx_mon_mpdu_pop\0".as_ptr()) as *const u8));
                    drop_mpdu = ((1 as i32)) != 0;
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: next_msdu
            3 => {
                (*(mon_mac)).mon_last_buf_cookie = (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize));
                { let __old = rx_bufs_used; let __nv = (__old).wrapping_add(1); rx_bufs_used = __nv; __old };
                __dp_rx_add_to_free_desc_list(head, tail, rx_desc, ((b"dp_rx_mon_mpdu_pop\0".as_ptr()) as *const u8));
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            4 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            5 => {
                hal_rxdma_buff_addr_info_set((*(soc)).hal_soc, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut core::ffi::c_void), (buf_info).paddr, (buf_info).sw_cookie, (buf_info).rbm);
                hal_rx_mon_next_link_desc_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (buf_info))) as *mut hal_buf_info));
                if ((dp_rx_monitor_link_desc_return(dp_pdev, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut hal_buff_addrinfo), ((mac_id) as u8), bm_action)) != ((0 as u32))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: monitor link desc return failed\0".as_ptr()) as *const u8), ((b"dp_rx_mon_mpdu_pop\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                }
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_dcond_0
            6 => {
                if ((buf_info).paddr) != 0 {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_dend_0
            7 => {
                dp_rx_mon_init_tail_msdu(head_msdu, msdu, last, tail_msdu);
                dp_rx_mon_remove_raw_frame_fcs_len(soc, mon_pdev, (((&raw mut (*(mon_mac)).ppdu_info)) as *mut hal_rx_ppdu_info), head_msdu, tail_msdu);
                return rx_bufs_used;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 495
unsafe extern "C" fn dp_rx_mon_drop_one_mpdu(mut pdev: *mut dp_pdev, mut mac_id: u32, mut rxdma_dst_ring_desc: *mut hal_rxdma_desc, mut head: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t) -> i32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut hal_soc: *mut hal_soc_handle = (*(soc)).hal_soc;
    let mut buf_info: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut msdu_count: u32 = (0 as u32);
    let mut rx_bufs_used: u32 = (0 as u32);
    let mut rx_msdu_link_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut num_msdus: u16 = 0 as u16;
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut i: u32 = 0 as u32;
    let mut bm_action: u8 = (0 as u8);
    let mut rx_link_buf_info: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    rx_desc_pool = dp_rx_get_mon_desc_pool(soc, ((mac_id) as u8), (*(pdev)).pdev_id);
    hal_rx_reo_ent_buf_paddr_get(hal_soc, rxdma_dst_ring_desc, (((&raw mut (buf_info))) as *mut hal_buf_info), (((&raw mut (msdu_count))) as *mut u32));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            rx_msdu_link_desc = dp_rx_cookie_2_mon_link_desc(pdev, (((&raw mut (buf_info))) as *mut hal_buf_info), ((mac_id) as u8));
            if core::hint::unlikely((!(!(rx_msdu_link_desc).is_null()))) {
                { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).mon_link_desc_invalid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((rx_bufs_used) as i32);
            }
            hal_rx_msdu_list_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (num_msdus))) as *mut u16));
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((num_msdus) as u32)))) { break '__kf_loop_2; }
                    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
                    let mut buf_paddr: u64 = 0 as u64;
                    rx_desc = dp_rx_get_mon_desc(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                    if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                        { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).mon_rx_desc_invalid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        continue '__kf_loop_2;
                    }
                    nbuf = (*(rx_desc)).nbuf;
                    buf_paddr = dp_rx_mon_get_paddr_from_desc(rx_desc);
                    if core::hint::unlikely((((((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))) || ((!(!(nbuf).is_null()))))) || ((((*((((&raw mut (msdu_list).paddr)) as *mut u64)).wrapping_offset((i) as isize))) != (buf_paddr))))) {
                        { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).mon_nbuf_sanity_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        continue '__kf_loop_2;
                    }
                    { let __old = rx_bufs_used; let __nv = (__old).wrapping_add(1); rx_bufs_used = __nv; __old };
                    if (!((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0)) {
                        dp_rx_mon_buffer_unmap(soc, rx_desc, (*(rx_desc_pool)).buf_size);
                        dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                    }
                    qdf_nbuf_free(nbuf);
                    __dp_rx_add_to_free_desc_list(head, tail, rx_desc, ((b"dp_rx_mon_drop_one_mpdu\0".as_ptr()) as *const u8));
                    if (!((((((*((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))).msdu_flags) & ((((4 as i32)) as u32)))) != 0)) {
                        { let __old = msdu_count; let __nv = (__old).wrapping_sub(1); msdu_count = __nv; __old };
                    }
                }
            }
            hal_rxdma_buff_addr_info_set((*(soc)).hal_soc, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut core::ffi::c_void), (buf_info).paddr, (buf_info).sw_cookie, (buf_info).rbm);
            hal_rx_mon_next_link_desc_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (buf_info))) as *mut hal_buf_info));
            if ((dp_rx_monitor_link_desc_return(pdev, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut hal_buff_addrinfo), ((mac_id) as u8), bm_action)) != ((0 as u32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: monitor link desc return failed\0".as_ptr()) as *const u8), ((b"dp_rx_mon_drop_one_mpdu\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
        }
        if !(((((buf_info).paddr) != 0) && ((msdu_count) != 0))) { break '__kf_loop_1; }
    }
    return ((rx_bufs_used) as i32);
}

// source line 613
unsafe extern "C" fn dp_rx_mon_check_n_drop_mpdu(mut pdev: *mut dp_pdev, mut mac_id: u32, mut rxdma_dst_ring_desc: *mut hal_rxdma_desc, mut head: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut rx_bufs_dropped: *mut u32) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut src_link_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    '__lbl_drop_mpdu: {
        soc = (*(pdev)).soc;
        mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
        if (((*(mon_mac)).mon_chan_band) == ((((3 as i32)) as u32))) {
            break '__lbl_drop_mpdu;
        }
        status = hal_rx_reo_ent_get_src_link_id((*(soc)).hal_soc, rxdma_dst_ring_desc, (((&raw mut (src_link_id))) as *mut u8));
        if (((0 as u32)) != (status)) {
            return (((4 as i32)) as u32);
        }
        if ((((src_link_id) as i32)) == ((((*(mon_mac)).mac_id) as i32))) {
            return (((4 as i32)) as u32);
        }
    } // label: drop_mpdu
    (*(rx_bufs_dropped)) = ((dp_rx_mon_drop_one_mpdu(pdev, mac_id, rxdma_dst_ring_desc, head, tail)) as u32);
    return (0 as u32);
    0 as u32
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_dest_process(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) {
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut pdev_id: u8 = 0 as u8;
    let mut rxdma_dst_ring_desc: *mut hal_rxdma_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rxdma_desc);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut mon_dst_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut head: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut ppdu_id: u32 = 0 as u32;
    let mut rx_bufs_used: u32 = 0 as u32;
    let mut mpdu_rx_bufs_used: u32 = 0 as u32;
    let mut mac_for_pdev: i32 = ((mac_id) as i32);
    let mut rx_mon_stats: *mut cdp_pdev_mon_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_pdev_mon_stats);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, mac_id);
        return;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    mon_dst_srng = dp_rxdma_get_mon_dst_ring(pdev, ((mac_for_pdev) as u8));
    if (((!(!(mon_dst_srng).is_null()))) || ((!(hal_srng_initialized(((mon_dst_srng) as *mut hal_ring_handle)))))) {
        qdf_trace_msg((((133 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: : HAL Monitor Destination Ring Init Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_mon_dest_process\0".as_ptr()) as *const u8), soc, mon_dst_srng);
        return;
    }
    hal_soc = (*(soc)).hal_soc;
    qdf_spin_lock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock), ((b"dp_rx_mon_dest_process\0".as_ptr()) as *const u8));
    if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, ((mon_dst_srng) as *mut hal_ring_handle))) != 0) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s %d : HAL Mon Dest Ring access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_mon_dest_process\0".as_ptr()) as *const u8), (697 as i32), mon_dst_srng);
        qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
        return;
    }
    pdev_id = (*(pdev)).pdev_id;
    ppdu_id = (((*(mon_mac)).ppdu_info).com_info).ppdu_id;
    rx_bufs_used = (0 as u32);
    rx_mon_stats = (((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats);
    '__kf_loop_1: while core::hint::likely(!({ let __v: *mut hal_rxdma_desc = ((hal_srng_dst_peek(hal_soc, ((mon_dst_srng) as *mut hal_ring_handle))) as *mut hal_rxdma_desc); rxdma_dst_ring_desc = __v; __v }).is_null()) {
        let mut head_msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        let mut tail_msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        let mut npackets: u32 = 0 as u32;
        let mut rx_bufs_dropped: u32 = (0 as u32);
        head_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        tail_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        if (((0 as u32)) == (dp_rx_mon_check_n_drop_mpdu(pdev, mac_id, rxdma_dst_ring_desc, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (rx_bufs_dropped))) as *mut u32)))) {
            { let __old = rx_bufs_used; let __nv = __old.wrapping_add(rx_bufs_dropped); rx_bufs_used = __nv; __nv };
            hal_srng_dst_get_next(((hal_soc) as *mut core::ffi::c_void), ((mon_dst_srng) as *mut hal_ring_handle));
            continue '__kf_loop_1;
        }
        mpdu_rx_bufs_used = dp_rx_mon_mpdu_pop(soc, mac_id, rxdma_dst_ring_desc, (((&raw mut (head_msdu))) as *mut *mut sk_buff), (((&raw mut (tail_msdu))) as *mut *mut sk_buff), (((&raw mut (npackets))) as *mut u32), (((&raw mut (ppdu_id))) as *mut u32), (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t));
        { let __old = rx_bufs_used; let __nv = __old.wrapping_add(mpdu_rx_bufs_used); rx_bufs_used = __nv; __nv };
        if (mpdu_rx_bufs_used) != 0 {
            (*(mon_mac)).mon_dest_ring_stuck_cnt = (0 as u32);
        } else {
            { let __lp = ((&raw mut (*(mon_mac)).mon_dest_ring_stuck_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if (((*(mon_mac)).mon_dest_ring_stuck_cnt) > ((((16 as i32)) as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: destination ring stuck\0".as_ptr()) as *const u8), ((b"dp_rx_mon_dest_process\0".as_ptr()) as *const u8));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ppdu_id status=%d dest=%d\0".as_ptr()) as *const u8), ((b"dp_rx_mon_dest_process\0".as_ptr()) as *const u8), (((*(mon_mac)).ppdu_info).com_info).ppdu_id, ppdu_id);
            { let __lp = ((&raw mut (*(rx_mon_stats)).mon_rx_dest_stuck)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (((*(mon_mac)).ppdu_info).com_info).ppdu_id = ppdu_id;
            continue '__kf_loop_1;
        }
        if ((ppdu_id) != ((((*(mon_mac)).ppdu_info).com_info).ppdu_id)) {
            (*((((&raw mut (*(rx_mon_stats)).stat_ring_ppdu_id_hist)) as *mut u32)).wrapping_offset(((*(rx_mon_stats)).ppdu_id_hist_idx) as isize)) = (((*(mon_mac)).ppdu_info).com_info).ppdu_id;
            (*((((&raw mut (*(rx_mon_stats)).dest_ring_ppdu_id_hist)) as *mut u32)).wrapping_offset(((*(rx_mon_stats)).ppdu_id_hist_idx) as isize)) = ppdu_id;
            (*(rx_mon_stats)).ppdu_id_hist_idx = (((((*(rx_mon_stats)).ppdu_id_hist_idx).wrapping_add((((1 as i32)) as u32)))) & ((((127 as i32)) as u32)));
            __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: ppdu_id %x != ppdu_info.com_info.ppdu_id %x\0".as_ptr()) as *const u8), soc, ppdu_id, (((*(mon_mac)).ppdu_info).com_info).ppdu_id);
            break '__kf_loop_1;
        }
        if core::hint::likely(((!(head_msdu).is_null()) && (!(tail_msdu).is_null()))) {
            { let __lp = ((&raw mut (*(rx_mon_stats)).dest_mpdu_done)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            dp_rx_mon_deliver(soc, mac_id, head_msdu, tail_msdu);
        }
        rxdma_dst_ring_desc = ((hal_srng_dst_get_next(((hal_soc) as *mut core::ffi::c_void), ((mon_dst_srng) as *mut hal_ring_handle))) as *mut hal_rxdma_desc);
    }
    dp_srng_access_end(int_ctx, soc, ((mon_dst_srng) as *mut hal_ring_handle));
    qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
    if (rx_bufs_used) != 0 {
        { let __lp = ((&raw mut (*(rx_mon_stats)).dest_ppdu_done)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        __dp_rx_buffers_replenish(soc, mac_id, dp_rxdma_get_mon_buf_ring(pdev, ((mac_for_pdev) as u8)), dp_rx_get_mon_desc_pool(soc, ((mac_id) as u8), pdev_id), rx_bufs_used, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_rx_mon_dest_process\0".as_ptr()) as *const u8));
    }
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_buf_buffers_alloc(mut pdev: *mut dp_pdev, mut mac_id: u32, mut delayed_replenish: bool) -> u32 {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_buf_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut status: u32 = (0 as u32);
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    mon_buf_ring = dp_rxdma_get_mon_buf_ring(pdev, ((mac_id) as u8));
    num_entries = (*(mon_buf_ring)).num_entries;
    rx_desc_pool = dp_rx_get_mon_desc_pool(soc, ((mac_id) as u8), pdev_id);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc Pool[%d] entries=%u\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    if delayed_replenish {
        num_entries = (((*(soc_cfg_ctx)).delayed_replenish_entries).wrapping_add((((1 as i32)) as u32)));
        status = dp_pdev_rx_buffers_attach(soc, mac_id, mon_buf_ring, rx_desc_pool, ((num_entries).wrapping_sub((((1 as i32)) as u32))));
    } else {
        let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
        let mut desc_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
        status = __dp_rx_buffers_replenish(soc, mac_id, mon_buf_ring, rx_desc_pool, num_entries, (((&raw mut (desc_list))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_rx_pdev_mon_buf_buffers_alloc\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_buf_desc_pool_init(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_buf_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_desc_pool_size: u32 = 0 as u32;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    mon_buf_ring = (((((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
    num_entries = (*(mon_buf_ring)).num_entries;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_mon)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    if !((*(rx_desc_pool)).freelist).is_null() {
        return;
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc buf Pool[%d] init entries=%u\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    rx_desc_pool_size = ((((wlan_cfg_get_dp_soc_rx_sw_desc_weight(soc_cfg_ctx)) as u32)).wrapping_mul(num_entries));
    (*(rx_desc_pool)).owner = (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8);
    (*(rx_desc_pool)).buf_size = (((1664 as i32)) as u16);
    (*(rx_desc_pool)).buf_alignment = (((128 as i32)) as u8);
    dp_rx_enable_mon_dest_frag(rx_desc_pool, ((1 as i32)) != 0);
    dp_rx_desc_pool_init(soc, mac_id, rx_desc_pool_size, rx_desc_pool);
    (*(mon_mac)).mon_last_linkdesc_paddr = (0 as u64);
    (*(mon_mac)).mon_last_buf_cookie = (((2097152 as i32)) as u32);
    dp_full_mon_attach(pdev);
}

// source line 884
unsafe extern "C" fn dp_rx_pdev_mon_buf_desc_pool_deinit(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_mon)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc buf Pool[%d] deinit\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    dp_rx_desc_pool_deinit(soc, rx_desc_pool, mac_id);
    dp_full_mon_detach(pdev);
}

// source line 901
unsafe extern "C" fn dp_rx_pdev_mon_buf_desc_pool_free(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_mon)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Buf Desc Pool Free pdev[%d]\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    dp_rx_desc_pool_free(soc, rx_desc_pool);
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_buf_buffers_free(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_mon)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Buf buffers Free pdev[%d]\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    if (*(rx_desc_pool)).rx_mon_dest_frag_enable {
        dp_rx_desc_frag_free(soc, rx_desc_pool);
    } else {
        dp_rx_desc_nbuf_free(soc, rx_desc_pool, ((1 as i32)) != 0);
    }
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_buf_desc_pool_alloc(mut pdev: *mut dp_pdev, mut mac_id: u32) -> u32 {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_buf_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_desc_pool_size: u32 = 0 as u32;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    mon_buf_ring = (((((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
    num_entries = (*(mon_buf_ring)).num_entries;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_mon)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc Pool[%d] entries=%u\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    rx_desc_pool_size = ((((wlan_cfg_get_dp_soc_rx_sw_desc_weight(soc_cfg_ctx)) as u32)).wrapping_mul(num_entries));
    if ((dp_rx_desc_pool_is_allocated(rx_desc_pool)) == ((0 as u32))) {
        return (0 as u32);
    }
    return dp_rx_desc_pool_alloc(soc, rx_desc_pool_size, rx_desc_pool);
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_dest_srng_drop_for_mac(mut pdev: *mut dp_pdev, mut mac_id: u32, mut force_flush: bool) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rxdma_dst_ring_desc: *mut hal_rxdma_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rxdma_desc);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut mon_dst_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut head: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut rx_bufs_used: u32 = (0 as u32);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut reap_cnt: u32 = (0 as u32);
    let mut rx_bufs_dropped: u32 = 0 as u32;
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut is_rxdma_dst_ring_common: bool = false;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    if core::hint::unlikely((((!(!(soc).is_null()))) || ((!(!((*(soc)).hal_soc).is_null()))))) {
        return reap_cnt;
    }
    mon_dst_srng = dp_rxdma_get_mon_dst_ring(pdev, ((mac_id) as u8));
    if core::hint::unlikely((((!(!(mon_dst_srng).is_null()))) || ((!(hal_srng_initialized(((mon_dst_srng) as *mut hal_ring_handle))))))) {
        return reap_cnt;
    }
    hal_soc = (*(soc)).hal_soc;
    mon_pdev = (*(pdev)).monitor_pdev;
    mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    qdf_spin_lock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock), ((b"dp_mon_dest_srng_drop_for_mac\0".as_ptr()) as *const u8));
    if core::hint::unlikely((hal_srng_access_start(hal_soc, ((mon_dst_srng) as *mut hal_ring_handle))) != 0) {
        qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
        return reap_cnt;
    }
    rx_desc_pool = dp_rx_get_mon_desc_pool(soc, ((mac_id) as u8), (*(pdev)).pdev_id);
    is_rxdma_dst_ring_common = dp_is_rxdma_dst_ring_common(pdev);
    '__kf_loop_1: while ((!({ let __v: *mut hal_rxdma_desc = ((hal_srng_dst_peek(hal_soc, ((mon_dst_srng) as *mut hal_ring_handle))) as *mut hal_rxdma_desc); rxdma_dst_ring_desc = __v; __v }).is_null()) && (((((reap_cnt) < ((((64 as i32)) as u32)))) || ((((force_flush) as i32)) != 0)))) {
        if (((((is_rxdma_dst_ring_common) as i32)) != 0) && ((!(force_flush)))) {
            if (((0 as u32)) == (dp_rx_mon_check_n_drop_mpdu(pdev, mac_id, rxdma_dst_ring_desc, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (rx_bufs_dropped))) as *mut u32)))) {
                { let __old = rx_bufs_used; let __nv = __old.wrapping_add(rx_bufs_dropped); rx_bufs_used = __nv; __nv };
            } else {
                break '__kf_loop_1;
            }
        } else {
            { let __old = rx_bufs_used; let __nv = __old.wrapping_add(((dp_rx_mon_drop_one_mpdu(pdev, mac_id, rxdma_dst_ring_desc, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t))) as u32)); rx_bufs_used = __nv; __nv };
        }
        { let __old = reap_cnt; let __nv = (__old).wrapping_add(1); reap_cnt = __nv; __old };
        rxdma_dst_ring_desc = ((hal_srng_dst_get_next(((hal_soc) as *mut core::ffi::c_void), ((mon_dst_srng) as *mut hal_ring_handle))) as *mut hal_rxdma_desc);
    }
    hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), ((mon_dst_srng) as *mut hal_ring_handle));
    qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
    if (rx_bufs_used) != 0 {
        __dp_rx_buffers_replenish(soc, mac_id, dp_rxdma_get_mon_buf_ring(pdev, ((mac_id) as u8)), rx_desc_pool, rx_bufs_used, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_mon_dest_srng_drop_for_mac\0".as_ptr()) as *const u8));
    }
    return reap_cnt;
}

// source line 1201
unsafe extern "C" fn dp_rx_pdev_mon_dest_desc_pool_free(mut pdev: *mut dp_pdev, mut mac_for_pdev: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    dp_rx_pdev_mon_buf_desc_pool_free(pdev, ((mac_for_pdev) as u32));
    dp_hw_link_desc_pool_banks_free(soc, ((mac_for_pdev) as u32));
}

// source line 1210
unsafe extern "C" fn dp_rx_pdev_mon_dest_desc_pool_deinit(mut pdev: *mut dp_pdev, mut mac_for_pdev: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (!((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable)) {
        return;
    }
    dp_rx_pdev_mon_buf_desc_pool_deinit(pdev, ((mac_for_pdev) as u32));
}

// source line 1221
unsafe extern "C" fn dp_rx_pdev_mon_dest_desc_pool_init(mut pdev: *mut dp_pdev, mut mac_for_pdev: u32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (((!((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable))) || ((!(wlan_cfg_is_delay_mon_replenish((*(soc)).wlan_cfg_ctx))))) {
        return;
    }
    dp_rx_pdev_mon_buf_desc_pool_init(pdev, mac_for_pdev);
    dp_link_desc_ring_replenish(soc, mac_for_pdev, ((1 as i32)) != 0);
}

// source line 1234
unsafe extern "C" fn dp_rx_pdev_mon_dest_buffers_free(mut pdev: *mut dp_pdev, mut mac_for_pdev: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (!((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable)) {
        return;
    }
    dp_rx_pdev_mon_buf_buffers_free(pdev, ((mac_for_pdev) as u32));
}

// source line 1245
unsafe extern "C" fn dp_rx_pdev_mon_dest_buffers_alloc(mut pdev: *mut dp_pdev, mut mac_for_pdev: i32) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    let mut delayed_replenish: bool = false;
    let mut status: u32 = (0 as u32);
    delayed_replenish = ((if ((*(soc_cfg_ctx)).delayed_replenish_entries) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (((!((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable))) || ((!(wlan_cfg_is_delay_mon_replenish((*(soc)).wlan_cfg_ctx))))) {
        return status;
    }
    status = dp_rx_pdev_mon_buf_buffers_alloc(pdev, ((mac_for_pdev) as u32), delayed_replenish);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_rx_pdev_mon_buf_desc_pool_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_dest_buffers_alloc\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1266
unsafe extern "C" fn dp_rx_pdev_mon_dest_desc_pool_alloc(mut pdev: *mut dp_pdev, mut mac_for_pdev: u32) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        '__lbl_mon_buf_dealloc: {
            soc = (*(pdev)).soc;
            status = (0 as u32);
            if (((!((*((*(soc)).wlan_cfg_ctx)).rxdma1_enable))) || ((!(wlan_cfg_is_delay_mon_replenish((*(soc)).wlan_cfg_ctx))))) {
                return status;
            }
            status = dp_rx_pdev_mon_buf_desc_pool_alloc(pdev, mac_for_pdev);
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_rx_pdev_mon_buf_desc_pool_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_dest_desc_pool_alloc\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            status = dp_hw_link_desc_pool_banks_alloc(soc, mac_for_pdev);
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_hw_link_desc_pool_banks_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_dest_desc_pool_alloc\0".as_ptr()) as *const u8));
                break '__lbl_mon_buf_dealloc;
            }
            return status;
        } // label: mon_buf_dealloc
        dp_rx_pdev_mon_status_desc_pool_free(pdev, mac_for_pdev);
    } // label: fail
    return status;
    0 as u32
}

// source line 1440
unsafe extern "C" fn dp_mon_hw_link_desc_bank_alloc(mut soc: *mut dp_soc, mut mac_id: u32) -> u32 {
    return (0 as u32);
}

// source line 1446
unsafe extern "C" fn dp_mon_hw_link_desc_bank_free(mut soc: *mut dp_soc, mut mac_id: u32) {
}

// source line 1449
unsafe extern "C" fn dp_mon_link_desc_ring_replenish(mut soc: *mut dp_soc, mut mac_id: i32) {
}

// source line 1453
unsafe extern "C" fn dp_rx_pdev_mon_cmn_desc_pool_free(mut pdev: *mut dp_pdev, mut mac_id: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut mac_for_pdev: i32 = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), ((pdev_id) as u32));
    dp_rx_pdev_mon_status_desc_pool_free(pdev, ((mac_for_pdev) as u32));
    dp_mon_hw_link_desc_bank_free(soc, ((mac_for_pdev) as u32));
    dp_rx_pdev_mon_dest_desc_pool_free(pdev, mac_for_pdev);
}

// source line 1464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_desc_pool_free(mut pdev: *mut dp_pdev) {
    let mut mac_id: i32 = 0 as i32;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((1 as i32)))) { break '__kf_loop_1; }
            dp_rx_pdev_mon_cmn_desc_pool_free(pdev, mac_id);
        }
    }
}

// source line 1473
unsafe extern "C" fn dp_rx_pdev_mon_cmn_desc_pool_deinit(mut pdev: *mut dp_pdev, mut mac_id: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut mac_for_pdev: i32 = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), ((pdev_id) as u32));
    dp_rx_pdev_mon_status_desc_pool_deinit(pdev, ((mac_for_pdev) as u32));
    dp_rx_pdev_mon_dest_desc_pool_deinit(pdev, mac_for_pdev);
}

// source line 1485
unsafe extern "C" fn dp_rx_pdev_mon_cmn_desc_pool_init(mut pdev: *mut dp_pdev, mut mac_id: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mac_for_pdev: u32 = ((dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32))) as u32);
    dp_rx_pdev_mon_status_desc_pool_init(pdev, mac_for_pdev);
    dp_mon_link_desc_ring_replenish(soc, ((mac_for_pdev) as i32));
    dp_rx_pdev_mon_dest_desc_pool_init(pdev, mac_for_pdev);
}

// source line 1511
#[inline(always)]
unsafe extern "C" fn dp_rx_lpc_lock_create(mut mon_mac: *mut dp_mon_mac) {
}

// source line 1516
#[inline(always)]
unsafe extern "C" fn dp_rx_lpc_lock_destroy(mut mon_mac: *mut dp_mon_mac) {
}

// source line 1548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_desc_pool_deinit(mut pdev: *mut dp_pdev) {
    let mut mac_id: i32 = 0 as i32;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((1 as i32)))) { break '__kf_loop_1; }
            dp_rx_pdev_mon_cmn_desc_pool_deinit(pdev, mac_id);
        }
    }
    qdf_spinlock_destroy((((&raw mut ((*((*(pdev)).monitor_pdev)).mon_mac).mon_lock)) as *mut qdf_spinlock));
    dp_rx_lpc_lock_destroy((((&raw mut (*((*(pdev)).monitor_pdev)).mon_mac)) as *mut dp_mon_mac));
}

// source line 1559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_desc_pool_init(mut pdev: *mut dp_pdev) {
    let mut mac_id: i32 = 0 as i32;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((1 as i32)))) { break '__kf_loop_1; }
            dp_rx_pdev_mon_cmn_desc_pool_init(pdev, mac_id);
        }
    }
    qdf_spinlock_create((((&raw mut ((*((*(pdev)).monitor_pdev)).mon_mac).mon_lock)) as *mut qdf_spinlock), ((b"dp_rx_pdev_mon_desc_pool_init\0".as_ptr()) as *const u8), (1565 as i32));
    dp_rx_lpc_lock_create((((&raw mut (*((*(pdev)).monitor_pdev)).mon_mac)) as *mut dp_mon_mac));
}

// source line 1571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_buffers_free(mut pdev: *mut dp_pdev) {
    let mut mac_id: i32 = 0 as i32;
    let mut mac_for_pdev: i32 = 0 as i32;
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*((*(pdev)).soc)).wlan_cfg_ctx;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((((*(soc_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
            mac_for_pdev = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, ((mac_id) as u32), ((pdev_id) as u32));
            dp_rx_pdev_mon_status_buffers_free(pdev, ((mac_for_pdev) as u32));
        }
    }
    {
        mac_id = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((((*(soc_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as i32)))) { break '__kf_loop_2; }
            mac_for_pdev = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, ((mac_id) as u32), ((pdev_id) as u32));
            dp_rx_pdev_mon_dest_buffers_free(pdev, mac_for_pdev);
        }
    }
    (*((*(pdev)).monitor_pdev)).pdev_mon_init = (0 as u8);
}

// source line 1595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_buffers_alloc(mut pdev: *mut dp_pdev) -> u32 {
    let mut mac_id: i32 = 0 as i32;
    let mut mac_for_pdev: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    '__lbl_mon_status_buf_fail: {
        '__lbl_mon_stat_buf_dealloc: {
            status = (0 as u32);
            pdev_id = (*(pdev)).pdev_id;
            soc_cfg_ctx = (*((*(pdev)).soc)).wlan_cfg_ctx;
            {
                mac_id = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                    if !(((mac_id) < ((((*(soc_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
                    mac_for_pdev = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, ((mac_id) as u32), ((pdev_id) as u32));
                    status = dp_rx_pdev_mon_status_buffers_alloc(pdev, ((mac_for_pdev) as u32));
                    if (!((((0 as u32)) == (status)))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_rx_pdev_mon_status_desc_pool_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_buffers_alloc\0".as_ptr()) as *const u8));
                        break '__lbl_mon_status_buf_fail;
                    }
                }
            }
            {
                mac_id = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                    if !(((mac_id) < ((((*(soc_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as i32)))) { break '__kf_loop_2; }
                    mac_for_pdev = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, ((mac_id) as u32), ((pdev_id) as u32));
                    status = dp_rx_pdev_mon_dest_buffers_alloc(pdev, mac_for_pdev);
                    if (!((((0 as u32)) == (status)))) {
                        break '__lbl_mon_stat_buf_dealloc;
                    }
                }
            }
            return status;
        } // label: mon_stat_buf_dealloc
        dp_rx_pdev_mon_status_buffers_free(pdev, ((mac_for_pdev) as u32));
    } // label: mon_status_buf_fail
    return status;
    0 as u32
}

// source line 1633
unsafe extern "C" fn dp_rx_pdev_mon_cmn_desc_pool_alloc(mut pdev: *mut dp_pdev, mut mac_id: i32) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev_id: u8 = 0 as u8;
    let mut mac_for_pdev: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        '__lbl_mon_status_dealloc: {
            '__lbl_link_desc_bank_free: {
                soc = (*(pdev)).soc;
                pdev_id = (*(pdev)).pdev_id;
                mac_for_pdev = ((dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), ((pdev_id) as u32))) as u32);
                status = dp_rx_pdev_mon_status_desc_pool_alloc(pdev, mac_for_pdev);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_rx_pdev_mon_status_desc_pool_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_cmn_desc_pool_alloc\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
                status = dp_mon_hw_link_desc_bank_alloc(soc, mac_for_pdev);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_mon_hw_link_desc_bank_alloc() failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_cmn_desc_pool_alloc\0".as_ptr()) as *const u8));
                    break '__lbl_mon_status_dealloc;
                }
                status = dp_rx_pdev_mon_dest_desc_pool_alloc(pdev, mac_for_pdev);
                if (!((((0 as u32)) == (status)))) {
                    break '__lbl_link_desc_bank_free;
                }
                return status;
            } // label: link_desc_bank_free
            dp_mon_hw_link_desc_bank_free(soc, mac_for_pdev);
        } // label: mon_status_dealloc
        dp_rx_pdev_mon_status_desc_pool_free(pdev, mac_for_pdev);
    } // label: fail
    return status;
    0 as u32
}

// source line 1673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_desc_pool_alloc(mut pdev: *mut dp_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mac_id: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((1 as i32)))) { break '__kf_loop_1; }
            status = dp_rx_pdev_mon_cmn_desc_pool_alloc(pdev, mac_id);
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((133 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: %d failed\0".as_ptr()) as *const u8), ((b"dp_rx_pdev_mon_desc_pool_alloc\0".as_ptr()) as *const u8), (*(pdev)).soc, mac_id);
                {
                    count = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                        if !(((count) < (mac_id))) { break '__kf_loop_2; }
                        dp_rx_pdev_mon_cmn_desc_pool_free(pdev, count);
                    }
                }
                return status;
            }
        }
    }
    return status;
}

// source line 1695
#[inline(always)]
unsafe extern "C" fn hal_rx_populate_buf_info(mut soc: *mut dp_soc, mut buf_info: *mut hal_rx_mon_dest_buf_info, mut rx_desc: *mut core::ffi::c_void) {
    hal_rx_priv_info_get_from_tlv((*(soc)).hal_soc, ((rx_desc) as *mut u8), ((buf_info) as *mut u8), (((1u64)) as u32));
}

// source line 1705
#[inline(always)]
unsafe extern "C" fn hal_rx_frag_msdu_get_l2_hdr_offset(mut soc: *mut dp_soc, mut buf_info: *mut hal_rx_mon_dest_buf_info, mut rx_desc: *mut core::ffi::c_void, mut is_first_frag: bool) -> u8 {
    if is_first_frag {
        return hal_rx_mon_dest_buf_info::__bf_get_l2_hdr_pad(((buf_info) as *const hal_rx_mon_dest_buf_info));
    } else {
        return (0 as u8);
    }
    0 as u8
}

// source line 1738
#[inline(always)]
unsafe extern "C" fn dp_rx_msdus_set_payload(mut soc: *mut dp_soc, mut msdu: *mut sk_buff, mut l2_hdr_offset: u8) {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_pkt_offset: u32 = 0 as u32;
    data = qdf_nbuf_data(msdu);
    rx_pkt_offset = ((dp_rx_mon_get_rx_pkt_tlv_size(soc)) as u32);
    qdf_nbuf_pull_head(msdu, ((((rx_pkt_offset).wrapping_add(((l2_hdr_offset) as u32)))) as u64));
}

// source line 1750
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_restitch_mpdu_from_msdus(mut soc: *mut dp_soc, mut mac_id: u32, mut head_msdu: *mut sk_buff, mut last_msdu: *mut sk_buff, mut rx_status: *mut cdp_mon_status) -> *mut sk_buff {
    let mut msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut mpdu_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut prev_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_orig: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head_frag_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut first_rx_msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wifi_hdr_len: u32 = 0 as u32;
    let mut sec_hdr_len: u32 = 0 as u32;
    let mut msdu_llc_len: u32 = 0 as u32;
    let mut mpdu_buf_len: u32 = 0 as u32;
    let mut decap_hdr_pull_bytes: u32 = 0 as u32;
    let mut frag_list_sum_len: u32 = 0 as u32;
    let mut dir: u32 = 0 as u32;
    let mut is_amsdu: u32 = 0 as u32;
    let mut is_first_frag: u32 = 0 as u32;
    let mut amsdu_pad: u32 = 0 as u32;
    let mut rx_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdr_desc: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut qos: *mut ieee80211_qoscntl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_qoscntl);
    let mut dp_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut buf_info: hal_rx_mon_dest_buf_info = core::mem::zeroed::<hal_rx_mon_dest_buf_info>();
    let mut l2_hdr_offset: u8 = 0 as u8;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut iv: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_mpdu_stitch_fail: {
        '__lbl_mpdu_stitch_done: {
            dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
            head_frag_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            mpdu_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            if core::hint::unlikely((!(!(dp_pdev).is_null()))) {
                __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, mac_id);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
            mon_pdev = (*(dp_pdev)).monitor_pdev;
            mon_mac = dp_get_mon_mac(dp_pdev, ((mac_id) as u8));
            if (!(!(head_msdu).is_null())) {
                break '__lbl_mpdu_stitch_fail;
            }
            msdu_orig = head_msdu;
            first_rx_msdu = qdf_nbuf_next(head_msdu);
            rx_desc = ((qdf_nbuf_data(first_rx_msdu)) as *mut core::ffi::c_void);
            qdf_mem_zero((((((&raw mut (buf_info))) as *mut hal_rx_mon_dest_buf_info)) as *mut core::ffi::c_void), (((1u64)) as u32));
            hal_rx_populate_buf_info(soc, (((&raw mut (buf_info))) as *mut hal_rx_mon_dest_buf_info), rx_desc);
            if (hal_rx_mon_dest_buf_info::__bf_get_mpdu_len_err((((&raw mut (buf_info))) as *const hal_rx_mon_dest_buf_info))) != 0 {
                {
                    if core::hint::likely(!(dp_pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(dp_pdev)).stats).dropped).mon_rx_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            }
            rx_desc = ((qdf_nbuf_data(last_msdu)) as *mut core::ffi::c_void);
            (*(rx_status)).cdp_rs_fcs_err = ((hal_rx_tlv_mpdu_fcs_err_get((*(soc)).hal_soc, rx_desc)) as u8);
            mon_rx_status::__bf_set_rs_fcs_err((((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status), (((*(rx_status)).cdp_rs_fcs_err) as u32));
            rx_desc = ((qdf_nbuf_data(first_rx_msdu)) as *mut core::ffi::c_void);
            if (hal_rx_mon_dest_buf_info::__bf_get_is_decap_raw((((&raw mut (buf_info))) as *const hal_rx_mon_dest_buf_info))) != 0 {
                mpdu_buf = head_msdu;
                frag_list_sum_len = (0 as u32);
                msdu = first_rx_msdu;
                is_first_frag = (((1 as i32)) as u32);
                '__kf_loop_1: while !(msdu).is_null() {
                    l2_hdr_offset = hal_rx_frag_msdu_get_l2_hdr_offset(soc, (((&raw mut (buf_info))) as *mut hal_rx_mon_dest_buf_info), rx_desc, ((0 as i32)) != 0);
                    dp_rx_msdus_set_payload(soc, msdu, l2_hdr_offset);
                    if ((((msdu) != (head_msdu))) && ((is_first_frag) != 0)) {
                        is_first_frag = (0 as u32);
                        head_frag_list = msdu;
                    }
                    if (!((is_first_frag) != 0)) {
                        { let __old = frag_list_sum_len; let __nv = __old.wrapping_add(((qdf_nbuf_len(msdu)) as u32)); frag_list_sum_len = __nv; __nv };
                    }
                    prev_buf = msdu;
                    msdu = qdf_nbuf_next(msdu);
                }
                qdf_nbuf_trim_tail(prev_buf, (((4 as i32)) as u64));
                if !(head_frag_list).is_null() {
                    if ((((frag_list_sum_len) as u64)) < ((10u64))) {
                        {
                            if core::hint::likely(!(dp_pdev).is_null()) {
                                { let __lp = ((&raw mut (((*(dp_pdev)).stats).dropped).mon_rx_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    }
                    { let __old = frag_list_sum_len; let __nv = __old.wrapping_sub((((4 as i32)) as u32)); frag_list_sum_len = __nv; __nv };
                    qdf_nbuf_append_ext_list(mpdu_buf, head_frag_list, ((frag_list_sum_len) as u64));
                    qdf_nbuf_set_next(mpdu_buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                }
                break '__lbl_mpdu_stitch_done;
            }
            rx_desc = ((qdf_nbuf_data(head_msdu)) as *mut core::ffi::c_void);
            hdr_desc = hal_rx_desc_get_80211_hdr((*(soc)).hal_soc, rx_desc);
            if (!(!(hdr_desc).is_null())) {
                break '__lbl_mpdu_stitch_fail;
            }
            __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: decap format not raw\0".as_ptr()) as *const u8), soc);
            wifi_hdr_len = (((24u64)) as u32);
            wh = ((hdr_desc) as *mut ieee80211_frame);
            dir = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) as u32);
            if ((dir) == ((((3 as i32)) as u32))) {
                { let __old = wifi_hdr_len; let __nv = __old.wrapping_add((((6 as i32)) as u32)); wifi_hdr_len = __nv; __nv };
            }
            is_amsdu = (0 as u32);
            if ((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 {
                qos = (((hdr_desc).wrapping_offset((wifi_hdr_len) as isize)) as *mut ieee80211_qoscntl);
                { let __old = wifi_hdr_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); wifi_hdr_len = __nv; __nv };
                is_amsdu = (((((((*((((&raw mut (*(qos)).i_qos)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) as u32);
            }
            if ((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0 {
                iv = (((wh) as *mut u8)).wrapping_offset((wifi_hdr_len) as isize);
                if ((((((*(iv).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0 {
                    sec_hdr_len = (((8 as i32)) as u32);
                } else {
                    sec_hdr_len = (((4 as i32)) as u32);
                }
            } else {
                sec_hdr_len = (0 as u32);
            }
            { let __old = wifi_hdr_len; let __nv = __old.wrapping_add(sec_hdr_len); wifi_hdr_len = __nv; __nv };
            msdu_llc_len = (((if (is_amsdu) != 0 { (22 as i32) } else { (8 as i32) })) as u32);
            mpdu_buf_len = ((wifi_hdr_len).wrapping_add(msdu_llc_len));
            decap_hdr_pull_bytes = (((14 as i32)) as u32);
            mpdu_buf = qdf_nbuf_alloc_fl((*(soc)).osdev, (((((((512 as i32)) as u32)).wrapping_add(mpdu_buf_len))) as u64), (512 as i32), (4 as i32), (0 as i32), ((b"dp_rx_mon_restitch_mpdu_from_msdus\0".as_ptr()) as *const u8), (((1928 as i32)) as u32));
            if (!(!(mpdu_buf).is_null())) {
                break '__lbl_mpdu_stitch_done;
            }
            prev_buf = mpdu_buf;
            dest = qdf_nbuf_put_tail(prev_buf, ((wifi_hdr_len) as u64));
            if (!(!(dest).is_null())) {
                break '__lbl_mpdu_stitch_fail;
            }
            qdf_mem_copy(((dest) as *mut core::ffi::c_void), ((hdr_desc) as *const core::ffi::c_void), wifi_hdr_len);
            { let __old = hdr_desc; let __nv = __old.wrapping_offset((wifi_hdr_len) as isize); hdr_desc = __nv; __nv };
            frag_list_sum_len = (0 as u32);
            msdu_orig = head_msdu;
            is_first_frag = (((1 as i32)) as u32);
            amsdu_pad = (0 as u32);
            '__kf_loop_2: while !(msdu_orig).is_null() {
                msdu = msdu_orig;
                if (is_first_frag) != 0 {
                    head_frag_list = msdu;
                } else {
                    rx_desc = ((qdf_nbuf_data(msdu_orig)) as *mut core::ffi::c_void);
                    hdr_desc = hal_rx_desc_get_80211_hdr((*(soc)).hal_soc, rx_desc);
                }
                if (is_first_frag) != 0 {
                    is_first_frag = (0 as u32);
                }
                dp_rx_mon_update_protocol_flow_tag(soc, dp_pdev, msdu_orig, rx_desc);
                dest = qdf_nbuf_put_tail(prev_buf, ((((msdu_llc_len).wrapping_add(amsdu_pad))) as u64));
                if (!(!(dest).is_null())) {
                    break '__lbl_mpdu_stitch_fail;
                }
                { let __old = dest; let __nv = __old.wrapping_offset((amsdu_pad) as isize); dest = __nv; __nv };
                qdf_mem_copy(((dest) as *mut core::ffi::c_void), ((hdr_desc) as *const core::ffi::c_void), msdu_llc_len);
                l2_hdr_offset = hal_rx_frag_msdu_get_l2_hdr_offset(soc, (((&raw mut (buf_info))) as *mut hal_rx_mon_dest_buf_info), rx_desc, ((1 as i32)) != 0);
                dp_rx_msdus_set_payload(soc, msdu, l2_hdr_offset);
                qdf_nbuf_pull_head(msdu, ((decap_hdr_pull_bytes) as u64));
                { let __old = frag_list_sum_len; let __nv = __old.wrapping_add(((((((((msdu_llc_len) as u64)).wrapping_add(qdf_nbuf_len(msdu)))).wrapping_add(((amsdu_pad) as u64)))) as u32)); frag_list_sum_len = __nv; __nv };
                amsdu_pad = ((((((((msdu_llc_len) as u64)).wrapping_add(qdf_nbuf_len(msdu)))) & ((((3 as i32)) as u64)))) as u32);
                amsdu_pad = (if (amsdu_pad) != 0 { (((((4 as i32)) as u32)).wrapping_sub(amsdu_pad)) } else { (0 as u32) });
                prev_buf = msdu;
                msdu_orig = qdf_nbuf_next(msdu_orig);
            }
            { let __old = frag_list_sum_len; let __nv = __old.wrapping_sub(msdu_llc_len); frag_list_sum_len = __nv; __nv };
            qdf_nbuf_append_ext_list(mpdu_buf, head_frag_list, ((frag_list_sum_len) as u64));
            __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: mpdu_buf %pK mpdu_buf->len %u\0".as_ptr()) as *const u8), soc, mpdu_buf, (*(mpdu_buf)).len);
        } // label: mpdu_stitch_done
        return mpdu_buf;
    } // label: mpdu_stitch_fail
    if ((!(mpdu_buf).is_null()) && ((!((hal_rx_mon_dest_buf_info::__bf_get_is_decap_raw((((&raw mut (buf_info))) as *const hal_rx_mon_dest_buf_info))) != 0)))) {
        qdf_trace_msg((((133 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: mpdu_stitch_fail mpdu_buf %pK\0".as_ptr()) as *const u8), ((b"dp_rx_mon_restitch_mpdu_from_msdus\0".as_ptr()) as *const u8), soc, mpdu_buf);
        qdf_nbuf_free(mpdu_buf);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 2539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_restitch_mpdu(mut soc: *mut dp_soc, mut mac_id: u32, mut head_msdu: *mut sk_buff, mut tail_msdu: *mut sk_buff, mut rs: *mut cdp_mon_status) -> *mut sk_buff {
    return dp_rx_mon_restitch_mpdu_from_msdus(soc, mac_id, head_msdu, tail_msdu, rs);
}

// source line 2608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_htt_dest_srng_setup(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut mac_id: i32, mut mac_for_pdev: i32) -> u32 {
    let mut status: u32 = (0 as u32);
    if (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable {
        status = ((htt_srng_setup((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (16 as i32))) as u32);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt srng setup message for Rxdma mon buf ring\0".as_ptr()) as *const u8), ((b"dp_mon_htt_dest_srng_setup\0".as_ptr()) as *const u8));
            return status;
        }
        status = ((htt_srng_setup((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (18 as i32))) as u32);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt srng setup message for Rxdma mon dst ring\0".as_ptr()) as *const u8), ((b"dp_mon_htt_dest_srng_setup\0".as_ptr()) as *const u8));
            return status;
        }
        status = ((htt_srng_setup((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (19 as i32))) as u32);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt srng message for Rxdma mon desc ring\0".as_ptr()) as *const u8), ((b"dp_mon_htt_dest_srng_setup\0".as_ptr()) as *const u8));
            return status;
        }
    }
    return status;
}

// source line 2652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_dest_rings_deinit(mut pdev: *mut dp_pdev, mut lmac_id: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable {
        dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (16 as i32), (0 as i32));
        dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (18 as i32), (0 as i32));
        dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (19 as i32), (0 as i32));
    }
}

// source line 2666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_dest_rings_free(mut pdev: *mut dp_pdev, mut lmac_id: i32) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable {
        dp_srng_free(soc, (((((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng));
        dp_srng_free(soc, (((((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng));
        dp_srng_free(soc, (((((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng));
    }
}

// source line 2677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_dest_rings_init(mut pdev: *mut dp_pdev, mut lmac_id: i32) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    '__lbl_fail1: {
        soc = (*(pdev)).soc;
        if (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable {
            if (dp_srng_init(soc, (((((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (16 as i32), (0 as i32), lmac_id)) != 0 {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_buf_ring \0".as_ptr()) as *const u8), ((b"dp_mon_dest_rings_init\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
            if (dp_srng_init(soc, (((((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (18 as i32), (0 as i32), lmac_id)) != 0 {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_dst_ring\0".as_ptr()) as *const u8), ((b"dp_mon_dest_rings_init\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
            if (dp_srng_init(soc, (((((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (19 as i32), (0 as i32), lmac_id)) != 0 {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_desc_ring\0".as_ptr()) as *const u8), ((b"dp_mon_dest_rings_init\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
        }
        return (0 as u32);
    } // label: fail1
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 2706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_dest_rings_alloc(mut pdev: *mut dp_pdev, mut lmac_id: i32) -> u32 {
    let mut entries: i32 = 0 as i32;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_pdev_ctxt);
    '__lbl_fail1: {
        soc = (*(pdev)).soc;
        pdev_cfg_ctx = (*(pdev)).wlan_cfg_ctx;
        if (*((*(soc)).wlan_cfg_ctx)).rxdma1_enable {
            entries = wlan_cfg_get_dma_mon_buf_ring_size(pdev_cfg_ctx);
            if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (16 as i32), ((entries) as u32), ((0 as i32)) != 0)) != 0 {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_buf_ring \0".as_ptr()) as *const u8), ((b"dp_mon_dest_rings_alloc\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
            entries = wlan_cfg_get_dma_rx_mon_dest_ring_size(pdev_cfg_ctx);
            if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (18 as i32), ((entries) as u32), ((0 as i32)) != 0)) != 0 {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_dst_ring\0".as_ptr()) as *const u8), ((b"dp_mon_dest_rings_alloc\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
            entries = wlan_cfg_get_dma_mon_desc_ring_size(pdev_cfg_ctx);
            if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (19 as i32), ((entries) as u32), ((0 as i32)) != 0)) != 0 {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: SRNG setup failed forrxdma_mon_desc_ring\0".as_ptr()) as *const u8), ((b"dp_mon_dest_rings_alloc\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
        }
        return (0 as u32);
    } // label: fail1
    return (((2 as i32)) as u32);
    0 as u32
}

