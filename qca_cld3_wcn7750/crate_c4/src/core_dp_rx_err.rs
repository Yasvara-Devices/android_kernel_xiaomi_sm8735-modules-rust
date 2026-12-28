// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_err
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_err.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_rx_link_desc_return_by_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_rx_link_desc_return_by_addr ; .previous");

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_link_desc_refill_duplicate_check(mut soc: *mut dp_soc, mut buf_info: *mut hal_buf_info, mut ring_buf_info: *mut hal_buff_addrinfo) {
    let mut current_link_desc_buf_info: hal_buf_info = { let mut __init: hal_buf_info = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
    hal_rx_buffer_addr_info_get_paddr(((ring_buf_info) as *mut core::ffi::c_void), (((&raw mut (current_link_desc_buf_info))) as *mut hal_buf_info));
    hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((ring_buf_info) as *mut u32), (((&raw mut (current_link_desc_buf_info))) as *mut hal_buf_info));
    if core::hint::unlikely((((current_link_desc_buf_info).paddr) == ((*(buf_info)).paddr))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: duplicate link desc addr: %llu, cookie: 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_link_desc_refill_duplicate_check\0".as_ptr()) as *const u8), (current_link_desc_buf_info).paddr, (current_link_desc_buf_info).sw_cookie);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).dup_refill_link_desc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    (*(buf_info)) = current_link_desc_buf_info;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_link_desc_return_by_addr(mut soc: *mut dp_soc, mut link_desc_addr: *mut hal_buff_addrinfo, mut bm_action: u8) -> u32 {
    let mut wbm_desc_rel_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut wbm_rel_srng: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut status: u32 = 0 as u32;
    let mut src_srng_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut srng: *mut hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_srng);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_done: {
        wbm_desc_rel_ring = (((&raw mut (*(soc)).wbm_desc_rel_ring)) as *mut dp_srng);
        wbm_rel_srng = (*(wbm_desc_rel_ring)).hal_srng;
        hal_soc = (*(soc)).hal_soc;
        status = (((16 as i32)) as u32);
        if (!(!(wbm_rel_srng).is_null())) {
            qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: WBM RELEASE RING not initialized\0".as_ptr()) as *const u8), ((b"dp_rx_link_desc_return_by_addr\0".as_ptr()) as *const u8), soc);
            return status;
        }
        dp_rx_link_desc_refill_duplicate_check(soc, (((&raw mut ((*(soc)).last_op_info).wbm_rel_link_desc)) as *mut hal_buf_info), link_desc_addr);
        if core::hint::unlikely((hal_srng_access_start(hal_soc, wbm_rel_srng)) != 0) {
            qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: HAL RING Access For WBM Release SRNG Failed - %pK\0".as_ptr()) as *const u8), ((b"dp_rx_link_desc_return_by_addr\0".as_ptr()) as *const u8), soc, wbm_rel_srng);
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_ring_access_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__lbl_done;
        }
        src_srng_desc = hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), wbm_rel_srng);
        if core::hint::likely(!(src_srng_desc).is_null()) {
            hal_rx_msdu_link_desc_set(hal_soc, src_srng_desc, link_desc_addr, bm_action);
            status = (0 as u32);
        } else {
            srng = ((wbm_rel_srng) as *mut hal_srng);
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_ring_access_full_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: WBM Release Ring (Id %d) Full(Fail CNT %u)\0".as_ptr()) as *const u8), ((b"dp_rx_link_desc_return_by_addr\0".as_ptr()) as *const u8), (((*(srng)).ring_id) as i32), ((((*(soc)).stats).rx).err).hal_ring_access_full_fail);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HP 0x%x Reap HP 0x%x TP 0x%x Cached TP 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_link_desc_return_by_addr\0".as_ptr()) as *const u8), (*((((*(srng)).u).src_ring).hp_addr)), (((*(srng)).u).src_ring).reap_hp, (*((((*(srng)).u).src_ring).tp_addr)), (((*(srng)).u).src_ring).cached_tp);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            {
                {
                }
            }
        }
    } // label: done
    hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), wbm_rel_srng);
    return status;
    0 as u32
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_link_desc_return(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut bm_action: u8) -> u32 {
    let mut buf_addr_info: *mut core::ffi::c_void = ((((ring_desc) as *mut hal_link_desc)) as *mut core::ffi::c_void);
    return dp_rx_link_desc_return_by_addr(soc, ((buf_addr_info) as *mut hal_buff_addrinfo), bm_action);
}

// source line 280
unsafe extern "C" fn dp_rx_msdus_drop(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut mac_id: *mut u8, mut pn_err: bool) -> u32 {
    let mut rx_bufs_used: u32 = 0 as u32;
    let mut link_desc_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buf_info: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut i: i32 = 0 as i32;
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tid: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut buf_addr_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cur_link_desc_addr_info: buffer_addr_info = core::mem::zeroed::<buffer_addr_info>();
    let mut next_link_desc_addr_info: buffer_addr_info = core::mem::zeroed::<buffer_addr_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_bufs_used = (0 as u32);
                buf_addr_info = ((ring_desc) as *mut core::ffi::c_void);
                cur_link_desc_addr_info = { let mut __init: buffer_addr_info = core::mem::zeroed();
buffer_addr_info::__bf_set_buffer_addr_31_0(&raw mut __init, (0 as u32));
__init };
                next_link_desc_addr_info = { let mut __init: buffer_addr_info = core::mem::zeroed();
buffer_addr_info::__bf_set_buffer_addr_31_0(&raw mut __init, (0 as u32));
__init };
                hal_rx_reo_buf_paddr_get((*(soc)).hal_soc, ring_desc, (((&raw mut (buf_info))) as *mut hal_buf_info));
                hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((ring_desc) as *mut u32), (((&raw mut (buf_info))) as *mut hal_buf_info));
                link_desc_va = dp_rx_cookie_2_link_desc_va(soc, (((&raw mut (buf_info))) as *mut hal_buf_info));
                if (!(!(link_desc_va).is_null())) {
                    __qdf_trace_noop((((130 as i32)) as u32), ((b"link desc va is null, soc %pk\0".as_ptr()) as *const u8), soc);
                    return rx_bufs_used;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: more_msdu_link_desc
            1 => {
                hal_rx_msdu_list_get((*(soc)).hal_soc, link_desc_va, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (*(mpdu_desc_info)).msdu_count)) as *mut u16));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(mpdu_desc_info)).msdu_count) as i32)))) { break '__kf_loop_1; }
                        rx_desc = ((((*(soc)).arch_ops).dp_rx_desc_cookie_2_va).unwrap_unchecked())(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                        {
                            if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_msdus_drop\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (321 as i32)) };
                                dump_stack();
                                {
                                    {
                                    }
                                }
                            }
                        }
                        (*(mac_id)) = (*(rx_desc)).pool_id;
                        pdev = dp_get_pdev_for_lmac_id(soc, (((*(rx_desc)).pool_id) as u32));
                        if (!(!(pdev).is_null())) {
                            __qdf_trace_noop((((130 as i32)) as u32), ((b"%pK: pdev is null for pool_id = %d\0".as_ptr()) as *const u8), soc, (((*(rx_desc)).pool_id) as i32));
                            return rx_bufs_used;
                        }
                        if (!(dp_rx_desc_check_magic(rx_desc))) {
                            qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid rx_desc cookie=%d\0".as_ptr()) as *const u8), ((b"dp_rx_msdus_drop\0".as_ptr()) as *const u8), soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                            return rx_bufs_used;
                        }
                        rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
                        dp_rx_buf_smmu_mapping_lock(soc);
                        dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, (*(rx_desc)).nbuf);
                        dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                        dp_rx_buf_smmu_mapping_unlock(soc);
                        (*(rx_desc)).rx_buf_start = qdf_nbuf_data((*(rx_desc)).nbuf);
                        { let __old = rx_bufs_used; let __nv = (__old).wrapping_add(1); rx_bufs_used = __nv; __old };
                        if pn_err {
                            tid = hal_rx_mpdu_start_tid_get((*(soc)).hal_soc, (*(rx_desc)).rx_buf_start);
                            qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Packet with PN error for tid :%d\0".as_ptr()) as *const u8), ((b"dp_rx_msdus_drop\0".as_ptr()) as *const u8), soc, tid);
                            rx_tlv_hdr = qdf_nbuf_data((*(rx_desc)).nbuf);
                            if (hal_rx_encryption_info_valid((*(soc)).hal_soc, rx_tlv_hdr)) != 0 {
                                hal_rx_print_pn((*(soc)).hal_soc, rx_tlv_hdr);
                            }
                        }
                        dp_rx_err_send_pktlog(soc, pdev, mpdu_desc_info, (*(rx_desc)).nbuf, (((4 as i32)) as u32), ((1 as i32)) != 0);
                        dp_rx_buffer_pool_nbuf_free(soc, (*(rx_desc)).nbuf, (*(mac_id)));
                        __dp_rx_add_to_free_desc_list((((&raw mut (*(pdev)).free_list_head)) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (*(pdev)).free_list_tail)) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_msdus_drop\0".as_ptr()) as *const u8));
                    }
                }
                hal_rx_get_next_msdu_link_desc_buf_addr_info(link_desc_va, (((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info));
                if hal_rx_is_buf_addr_info_valid((((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info)) {
                    hal_rx_clear_next_msdu_link_desc_buf_addr_info(link_desc_va);
                    dp_rx_link_desc_return_by_addr(soc, ((buf_addr_info) as *mut hal_buff_addrinfo), (0 as u8));
                    hal_rx_buffer_addr_info_get_paddr((((((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info)) as *mut core::ffi::c_void), (((&raw mut (buf_info))) as *mut hal_buf_info));
                    hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, (((((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info)) as *mut u32), (((&raw mut (buf_info))) as *mut hal_buf_info));
                    cur_link_desc_addr_info = next_link_desc_addr_info;
                    buf_addr_info = (((((&raw mut (cur_link_desc_addr_info))) as *mut buffer_addr_info)) as *mut core::ffi::c_void);
                    link_desc_va = dp_rx_cookie_2_link_desc_va(soc, (((&raw mut (buf_info))) as *mut hal_buf_info));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                dp_rx_link_desc_return_by_addr(soc, ((buf_addr_info) as *mut hal_buff_addrinfo), (0 as u8));
                return rx_bufs_used;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 426
unsafe extern "C" fn dp_rx_pn_error_handle(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut mac_id: *mut u8) -> u32 {
    let mut peer_id: u16 = 0 as u16;
    let mut rx_bufs_used: u32 = (0 as u32);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut peer_pn_policy: bool = ((0 as i32)) != 0;
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    peer_id = dp_rx_peer_metadata_peer_id_get(soc, (*(mpdu_desc_info)).peer_meta_data);
    txrx_peer = dp_tgt_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
    if core::hint::likely(!(txrx_peer).is_null()) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: discard rx due to PN error for peer  %pK\0".as_ptr()) as *const u8), ((b"dp_rx_pn_error_handle\0".as_ptr()) as *const u8), txrx_peer);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
    }
    qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Packet received with PN error\0".as_ptr()) as *const u8), ((b"dp_rx_pn_error_handle\0".as_ptr()) as *const u8), soc);
    if (!(peer_pn_policy)) {
        rx_bufs_used = dp_rx_msdus_drop(soc, ring_desc, mpdu_desc_info, mac_id, ((1 as i32)) != 0);
    }
    return rx_bufs_used;
}

// source line 512
unsafe extern "C" fn dp_rx_deliver_oor_frame(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut frame_mask: u32, mut rx_tlv_hdr: *mut u8) -> bool {
    return dp_rx_deliver_special_frame(soc, txrx_peer, nbuf, frame_mask, rx_tlv_hdr);
}

// source line 536
unsafe extern "C" fn dp_rx_oor_handle(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut peer_id: u16, mut rx_tlv_hdr: *mut u8) {
    let mut frame_mask: u32 = 0 as u32;
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_free_nbuf: {
        frame_mask = wlan_cfg_get_special_frame_cfg((*(soc)).wlan_cfg_ctx);
        txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
        txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        txrx_peer = dp_tgt_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
        if (!(!(txrx_peer).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer not found\0".as_ptr()) as *const u8), ((b"dp_rx_oor_handle\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_free_nbuf;
        }
        if dp_rx_deliver_oor_frame(soc, txrx_peer, nbuf, frame_mask, rx_tlv_hdr) {
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_err_oor_to_stack)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
            return;
        }
    } // label: free_nbuf
    if !(txrx_peer).is_null() {
        dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
    }
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_err_oor_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    dp_rx_nbuf_free(nbuf);
}

// source line 581
#[inline(always)]
unsafe extern "C" fn dp_rx_err_nbuf_pn_check(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut nbuf: *mut sk_buff) -> u32 {
    let mut prev_pn: u64 = 0 as u64;
    let mut curr_pn: [u64; 2] = core::mem::zeroed::<[u64; 2]>();
    if (!((hal_rx_encryption_info_valid((*(soc)).hal_soc, qdf_nbuf_data(nbuf))) != 0)) {
        return (0 as u32);
    }
    hal_rx_reo_prev_pn_get((*(soc)).hal_soc, ring_desc, (((&raw mut (prev_pn))) as *mut u64));
    hal_rx_tlv_get_pn_num((*(soc)).hal_soc, qdf_nbuf_data(nbuf), (((&raw mut (curr_pn))) as *mut u64));
    if (((*((((&raw mut (curr_pn))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) > (prev_pn)) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 600
unsafe extern "C" fn dp_rx_err_handle_bar(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut nbuf: *mut sk_buff) {
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: BAR update to H.W is skipped\0".as_ptr()) as *const u8), ((b"dp_rx_err_handle_bar\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).bar_handle_fail_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 672
unsafe extern "C" fn _dp_rx_bar_frame_handle(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut tid: u32, mut err_status: u8, mut error_code: u32) {
    let mut peer_id: u16 = 0 as u16;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    peer_id = dp_rx_peer_metadata_peer_id_get(soc, (*(mpdu_desc_info)).peer_meta_data);
    peer = dp_peer_get_tgt_peer_by_id(soc, peer_id, (((4 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: BAR frame:  peer_id = %d tid = %u SSN = %d error status = %d\0".as_ptr()) as *const u8), ((b"_dp_rx_bar_frame_handle\0".as_ptr()) as *const u8), (((*(peer)).peer_id) as i32), tid, (((*(mpdu_desc_info)).mpdu_seq) as i32), ((err_status) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    if ((((err_status) as i32)) == ((0 as i32))) {
        match ((error_code) as i128) {
            6 | 8 => '__kf_sw_1: {
                dp_rx_err_handle_bar(soc, peer, nbuf);
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((error_code) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut (((*(soc)).stats).rx).bar_frame)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            },
        }
    }
    dp_peer_unref_delete(peer, (((4 as i32)) as u32));
}

// source line 728
unsafe extern "C" fn dp_rx_bar_frame_handle(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut err_status: u8, mut err_code: u32) {
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tid: u32 = 0 as u32;
    nbuf = (*(rx_desc)).nbuf;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
    dp_rx_buf_smmu_mapping_lock(soc);
    dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, nbuf);
    dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
    dp_rx_buf_smmu_mapping_unlock(soc);
    rx_tlv_hdr = qdf_nbuf_data(nbuf);
    tid = hal_rx_mpdu_start_tid_get((*(soc)).hal_soc, rx_tlv_hdr);
    pdev = dp_get_pdev_for_lmac_id(soc, (((*(rx_desc)).pool_id) as u32));
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((130 as i32)) as u32), ((b"%pK: pdev is null for pool_id = %d\0".as_ptr()) as *const u8), soc, (((*(rx_desc)).pool_id) as i32));
        return;
    }
    _dp_rx_bar_frame_handle(soc, nbuf, mpdu_desc_info, tid, err_status, err_code);
    dp_rx_err_send_pktlog(soc, pdev, mpdu_desc_info, nbuf, (((4 as i32)) as u32), ((1 as i32)) != 0);
    dp_rx_link_desc_return(soc, ring_desc, (0 as u8));
    dp_rx_buffer_pool_nbuf_free(soc, (*(rx_desc)).nbuf, (*(rx_desc)).pool_id);
    __dp_rx_add_to_free_desc_list((((&raw mut (*(pdev)).free_list_head)) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (*(pdev)).free_list_tail)) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_bar_frame_handle\0".as_ptr()) as *const u8));
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_2k_jump_handle(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut peer_id: u16, mut tid: u8) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_tid: *mut dp_rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut frame_mask: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    '__lbl_free_nbuf: {
        '__lbl_nbuf_deliver: {
            peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            rx_tid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid);
            frame_mask = (((1 as i32)) as u32);
            peer = dp_peer_get_ref_by_id(soc, peer_id, (((4 as i32)) as u32));
            if (!(!(peer).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: peer not found\0".as_ptr()) as *const u8), ((b"dp_2k_jump_handle\0".as_ptr()) as *const u8), soc);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                break '__lbl_free_nbuf;
            }
            txrx_peer = dp_get_txrx_peer(peer);
            if (!(!(txrx_peer).is_null())) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: txrx_peer not found\0".as_ptr()) as *const u8), ((b"dp_2k_jump_handle\0".as_ptr()) as *const u8), soc);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                break '__lbl_free_nbuf;
            }
            if ((((tid) as i32)) >= ((17 as i32))) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: invalid tid\0".as_ptr()) as *const u8), ((b"dp_2k_jump_handle\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                break '__lbl_nbuf_deliver;
            }
            rx_tid = (((((*(peer)).rx_tid).wrapping_offset((tid) as isize))) as *mut dp_rx_tid);
            qdf_spin_lock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock), ((b"dp_2k_jump_handle\0".as_ptr()) as *const u8));
            if (((*(rx_tid)).ba_status) != ((1 as i32))) {
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                break '__lbl_nbuf_deliver;
            }
            if (!(((*(rx_tid)).delba_tx_status) != 0)) {
                { let __lp = ((&raw mut (*(rx_tid)).delba_tx_retry)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(rx_tid)).delba_tx_status = (((1 as i32)) as u8);
                (*(rx_tid)).delba_rcode = (((38 as i32)) as u8);
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
                if ((*(((*(soc)).cdp_soc).ol_ops)).send_delba).is_some() {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rx_2k_jump_delba_sent)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    (((*(((*(soc)).cdp_soc).ol_ops)).send_delba).unwrap_unchecked())((*((*((*((*(peer)).vdev)).pdev)).soc)).ctrl_psoc, (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), tid, (*(rx_tid)).delba_rcode, (((1 as i32)) as u8));
                }
            } else {
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).tid_lock)) as *mut qdf_spinlock));
            }
        } // label: nbuf_deliver
        if dp_rx_deliver_special_frame(soc, txrx_peer, nbuf, frame_mask, rx_tlv_hdr) {
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rx_2k_jump_to_stack)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_peer_unref_delete(peer, (((4 as i32)) as u32));
            return;
        }
    } // label: free_nbuf
    if !(peer).is_null() {
        dp_peer_unref_delete(peer, (((4 as i32)) as u32));
    }
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rx_2k_jump_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    dp_rx_nbuf_free(nbuf);
}

// source line 847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_null_q_handle_invalid_peer_id_exception(mut soc: *mut dp_soc, mut pool_id: u8, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff) -> bool {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_pkt_hdr: *mut u8 = hal_rx_pkt_hdr_get((*(soc)).hal_soc, rx_tlv_hdr);
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, ((pool_id) as u32));
    let mut wh: *mut ieee80211_frame = ((rx_pkt_hdr) as *mut ieee80211_frame);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((130 as i32)) as u32), ((b"%pK: pdev is null for pool_id = %d\0".as_ptr()) as *const u8), soc, ((pool_id) as i32));
        return ((0 as i32)) != 0;
    }
    if !(wh).is_null() {
        peer = dp_peer_find_hash_find(soc, (((&raw mut (*(wh)).i_addr2)) as *mut u8), (0 as i32), (((255 as i32)) as u8), (((4 as i32)) as u32));
    }
    if !(peer).is_null() {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"MPDU sw_peer_id & ast_idx is corrupted\0".as_ptr()) as *const u8));
        hal_rx_dump_pkt_tlvs((*(soc)).hal_soc, rx_tlv_hdr, (((8 as i32)) as u8));
        {
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer_id).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_peer_id).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                }
            }
        }
        dp_rx_nbuf_free(nbuf);
        dp_peer_unref_delete(peer, (((4 as i32)) as u32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_check_pkt_len(mut soc: *mut dp_soc, mut pkt_len: u32) -> bool {
    let mut buf_size: u16 = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
    if core::hint::unlikely(((pkt_len) > (((buf_size) as u32)))) {
        {
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_pkt_len).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut (((((*(soc)).stats).rx).err).rx_invalid_pkt_len).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((pkt_len) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_deliver_to_osif_stack(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut txrx_peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut tail: *mut sk_buff, mut is_eapol: bool) {
    dp_rx_deliver_to_stack(soc, vdev, txrx_peer, nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
}

// source line 938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_err_match_dhost(mut eh: *mut qdf_ether_header_t, mut vdev: *mut dp_vdev, mut is_ml: bool) -> i32 {
    if is_ml {
        return ((((((qdf_mem_cmp((((((&raw mut (*(eh)).ether_dhost)) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut ((*(vdev)).mld_mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))) || (((qdf_mem_cmp((((((&raw mut (*(eh)).ether_dhost)) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))))) as i32);
    } else {
        return ((((qdf_mem_cmp((((((&raw mut (*(eh)).ether_dhost)) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))) as i32);
    }
    0 as i32
}

// source line 964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_err_drop_3addr_mcast(mut vdev: *mut dp_vdev, mut rx_tlv_hdr: *mut u8) -> bool {
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    if (!((*(vdev)).drop_3addr_mcast)) {
        return ((0 as i32)) != 0;
    }
    if (((*(vdev)).opmode) != ((((3 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if (hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 991
#[inline(always)]
unsafe extern "C" fn dp_rx_err_is_pn_check_needed(mut soc: *mut dp_soc, mut error: u8, mut error_code: u32) -> bool {
    return (((((dp_soc_features::__bf_get_pn_in_reo_dest((((&raw mut (*(soc)).features)) as *const dp_soc_features))) as i32)) != 0) && (((((((error) as i32)) == ((0 as i32)))) && ((((((((hal_rx_reo_is_2k_jump(error_code)) as i32)) != 0) || ((((hal_rx_reo_is_oor_error(error_code)) as i32)) != 0))) || ((((hal_rx_reo_is_bar_oor_2k_jump(error_code)) as i32)) != 0))))));
}

// source line 1003
#[inline(always)]
unsafe extern "C" fn dp_rx_err_populate_mpdu_desc_info(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut first_msdu_in_mpdu_processed: bool) {
    if first_msdu_in_mpdu_processed {
    } else {
        hal_rx_tlv_populate_mpdu_desc_info((*(soc)).hal_soc, qdf_nbuf_data(nbuf), ((mpdu_desc_info) as *mut core::ffi::c_void));
    }
}

// source line 1046
unsafe extern "C" fn dp_rx_reo_err_entry_process(mut soc: *mut dp_soc, mut ring_desc: *mut core::ffi::c_void, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut link_desc_va: *mut core::ffi::c_void, mut err_code: u32) -> u32 {
    let mut rx_bufs_used: u32 = 0 as u32;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut i: i32 = 0 as i32;
    let mut rx_tlv_hdr_first: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_tlv_hdr_last: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tid: u32 = 0 as u32;
    let mut peer_id: u16 = 0 as u16;
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_info: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut num_msdus: u16 = 0 as u16;
    let mut cur_link_desc_addr_info: buffer_addr_info = core::mem::zeroed::<buffer_addr_info>();
    let mut next_link_desc_addr_info: buffer_addr_info = core::mem::zeroed::<buffer_addr_info>();
    let mut buf_addr_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut head_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tail_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_processed: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut ret: bool = false;
    let mut is_pn_check_needed: bool = false;
    let mut rx_desc_pool_id: u8 = 0 as u8;
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hal_ring_hdl: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut first_msdu_in_mpdu_processed: bool = false;
    let mut msdu_dropped: bool = false;
    let mut link_id: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_bufs_used = (0 as u32);
                tid = (((17 as i32)) as u32);
                cur_link_desc_addr_info = { let mut __init: buffer_addr_info = core::mem::zeroed();
buffer_addr_info::__bf_set_buffer_addr_31_0(&raw mut __init, (0 as u32));
__init };
                next_link_desc_addr_info = { let mut __init: buffer_addr_info = core::mem::zeroed();
buffer_addr_info::__bf_set_buffer_addr_31_0(&raw mut __init, (0 as u32));
__init };
                buf_addr_info = ring_desc;
                head_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                tail_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                msdu_processed = (0 as u16);
                txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
                txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                hal_ring_hdl = ((*(soc)).reo_exception_ring).hal_srng;
                first_msdu_in_mpdu_processed = ((0 as i32)) != 0;
                msdu_dropped = ((0 as i32)) != 0;
                link_id = (0 as u8);
                peer_id = dp_rx_peer_metadata_peer_id_get(soc, (*(mpdu_desc_info)).peer_meta_data);
                is_pn_check_needed = dp_rx_err_is_pn_check_needed(soc, (0 as u8), err_code);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: more_msdu_link_desc
            1 => {
                hal_rx_msdu_list_get((*(soc)).hal_soc, link_desc_va, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (num_msdus))) as *mut u16));
                i = (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            2 => {
                if (!(((i) < (((num_msdus) as i32))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                rx_desc = ((((*(soc)).arch_ops).dp_rx_desc_cookie_2_va).unwrap_unchecked())(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                if __dp_assert_always_internal(!(rx_desc).is_null()) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                nbuf = (*(rx_desc)).nbuf;
                if ((core::hint::unlikely((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0)))) || (core::hint::unlikely((!(!(nbuf).is_null()))))) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_reo_dest_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reaping rx_desc not in use!\0".as_ptr()) as *const u8), ((b"dp_rx_reo_err_entry_process\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    dp_rx_dump_info_and_assert(soc, hal_ring_hdl, ((ring_desc) as *mut hal_ring_desc), rx_desc);
                    msdu_dropped = ((1 as i32)) != 0;
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                ret = dp_rx_desc_paddr_sanity_check(rx_desc, (*((((&raw mut (msdu_list).paddr)) as *mut u64)).wrapping_offset((i) as isize)));
                if (!(ret)) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).nbuf_sanity_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    dp_rx_desc::__bf_set_in_err_state(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                    msdu_dropped = ((1 as i32)) != 0;
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rx_desc_pool_id = (*(rx_desc)).pool_id;
                pdev = dp_get_pdev_for_lmac_id(soc, ((rx_desc_pool_id) as u32));
                rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((rx_desc_pool_id) as isize))) as *mut rx_desc_pool);
                dp_rx_buf_smmu_mapping_lock(soc);
                dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, nbuf);
                dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                dp_rx_buf_smmu_mapping_unlock(soc);
                (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = ((*((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))).msdu_len;
                { let __old = rx_bufs_used; let __nv = (__old).wrapping_add(1); rx_bufs_used = __nv; __old };
                __dp_rx_add_to_free_desc_list((((&raw mut (*(pdev)).free_list_head)) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (*(pdev)).free_list_tail)) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_reo_err_entry_process\0".as_ptr()) as *const u8));
                {
                    if (!(!(head_nbuf).is_null())) {
                        head_nbuf = nbuf;
                        __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(head_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                    } else {
                        qdf_nbuf_set_next(tail_nbuf, nbuf);
                        { let __bp = (((&raw mut ((*((((((&raw mut (*(head_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
                    }
                    tail_nbuf = nbuf;
                    qdf_nbuf_set_next(tail_nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                }
                if core::hint::unlikely((((((*((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))).msdu_flags) & ((((4 as i32)) as u32)))) != 0) {
                    qdf_nbuf_set_rx_chfrag_cont(nbuf, (((1 as i32)) as u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if dp_rx_buffer_pool_refill(soc, head_nbuf, rx_desc_pool_id) {
                    msdu_dropped = ((1 as i32)) != 0;
                    head_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if is_pn_check_needed {
                    if (((((*((((&raw mut (msdu_list).msdu_info)) as *mut hal_rx_msdu_desc_info)).wrapping_offset((i) as isize))).msdu_flags) & ((((1 as i32)) as u32)))) != 0 {
                        dp_rx_err_populate_mpdu_desc_info(soc, nbuf, mpdu_desc_info, first_msdu_in_mpdu_processed);
                        first_msdu_in_mpdu_processed = ((1 as i32)) != 0;
                    } else {
                        if (!(first_msdu_in_mpdu_processed)) {
                            if (!(msdu_dropped)) {
                                {
                                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_reo_err_entry_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (1177 as i32)) };
                                    dump_stack();
                                    {
                                        {
                                        }
                                    }
                                }
                            }
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                    }
                    status = dp_rx_err_nbuf_pn_check(soc, ((ring_desc) as *mut hal_ring_desc), nbuf);
                    if (((0 as u32)) != (status)) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).pn_in_dest_check_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    peer_id = dp_rx_peer_metadata_peer_id_get(soc, (*(mpdu_desc_info)).peer_meta_data);
                    if ((*(mpdu_desc_info)).bar_frame) != 0 {
                        _dp_rx_bar_frame_handle(soc, nbuf, mpdu_desc_info, tid, (0 as u8), err_code);
                    }
                }
                rx_tlv_hdr_first = qdf_nbuf_data(head_nbuf);
                rx_tlv_hdr_last = qdf_nbuf_data(tail_nbuf);
                if core::hint::unlikely(((head_nbuf) != (tail_nbuf))) {
                    (((((((*((((((&raw mut (*(head_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = (((((((*((((((&raw mut (*(tail_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len;
                    nbuf = dp_rx_sg_create(soc, head_nbuf, ((0 as i32)) != 0);
                    qdf_nbuf_set_is_frag(nbuf, (((1 as i32)) as u8));
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_err_oor_sg_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
                head_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                txrx_peer = dp_tgt_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
                if (!(!(txrx_peer).is_null())) {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: txrx_peer is null peer_id %u\0".as_ptr()) as *const u8), ((b"dp_rx_reo_err_entry_process\0".as_ptr()) as *const u8), ((peer_id) as i32));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                }
                dp_rx_nbuf_set_link_id_from_tlv(soc, qdf_nbuf_data(nbuf), nbuf);
                if ((((((!(pdev).is_null()) && ((((dp_pdev::__bf_get_link_peer_stats(((pdev) as *const dp_pdev))) as i32)) != 0))) && (!(txrx_peer).is_null()))) && ((((dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0)) {
                    link_id = dp_rx_get_stats_arr_idx_from_link_id(nbuf, txrx_peer);
                }
                if !(txrx_peer).is_null() {
                    dp_rx_set_nbuf_band(nbuf, txrx_peer, link_id);
                }
                match ((err_code) as i128) {
                    5 | 12 | 6 => '__kf_sw_1: {
                        if (hal_rx_msdu_end_first_msdu_get((*(soc)).hal_soc, rx_tlv_hdr_last)) != 0 {
                            tid = hal_rx_mpdu_start_tid_get((*(soc)).hal_soc, rx_tlv_hdr_first);
                        }
                        dp_2k_jump_handle(soc, nbuf, rx_tlv_hdr_last, peer_id, ((tid) as u8));
                        break '__kf_sw_1;
                    },
                    7 | 8 => '__kf_sw_1: {
                        dp_rx_oor_handle(soc, nbuf, peer_id, rx_tlv_hdr_last);
                        break '__kf_sw_1;
                    },
                    0 => '__kf_sw_1: {
                        ((((*(soc)).arch_ops).dp_rx_null_q_desc_handle).unwrap_unchecked())(soc, nbuf, rx_tlv_hdr_last, rx_desc_pool_id, txrx_peer, ((1 as i32)) != 0, link_id);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-support error code %d\0".as_ptr()) as *const u8), ((b"dp_rx_reo_err_entry_process\0".as_ptr()) as *const u8), err_code);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                        dp_rx_nbuf_free(nbuf);
                    },
                }
                if !(txrx_peer).is_null() {
                    dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: process_next_msdu
            3 => {
                nbuf = head_nbuf;
                '__kf_loop_2: while !(nbuf).is_null() {
                    next_nbuf = qdf_nbuf_next(nbuf);
                    dp_rx_nbuf_free(nbuf);
                    nbuf = next_nbuf;
                }
                { let __old = msdu_processed; let __nv = (__old).wrapping_add(1); msdu_processed = __nv; __old };
                head_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                tail_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            4 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            5 => {
                hal_rx_get_next_msdu_link_desc_buf_addr_info(link_desc_va, (((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info));
                if hal_rx_is_buf_addr_info_valid((((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info)) {
                    hal_rx_clear_next_msdu_link_desc_buf_addr_info(link_desc_va);
                    dp_rx_link_desc_return_by_addr(soc, ((buf_addr_info) as *mut hal_buff_addrinfo), (0 as u8));
                    hal_rx_buffer_addr_info_get_paddr((((((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info)) as *mut core::ffi::c_void), (((&raw mut (buf_info))) as *mut hal_buf_info));
                    hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, (((((&raw mut (next_link_desc_addr_info))) as *mut buffer_addr_info)) as *mut u32), (((&raw mut (buf_info))) as *mut hal_buf_info));
                    link_desc_va = dp_rx_cookie_2_link_desc_va(soc, (((&raw mut (buf_info))) as *mut hal_buf_info));
                    cur_link_desc_addr_info = next_link_desc_addr_info;
                    buf_addr_info = (((((&raw mut (cur_link_desc_addr_info))) as *mut buffer_addr_info)) as *mut core::ffi::c_void);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                dp_rx_link_desc_return_by_addr(soc, ((buf_addr_info) as *mut hal_buff_addrinfo), (0 as u8));
                if core::hint::unlikely(((((msdu_processed) as i32)) != ((((*(mpdu_desc_info)).msdu_count) as i32)))) {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).msdu_count_mismatch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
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

// source line 1394
unsafe extern "C" fn dp_rx_amsdu_adr_mismatch_hdl(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer, mut mac_id: u8, mut link_id: u8) {
    dp_rx_nbuf_free(nbuf);
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RXDMA error %d\0".as_ptr()) as *const u8), ((b"dp_rx_amsdu_adr_mismatch_hdl\0".as_ptr()) as *const u8), (16 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
}

// source line 1405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_process_rxdma_err(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer, mut err_code: u8, mut mac_id: u8, mut link_id: u8) {
    let mut pkt_len: u32 = 0 as u32;
    let mut l2_hdr_offset: u32 = 0 as u32;
    let mut msdu_len: u16 = 0 as u16;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut is_broadcast: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut pkt_type: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_process_rx: {
        '__lbl_process_mesh: {
            if (!((hal_rx_attn_msdu_done_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MSDU DONE failure\0".as_ptr()) as *const u8), ((b"dp_rx_process_rxdma_err\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                hal_rx_dump_pkt_tlvs((*(soc)).hal_soc, rx_tlv_hdr, (((4 as i32)) as u8));
            }
            l2_hdr_offset = hal_rx_msdu_end_l3_hdr_padding_get((*(soc)).hal_soc, rx_tlv_hdr);
            msdu_len = ((hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, rx_tlv_hdr)) as u16);
            pkt_len = ((((((msdu_len) as u32)).wrapping_add(l2_hdr_offset))).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32)));
            if dp_rx_check_pkt_len(soc, pkt_len) {
                dp_rx_nbuf_free(nbuf);
                return;
            }
            qdf_nbuf_set_pktlen(nbuf, pkt_len);
            qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            qdf_nbuf_set_rx_chfrag_start(nbuf, (((1 as i32)) as u8));
            qdf_nbuf_set_rx_chfrag_end(nbuf, (((1 as i32)) as u8));
            if (!(!(txrx_peer).is_null())) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txrx_peer is NULL\0".as_ptr()) as *const u8), ((b"dp_rx_process_rxdma_err\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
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
                dp_rx_process_invalid_peer_wrapper(soc, nbuf, ((1 as i32)) != 0, mac_id);
                return;
            }
            vdev = (*(txrx_peer)).vdev;
            if (!(!(vdev).is_null())) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: INVALID vdev %pK OR osif_rx\0".as_ptr()) as *const u8), ((b"dp_rx_process_rxdma_err\0".as_ptr()) as *const u8), soc, vdev);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                dp_rx_nbuf_free(nbuf);
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_vdev)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                return;
            }
            dp_rx_skip_tlvs(soc, nbuf, l2_hdr_offset);
            if ((((err_code) as i32)) == ((8 as i32))) {
                pkt_type = (qdf_nbuf_data(nbuf)).wrapping_offset(((12 as i32)) as isize);
                if (((((*(((pkt_type) as *mut u16)))) as i32)) == ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    if (((((*((((pkt_type).wrapping_offset(((8 as i32)) as isize)) as *mut u16)))) as i32)) == ((((((((((16962 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        {
                            if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                                { let __lp = ((&raw mut ((*((*(vdev)).pdev)).stats).vlan_tag_stp_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        break '__lbl_process_mesh;
                    } else {
                        break '__lbl_process_rx;
                    }
                }
            }
            if (((*(vdev)).rx_decap_type) == ((0 as u32))) {
                break '__lbl_process_mesh;
            }
            if qdf_nbuf_is_ipv4_wapi_pkt(nbuf) {
                break '__lbl_process_rx;
            }
            if (((((*(vdev)).sec_type) == ((((2 as i32)) as u32)))) && ((((qdf_nbuf_is_ipv4_eapol_pkt(nbuf)) as i32)) != 0)) {
                break '__lbl_process_rx;
            }
        } // label: process_mesh
        if (((!(((*(vdev)).mesh_vdev) != 0))) && (((((err_code) as i32)) == ((5 as i32))))) {
            dp_rx_nbuf_free(nbuf);
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_vdev)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            return;
        }
        if ((*(vdev)).mesh_vdev) != 0 {
            if ((dp_rx_filter_mesh_packets(vdev, nbuf, rx_tlv_hdr)) == ((0 as u32))) {
                qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: mesh pkt filtered\0".as_ptr()) as *const u8), ((b"dp_rx_process_rxdma_err\0".as_ptr()) as *const u8), soc);
                {
                    if core::hint::likely(!((*(vdev)).pdev).is_null()) {
                        { let __lp = ((&raw mut (((*((*(vdev)).pdev)).stats).dropped).mesh_filter)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                dp_rx_nbuf_free(nbuf);
                return;
            }
            dp_rx_fill_mesh_stats(vdev, nbuf, rx_tlv_hdr, txrx_peer);
        }
    } // label: process_rx
    if core::hint::unlikely((((((hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr)) as i32)) != 0) && ((((*(vdev)).rx_decap_type) == ((((2 as i32)) as u32)))))) {
        eh = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
        is_broadcast = ((if (((((((((((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(eh)).ether_dhost)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) { (1 as i32) } else { (0 as i32) })) != 0;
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
        if is_broadcast {
            {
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
    if core::hint::unlikely((((*(vdev)).rx_decap_type) == ((0 as u32)))) {
        dp_rx_deliver_raw(vdev, nbuf, txrx_peer, link_id, rx_tlv_hdr);
    } else {
        dp_rx_update_protocol_tag(soc, vdev, nbuf, rx_tlv_hdr, (0 as u16), ((1 as i32)) != 0, ((1 as i32)) != 0);
        dp_rx_update_flow_tag(soc, vdev, nbuf, rx_tlv_hdr, ((1 as i32)) != 0);
        {
            if core::hint::likely(!(txrx_peer).is_null()) {
                { let __lp = ((&raw mut ((*(txrx_peer)).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        qdf_nbuf_set_exc_frame(nbuf, (((1 as i32)) as u8));
        dp_rx_deliver_to_osif_stack(soc, vdev, txrx_peer, nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), qdf_nbuf_is_ipv4_eapol_pkt(nbuf));
    }
    return;
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_process_mic_error(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut txrx_peer: *mut dp_txrx_peer) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut tops: *mut ol_if_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_if_ops);
    let mut rx_seq: u16 = 0 as u16;
    let mut fragno: u16 = 0 as u16;
    let mut is_raw: u8 = 0 as u8;
    let mut tid: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut mic_failure_info: cdp_rx_mic_err_info = core::mem::zeroed::<cdp_rx_mic_err_info>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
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
    '__lbl_fail: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
        tops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_if_ops);
        if (!((hal_rx_msdu_end_first_msdu_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0)) {
            return;
        }
        if (!(!(txrx_peer).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: txrx_peer not found\0".as_ptr()) as *const u8), ((b"dp_rx_process_mic_error\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_fail;
        }
        vdev = (*(txrx_peer)).vdev;
        if (!(!(vdev).is_null())) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: VDEV not found\0".as_ptr()) as *const u8), ((b"dp_rx_process_mic_error\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            break '__lbl_fail;
        }
        pdev = (*(vdev)).pdev;
        if (!(!(pdev).is_null())) {
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: PDEV not found\0".as_ptr()) as *const u8), ((b"dp_rx_process_mic_error\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            break '__lbl_fail;
        }
        is_raw = ((HAL_IS_DECAP_FORMAT_RAW((*(soc)).hal_soc, qdf_nbuf_data(nbuf))) as u8);
        if (is_raw) != 0 {
            fragno = ((dp_rx_frag_get_mpdu_frag_number(soc, qdf_nbuf_data(nbuf))) as u16);
            if (fragno) != 0 {
                tid = hal_rx_mpdu_start_tid_get((*(soc)).hal_soc, qdf_nbuf_data(nbuf));
                rx_seq = hal_rx_get_rx_sequence((*(soc)).hal_soc, qdf_nbuf_data(nbuf));
                status = dp_rx_defrag_add_last_frag(soc, txrx_peer, ((tid) as u16), rx_seq, nbuf);
                { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Frag pkt seq# %d frag# %d consumed status %d !\0".as_ptr()) as *const u8), ((b"dp_rx_process_mic_error\0".as_ptr()) as *const u8), ((rx_seq) as i32), ((fragno) as i32), status);
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                return;
            }
        }
        if (hal_rx_mpdu_get_addr1((*(soc)).hal_soc, qdf_nbuf_data(nbuf), (((((((&raw mut ((mic_failure_info).da_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) != 0 {
            { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get da_mac_addr\0".as_ptr()) as *const u8), ((b"dp_rx_process_mic_error\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
            break '__lbl_fail;
        }
        if (hal_rx_mpdu_get_addr2((*(soc)).hal_soc, qdf_nbuf_data(nbuf), (((((((&raw mut ((mic_failure_info).ta_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) != 0 {
            { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get ta_mac_addr\0".as_ptr()) as *const u8), ((b"dp_rx_process_mic_error\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
            break '__lbl_fail;
        }
        (mic_failure_info).key_id = (0 as u8);
        (mic_failure_info).multicast = ((((((*((((&raw mut ((mic_failure_info).da_mac_addr).bytes)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0;
        qdf_mem_zero((((((&raw mut (mic_failure_info).tsc)) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        (mic_failure_info).frame_type = (0 as u8);
        (mic_failure_info).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (mic_failure_info).vdev_id = (((*(vdev)).vdev_id) as u16);
        tops = ((*((*(pdev)).soc)).cdp_soc).ol_ops;
        if ((*(tops)).rx_mic_error).is_some() {
            (((*(tops)).rx_mic_error).unwrap_unchecked())((*(soc)).ctrl_psoc, (*(pdev)).pdev_id, (((&raw mut (mic_failure_info))) as *mut cdp_rx_mic_err_info));
        }
    } // label: fail
    dp_rx_nbuf_free(nbuf);
    return;
}

// source line 1655
unsafe extern "C" fn dp_rx_peek_trapped_packet(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) {
    return;
}

// source line 1678
unsafe extern "C" fn dp_rx_igmp_handler(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut peer: *mut dp_txrx_peer, mut nbuf: *mut sk_buff, mut link_id: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1706
#[inline(always)]
unsafe extern "C" fn dp_rx_err_check_flow_drop(mut soc: *mut dp_soc, mut rx_tlv_hdr: *mut u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1730
unsafe extern "C" fn dp_rx_err_route_hdl(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut txrx_peer: *mut dp_txrx_peer, mut rx_tlv_hdr: *mut u8, mut err_src: u32, mut link_id: u8) {
    let mut pkt_len: u32 = 0 as u32;
    let mut msdu_len: u16 = 0 as u16;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut msdu_metadata: hal_rx_msdu_metadata = core::mem::zeroed::<hal_rx_msdu_metadata>();
    let mut is_eapol: bool = false;
    let mut buf_size: u16 = 0 as u16;
    let mut __UNIQUE_ID_x__1213: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__1214: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    '__lbl_drop_nbuf: {
        if dp_rx_err_check_flow_drop(soc, rx_tlv_hdr) {
            break '__lbl_drop_nbuf;
        }
        buf_size = ((wlan_cfg_rx_buffer_size((*(soc)).wlan_cfg_ctx)) as u16);
        qdf_nbuf_set_rx_chfrag_start(nbuf, hal_rx_msdu_end_first_msdu_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_rx_chfrag_end(nbuf, hal_rx_msdu_end_last_msdu_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_da_mcbc(nbuf, hal_rx_msdu_end_da_is_mcbc_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_da_valid(nbuf, hal_rx_msdu_end_da_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr));
        qdf_nbuf_set_sa_valid(nbuf, hal_rx_msdu_end_sa_is_valid_get((*(soc)).hal_soc, rx_tlv_hdr));
        hal_rx_msdu_metadata_get((*(soc)).hal_soc, rx_tlv_hdr, (((&raw mut (msdu_metadata))) as *mut hal_rx_msdu_metadata));
        msdu_len = ((hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, rx_tlv_hdr)) as u16);
        pkt_len = ((((((((msdu_len) as i32)).wrapping_add(((hal_rx_msdu_metadata::__bf_get_l3_hdr_pad((((&raw mut (msdu_metadata))) as *const hal_rx_msdu_metadata))) as i32)))).wrapping_add((((*(soc)).rx_pkt_tlv_size) as i32)))) as u32);
        if core::hint::likely((!((qdf_nbuf_is_frag(nbuf)) != 0))) {
            if dp_rx_check_pkt_len(soc, pkt_len) {
                break '__lbl_drop_nbuf;
            }
            qdf_nbuf_set_pktlen(nbuf, { let mut __UNIQUE_ID_x__1213: u32 = pkt_len;
let mut __UNIQUE_ID_y__1214: u32 = ((buf_size) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1213) < (__UNIQUE_ID_y__1214)) { __UNIQUE_ID_x__1213 } else { __UNIQUE_ID_y__1214 }) });
        }
        if (!((hal_rx_attn_msdu_done_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MSDU DONE failure\0".as_ptr()) as *const u8), ((b"dp_rx_err_route_hdl\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            hal_rx_dump_pkt_tlvs((*(soc)).hal_soc, rx_tlv_hdr, (((4 as i32)) as u8));
        }
        if (!(!(txrx_peer).is_null())) {
            break '__lbl_drop_nbuf;
        }
        vdev = (*(txrx_peer)).vdev;
        if (!(!(vdev).is_null())) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev!\0".as_ptr()) as *const u8), ((b"dp_rx_err_route_hdl\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_vdev)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__lbl_drop_nbuf;
        }
        if (qdf_nbuf_is_frag(nbuf)) != 0 {
            qdf_nbuf_pull_head(nbuf, (((*(soc)).rx_pkt_tlv_size) as u64));
        } else {
            qdf_nbuf_pull_head(nbuf, ((((((hal_rx_msdu_metadata::__bf_get_l3_hdr_pad((((&raw mut (msdu_metadata))) as *const hal_rx_msdu_metadata))) as i32)).wrapping_add((((*(soc)).rx_pkt_tlv_size) as i32)))) as u64));
        }
        if ((((hal_rx_msdu_cce_metadata_get((*(soc)).hal_soc, rx_tlv_hdr)) as i32)) == ((5588 as i32))) {
            dp_rx_peek_trapped_packet(soc, vdev);
        }
        (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).peer_id = (*(txrx_peer)).peer_id;
        if dp_rx_igmp_handler(soc, vdev, txrx_peer, nbuf, link_id) {
            return;
        }
        is_eapol = qdf_nbuf_is_ipv4_eapol_pkt(nbuf);
        if (((((is_eapol) as i32)) != 0) || ((((qdf_nbuf_is_ipv4_wapi_pkt(nbuf)) as i32)) != 0)) {
            eh = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
            if (dp_rx_err_match_dhost(eh, vdev, (dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) != 0)) != 0 {
                {
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut ((((*(vdev)).stats).rx_i).routed_eapol_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if core::hint::likely(!(vdev).is_null()) {
                            { let __lp = ((&raw mut ((((*(vdev)).stats).rx_i).routed_eapol_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
                        }
                    }
                }
                dp_rx_update_protocol_tag(soc, vdev, nbuf, rx_tlv_hdr, (0 as u16), ((1 as i32)) != 0, ((1 as i32)) != 0);
                dp_rx_update_flow_tag(soc, vdev, nbuf, rx_tlv_hdr, ((1 as i32)) != 0);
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
                qdf_nbuf_set_exc_frame(nbuf, (((1 as i32)) as u8));
                qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                dp_rx_deliver_to_osif_stack(soc, vdev, txrx_peer, nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), is_eapol);
                return;
            }
        }
    } // label: drop_nbuf
    {
        if ((((err_src) == ((((2 as i32)) as u32)))) && (core::hint::likely(!(soc).is_null()))) {
            { let __lp = ((&raw mut (((*(soc)).stats).rx).reo2rel_route_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    {
        if ((((err_src) == ((((1 as i32)) as u32)))) && (core::hint::likely(!(soc).is_null()))) {
            { let __lp = ((&raw mut (((*(soc)).stats).rx).rxdma2rel_route_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    dp_rx_nbuf_free(nbuf);
}

// source line 1896
#[inline(always)]
unsafe extern "C" fn dp_rx_link_cookie_check(mut ring_desc: *mut hal_ring_desc) -> u32 {
    return (0 as u32);
}

// source line 1902
#[inline(always)]
unsafe extern "C" fn dp_rx_link_cookie_invalidate(mut ring_desc: *mut hal_ring_desc) {
}

// source line 1940
#[inline(always)]
unsafe extern "C" fn dp_rx_err_ring_record_entry(mut soc: *mut dp_soc, mut paddr: u64, mut sw_cookie: u32, mut rbm: u8) {
}

// source line 1947
unsafe extern "C" fn dp_rx_err_handle_msdu_buf(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc) -> i32 {
    let mut lmac_id: i32 = 0 as i32;
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    '__lbl_assert_return: {
        lmac_id = ((1 as i32)).wrapping_neg();
        hal_rx_reo_buf_paddr_get((*(soc)).hal_soc, ring_desc, (((&raw mut (hbi))) as *mut hal_buf_info));
        rx_desc = dp_rx_cookie_2_va_rxdma_buf(soc, (hbi).sw_cookie);
        if (!(!(rx_desc).is_null())) {
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_err_msdu_buf_invalid_cookie)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__lbl_assert_return;
        }
        if (!(!((*(rx_desc)).nbuf).is_null())) {
            break '__lbl_assert_return;
        }
        dp_rx_err_ring_record_entry(soc, (hbi).paddr, (hbi).sw_cookie, hal_rx_ret_buf_manager_get((*(soc)).hal_soc, ring_desc));
        if (((hbi).paddr) != (qdf_nbuf_get_frag_paddr((*(rx_desc)).nbuf, (0 as u32)))) {
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).nbuf_sanity_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_rx_desc::__bf_set_in_err_state(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
            break '__lbl_assert_return;
        }
        rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
        dp_rx_buf_smmu_mapping_lock(soc);
        {
            if core::hint::unlikely((!((!((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0))))) {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"!rx_desc->unmapped\0".as_ptr()) as *mut u8), ((b"dp_rx_err_handle_msdu_buf\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (1982 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, (*(rx_desc)).nbuf);
        dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
        dp_rx_buf_smmu_mapping_unlock(soc);
        dp_rx_buffer_pool_nbuf_free(soc, (*(rx_desc)).nbuf, (*(rx_desc)).pool_id);
        pdev = dp_get_pdev_for_lmac_id(soc, (((*(rx_desc)).pool_id) as u32));
        lmac_id = (((*(rx_desc)).pool_id) as i32);
        if (!(!(pdev).is_null())) {
            break '__lbl_assert_return;
        }
        __dp_rx_add_to_free_desc_list((((&raw mut (*(pdev)).free_list_head)) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (*(pdev)).free_list_tail)) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_err_handle_msdu_buf\0".as_ptr()) as *const u8));
        return lmac_id;
    } // label: assert_return
    return lmac_id;
    0 as i32
}

// source line 2005
unsafe extern "C" fn dp_rx_err_exception(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cur_time_stamp: u64 = 0 as u64;
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).reo_err_msdu_buf_rcved)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    if ((((((*(soc)).stats).rx).err).reo_err_msdu_buf_rcved) > ((((20 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pkt threshold breached! reo_err_msdu_buf_rcved %u first err pkt time_stamp %llu\0".as_ptr()) as *const u8), ((b"dp_rx_err_exception\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).reo_err_msdu_buf_rcved, (*(soc)).rx_route_err_start_pkt_ts);
        __qdf_trigger_self_recovery((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((25 as i32)) as u32), ((b"dp_rx_err_exception\0".as_ptr()) as *const u8), (((2018 as i32)) as u32));
    }
    cur_time_stamp = qdf_get_log_timestamp_usecs();
    if (!(((*(soc)).rx_route_err_start_pkt_ts) != 0)) {
        (*(soc)).rx_route_err_start_pkt_ts = cur_time_stamp;
    }
    if ((((cur_time_stamp).wrapping_sub((*(soc)).rx_route_err_start_pkt_ts))) > ((((5000000 as i32)) as u64))) {
        (*(soc)).rx_route_err_start_pkt_ts = cur_time_stamp;
        if (((*(soc)).rx_route_err_in_window) > ((((10 as i32)) as u32))) {
            __qdf_trigger_self_recovery((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((25 as i32)) as u32), ((b"dp_rx_err_exception\0".as_ptr()) as *const u8), (((2033 as i32)) as u32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rate threshold breached! reo_err_msdu_buf_rcved %u first err pkt time_stamp %llu\0".as_ptr()) as *const u8), ((b"dp_rx_err_exception\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).reo_err_msdu_buf_rcved, (*(soc)).rx_route_err_start_pkt_ts);
        } else {
            (*(soc)).rx_route_err_in_window = (((1 as i32)) as u32);
        }
    } else {
        { let __lp = ((&raw mut (*(soc)).rx_route_err_in_window)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    ret = dp_rx_err_handle_msdu_buf(soc, ring_desc);
    return ret;
}

// source line 2107
unsafe extern "C" fn dp_idle_link_bm_id_check(mut soc: *mut dp_soc, mut rbm: u8, mut ring_desc: *mut core::ffi::c_void) -> bool {
    return ((0 as i32)) != 0;
}

// source line 2115
#[inline(always)]
unsafe extern "C" fn dp_rx_err_dup_frame(mut soc: *mut dp_soc, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut peer_id: u16 = dp_rx_peer_metadata_peer_id_get(soc, (*(mpdu_desc_info)).peer_meta_data);
    txrx_peer = dp_tgt_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
    if !(txrx_peer).is_null() {
        {
            if core::hint::likely(!((*(txrx_peer)).vdev).is_null()) {
                { let __lp = ((&raw mut (((*((*(txrx_peer)).vdev)).stats).rx).duplicate_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
    }
}

// source line 2438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_err_process(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut quota: u32) -> u32 {
    let mut ring_desc: *mut hal_ring_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut count: u32 = 0 as u32;
    let mut rx_bufs_used: u32 = 0 as u32;
    let mut rx_bufs_reaped: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut mac_id: u8 = 0 as u8;
    let mut buf_type: u8 = 0 as u8;
    let mut err_status: u8 = 0 as u8;
    let mut mpdu_desc_info: hal_rx_mpdu_desc_info = core::mem::zeroed::<hal_rx_mpdu_desc_info>();
    let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut dp_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut link_desc_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut num_msdus: u16 = 0 as u16;
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut status: u32 = 0 as u32;
    let mut ret: bool = false;
    let mut error_code: u32 = 0 as u32;
    let mut sw_pn_check_needed: bool = false;
    let mut max_reap_limit: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rx_bufs_reaped_total: i32 = 0 as i32;
    let mut peer_id: u16 = 0 as u16;
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut num_pending: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut near_full: bool = false;
    let mut lmac_id: i32 = 0 as i32;
    let mut num_bufs_reaped: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut now_ms: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                count = (0 as u32);
                rx_bufs_used = (0 as u32);
                rx_bufs_reaped = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
                mac_id = (0 as u8);
                rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
                error_code = (0 as u32);
                max_reap_limit = dp_rx_get_loop_pkt_limit(soc);
                txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
                txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                hal_soc = (*(soc)).hal_soc;
                num_entries = hal_srng_get_num_entries(hal_soc, hal_ring_hdl);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: more_data
            1 => {
                if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, hal_ring_hdl)) != 0) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_ring_access_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: HAL RING Access Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), soc, hal_ring_hdl);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            2 => {
                if (!(core::hint::likely(((({ let __old = quota; let __nv = (__old).wrapping_sub(1); quota = __nv; __old }) != 0) && (!({ let __v: *mut hal_ring_desc = ((hal_srng_dst_peek(hal_soc, hal_ring_hdl)) as *mut hal_ring_desc); ring_desc = __v; __v }).is_null()))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut (((*(soc)).stats).rx).err_ring_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                err_status = hal_rx_err_status_get(hal_soc, ring_desc);
                buf_type = hal_rx_reo_buf_type_get(hal_soc, ring_desc);
                if ((((err_status) as i32)) == ((0 as i32))) {
                    error_code = hal_rx_get_reo_error_code(hal_soc, ring_desc);
                }
                qdf_mem_set((((((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info)) as *mut core::ffi::c_void), (((16u64)) as u32), (0 as u32));
                sw_pn_check_needed = dp_rx_err_is_pn_check_needed(soc, err_status, error_code);
                if (!(sw_pn_check_needed)) {
                    hal_rx_mpdu_desc_info_get(hal_soc, ((ring_desc) as *mut core::ffi::c_void), (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info));
                }
                if (((((*((((ring_desc) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((255 as i32)) as u32)))) == ((0 as u32))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if core::hint::unlikely(((((buf_type) as i32)) != ((1 as i32)))) {
                    num_bufs_reaped = (0 as u32);
                    lmac_id = dp_rx_err_process_passthru_msdu(soc, hal_ring_hdl, ring_desc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), (((&raw mut (num_bufs_reaped))) as *mut u32));
                    if ((((lmac_id) >= ((0 as i32)))) && (((lmac_id) < ((1 as i32))))) {
                        { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((lmac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_bufs_reaped); *__lp = __nv; __nv };
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    lmac_id = dp_rx_err_exception(soc, ring_desc);
                    if ((((lmac_id) >= ((0 as i32)))) && (((lmac_id) < ((1 as i32))))) {
                        { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((lmac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                hal_rx_buf_cookie_rbm_get(hal_soc, ((ring_desc) as *mut u32), (((&raw mut (hbi))) as *mut hal_buf_info));
                {
                    if core::hint::unlikely((!(((((((hbi).sw_cookie) >> (((5 as i32)) as u32))) & ((*(soc)).link_desc_id_start))) != 0))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"(hbi.sw_cookie >> 5) & soc->link_desc_id_start\0".as_ptr()) as *mut u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (2552 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                if dp_idle_link_bm_id_check(soc, (hbi).rbm, ((ring_desc) as *mut core::ffi::c_void)) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_link_cookie)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                status = dp_rx_link_cookie_check(ring_desc);
                if core::hint::unlikely((((0 as u32)) != (status))) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_link_cookie)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                hal_rx_reo_buf_paddr_get((*(soc)).hal_soc, ring_desc, (((&raw mut (hbi))) as *mut hal_buf_info));
                link_desc_va = dp_rx_cookie_2_link_desc_va(soc, (((&raw mut (hbi))) as *mut hal_buf_info));
                hal_rx_msdu_list_get((*(soc)).hal_soc, link_desc_va, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (num_msdus))) as *mut u16));
                if (((!((num_msdus) != 0))) || ((!(dp_rx_is_sw_cookie_valid(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Invalid MSDU info num_msdus %u cookie: 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), ((num_msdus) as i32), (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    dp_rx_link_desc_return(soc, ring_desc, (0 as u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                dp_rx_err_ring_record_entry(soc, (*((((&raw mut (msdu_list).paddr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (msdu_list).rbm)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)));
                if core::hint::unlikely((((((((((*((((&raw mut (msdu_list).rbm)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != (((dp_rx_get_rx_bm_id(soc)) as i32)))) && ((((((*((((&raw mut (msdu_list).rbm)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((((*(soc)).idle_link_bm_id) as i32)))))) && ((((((*((((&raw mut (msdu_list).rbm)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != (((dp_rx_get_defrag_bm_id(soc)) as i32)))))) {
                    if (!((wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0)) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).invalid_rbm)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid RBM %d\0".as_ptr()) as *const u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), soc, (((*((((&raw mut (msdu_list).rbm)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
                    }
                    dp_rx_link_desc_return(soc, ring_desc, (((1 as i32)) as u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rx_desc = ((((*(soc)).arch_ops).dp_rx_desc_cookie_2_va).unwrap_unchecked())(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                {
                    if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (2605 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                mac_id = (*(rx_desc)).pool_id;
                if sw_pn_check_needed {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((mpdu_desc_info).bar_frame) != 0 {
                    {
                        if core::hint::unlikely((!((((((mpdu_desc_info).msdu_count) as i32)) == ((1 as i32)))))) {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"mpdu_desc_info.msdu_count == 1\0".as_ptr()) as *mut u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (2614 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                    dp_rx_bar_frame_handle(soc, ring_desc, rx_desc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), err_status, error_code);
                    { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((mpdu_desc_info).mpdu_flags) & ((((1048576 as i32)) as u32)))) != 0 {
                    if core::hint::unlikely(((((num_msdus) as i32)) > ((1 as i32)))) {
                        count = dp_rx_msdus_drop(soc, ring_desc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), (((&raw mut (mac_id))) as *mut u8), ((0 as i32)) != 0);
                        { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(count); *__lp = __nv; __nv };
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    if core::hint::unlikely((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_reo_dest_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reaping rx_desc not in use!\0".as_ptr()) as *const u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                        dp_rx_dump_info_and_assert(soc, hal_ring_hdl, ring_desc, rx_desc);
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    ret = dp_rx_desc_paddr_sanity_check(rx_desc, (*((((&raw mut (msdu_list).paddr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)));
                    if (!(ret)) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).nbuf_sanity_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        dp_rx_desc::__bf_set_in_err_state(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    count = dp_rx_frag_handle(soc, ring_desc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), rx_desc, (((&raw mut (mac_id))) as *mut u8), quota);
                    { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(count); *__lp = __nv; __nv };
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frags)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    peer_id = dp_rx_peer_metadata_peer_id_get(soc, (mpdu_desc_info).peer_meta_data);
                    txrx_peer = dp_tgt_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
                    if !(txrx_peer).is_null() {
                        {
                            if core::hint::likely(!((*(txrx_peer)).vdev).is_null()) {
                                { let __lp = ((&raw mut (((*((*(txrx_peer)).vdev)).stats).rx).fragment_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: process_reo_error_code
            3 => {
                {
                    if core::hint::unlikely((!(((((err_status) as i32)) == ((0 as i32)))))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"err_status == HAL_REO_ERROR_DETECTED\0".as_ptr()) as *mut u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (2690 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                if (((!(sw_pn_check_needed))) && ((!(dp_vdev_is_passthru_mode(soc, (mpdu_desc_info).peer_meta_data))))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Got pkt with REO ERROR: %d\0".as_ptr()) as *const u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), error_code);
                }
                let __kf_sw_s_1: usize = match ((error_code) as i128) {
                    11 => 0,
                    13 => 1,
                    5 => 2,
                    12 => 3,
                    6 => 4,
                    7 => 5,
                    8 => 6,
                    0 => 7,
                    3 => 8,
                    1 => 9,
                    2 => 10,
                    4 => 11,
                    9 => 12,
                    10 => 13,
                    14 => 14,
                    _ => 15,
                };
                '__kf_sw_1: {
                    if __kf_sw_s_1 <= 1 {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((error_code) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        dp_pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
                        if !(dp_pdev).is_null() {
                            if core::hint::likely(!(dp_pdev).is_null()) {
                                { let __lp = ((&raw mut (((*(dp_pdev)).stats).err).reo_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        count = dp_rx_pn_error_handle(soc, ring_desc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), (((&raw mut (mac_id))) as *mut u8));
                        { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(count); *__lp = __nv; __nv };
                        break '__kf_sw_1;
                    }
                    if __kf_sw_s_1 <= 7 {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((error_code) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        dp_pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
                        if !(dp_pdev).is_null() {
                            if core::hint::likely(!(dp_pdev).is_null()) {
                                { let __lp = ((&raw mut (((*(dp_pdev)).stats).err).reo_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        count = dp_rx_reo_err_entry_process(soc, ((ring_desc) as *mut core::ffi::c_void), (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), link_desc_va, error_code);
                        { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(count); *__lp = __nv; __nv };
                        break '__kf_sw_1;
                    }
                    if __kf_sw_s_1 <= 8 {
                        dp_rx_err_dup_frame(soc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info));
                    }
                    if __kf_sw_s_1 <= 14 {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((error_code) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        count = dp_rx_msdus_drop(soc, ring_desc, (((&raw mut (mpdu_desc_info))) as *mut hal_rx_mpdu_desc_info), (((&raw mut (mac_id))) as *mut u8), ((0 as i32)) != 0);
                        { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(count); *__lp = __nv; __nv };
                        break '__kf_sw_1;
                    }
                    if __kf_sw_s_1 <= 15 {
                        {
                            {
                                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_err_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (2747 as i32)) };
                                dump_stack();
                                {
                                    {
                                    }
                                }
                            }
                        }
                    }
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: next_entry
            4 => {
                dp_rx_link_cookie_invalidate(ring_desc);
                hal_srng_dst_get_next(((hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
                rx_bufs_reaped_total = (0 as i32);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((1 as i32)))) { break '__kf_loop_2; }
                        { let __old = rx_bufs_reaped_total; let __nv = __old.wrapping_add((((*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((i) as isize))) as i32)); rx_bufs_reaped_total = __nv; __nv };
                    }
                }
                if dp_rx_reap_loop_pkt_limit_hit(soc, rx_bufs_reaped_total, max_reap_limit) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: done
            6 => {
                dp_srng_access_end(int_ctx, soc, hal_ring_hdl);
                if ((((*(soc)).rx).flags).defrag_timeout_check) != 0 {
                    now_ms = qdf_system_ticks_to_msecs(qdf_system_ticks());
                    if ((now_ms) >= ((((*(soc)).rx).defrag).next_flush_ms)) {
                        dp_rx_defrag_waitlist_flush(soc);
                    }
                }
                {
                    mac_id = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                        if !(((((mac_id) as i32)) < ((1 as i32)))) { break '__kf_loop_3; }
                        if ((*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) != 0 {
                            dp_pdev = dp_get_pdev_for_lmac_id(soc, ((mac_id) as u32));
                            dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
                            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
                            if !(dp_pdev).is_null() {
                                __dp_rx_buffers_replenish(soc, ((mac_id) as u32), dp_rxdma_srng, rx_desc_pool, (*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize)), (((&raw mut (*(dp_pdev)).free_list_head)) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (*(dp_pdev)).free_list_tail)) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_rx_err_process\0".as_ptr()) as *const u8));
                                { let __old = rx_bufs_used; let __nv = __old.wrapping_add((*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))); rx_bufs_used = __nv; __nv };
                            }
                        }
                        (*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize)) = (0 as u32);
                    }
                }
                if (((((dp_rx_enable_eol_data_check(soc)) as i32)) != 0) && ((rx_bufs_used) != 0)) {
                    if (quota) != 0 {
                        num_pending = dp_rx_srng_get_num_pending(hal_soc, hal_ring_hdl, num_entries, (((&raw mut (near_full))) as *mut bool));
                        if (num_pending) != 0 {
                            {
                                if core::hint::likely(!(soc).is_null()) {
                                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hp_oos2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                            if (!(hif_exec_should_yield((*(soc)).hif_handle, (((*(int_ctx)).dp_intr_id) as u32)))) {
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            if core::hint::unlikely(near_full) {
                                {
                                    if core::hint::likely(!(soc).is_null()) {
                                        { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).near_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                                __kforge_lbl = 1; continue '__kforge_sm;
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

// source line 2829
#[inline(always)]
unsafe extern "C" fn dp_handle_rxdma_decrypt_err() -> bool {
    return ((1 as i32)) != 0;
}

// source line 2835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_wbm_sg_list_last_msdu_war(mut soc: *mut dp_soc) {
    if (dp_soc::__bf_get_wbm_sg_last_msdu_war(((soc) as *const dp_soc))) != 0 {
        let mut len: u32 = 0 as u32;
        let mut temp: *mut sk_buff = ((*(soc)).wbm_sg_param).wbm_sg_nbuf_tail;
        len = hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, qdf_nbuf_data(temp));
        temp = ((*(soc)).wbm_sg_param).wbm_sg_nbuf_head;
        '__kf_loop_1: while !(temp).is_null() {
            (((((((*((((((&raw mut (*(temp)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = ((len) as u16);
            temp = (*(temp)).next;
        }
    }
}

// source line 2870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_wbm_desc_nbuf_sanity_check(mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc) -> u32 {
    return (0 as u32);
}

// source line 2879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_is_sg_formation_required(mut info: *mut hal_wbm_err_desc_info) -> bool {
    if ((((((((hal_wbm_err_desc_info::__bf_get_wbm_err_src(((info) as *const hal_wbm_err_desc_info))) as i32)) == ((2 as i32)))) && (((((hal_wbm_err_desc_info::__bf_get_reo_err_code(((info) as *const hal_wbm_err_desc_info))) as i32)) == ((0 as i32)))))) || (((((((hal_wbm_err_desc_info::__bf_get_wbm_err_src(((info) as *const hal_wbm_err_desc_info))) as i32)) == ((1 as i32)))) && (((((hal_wbm_err_desc_info::__bf_get_rxdma_err_code(((info) as *const hal_wbm_err_desc_info))) as i32)) == ((5 as i32))))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_err_tlv_invalidate(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) {
}

// source line 2917
#[inline(always)]
unsafe extern "C" fn dp_rx_get_peer_id(mut soc: *mut dp_soc, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff) -> u16 {
    let mut peer_mdata: u32 = (0 as u32);
    peer_mdata = hal_rx_tlv_peer_meta_data_get((*(soc)).hal_soc, rx_tlv_hdr);
    return dp_rx_peer_metadata_peer_id_get(soc, peer_mdata);
}

// source line 2929
#[inline(always)]
unsafe extern "C" fn dp_rx_get_wbm_err_info_from_nbuf(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut wbm_err: *mut hal_wbm_err_info_u) {
    hal_rx_priv_info_get_from_tlv((*(soc)).hal_soc, rx_tlv_hdr, (((((&raw mut (*(wbm_err)).info)) as *mut u32)) as *mut u8), (((4u64)) as u32));
}

// source line 2940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_set_wbm_err_info_in_nbuf(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut wbm_err: hal_wbm_err_info_u) {
    hal_rx_priv_info_set_in_tlv((*(soc)).hal_soc, qdf_nbuf_data(nbuf), (((((&raw mut (wbm_err).info)) as *mut u32)) as *mut u8), (((4u64)) as u32));
}

// source line 2993
#[inline(always)]
unsafe extern "C" fn dp_rx_err_update_protocol_stats_wrapper(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut nbuf: *mut sk_buff, mut wbm_err: *mut hal_wbm_err_info_u, mut rx_tlv_hdr: *mut u8) {
}

// source line 3002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_wbm_err_process(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut hal_ring_hdl: *mut hal_ring_handle, mut quota: u32) -> u32 {
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut rx_bufs_used: u32 = (0 as u32);
    let mut dp_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_tkip_mic_err: bool = false;
    let mut nbuf_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wbm_err: hal_wbm_err_info_u = { let mut __init: hal_wbm_err_info_u = core::mem::zeroed();
__init };
    let mut pool_id: u8 = 0 as u8;
    let mut tid: u8 = (0 as u8);
    let mut link_id: u8 = (0 as u8);
    hal_soc = (*(soc)).hal_soc;
    nbuf_head = ((((*(soc)).arch_ops).dp_rx_wbm_err_reap_desc).unwrap_unchecked())(int_ctx, soc, hal_ring_hdl, quota, (((&raw mut (rx_bufs_used))) as *mut u32));
    nbuf = nbuf_head;
    '__kf_loop_1: while !(nbuf).is_null() {
        let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
        let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        let mut peer_id: u16 = 0 as u16;
        let mut err_code: u8 = 0 as u8;
        let mut tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        rx_tlv_hdr = qdf_nbuf_data(nbuf);
        dp_rx_get_wbm_err_info_from_nbuf(soc, nbuf, rx_tlv_hdr, (((&raw mut (wbm_err))) as *mut hal_wbm_err_info_u));
        peer_id = dp_rx_get_peer_id(soc, rx_tlv_hdr, nbuf);
        txrx_peer = dp_tgt_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
        if (!(!(txrx_peer).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer is null peer_id %u err_src %u, REO: push_rsn %u err_code %u, RXDMA: push_rsn %u err_code %u\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8), ((peer_id) as i32), ((hal_wbm_err_desc_info::__bf_get_wbm_err_src((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32), ((hal_wbm_err_desc_info::__bf_get_reo_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32), ((hal_wbm_err_desc_info::__bf_get_reo_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32), ((hal_wbm_err_desc_info::__bf_get_rxdma_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32), ((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        dp_set_rx_queue(nbuf, (0 as u8));
        next = (*(nbuf)).next;
        if (qdf_nbuf_is_rx_chfrag_cont(nbuf)) != 0 {
            nbuf = dp_rx_sg_create(soc, nbuf, ((1 as i32)) != 0);
            next = (*(nbuf)).next;
            dp_rx_nbuf_free(nbuf);
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: scattered msdu dropped\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            nbuf = next;
            if !(txrx_peer).is_null() {
                dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
            }
            continue '__kf_loop_1;
        }
        dp_rx_nbuf_set_link_id_from_tlv(soc, rx_tlv_hdr, nbuf);
        pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
        dp_pdev = dp_get_pdev_for_lmac_id(soc, ((pool_id) as u32));
        if ((((((!(dp_pdev).is_null()) && ((((dp_pdev::__bf_get_link_peer_stats(((dp_pdev) as *const dp_pdev))) as i32)) != 0))) && (!(txrx_peer).is_null()))) && ((((dp_txrx_peer::__bf_get_is_mld_peer(((txrx_peer) as *const dp_txrx_peer))) as i32)) != 0)) {
            link_id = dp_rx_get_stats_arr_idx_from_link_id(nbuf, txrx_peer);
        } else {
            link_id = (0 as u8);
        }
        dp_rx_err_update_protocol_stats_wrapper(soc, dp_pdev, nbuf, (((&raw mut (wbm_err))) as *mut hal_wbm_err_info_u), rx_tlv_hdr);
        if ((((hal_wbm_err_desc_info::__bf_get_wbm_err_src((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((2 as i32))) {
            if ((((hal_wbm_err_desc_info::__bf_get_reo_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((0 as i32))) {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((hal_wbm_err_desc_info::__bf_get_reo_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                if !(dp_pdev).is_null() {
                    if core::hint::likely(!(dp_pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(dp_pdev)).stats).err).reo_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                match ((((hal_wbm_err_desc_info::__bf_get_reo_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) as i128) {
                    0 => '__kf_sw_2: {
                        pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                        ((((*(soc)).arch_ops).dp_rx_null_q_desc_handle).unwrap_unchecked())(soc, nbuf, rx_tlv_hdr, pool_id, txrx_peer, ((0 as i32)) != 0, link_id);
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        if !(txrx_peer).is_null() {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).jump_2k_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                        if (hal_rx_msdu_end_first_msdu_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0 {
                            tid = ((hal_rx_mpdu_start_tid_get(hal_soc, rx_tlv_hdr)) as u8);
                        }
                        (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = ((hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, rx_tlv_hdr)) as u16);
                        (*(nbuf)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        dp_2k_jump_handle(soc, nbuf, rx_tlv_hdr, peer_id, tid);
                        break '__kf_sw_2;
                    },
                    7 => '__kf_sw_2: {
                        if !(txrx_peer).is_null() {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).oor_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        if (hal_rx_msdu_end_first_msdu_get((*(soc)).hal_soc, rx_tlv_hdr)) != 0 {
                            tid = ((hal_rx_mpdu_start_tid_get(hal_soc, rx_tlv_hdr)) as u8);
                        }
                        (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len = ((hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, rx_tlv_hdr)) as u16);
                        (*(nbuf)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        dp_rx_oor_handle(soc, nbuf, peer_id, rx_tlv_hdr);
                        break '__kf_sw_2;
                    },
                    6 | 8 => '__kf_sw_2: {
                        peer = dp_peer_get_tgt_peer_by_id(soc, peer_id, (((4 as i32)) as u32));
                        if !(peer).is_null() {
                            dp_rx_err_handle_bar(soc, peer, nbuf);
                            dp_peer_unref_delete(peer, (((4 as i32)) as u32));
                        }
                        dp_rx_nbuf_free(nbuf);
                        break '__kf_sw_2;
                    },
                    11 | 13 => '__kf_sw_2: {
                        if !(txrx_peer).is_null() {
                            {
                                if core::hint::likely(!(txrx_peer).is_null()) {
                                    { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).pn_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                        }
                        dp_rx_nbuf_free(nbuf);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Got pkt with REO ERROR: %d\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8), ((hal_wbm_err_desc_info::__bf_get_reo_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        dp_rx_nbuf_free(nbuf);
                    },
                }
            } else {
                if ((((hal_wbm_err_desc_info::__bf_get_reo_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((1 as i32))) {
                    dp_rx_err_route_hdl(soc, nbuf, txrx_peer, rx_tlv_hdr, (((2 as i32)) as u32), link_id);
                } else {
                    qdf_trace_msg((((130 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: invalid reo push reason %u\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8), ((hal_wbm_err_desc_info::__bf_get_reo_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32));
                    dp_rx_nbuf_free(nbuf);
                    __dp_assert_always_internal(((0 as i32)) != 0);
                }
            }
        } else {
            if ((((hal_wbm_err_desc_info::__bf_get_wbm_err_src((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((1 as i32))) {
                if ((((hal_wbm_err_desc_info::__bf_get_rxdma_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((0 as i32))) {
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    if !(dp_pdev).is_null() {
                        if core::hint::likely(!(dp_pdev).is_null()) {
                            { let __lp = ((&raw mut (((*(dp_pdev)).stats).err).rxdma_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    match ((((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) as i128) {
                        5 | 8 => '__kf_sw_3: {
                            if !(txrx_peer).is_null() {
                                {
                                    if core::hint::likely(!(txrx_peer).is_null()) {
                                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).rxdma_wifi_parse_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                            }
                            pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                            dp_rx_process_rxdma_err(soc, nbuf, rx_tlv_hdr, txrx_peer, ((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8), pool_id, link_id);
                            break '__kf_sw_3;
                        },
                        4 => '__kf_sw_3: {
                            dp_rx_process_mic_error(soc, nbuf, rx_tlv_hdr, txrx_peer);
                            if !(txrx_peer).is_null() {
                                {
                                    if core::hint::likely(!(txrx_peer).is_null()) {
                                        { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                    }
                                }
                            }
                            break '__kf_sw_3;
                        },
                        3 => '__kf_sw_3: {
                            is_tkip_mic_err = (hal_rx_msdu_end_is_tkip_mic_err(hal_soc, rx_tlv_hdr)) != 0;
                            if (((((is_tkip_mic_err) as i32)) != 0) && (!(txrx_peer).is_null())) {
                                dp_rx_process_mic_error(soc, nbuf, rx_tlv_hdr, txrx_peer);
                                {
                                    {
                                        if core::hint::likely(!(txrx_peer).is_null()) {
                                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                        }
                                    }
                                }
                                break '__kf_sw_3;
                            }
                            if !(txrx_peer).is_null() {
                                {
                                    {
                                        if core::hint::likely(!(txrx_peer).is_null()) {
                                            { let __lp = ((&raw mut (((((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                        }
                                    }
                                }
                                dp_rx_nbuf_free(nbuf);
                                break '__kf_sw_3;
                            }
                            if (!(dp_handle_rxdma_decrypt_err())) {
                                dp_rx_nbuf_free(nbuf);
                                break '__kf_sw_3;
                            }
                            pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                            err_code = ((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                            tlv_hdr = rx_tlv_hdr;
                            dp_rx_process_rxdma_err(soc, nbuf, tlv_hdr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer), err_code, pool_id, link_id);
                            break '__kf_sw_3;
                        },
                        15 => '__kf_sw_3: {
                            if !(txrx_peer).is_null() {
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
                            dp_rx_nbuf_free(nbuf);
                            break '__kf_sw_3;
                        },
                        16 => '__kf_sw_3: {
                            if (!(!(txrx_peer).is_null())) {
                                dp_rx_nbuf_free(nbuf);
                                break '__kf_sw_3;
                            }
                            pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                            tlv_hdr = rx_tlv_hdr;
                            dp_rx_amsdu_adr_mismatch_hdl(soc, nbuf, tlv_hdr, txrx_peer, pool_id, link_id);
                            break '__kf_sw_3;
                        },
                        17 => '__kf_sw_3: {
                            pool_id = ((hal_wbm_err_desc_info::__bf_get_pool_id((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                            err_code = ((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as u8);
                            tlv_hdr = rx_tlv_hdr;
                            dp_rx_process_rxdma_err(soc, nbuf, tlv_hdr, txrx_peer, err_code, pool_id, link_id);
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            dp_rx_nbuf_free(nbuf);
                            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RXDMA error %d\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8), ((hal_wbm_err_desc_info::__bf_get_rxdma_err_code((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        },
                    }
                } else {
                    if ((((hal_wbm_err_desc_info::__bf_get_rxdma_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((1 as i32))) {
                        dp_rx_err_route_hdl(soc, nbuf, txrx_peer, rx_tlv_hdr, (((1 as i32)) as u32), link_id);
                    } else {
                        if ((((hal_wbm_err_desc_info::__bf_get_rxdma_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32)) == ((2 as i32))) {
                            qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rxdma push reason %u\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8), ((hal_wbm_err_desc_info::__bf_get_rxdma_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32));
                            {
                                if core::hint::likely(!(soc).is_null()) {
                                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).rx_flush_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                }
                            }
                            dp_rx_nbuf_free(nbuf);
                        } else {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid rxdma push reason %u, wbm_err 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_wbm_err_process\0".as_ptr()) as *const u8), ((hal_wbm_err_desc_info::__bf_get_rxdma_psh_rsn((((&raw mut (wbm_err).info_bit)) as *const hal_wbm_err_desc_info))) as i32), (wbm_err).info);
                            dp_rx_nbuf_free(nbuf);
                            __dp_assert_always_internal(((0 as i32)) != 0);
                        }
                    }
                }
            } else {
            }
        }
        if !(txrx_peer).is_null() {
            dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
        }
        nbuf = next;
    }
    return rx_bufs_used;
}

// source line 3382
unsafe extern "C" fn dup_desc_dbg(mut soc: *mut dp_soc, mut rxdma_dst_ring_desc: *mut hal_rxdma_desc, mut rx_desc: *mut core::ffi::c_void) {
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).hal_rxdma_err_dup)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    dp_rx_dump_info_and_assert(soc, ((*(soc)).rx_rel_ring).hal_srng, hal_rxdma_desc_to_hal_ring_desc(rxdma_dst_ring_desc), ((rx_desc) as *mut dp_rx_desc));
}

// source line 3406
#[inline(always)]
unsafe extern "C" fn dp_rx_err_mpdu_pop(mut soc: *mut dp_soc, mut mac_id: u32, mut rxdma_dst_ring_desc: *mut hal_rxdma_desc, mut head: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t) -> u32 {
    let mut rx_msdu_link_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut last: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut num_msdus: u16 = 0 as u16;
    let mut buf_info: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut rx_bufs_used: u32 = (0 as u32);
    let mut msdu_cnt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut push_reason: u8 = 0 as u8;
    let mut rxdma_error_code: u8 = (0 as u8);
    let mut bm_action: u8 = (0 as u8);
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut rx_link_buf_info: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ring_desc: *mut hal_rxdma_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rxdma_desc);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((130 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, mac_id);
        return rx_bufs_used;
    }
    msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    last = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    hal_rx_reo_ent_buf_paddr_get((*(soc)).hal_soc, rxdma_dst_ring_desc, (((&raw mut (buf_info))) as *mut hal_buf_info), (((&raw mut (msdu_cnt))) as *mut u32));
    push_reason = hal_rx_reo_ent_rxdma_push_reason_get(rxdma_dst_ring_desc);
    if ((((push_reason) as i32)) == ((0 as i32))) {
        rxdma_error_code = hal_rx_reo_ent_rxdma_error_code_get(rxdma_dst_ring_desc);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            rx_msdu_link_desc = dp_rx_cookie_2_link_desc_va(soc, (((&raw mut (buf_info))) as *mut hal_buf_info));
            {
                if core::hint::unlikely((!(!(rx_msdu_link_desc).is_null()))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_msdu_link_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_err_mpdu_pop\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (3452 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            hal_rx_msdu_list_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (num_msdus))) as *mut u16));
            if (((*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((((2097151 as i32)) as u32))) {
                if (((((((*((((&raw mut (msdu_list).rbm)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) != ((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))))) && ((wlan_cfg_get_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx)) != 0)) {
                    bm_action = (((1 as i32)) as u8);
                } else {
                    {
                        i = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (((num_msdus) as u32)))) { break '__kf_loop_2; }
                            let mut rx_desc: *mut dp_rx_desc = ((((*(soc)).arch_ops).dp_rx_desc_cookie_2_va).unwrap_unchecked())(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                            {
                                if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_err_mpdu_pop\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (3478 as i32)) };
                                    dump_stack();
                                    {
                                        {
                                        }
                                    }
                                }
                            }
                            msdu = (*(rx_desc)).nbuf;
                            ring_desc = rxdma_dst_ring_desc;
                            if core::hint::unlikely((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0))) {
                                dup_desc_dbg(soc, ring_desc, ((rx_desc) as *mut core::ffi::c_void));
                                continue '__kf_loop_2;
                            }
                            if ((((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) as i32)) == ((0 as i32))) {
                                rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
                                dp_rx_buf_smmu_mapping_lock(soc);
                                dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, msdu);
                                dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                                dp_rx_buf_smmu_mapping_unlock(soc);
                            }
                            __qdf_trace_noop((((130 as i32)) as u32), ((b"%pK: msdu_nbuf=%pK \0".as_ptr()) as *const u8), soc, msdu);
                            dp_rx_buffer_pool_nbuf_free(soc, msdu, (*(rx_desc)).pool_id);
                            { let __old = rx_bufs_used; let __nv = (__old).wrapping_add(1); rx_bufs_used = __nv; __old };
                            __dp_rx_add_to_free_desc_list(head, tail, rx_desc, ((b"dp_rx_err_mpdu_pop\0".as_ptr()) as *const u8));
                        }
                    }
                }
            } else {
                rxdma_error_code = (((31 as i32)) as u8);
            }
            hal_rxdma_buff_addr_info_set((*(soc)).hal_soc, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut core::ffi::c_void), (buf_info).paddr, (buf_info).sw_cookie, (buf_info).rbm);
            hal_rx_mon_next_link_desc_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (buf_info))) as *mut hal_buf_info));
            dp_rx_link_desc_return_by_addr(soc, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut hal_buff_addrinfo), bm_action);
        }
        if !(((buf_info).paddr) != 0) { break '__kf_loop_1; }
    }
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((((((&raw mut ((((*(soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset((rxdma_error_code) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    if !(pdev).is_null() {
        if core::hint::likely(!(pdev).is_null()) {
            { let __lp = ((&raw mut (((*(pdev)).stats).err).rxdma_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    if ((((rxdma_error_code) as i32)) == ((3 as i32))) {
        qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Packet received with Decrypt error\0".as_ptr()) as *const u8), ((b"dp_rx_err_mpdu_pop\0".as_ptr()) as *const u8), soc);
    }
    return rx_bufs_used;
}

// source line 3553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rxdma_err_process(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc, mut mac_id: u32, mut quota: u32) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut rxdma_dst_ring_desc: *mut hal_rxdma_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rxdma_desc);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut err_dst_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut head: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut work_done: u32 = (0 as u32);
    let mut rx_bufs_used: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        return (0 as u32);
    }
    err_dst_srng = ((((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng) as *mut core::ffi::c_void);
    if (!(!(err_dst_srng).is_null())) {
        qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: HAL Monitor Destination Ring Init Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rxdma_err_process\0".as_ptr()) as *const u8), soc, err_dst_srng);
        return (0 as u32);
    }
    hal_soc = (*(soc)).hal_soc;
    if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, ((err_dst_srng) as *mut hal_ring_handle))) != 0) {
        qdf_trace_msg((((130 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: HAL Monitor Destination Ring Init Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rxdma_err_process\0".as_ptr()) as *const u8), soc, err_dst_srng);
        return (0 as u32);
    }
    '__kf_loop_1: while core::hint::likely(((({ let __old = quota; let __nv = (__old).wrapping_sub(1); quota = __nv; __old }) != 0) && (!({ let __v: *mut hal_rxdma_desc = ((hal_srng_dst_get_next(((hal_soc) as *mut core::ffi::c_void), ((err_dst_srng) as *mut hal_ring_handle))) as *mut hal_rxdma_desc); rxdma_dst_ring_desc = __v; __v }).is_null()))) {
        { let __old = rx_bufs_used; let __nv = __old.wrapping_add(dp_rx_err_mpdu_pop(soc, mac_id, rxdma_dst_ring_desc, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t))); rx_bufs_used = __nv; __nv };
    }
    dp_srng_access_end(int_ctx, soc, ((err_dst_srng) as *mut hal_ring_handle));
    if (rx_bufs_used) != 0 {
        if (wlan_cfg_per_pdev_lmac_ring((*(soc)).wlan_cfg_ctx)) != 0 {
            dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
        } else {
            dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut dp_srng);
            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut rx_desc_pool);
        }
        __dp_rx_buffers_replenish(soc, mac_id, dp_rxdma_srng, rx_desc_pool, rx_bufs_used, (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_rxdma_err_process\0".as_ptr()) as *const u8));
        { let __old = work_done; let __nv = __old.wrapping_add(rx_bufs_used); work_done = __nv; __nv };
    }
    return work_done;
}

// source line 3619
#[inline(always)]
unsafe extern "C" fn dp_wbm_int_err_mpdu_pop(mut soc: *mut dp_soc, mut mac_id: u32, mut rxdma_dst_ring_desc: *mut hal_rxdma_desc, mut head: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut rx_bufs_used: *mut u32) {
    let mut rx_msdu_link_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut last: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_list: hal_rx_msdu_list = core::mem::zeroed::<hal_rx_msdu_list>();
    let mut num_msdus: u16 = 0 as u16;
    let mut buf_info: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut msdu_cnt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rx_link_buf_info: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    last = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    hal_rx_reo_ent_buf_paddr_get((*(soc)).hal_soc, rxdma_dst_ring_desc, (((&raw mut (buf_info))) as *mut hal_buf_info), (((&raw mut (msdu_cnt))) as *mut u32));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            rx_msdu_link_desc = dp_rx_cookie_2_link_desc_va(soc, (((&raw mut (buf_info))) as *mut hal_buf_info));
            if (!(!(rx_msdu_link_desc).is_null())) {
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                break '__kf_loop_1;
            }
            hal_rx_msdu_list_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (msdu_list))) as *mut hal_rx_msdu_list), (((&raw mut (num_msdus))) as *mut u16));
            if (((*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((((2097151 as i32)) as u32))) {
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((num_msdus) as u32)))) { break '__kf_loop_2; }
                        if (!(dp_rx_is_sw_cookie_valid(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize))))) {
                            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Invalid MSDU info cookie: 0x%x\0".as_ptr()) as *const u8), ((b"dp_wbm_int_err_mpdu_pop\0".as_ptr()) as *const u8), (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                            continue '__kf_loop_2;
                        }
                        rx_desc = ((((*(soc)).arch_ops).dp_rx_desc_cookie_2_va).unwrap_unchecked())(soc, (*((((&raw mut (msdu_list).sw_cookie)) as *mut u32)).wrapping_offset((i) as isize)));
                        {
                            if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_wbm_int_err_mpdu_pop\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_err.c\0".as_ptr()) as *mut u8), (3666 as i32)) };
                                dump_stack();
                                {
                                    {
                                    }
                                }
                            }
                        }
                        rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
                        msdu = (*(rx_desc)).nbuf;
                        if ((core::hint::unlikely((!((dp_rx_desc::__bf_get_in_use(((rx_desc) as *const dp_rx_desc))) != 0)))) || (core::hint::unlikely((!(!(msdu).is_null()))))) {
                            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((130 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reaping rx_desc not in use!\0".as_ptr()) as *const u8), ((b"dp_wbm_int_err_mpdu_pop\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                            continue '__kf_loop_2;
                        }
                        dp_rx_buf_smmu_mapping_lock(soc);
                        dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, msdu);
                        dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                        dp_rx_buf_smmu_mapping_unlock(soc);
                        dp_rx_buffer_pool_nbuf_free(soc, msdu, (*(rx_desc)).pool_id);
                        { let __lp = (((rx_bufs_used).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        __dp_rx_add_to_free_desc_list(head, tail, rx_desc, ((b"dp_wbm_int_err_mpdu_pop\0".as_ptr()) as *const u8));
                    }
                }
            }
            hal_rxdma_buff_addr_info_set((*(soc)).hal_soc, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut core::ffi::c_void), (buf_info).paddr, (buf_info).sw_cookie, (buf_info).rbm);
            hal_rx_mon_next_link_desc_get((*(soc)).hal_soc, rx_msdu_link_desc, (((&raw mut (buf_info))) as *mut hal_buf_info));
            dp_rx_link_desc_return_by_addr(soc, (((((&raw mut (rx_link_buf_info))) as *mut u32)) as *mut hal_buff_addrinfo), (0 as u8));
        }
        if !(((buf_info).paddr) != 0) { break '__kf_loop_1; }
    }
}

// source line 3712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_handle_wbm_internal_error(mut soc: *mut dp_soc, mut hal_desc: *mut core::ffi::c_void, mut buf_type: u32) {
    let mut buf_info: hal_buf_info = { let mut __init: hal_buf_info = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut rx_bufs_reaped: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut head: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut pool_id: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    hal_rx_reo_buf_paddr_get((*(soc)).hal_soc, ((hal_desc) as *mut hal_ring_desc), (((&raw mut (buf_info))) as *mut hal_buf_info));
    if (!(((buf_info).paddr) != 0)) {
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return;
    }
    hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((hal_desc) as *mut u32), (((&raw mut (buf_info))) as *mut hal_buf_info));
    if ((buf_type) == ((0 as u32))) {
        {
            if core::hint::likely(!(soc).is_null()) {
                { let __lp = ((((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        rx_desc = ((((*(soc)).arch_ops).dp_rx_desc_cookie_2_va).unwrap_unchecked())(soc, (buf_info).sw_cookie);
        if ((!(rx_desc).is_null()) && (!((*(rx_desc)).nbuf).is_null())) {
            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
            dp_rx_buf_smmu_mapping_lock(soc);
            dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, (*(rx_desc)).nbuf);
            dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
            dp_rx_buf_smmu_mapping_unlock(soc);
            dp_rx_buffer_pool_nbuf_free(soc, (*(rx_desc)).nbuf, (*(rx_desc)).pool_id);
            __dp_rx_add_to_free_desc_list((((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_handle_wbm_internal_error\0".as_ptr()) as *const u8));
            { let __lp = ((((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        if ((buf_type) == ((((1 as i32)) as u32))) {
            pool_id = (((((((buf_info).sw_cookie) & ((((1835008 as i32)) as u32)))) >> (((18 as i32)) as u32))) as u8);
            dp_wbm_int_err_mpdu_pop(soc, ((pool_id) as u32), ((hal_desc) as *mut hal_rxdma_desc), (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (rx_bufs_reaped))) as *mut u32));
        }
    }
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
            let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
            let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
            if (!(((*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
            rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
            __dp_rx_buffers_replenish(soc, ((mac_id) as u32), dp_rxdma_srng, rx_desc_pool, (*((((&raw mut (rx_bufs_reaped))) as *mut u32)).wrapping_offset((mac_id) as isize)), (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_handle_wbm_internal_error\0".as_ptr()) as *const u8));
        }
    }
}

