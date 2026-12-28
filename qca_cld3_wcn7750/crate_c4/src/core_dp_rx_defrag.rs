// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_defrag
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_defrag.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static dp_f_ccmp: dp_rx_defrag_cipher = unsafe { { let mut __init: dp_rx_defrag_cipher = core::mem::zeroed();
__init.ic_name = ((b"AES-CCM\0".as_ptr()) as *const u8);
__init.ic_header = (((8 as i32)) as u16);
__init.ic_trailer = (((8 as i32)) as u8);
__init.ic_miclen = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static dp_f_tkip: dp_rx_defrag_cipher = unsafe { { let mut __init: dp_rx_defrag_cipher = core::mem::zeroed();
__init.ic_name = ((b"TKIP\0".as_ptr()) as *const u8);
__init.ic_header = (((8 as i32)) as u16);
__init.ic_trailer = (((4 as i32)) as u8);
__init.ic_miclen = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static dp_f_wep: dp_rx_defrag_cipher = unsafe { { let mut __init: dp_rx_defrag_cipher = core::mem::zeroed();
__init.ic_name = ((b"WEP\0".as_ptr()) as *const u8);
__init.ic_header = (((4 as i32)) as u16);
__init.ic_trailer = (((4 as i32)) as u8);
__init.ic_miclen = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static dp_f_gcmp: dp_rx_defrag_cipher = unsafe { { let mut __init: dp_rx_defrag_cipher = core::mem::zeroed();
__init.ic_name = ((b"AES-GCMP\0".as_ptr()) as *const u8);
__init.ic_header = (((8 as i32)) as u16);
__init.ic_trailer = (((16 as i32)) as u8);
__init.ic_miclen = (((16 as i32)) as u8);
__init } };
}
pub use __globals::dp_f_ccmp;
pub use __globals::dp_f_tkip;
pub use __globals::dp_f_wep;
pub use __globals::dp_f_gcmp;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_f_ccmp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_f_ccmp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_f_tkip: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_f_tkip ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_f_wep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_f_wep ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_f_gcmp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_f_gcmp ; .previous");

// source line 86
unsafe extern "C" fn dp_rx_defrag_frames_free(mut frames: *mut sk_buff) {
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut frag: *mut sk_buff = frames;
    '__kf_loop_1: while !(frag).is_null() {
        next = qdf_nbuf_next(frag);
        dp_rx_nbuf_free(frag);
        frag = next;
    }
}

// source line 108
unsafe extern "C" fn dp_rx_clear_saved_desc_info(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) {
    if !(((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc).is_null() {
        __qdf_mem_free(((((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc) as *mut core::ffi::c_void));
    }
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc);
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).head_frag_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
}

// source line 118
unsafe extern "C" fn dp_rx_return_head_frag_desc(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut dp_rxdma_srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut head: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut pool_id: u8 = 0 as u8;
    pdev = (*((*(txrx_peer)).vdev)).pdev;
    soc = (*(pdev)).soc;
    if !(((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).head_frag_desc).is_null() {
        pool_id = (*(((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).head_frag_desc)).pool_id;
        dp_rxdma_srng = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((pool_id) as isize))) as *mut dp_srng);
        rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((pool_id) as isize))) as *mut rx_desc_pool);
        __dp_rx_add_to_free_desc_list((((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).head_frag_desc, ((b"dp_rx_return_head_frag_desc\0".as_ptr()) as *const u8));
        __dp_rx_buffers_replenish(soc, (0 as u32), dp_rxdma_srng, rx_desc_pool, (((1 as i32)) as u32), (((&raw mut (head))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((0 as i32)) != 0, ((0 as i32)) != 0, ((b"dp_rx_return_head_frag_desc\0".as_ptr()) as *const u8));
    }
    if !(((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc).is_null() {
        if ((dp_rx_link_desc_return(soc, ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc, (0 as u8))) != ((0 as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to return link desc\0".as_ptr()) as *const u8), ((b"dp_rx_return_head_frag_desc\0".as_ptr()) as *const u8));
        }
    }
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_reorder_flush_frag(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) {
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flushing TID %d\0".as_ptr()) as *const u8), ((b"dp_rx_reorder_flush_frag\0".as_ptr()) as *const u8), tid);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    if (!(!(txrx_peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL peer\0".as_ptr()) as *const u8), ((b"dp_rx_reorder_flush_frag\0".as_ptr()) as *const u8));
        return;
    }
    dp_rx_return_head_frag_desc(txrx_peer, tid);
    dp_rx_defrag_cleanup(txrx_peer, tid);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag_waitlist_flush(mut soc: *mut dp_soc) {
    let mut waitlist_elem: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    let mut tmp: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    let mut now_ms: u32 = qdf_system_ticks_to_msecs(qdf_system_ticks());
    let mut temp_list: __anon_rec_bc89e8909ca8 = core::mem::zeroed::<__anon_rec_bc89e8909ca8>();
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
        (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_last = (((&raw mut (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_first)) as *mut *mut dp_rx_tid_defrag);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Current time  %u\0".as_ptr()) as *const u8), now_ms);
    qdf_spin_lock_bh((((&raw mut (((*(soc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock), ((b"dp_rx_defrag_waitlist_flush\0".as_ptr()) as *const u8));
    {
        waitlist_elem = (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_rx_tid_defrag = tmp; waitlist_elem = __v; __v }; }
            if !(((!(waitlist_elem).is_null()) && (({ { let __v: *mut dp_rx_tid_defrag = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next; tmp = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            let mut tid: u32 = 0 as u32;
            if (((*(waitlist_elem)).defrag_timeout_ms) > (now_ms)) {
                break '__kf_loop_1;
            }
            tid = (((*(waitlist_elem)).tid) as u32);
            if ((tid) >= ((((17 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            {
                if ((((*(waitlist_elem)).defrag_waitlist_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag))) {
                    ((*(((*(waitlist_elem)).defrag_waitlist_elem).tqe_next)).defrag_waitlist_elem).tqe_prev = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev;
                } else {
                    (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_last = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev;
                }
                (*(((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev)) = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next;
                {
                    ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
                }
                {
                    ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_rx_tid_defrag);
                }
            }
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frag_wait)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            {
                ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
                ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev = (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_last;
                (*((*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_last)) = waitlist_elem;
                (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_last = (((&raw mut ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next)) as *mut *mut dp_rx_tid_defrag);
            }
        }
    }
    if !(waitlist_elem).is_null() {
        (((*(soc)).rx).defrag).next_flush_ms = (*(waitlist_elem)).defrag_timeout_ms;
    } else {
        (((*(soc)).rx).defrag).next_flush_ms = ((now_ms).wrapping_add((((*(soc)).rx).defrag).timeout_ms));
    }
    qdf_spin_unlock_bh((((&raw mut (((*(soc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock));
    {
        waitlist_elem = (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_first;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_rx_tid_defrag = tmp; waitlist_elem = __v; __v }; }
            if !(((!(waitlist_elem).is_null()) && (({ { let __v: *mut dp_rx_tid_defrag = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next; tmp = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_2; }
            let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
            let mut temp_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
            qdf_spin_lock_bh((((&raw mut (*(waitlist_elem)).defrag_tid_lock)) as *mut qdf_spinlock), ((b"dp_rx_defrag_waitlist_flush\0".as_ptr()) as *const u8));
            {
                if ((((*(waitlist_elem)).defrag_waitlist_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag))) {
                    ((*(((*(waitlist_elem)).defrag_waitlist_elem).tqe_next)).defrag_waitlist_elem).tqe_prev = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev;
                } else {
                    (*((((&raw mut (temp_list))) as *mut __anon_rec_bc89e8909ca8))).tqh_last = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev;
                }
                (*(((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev)) = ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next;
                {
                    ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
                }
                {
                    ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_rx_tid_defrag);
                }
            }
            txrx_peer = (*(waitlist_elem)).defrag_peer;
            qdf_spin_unlock_bh((((&raw mut (*(waitlist_elem)).defrag_tid_lock)) as *mut qdf_spinlock));
            temp_peer = dp_txrx_peer_get_ref_by_id(soc, (*(txrx_peer)).peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
            if ((temp_peer) == (txrx_peer)) {
                qdf_spin_lock_bh((((&raw mut (*(waitlist_elem)).defrag_tid_lock)) as *mut qdf_spinlock), ((b"dp_rx_defrag_waitlist_flush\0".as_ptr()) as *const u8));
                dp_rx_reorder_flush_frag(txrx_peer, (((*(waitlist_elem)).tid) as u32));
                qdf_spin_unlock_bh((((&raw mut (*(waitlist_elem)).defrag_tid_lock)) as *mut qdf_spinlock));
            }
            if !(temp_peer).is_null() {
                dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
            }
        }
    }
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag_waitlist_add(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) {
    let mut psoc: *mut dp_soc = (*((*((*(txrx_peer)).vdev)).pdev)).soc;
    let mut waitlist_elem: *mut dp_rx_tid_defrag = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Adding TID %u to waitlist for peer %pK with peer_id = %d \0".as_ptr()) as *const u8), tid, txrx_peer, (((*(txrx_peer)).peer_id) as i32));
    qdf_spin_lock_bh((((&raw mut (((*(psoc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock), ((b"dp_rx_defrag_waitlist_add\0".as_ptr()) as *const u8));
    if (((*((((&raw mut (((*(psoc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag))) {
        (((*(psoc)).rx).defrag).next_flush_ms = (*(waitlist_elem)).defrag_timeout_ms;
    }
    {
        ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
        ((*(waitlist_elem)).defrag_waitlist_elem).tqe_prev = (*((((&raw mut (((*(psoc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_last;
        (*((*((((&raw mut (((*(psoc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_last)) = waitlist_elem;
        (*((((&raw mut (((*(psoc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_last = (((&raw mut ((*(waitlist_elem)).defrag_waitlist_elem).tqe_next)) as *mut *mut dp_rx_tid_defrag);
    }
    {
        if core::hint::likely(!(psoc).is_null()) {
            { let __lp = ((&raw mut (((*(psoc)).stats).rx).rx_frag_wait)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    qdf_spin_unlock_bh((((&raw mut (((*(psoc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock));
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag_waitlist_remove(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) {
    let mut pdev: *mut dp_pdev = (*((*(txrx_peer)).vdev)).pdev;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut waitlist_elm: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    let mut tmp: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Removing TID %u to waitlist for peer %pK peer_id = %d \0".as_ptr()) as *const u8), tid, txrx_peer, (((*(txrx_peer)).peer_id) as i32));
    if ((tid) >= ((((17 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TID out of bounds: %d\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_waitlist_remove\0".as_ptr()) as *const u8), tid);
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_defrag_waitlist_remove\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_defrag.c\0".as_ptr()) as *mut u8), (285 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
    }
    qdf_spin_lock_bh((((&raw mut (((*(soc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock), ((b"dp_rx_defrag_waitlist_remove\0".as_ptr()) as *const u8));
    {
        waitlist_elm = (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_rx_tid_defrag = tmp; waitlist_elm = __v; __v }; }
            if !(((!(waitlist_elm).is_null()) && (({ { let __v: *mut dp_rx_tid_defrag = ((*(waitlist_elm)).defrag_waitlist_elem).tqe_next; tmp = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            let mut peer_on_waitlist: *mut dp_txrx_peer = (*(waitlist_elm)).defrag_peer;
            if ((((peer_on_waitlist) == (txrx_peer))) && ((((((*(waitlist_elm)).tid) as u32)) == (tid)))) {
                {
                    if ((((*(waitlist_elm)).defrag_waitlist_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag))) {
                        ((*(((*(waitlist_elm)).defrag_waitlist_elem).tqe_next)).defrag_waitlist_elem).tqe_prev = ((*(waitlist_elm)).defrag_waitlist_elem).tqe_prev;
                    } else {
                        (*((((&raw mut (((*(soc)).rx).defrag).waitlist)) as *mut __anon_rec_dedf9b230133))).tqh_last = ((*(waitlist_elm)).defrag_waitlist_elem).tqe_prev;
                    }
                    (*(((*(waitlist_elm)).defrag_waitlist_elem).tqe_prev)) = ((*(waitlist_elm)).defrag_waitlist_elem).tqe_next;
                    {
                        ((*(waitlist_elm)).defrag_waitlist_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
                    }
                    {
                        ((*(waitlist_elm)).defrag_waitlist_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_rx_tid_defrag);
                    }
                }
                {
                    if core::hint::likely(!(soc).is_null()) {
                        { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frag_wait)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (((*(soc)).rx).defrag).defrag_lock)) as *mut qdf_spinlock));
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag_fraglist_insert(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32, mut head_addr: *mut *mut sk_buff, mut tail_addr: *mut *mut sk_buff, mut frag: *mut sk_buff, mut all_frag_present: *mut u8) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut prev: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cur: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head_fragno: u16 = 0 as u16;
    let mut cur_fragno: u16 = 0 as u16;
    let mut next_fragno: u16 = 0 as u16;
    let mut last_morefrag: u8 = 0 as u8;
    let mut count: u8 = 0 as u8;
    let mut rx_tid: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    let mut rx_desc_info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_insert_fail: {
        '__lbl_insert_done: {
            soc = (*((*((*(txrx_peer)).vdev)).pdev)).soc;
            prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            last_morefrag = (((1 as i32)) as u8);
            count = (0 as u8);
            rx_tid = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
            (*(all_frag_present)) = (0 as u8);
            rx_desc_info = qdf_nbuf_data(frag);
            cur_fragno = ((dp_rx_frag_get_mpdu_frag_number(soc, rx_desc_info)) as u16);
            __qdf_trace_noop((((69 as i32)) as u32), ((b"cur_fragno %d\0".as_ptr()) as *const u8), ((cur_fragno) as i32));
            if (!(!((*(head_addr))).is_null())) {
                (*(head_addr)) = { let __lp = (tail_addr) as *mut *mut sk_buff; let __v: *mut sk_buff = frag; *__lp = __v; __v };
                qdf_nbuf_set_next((*(tail_addr)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                (*(rx_tid)).curr_frag_num = ((cur_fragno) as u32);
                break '__lbl_insert_done;
            }
            if ((((cur_fragno) as u32)) > ((*(rx_tid)).curr_frag_num)) {
                qdf_nbuf_set_next((*(tail_addr)), frag);
                (*(tail_addr)) = frag;
                qdf_nbuf_set_next((*(tail_addr)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                (*(rx_tid)).curr_frag_num = ((cur_fragno) as u32);
            } else {
                cur = (*(head_addr));
                rx_desc_info = qdf_nbuf_data(cur);
                head_fragno = ((dp_rx_frag_get_mpdu_frag_number(soc, rx_desc_info)) as u16);
                if ((((cur_fragno) as i32)) == (((head_fragno) as i32))) {
                    dp_rx_nbuf_free(frag);
                    break '__lbl_insert_fail;
                } else {
                    if ((((head_fragno) as i32)) > (((cur_fragno) as i32))) {
                        qdf_nbuf_set_next(frag, cur);
                        cur = frag;
                        (*(head_addr)) = frag;
                    } else {
                        '__kf_loop_1: while ((((((cur_fragno) as i32)) > (((head_fragno) as i32)))) && (!(cur).is_null())) {
                            prev = cur;
                            cur = qdf_nbuf_next(cur);
                            if !(cur).is_null() {
                                rx_desc_info = qdf_nbuf_data(cur);
                                head_fragno = ((dp_rx_frag_get_mpdu_frag_number(soc, rx_desc_info)) as u16);
                            }
                        }
                        if ((((cur_fragno) as i32)) == (((head_fragno) as i32))) {
                            dp_rx_nbuf_free(frag);
                            break '__lbl_insert_fail;
                        }
                        qdf_nbuf_set_next(prev, frag);
                        qdf_nbuf_set_next(frag, cur);
                    }
                }
            }
            next = qdf_nbuf_next((*(head_addr)));
            rx_desc_info = qdf_nbuf_data((*(tail_addr)));
            last_morefrag = dp_rx_frag_get_more_frag_bit(soc, rx_desc_info);
            if (!((last_morefrag) != 0)) {
                '__kf_loop_2: loop {
                    '__kf_dw_2: {
                        rx_desc_info = qdf_nbuf_data(next);
                        next_fragno = ((dp_rx_frag_get_mpdu_frag_number(soc, rx_desc_info)) as u16);
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                        if ((((next_fragno) as i32)) != (((count) as i32))) {
                            break '__kf_loop_2;
                        }
                        next = qdf_nbuf_next(next);
                    }
                    if !(!(next).is_null()) { break '__kf_loop_2; }
                }
                if (!(!(next).is_null())) {
                    (*(all_frag_present)) = (((1 as i32)) as u8);
                    return (0 as u32);
                } else {
                }
            }
        } // label: insert_done
        return (0 as u32);
    } // label: insert_fail
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 429
unsafe extern "C" fn dp_rx_defrag_tkip_decap(mut soc: *mut dp_soc, mut msdu: *mut sk_buff, mut hdrlen: u16) -> u32 {
    let mut ivp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut orig_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_desc_len: i32 = (((*(soc)).rx_pkt_tlv_size) as i32);
    orig_hdr = (qdf_nbuf_data(msdu)).wrapping_offset((rx_desc_len) as isize);
    ivp = (orig_hdr).wrapping_offset((((hdrlen) as i32)) as isize);
    if (!(((((((*(ivp).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0)) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"IEEE80211_WEP_EXTIV is missing in TKIP fragment\0".as_ptr()) as *const u8));
        return (((45 as i32)) as u32);
    }
    qdf_nbuf_trim_tail(msdu, (((dp_f_tkip).ic_trailer) as u64));
    return (0 as u32);
}

// source line 462
unsafe extern "C" fn dp_rx_defrag_ccmp_demic(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut hdrlen: u16) -> u32 {
    let mut ivp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut orig_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_desc_len: i32 = (((*(soc)).rx_pkt_tlv_size) as i32);
    orig_hdr = (qdf_nbuf_data(nbuf)).wrapping_offset((rx_desc_len) as isize);
    ivp = (orig_hdr).wrapping_offset((((hdrlen) as i32)) as isize);
    if (!(((((((*(ivp).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0)) {
        return (((45 as i32)) as u32);
    }
    qdf_nbuf_trim_tail(nbuf, (((dp_f_ccmp).ic_trailer) as u64));
    return (0 as u32);
}

// source line 491
unsafe extern "C" fn dp_rx_defrag_ccmp_decap(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut hdrlen: u16) -> u32 {
    let mut ivp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut origHdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_desc_len: i32 = (((*(soc)).rx_pkt_tlv_size) as i32);
    origHdr = (qdf_nbuf_data(nbuf)).wrapping_offset((rx_desc_len) as isize);
    ivp = (origHdr).wrapping_offset((((hdrlen) as i32)) as isize);
    if (!(((((((*(ivp).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0)) {
        return (((45 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 516
unsafe extern "C" fn dp_rx_defrag_wep_decap(mut soc: *mut dp_soc, mut msdu: *mut sk_buff, mut hdrlen: u16) -> u32 {
    let mut origHdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_desc_len: i32 = (((*(soc)).rx_pkt_tlv_size) as i32);
    origHdr = (qdf_nbuf_data(msdu)).wrapping_offset((rx_desc_len) as isize);
    qdf_mem_move((((origHdr).wrapping_offset(((((dp_f_wep).ic_header) as i32)) as isize)) as *mut core::ffi::c_void), ((origHdr) as *const core::ffi::c_void), ((hdrlen) as u32));
    qdf_nbuf_trim_tail(msdu, (((dp_f_wep).ic_trailer) as u64));
    return (0 as u32);
}

// source line 538
unsafe extern "C" fn dp_rx_defrag_hdrsize(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) -> u16 {
    let mut rx_tlv_hdr: *mut u8 = qdf_nbuf_data(nbuf);
    let mut size: u16 = (((24u64)) as u16);
    let mut fc: u16 = (0 as u16);
    let mut to_ds: u32 = 0 as u32;
    let mut fr_ds: u32 = 0 as u32;
    let mut frm_ctrl_valid: u8 = 0 as u8;
    let mut frm_ctrl_field: u16 = 0 as u16;
    to_ds = hal_rx_mpdu_get_to_ds((*(soc)).hal_soc, rx_tlv_hdr);
    fr_ds = hal_rx_mpdu_get_fr_ds((*(soc)).hal_soc, rx_tlv_hdr);
    frm_ctrl_valid = hal_rx_get_mpdu_frame_control_valid((*(soc)).hal_soc, rx_tlv_hdr);
    frm_ctrl_field = hal_rx_get_frame_ctrl_field((*(soc)).hal_soc, rx_tlv_hdr);
    if (((to_ds) != 0) && ((fr_ds) != 0)) {
        { let __old = size; let __nv = __old.wrapping_add((((6 as i32)) as u16)); size = __nv; __nv };
    }
    if (frm_ctrl_valid) != 0 {
        fc = frm_ctrl_field;
        if ((((((((fc) as i32)) & ((255 as i32)))) & ((140 as i32)))) == ((136 as i32))) {
            { let __old = size; let __nv = __old.wrapping_add((((2u64)) as u16)); size = __nv; __nv };
            if (((((((((fc) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) & ((128 as i32)))) != 0 {
                { let __old = size; let __nv = __old.wrapping_add((((4u64)) as u16)); size = __nv; __nv };
            }
        }
    }
    return size;
}

// source line 581
unsafe extern "C" fn dp_rx_defrag_michdr(mut wh0: *const ieee80211_frame, mut hdr: *mut u8) {
    let mut wh: *const ieee80211_frame_addr4 = ((wh0) as *const ieee80211_frame_addr4);
    match (((((((*((((&raw const (*(wh)).i_fc)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) as i128) {
        0 => '__kf_sw_1: {
            qdf_mem_copy(((hdr) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr1)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((hdr).wrapping_offset(((6 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr2)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_mem_copy(((hdr) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr3)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((hdr).wrapping_offset(((6 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr2)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_mem_copy(((hdr) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr1)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((hdr).wrapping_offset(((6 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr3)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_mem_copy(((hdr) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr3)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((hdr).wrapping_offset(((6 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw const (*(wh)).i_addr4)) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    if ((((((*((((&raw const (*(wh)).i_fc)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 {
        if (((((((*((((&raw const (*(wh)).i_fc)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) == ((3 as i32))) {
            let mut qwh: *const ieee80211_qosframe_addr4 = ((wh) as *const ieee80211_qosframe_addr4);
            (*(hdr).wrapping_offset(((12 as i32)) as isize)) = (((((((*((((&raw const (*(qwh)).i_qos)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
        } else {
            let mut qwh: *const ieee80211_qosframe = ((wh) as *const ieee80211_qosframe);
            (*(hdr).wrapping_offset(((12 as i32)) as isize)) = (((((((*((((&raw const (*(qwh)).i_qos)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
        }
    } else {
        (*(hdr).wrapping_offset(((12 as i32)) as isize)) = (0 as u8);
    }
    (*(hdr).wrapping_offset(((13 as i32)) as isize)) = { let __lp = (((hdr).wrapping_offset(((14 as i32)) as isize))) as *mut u8; let __v: u8 = { let __lp = (((hdr).wrapping_offset(((15 as i32)) as isize))) as *mut u8; let __v: u8 = (0 as u8); *__lp = __v; __v }; *__lp = __v; __v };
}

// source line 646
unsafe extern "C" fn dp_rx_defrag_mic(mut soc: *mut dp_soc, mut key: *const u8, mut wbuf: *mut sk_buff, mut off: u16, mut data_len: u16, mut mic: *mut u8) -> u32 {
    let mut hdr: [u8; 16] = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut l: u32 = 0 as u32;
    let mut r: u32 = 0 as u32;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut space: u32 = 0 as u32;
    let mut rx_desc_len: i32 = (((*(soc)).rx_pkt_tlv_size) as i32);
    dp_rx_defrag_michdr((((((qdf_nbuf_data(wbuf)).wrapping_offset((rx_desc_len) as isize)) as *mut ieee80211_frame)) as *const ieee80211_frame), (((&raw mut (hdr))) as *mut u8));
    l = dp_rx_get_le32(key);
    r = dp_rx_get_le32((key).wrapping_offset(((4 as i32)) as isize));
    { let __old = l; let __nv = (__old ^ (dp_rx_get_le32((((((&raw mut (hdr))) as *mut u8)) as *const u8)))); l = __nv; __nv };
    {
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
    }
    { let __old = l; let __nv = (__old ^ (dp_rx_get_le32((((((((((&raw mut (hdr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const u8)))); l = __nv; __nv };
    {
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
    }
    { let __old = l; let __nv = (__old ^ (dp_rx_get_le32((((((((((&raw mut (hdr))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const u8)))); l = __nv; __nv };
    {
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
    }
    { let __old = l; let __nv = (__old ^ (dp_rx_get_le32((((((((((&raw mut (hdr))) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as *mut u8)) as *const u8)))); l = __nv; __nv };
    {
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
    }
    data = (((qdf_nbuf_data(wbuf)).wrapping_offset((((off) as i32)) as isize)) as *const u8);
    space = ((((qdf_nbuf_len(wbuf)).wrapping_sub(((off) as u64)))) as u32);
    {
        '__kf_loop_1: loop {
            if ((space) > (((data_len) as u32))) {
                space = ((data_len) as u32);
            }
            '__kf_loop_2: while ((((space) as u64)) >= ((4u64))) {
                { let __old = l; let __nv = (__old ^ (dp_rx_get_le32(data))); l = __nv; __nv };
                {
                    { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                    { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                    { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                    { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                }
                { let __old = data; let __nv = __old.wrapping_offset(((4u64)) as isize); data = __nv; __nv };
                { let __old = space; let __nv = __old.wrapping_sub((((4u64)) as u32)); space = __nv; __nv };
                { let __old = data_len; let __nv = __old.wrapping_sub((((4u64)) as u16)); data_len = __nv; __nv };
            }
            if ((((data_len) as u64)) < ((4u64))) {
                break '__kf_loop_1;
            }
            wbuf = qdf_nbuf_next(wbuf);
            if (!(!(wbuf).is_null())) {
                return (((45 as i32)) as u32);
            }
            if ((space) != ((0 as u32))) {
                let mut data_next: *const u8 = (((qdf_nbuf_data(wbuf)).wrapping_offset((((off) as i32)) as isize)) as *const u8);
                if ((qdf_nbuf_len(wbuf)) < ((((4u64)).wrapping_sub(((space) as u64))))) {
                    return (((45 as i32)) as u32);
                }
                match ((space) as i128) {
                    1 => '__kf_sw_3: {
                        { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((*(data).wrapping_offset(((0 as i32)) as isize)), (*(data_next).wrapping_offset(((0 as i32)) as isize)), (*(data_next).wrapping_offset(((1 as i32)) as isize)), (*(data_next).wrapping_offset(((2 as i32)) as isize))))); l = __nv; __nv };
                        data = (data_next).wrapping_offset(((3 as i32)) as isize);
                        space = ((((((qdf_nbuf_len(wbuf)).wrapping_sub(((off) as u64)))).wrapping_sub((((3 as i32)) as u64)))) as u32);
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((*(data).wrapping_offset(((0 as i32)) as isize)), (*(data).wrapping_offset(((1 as i32)) as isize)), (*(data_next).wrapping_offset(((0 as i32)) as isize)), (*(data_next).wrapping_offset(((1 as i32)) as isize))))); l = __nv; __nv };
                        data = (data_next).wrapping_offset(((2 as i32)) as isize);
                        space = ((((((qdf_nbuf_len(wbuf)).wrapping_sub(((off) as u64)))).wrapping_sub((((2 as i32)) as u64)))) as u32);
                        break '__kf_sw_3;
                    },
                    3 => '__kf_sw_3: {
                        { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((*(data).wrapping_offset(((0 as i32)) as isize)), (*(data).wrapping_offset(((1 as i32)) as isize)), (*(data).wrapping_offset(((2 as i32)) as isize)), (*(data_next).wrapping_offset(((0 as i32)) as isize))))); l = __nv; __nv };
                        data = (data_next).wrapping_offset(((1 as i32)) as isize);
                        space = ((((((qdf_nbuf_len(wbuf)).wrapping_sub(((off) as u64)))).wrapping_sub((((1 as i32)) as u64)))) as u32);
                        break '__kf_sw_3;
                    },
                    _ => {}
                }
                {
                    { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                    { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                    { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                    { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
                    { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
                }
                { let __old = data_len; let __nv = __old.wrapping_sub((((4u64)) as u16)); data_len = __nv; __nv };
            } else {
                data = (((qdf_nbuf_data(wbuf)).wrapping_offset((((off) as i32)) as isize)) as *const u8);
                space = ((((qdf_nbuf_len(wbuf)).wrapping_sub(((off) as u64)))) as u32);
            }
        }
    }
    match ((((data_len) as i32)) as i128) {
        0 => '__kf_sw_4: {
            { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((((90 as i32)) as u8), (0 as u8), (0 as u8), (0 as u8)))); l = __nv; __nv };
            break '__kf_sw_4;
        },
        1 => '__kf_sw_4: {
            { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((*(data).wrapping_offset(((0 as i32)) as isize)), (((90 as i32)) as u8), (0 as u8), (0 as u8)))); l = __nv; __nv };
            break '__kf_sw_4;
        },
        2 => '__kf_sw_4: {
            { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((*(data).wrapping_offset(((0 as i32)) as isize)), (*(data).wrapping_offset(((1 as i32)) as isize)), (((90 as i32)) as u8), (0 as u8)))); l = __nv; __nv };
            break '__kf_sw_4;
        },
        3 => '__kf_sw_4: {
            { let __old = l; let __nv = (__old ^ (dp_rx_get_le32_split((*(data).wrapping_offset(((0 as i32)) as isize)), (*(data).wrapping_offset(((1 as i32)) as isize)), (*(data).wrapping_offset(((2 as i32)) as isize)), (((90 as i32)) as u8)))); l = __nv; __nv };
            break '__kf_sw_4;
        },
        _ => {}
    }
    {
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
    }
    {
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (17 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_xswap(l))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotl(l, (3 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
        { let __old = r; let __nv = (__old ^ (dp_rx_rotr(l, (2 as i32)))); r = __nv; __nv };
        { let __old = l; let __nv = __old.wrapping_add(r); l = __nv; __nv };
    }
    dp_rx_put_le32(mic, l);
    dp_rx_put_le32((mic).wrapping_offset(((4 as i32)) as isize), r);
    return (0 as u32);
}

// source line 771
unsafe extern "C" fn dp_rx_defrag_tkip_demic(mut soc: *mut dp_soc, mut key: *const u8, mut msdu: *mut sk_buff, mut hdrlen: u16) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pktlen: u32 = (0 as u32);
    let mut prev_data_len: u32 = 0 as u32;
    let mut mic: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut mic0: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut prev: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut prev0: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len0: u8 = (0 as u8);
    next = msdu;
    prev0 = msdu;
    '__kf_loop_1: while !(next).is_null() {
        { let __old = pktlen; let __nv = __old.wrapping_add(((((qdf_nbuf_len(next)).wrapping_sub(((hdrlen) as u64)))) as u32)); pktlen = __nv; __nv };
        prev = next;
        __qdf_trace_noop((((69 as i32)) as u32), ((b"pktlen %u\0".as_ptr()) as *const u8), ((((qdf_nbuf_len(next)).wrapping_sub(((hdrlen) as u64)))) as u32));
        next = qdf_nbuf_next(next);
        if ((!(next).is_null()) && ((!(!(qdf_nbuf_next(next)).is_null())))) {
            prev0 = prev;
        }
    }
    if (!(!(prev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s Defrag chaining failed !\n\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_tkip_demic\0".as_ptr()) as *const u8));
        return (((45 as i32)) as u32);
    }
    prev_data_len = ((((qdf_nbuf_len(prev)).wrapping_sub(((hdrlen) as u64)))) as u32);
    if ((prev_data_len) < ((((dp_f_tkip).ic_miclen) as u32))) {
        if ((prev0) == (prev)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s Fragments don't have MIC header !\n\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_tkip_demic\0".as_ptr()) as *const u8));
            return (((45 as i32)) as u32);
        }
        len0 = (((((((dp_f_tkip).ic_miclen) as i32)).wrapping_sub(((((prev_data_len) as u8)) as i32)))) as u8);
        qdf_nbuf_copy_bits(prev0, ((((qdf_nbuf_len(prev0)).wrapping_sub(((len0) as u64)))) as u32), ((len0) as u32), (((((&raw mut (mic0))) as *mut u8)) as *mut core::ffi::c_void));
        qdf_nbuf_trim_tail(prev0, ((len0) as u64));
    }
    qdf_nbuf_copy_bits(prev, ((((qdf_nbuf_len(prev)).wrapping_sub((((((((dp_f_tkip).ic_miclen) as i32)).wrapping_sub(((len0) as i32)))) as u64)))) as u32), (((((((dp_f_tkip).ic_miclen) as i32)).wrapping_sub(((len0) as i32)))) as u32), (((((((((&raw mut (mic0))) as *mut u8)).wrapping_offset((len0) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    qdf_nbuf_trim_tail(prev, (((((((dp_f_tkip).ic_miclen) as i32)).wrapping_sub(((len0) as i32)))) as u64));
    { let __old = pktlen; let __nv = __old.wrapping_sub((((dp_f_tkip).ic_miclen) as u32)); pktlen = __nv; __nv };
    if ((((((qdf_nbuf_len(prev)).wrapping_sub(((hdrlen) as u64)))) == ((0 as u64)))) && (((prev) != (msdu)))) {
        dp_rx_nbuf_free(prev);
        qdf_nbuf_set_next(prev0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    }
    status = dp_rx_defrag_mic(soc, key, msdu, hdrlen, ((pktlen) as u16), (((&raw mut (mic))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (qdf_mem_cmp((((((&raw mut (mic))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (mic0))) as *mut u8)) as *const core::ffi::c_void), (((dp_f_tkip).ic_miclen) as u64))) != 0 {
        return (((45 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 847
unsafe extern "C" fn dp_rx_frag_pull_hdr(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut hdrsize: u16) {
    hal_rx_print_pn((*(soc)).hal_soc, qdf_nbuf_data(nbuf));
    qdf_nbuf_pull_head(nbuf, (((((((*(soc)).rx_pkt_tlv_size) as i32)).wrapping_add(((hdrsize) as i32)))) as u64));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"final pktlen %d .11len %d\0".as_ptr()) as *const u8), ((qdf_nbuf_len(nbuf)) as u32), ((hdrsize) as i32));
}

// source line 867
unsafe extern "C" fn dp_rx_defrag_pn_check(mut soc: *mut dp_soc, mut msdu: *mut sk_buff, mut cur_pn128: *mut u64, mut prev_pn128: *mut u64) -> i32 {
    let mut out_of_order: i32 = (0 as i32);
    hal_rx_tlv_get_pn_num((*(soc)).hal_soc, qdf_nbuf_data(msdu), cur_pn128);
    if (((*(cur_pn128).wrapping_offset(((1 as i32)) as isize))) == ((*(prev_pn128).wrapping_offset(((1 as i32)) as isize)))) {
        out_of_order = (((((((*(cur_pn128).wrapping_offset(((0 as i32)) as isize))).wrapping_sub((*(prev_pn128).wrapping_offset(((0 as i32)) as isize))))) != ((((1 as i32)) as u64)))) as i32);
    } else {
        out_of_order = (((((((*(cur_pn128).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(prev_pn128).wrapping_offset(((1 as i32)) as isize))))) != ((((1 as i32)) as u64)))) as i32);
    }
    return out_of_order;
}

// source line 894
unsafe extern "C" fn dp_rx_construct_fraglist(mut txrx_peer: *mut dp_txrx_peer, mut tid: i32, mut head: *mut sk_buff, mut hdrsize: u16) -> i32 {
    let mut soc: *mut dp_soc = (*((*((*(txrx_peer)).vdev)).pdev)).soc;
    let mut msdu: *mut sk_buff = qdf_nbuf_next(head);
    let mut rx_nbuf: *mut sk_buff = msdu;
    let mut rx_tid: *mut dp_rx_tid_defrag = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
    let mut len: u32 = (0 as u32);
    let mut cur_pn128: [u64; 2] = { let mut __init: [u64; 2] = core::mem::zeroed();
__init[0] = (0 as u64);
__init[1] = (0 as u64);
__init };
    let mut prev_pn128: [u64; 2] = core::mem::zeroed::<[u64; 2]>();
    let mut out_of_order: i32 = (0 as i32);
    let mut index: i32 = 0 as i32;
    let mut needs_pn_check: i32 = (0 as i32);
    let mut sec_type: u32 = 0 as u32;
    (*((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(rx_tid)).pn128)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(rx_tid)).pn128)) as *mut u64)).wrapping_offset(((1 as i32)) as isize));
    index = (if (hal_rx_msdu_is_wlan_mcast((*(soc)).hal_soc, msdu)) != 0 { (0 as i32) } else { (1 as i32) });
    sec_type = ((*((((&raw mut (*(txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((index) as isize))).sec_type;
    if (!(((((((((sec_type) == ((0 as u32)))) || (((sec_type) == ((((1 as i32)) as u32)))))) || (((sec_type) == ((((2 as i32)) as u32)))))) || (((sec_type) == ((((3 as i32)) as u32))))))) {
        needs_pn_check = (1 as i32);
    }
    '__kf_loop_1: while !(msdu).is_null() {
        if core::hint::likely((needs_pn_check) != 0) {
            out_of_order = dp_rx_defrag_pn_check(soc, msdu, (((((((&raw mut (cur_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64), (((((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64));
        }
        if core::hint::unlikely((out_of_order) != 0) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cur_pn128[0] 0x%llx cur_pn128[1] 0x%llx prev_pn128[0] 0x%llx prev_pn128[1] 0x%llx\0".as_ptr()) as *const u8), ((b"dp_rx_construct_fraglist\0".as_ptr()) as *const u8), (*((((&raw mut (cur_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (cur_pn128))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (16 as i32);
        }
        (*((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (cur_pn128))) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (prev_pn128))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (cur_pn128))) as *mut u64)).wrapping_offset(((1 as i32)) as isize));
        if (hal_rx_msdu_is_wlan_mcast((*(soc)).hal_soc, msdu)) != 0 {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Dropping multicast/broadcast fragments\0".as_ptr()) as *const u8));
            return (16 as i32);
        }
        if (((((((((*(soc)).rx_pkt_tlv_size) as i32)).wrapping_add(((hdrsize) as i32)))) as u64)) > (qdf_nbuf_len(msdu))) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdrsize %u exceeds frag len %u\0".as_ptr()) as *const u8), ((b"dp_rx_construct_fraglist\0".as_ptr()) as *const u8), ((hdrsize) as i32), ((qdf_nbuf_len(msdu)) as u32));
            return (16 as i32);
        }
        dp_rx_frag_pull_hdr(soc, msdu, hdrsize);
        { let __old = len; let __nv = __old.wrapping_add(((qdf_nbuf_len(msdu)) as u32)); len = __nv; __nv };
        msdu = qdf_nbuf_next(msdu);
    }
    qdf_nbuf_append_ext_list(head, rx_nbuf, ((len) as u64));
    qdf_nbuf_set_next(head, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    qdf_nbuf_set_is_frag(head, (((1 as i32)) as u8));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"head len %d ext len %d data len %d \0".as_ptr()) as *const u8), ((qdf_nbuf_len(head)) as u32), ((qdf_nbuf_len(rx_nbuf)) as u32), (*(head)).data_len);
    return (0 as i32);
}

// source line 982
unsafe extern "C" fn dp_rx_defrag_err(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) {
    let mut tops: *mut ol_if_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_if_ops);
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut rx_desc_len: i32 = (((*((*(pdev)).soc)).rx_pkt_tlv_size) as i32);
    let mut orig_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut mic_failure_info: cdp_rx_mic_err_info = core::mem::zeroed::<cdp_rx_mic_err_info>();
    orig_hdr = (qdf_nbuf_data(nbuf)).wrapping_offset((rx_desc_len) as isize);
    wh = ((orig_hdr) as *mut ieee80211_frame);
    qdf_copy_macaddr((((&raw mut (mic_failure_info).da_mac_addr)) as *mut qdf_mac_addr), (((((((&raw mut (*(wh)).i_addr1)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_copy_macaddr((((&raw mut (mic_failure_info).ta_mac_addr)) as *mut qdf_mac_addr), (((((((&raw mut (*(wh)).i_addr2)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (mic_failure_info).key_id = (0 as u8);
    (mic_failure_info).multicast = ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0;
    qdf_mem_zero((((((&raw mut (mic_failure_info).tsc)) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    (mic_failure_info).frame_type = (0 as u8);
    (mic_failure_info).data = ((wh) as *mut u8);
    (mic_failure_info).vdev_id = (((*(vdev)).vdev_id) as u16);
    tops = ((*((*(pdev)).soc)).cdp_soc).ol_ops;
    if ((*(tops)).rx_mic_error).is_some() {
        (((*(tops)).rx_mic_error).unwrap_unchecked())((*((*(pdev)).soc)).ctrl_psoc, (*(pdev)).pdev_id, (((&raw mut (mic_failure_info))) as *mut cdp_rx_mic_err_info));
    }
}

// source line 1026
unsafe extern "C" fn dp_rx_defrag_nwifi_to_8023(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut tid: i32, mut nbuf: *mut sk_buff, mut hdrsize: u16) {
    let mut llchdr: *mut llc_snap_hdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llc_snap_hdr_t);
    let mut eth_hdr: *mut ethernet_hdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ethernet_hdr_t);
    let mut ether_type: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut fc: u16 = (0 as u16);
    let mut mac_addr: dp_align_mac_addr = core::mem::zeroed::<dp_align_mac_addr>();
    let mut rx_desc_info: *mut u8 = ((__qdf_mem_malloc((((*(soc)).rx_pkt_tlv_size) as u64), ((b"dp_rx_defrag_nwifi_to_8023\0".as_ptr()) as *const u8), (((1034 as i32)) as u32))) as *mut u8);
    let mut rx_tid: *mut dp_rx_tid_defrag = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
    let mut wh: ieee80211_frame_addr4 = { let mut __init: ieee80211_frame_addr4 = core::mem::zeroed();
__init };
    hal_rx_tlv_get_pn_num((*(soc)).hal_soc, qdf_nbuf_data(nbuf), (((&raw mut (*(rx_tid)).pn128)) as *mut u64));
    hal_rx_print_pn((*(soc)).hal_soc, qdf_nbuf_data(nbuf));
    if (!(!(rx_desc_info).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory alloc failed ! \0".as_ptr()) as *const u8), ((b"dp_rx_defrag_nwifi_to_8023\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    qdf_mem_zero((((((&raw mut (wh))) as *mut ieee80211_frame_addr4)) as *mut core::ffi::c_void), (((30u64)) as u32));
    if hal_rx_get_mpdu_mac_ad4_valid((*(soc)).hal_soc, qdf_nbuf_data(nbuf)) {
        qdf_mem_copy((((((&raw mut (wh))) as *mut ieee80211_frame_addr4)) as *mut core::ffi::c_void), (((qdf_nbuf_data(nbuf)).wrapping_offset(((((*(soc)).rx_pkt_tlv_size) as i32)) as isize)) as *const core::ffi::c_void), ((hdrsize) as u32));
    }
    qdf_mem_copy(((rx_desc_info) as *mut core::ffi::c_void), ((qdf_nbuf_data(nbuf)) as *const core::ffi::c_void), (((*(soc)).rx_pkt_tlv_size) as u32));
    llchdr = ((((qdf_nbuf_data(nbuf)).wrapping_offset(((((*(soc)).rx_pkt_tlv_size) as i32)) as isize)).wrapping_offset((((hdrsize) as i32)) as isize)) as *mut llc_snap_hdr_t);
    qdf_mem_copy((((((&raw mut (ether_type))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(llchdr)).ethertype)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
    qdf_nbuf_pull_head(nbuf, (((((((((((*(soc)).rx_pkt_tlv_size) as i32)).wrapping_add(((hdrsize) as i32)))) as u64)).wrapping_add((8u64)))).wrapping_sub((14u64))));
    eth_hdr = ((qdf_nbuf_data(nbuf)) as *mut ethernet_hdr_t);
    if (hal_rx_get_mpdu_frame_control_valid((*(soc)).hal_soc, rx_desc_info)) != 0 {
        fc = hal_rx_get_frame_ctrl_field((*(soc)).hal_soc, rx_desc_info);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Frame control type: 0x%x\0".as_ptr()) as *const u8), ((fc) as i32));
    match ((((((((((fc) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) & ((3 as i32)))) as i128) {
        0 => '__kf_sw_1: {
            hal_rx_mpdu_get_addr1((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            hal_rx_mpdu_get_addr2((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hal_rx_mpdu_get_addr3((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            hal_rx_mpdu_get_addr2((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            hal_rx_mpdu_get_addr1((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            hal_rx_mpdu_get_addr3((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            hal_rx_mpdu_get_addr3((*(soc)).hal_soc, rx_desc_info, (((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(eth_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (wh).i_addr4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown frame control type: 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_nwifi_to_8023\0".as_ptr()) as *const u8), ((fc) as i32));
        },
    }
    qdf_mem_copy((((((&raw mut (*(eth_hdr)).ethertype)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ether_type))) as *mut u8)) as *const core::ffi::c_void), (((2u64)) as u32));
    qdf_nbuf_push_head(nbuf, (((*(soc)).rx_pkt_tlv_size) as u64));
    qdf_mem_copy(((qdf_nbuf_data(nbuf)) as *mut core::ffi::c_void), ((rx_desc_info) as *const core::ffi::c_void), (((*(soc)).rx_pkt_tlv_size) as u32));
    __qdf_mem_free(((rx_desc_info) as *mut core::ffi::c_void));
}

// source line 1135
#[inline(always)]
unsafe extern "C" fn dp_rx_defrag_deliver(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32, mut head: *mut sk_buff) {
    let mut vdev: *mut dp_vdev = (*(txrx_peer)).vdev;
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    let mut deliver_list_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut deliver_list_tail: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rx_tlv_hdr: *mut u8 = qdf_nbuf_data(head);
    __anon_rec_32cab81bb447::__bf_set_vdev_id((((&raw mut ((*((((((&raw mut (*(head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((*(vdev)).vdev_id) as u16));
    qdf_nbuf_set_tid_val(head, ((tid) as u8));
    qdf_nbuf_pull_head(head, (((*(soc)).rx_pkt_tlv_size) as u64));
    {
        if (!(!(deliver_list_head).is_null())) {
            deliver_list_head = head;
            __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(deliver_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
        } else {
            qdf_nbuf_set_next(deliver_list_tail, head);
            { let __bp = (((&raw mut ((*((((((&raw mut (*(deliver_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447); let __old = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list(__bp as *const __anon_rec_32cab81bb447); let __nv = (__old).wrapping_add(1); __anon_rec_32cab81bb447::__bf_set_num_elements_in_list(__bp, __nv); __old };
        }
        deliver_list_tail = head;
        qdf_nbuf_set_next(deliver_list_tail, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    }
    dp_rx_deliver_to_stack(soc, vdev, txrx_peer, deliver_list_head, deliver_list_tail);
}

// source line 1167
unsafe extern "C" fn dp_rx_defrag_reo_reinject(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32, mut head: *mut sk_buff) -> u32 {
    let mut rx_reorder_array_elem: *mut dp_rx_reorder_array_elem = ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).array;
    dp_rx_defrag_deliver(txrx_peer, tid, head);
    (*(rx_reorder_array_elem)).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(rx_reorder_array_elem)).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    dp_rx_return_head_frag_desc(txrx_peer, tid);
    return (0 as u32);
}

// source line 1421
unsafe extern "C" fn dp_rx_defrag_gcmp_demic(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut hdrlen: u16) -> u32 {
    let mut ivp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut orig_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_desc_len: i32 = (((*(soc)).rx_pkt_tlv_size) as i32);
    orig_hdr = (qdf_nbuf_data(nbuf)).wrapping_offset((rx_desc_len) as isize);
    ivp = (orig_hdr).wrapping_offset((((hdrlen) as i32)) as isize);
    if (!(((((((*(ivp).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0)) {
        return (((45 as i32)) as u32);
    }
    qdf_nbuf_trim_tail(nbuf, (((dp_f_gcmp).ic_trailer) as u64));
    return (0 as u32);
}

// source line 1443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32, mut frag_list_head: *mut sk_buff, mut frag_list_tail: *mut sk_buff) -> u32 {
    let mut tmp_next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cur: *mut sk_buff = frag_list_head;
    let mut msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = 0 as u32;
    let mut tkip_demic: u32 = (0 as u32);
    let mut hdr_space: u16 = 0 as u16;
    let mut key: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut vdev: *mut dp_vdev = (*(txrx_peer)).vdev;
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    let mut status: u8 = (0 as u8);
    if (!(!(cur).is_null())) {
        return (((45 as i32)) as u32);
    }
    hdr_space = dp_rx_defrag_hdrsize(soc, cur);
    index = (((if (hal_rx_msdu_is_wlan_mcast((*(soc)).hal_soc, cur)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    '__kf_loop_1: while !(cur).is_null() {
        tmp_next = qdf_nbuf_next(cur);
        qdf_nbuf_set_next(cur, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        qdf_nbuf_trim_tail(cur, (((4 as i32)) as u64));
        qdf_nbuf_set_next(cur, tmp_next);
        cur = tmp_next;
    }
    cur = frag_list_head;
    qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: index %d Security type: %d\0".as_ptr()) as *const u8), ((b"dp_rx_defrag\0".as_ptr()) as *const u8), index, ((*((((&raw mut (*(txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((index) as isize))).sec_type);
    let __kf_sw_s_2: usize = match ((((*((((&raw mut (*(txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((index) as isize))).sec_type) as i128) {
        4 => 0,
        5 => 1,
        6 => 2,
        3 => 3,
        2 => 4,
        1 => 5,
        9 => 6,
        10 => 7,
        _ => 8,
    };
    '__kf_sw_2: {
        if __kf_sw_s_2 <= 0 {
            tkip_demic = (((1 as i32)) as u32);
        }
        if __kf_sw_s_2 <= 1 {
            '__kf_loop_3: while !(cur).is_null() {
                tmp_next = qdf_nbuf_next(cur);
                if (dp_rx_defrag_tkip_decap(soc, cur, hdr_space)) != 0 {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"dp_rx_defrag: TKIP decap failed\0".as_ptr()) as *const u8));
                    return (((45 as i32)) as u32);
                }
                cur = tmp_next;
            }
            { let __old = hdr_space; let __nv = __old.wrapping_add((((((dp_f_tkip).ic_header) as i32)) as u16)); hdr_space = __nv; __nv };
            break '__kf_sw_2;
        }
        if __kf_sw_s_2 <= 2 {
            '__kf_loop_4: while !(cur).is_null() {
                tmp_next = qdf_nbuf_next(cur);
                if (dp_rx_defrag_ccmp_demic(soc, cur, hdr_space)) != 0 {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"dp_rx_defrag: CCMP demic failed\0".as_ptr()) as *const u8));
                    return (((45 as i32)) as u32);
                }
                if (dp_rx_defrag_ccmp_decap(soc, cur, hdr_space)) != 0 {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"dp_rx_defrag: CCMP decap failed\0".as_ptr()) as *const u8));
                    return (((45 as i32)) as u32);
                }
                cur = tmp_next;
            }
            { let __old = hdr_space; let __nv = __old.wrapping_add((((((dp_f_ccmp).ic_header) as i32)) as u16)); hdr_space = __nv; __nv };
            break '__kf_sw_2;
        }
        if __kf_sw_s_2 <= 5 {
            '__kf_loop_5: while !(cur).is_null() {
                tmp_next = qdf_nbuf_next(cur);
                if (dp_rx_defrag_wep_decap(soc, cur, hdr_space)) != 0 {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"dp_rx_defrag: WEP decap failed\0".as_ptr()) as *const u8));
                    return (((45 as i32)) as u32);
                }
                cur = tmp_next;
            }
            { let __old = hdr_space; let __nv = __old.wrapping_add((((((dp_f_wep).ic_header) as i32)) as u16)); hdr_space = __nv; __nv };
            break '__kf_sw_2;
        }
        if __kf_sw_s_2 <= 7 {
            '__kf_loop_6: while !(cur).is_null() {
                tmp_next = qdf_nbuf_next(cur);
                if (dp_rx_defrag_gcmp_demic(soc, cur, hdr_space)) != 0 {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"dp_rx_defrag: GCMP demic failed\0".as_ptr()) as *const u8));
                    return (((45 as i32)) as u32);
                }
                cur = tmp_next;
            }
            { let __old = hdr_space; let __nv = __old.wrapping_add((((((dp_f_gcmp).ic_header) as i32)) as u16)); hdr_space = __nv; __nv };
            break '__kf_sw_2;
        }
        if __kf_sw_s_2 <= 8 {
            break '__kf_sw_2;
        }
    }
    if (tkip_demic) != 0 {
        msdu = frag_list_head;
        qdf_mem_copy((((((&raw mut (key))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((index) as isize))).michael_key)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        status = ((dp_rx_defrag_tkip_demic(soc, (((((&raw mut (key))) as *mut u8)) as *const u8), msdu, (((((((*(soc)).rx_pkt_tlv_size) as i32)).wrapping_add(((hdr_space) as i32)))) as u16))) as u8);
        if (status) != 0 {
            dp_rx_defrag_err(vdev, frag_list_head);
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TKIP demic failed status %d\0".as_ptr()) as *const u8), ((b"dp_rx_defrag\0".as_ptr()) as *const u8), ((status) as i32));
            return (((45 as i32)) as u32);
        }
    }
    if (((((((((((*(soc)).rx_pkt_tlv_size) as i32)).wrapping_add(((hdr_space) as i32)))) as u64)).wrapping_add((8u64)))) > (qdf_nbuf_len(frag_list_head))) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdr_space %u exceeds frag data len %u\0".as_ptr()) as *const u8), ((b"dp_rx_defrag\0".as_ptr()) as *const u8), ((hdr_space) as i32), ((qdf_nbuf_len(frag_list_head)) as u32));
        return (((45 as i32)) as u32);
    }
    dp_rx_defrag_nwifi_to_8023(soc, txrx_peer, ((tid) as i32), frag_list_head, hdr_space);
    if !(qdf_nbuf_next(frag_list_head)).is_null() {
        if (dp_rx_construct_fraglist(txrx_peer, ((tid) as i32), frag_list_head, hdr_space)) != 0 {
            return (((45 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 1607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag_cleanup(mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) {
    let mut rx_reorder_array_elem: *mut dp_rx_reorder_array_elem = ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).array;
    if !(rx_reorder_array_elem).is_null() {
        dp_rx_defrag_frames_free((*(rx_reorder_array_elem)).head);
        (*(rx_reorder_array_elem)).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        (*(rx_reorder_array_elem)).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Cleanup self peer %pK and TID %u\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_cleanup\0".as_ptr()) as *const u8), txrx_peer, tid);
    }
    dp_rx_clear_saved_desc_info(txrx_peer, tid);
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).defrag_timeout_ms = (0 as u32);
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).curr_frag_num = (0 as u32);
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).curr_seq_num = (0 as u32);
}

// source line 1688
#[inline(always)]
unsafe extern "C" fn dp_rx_defrag_addr1_check(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut rx_tlv_hdr: *mut u8) -> bool {
    return ((1 as i32)) != 0;
}

// source line 1697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_defrag_add_last_frag(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer, mut tid: u16, mut rxseq: u16, mut nbuf: *mut sk_buff) -> u32 {
    let mut rx_tid: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    let mut rx_reorder_array_elem: *mut dp_rx_reorder_array_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_reorder_array_elem);
    let mut all_frag_present: u8 = 0 as u8;
    let mut msdu_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut now_ms: u32 = 0 as u32;
    '__lbl_fail: {
        rx_tid = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
        rx_reorder_array_elem = ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).array;
        if (!(!(rx_reorder_array_elem).is_null())) {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"peer id:%d drop rx frame!\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32));
            {
                if core::hint::likely(!(soc).is_null()) {
                    { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).defrag_peer_uninit)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            dp_rx_nbuf_free(nbuf);
            break '__lbl_fail;
        }
        if ((!((*(rx_reorder_array_elem)).head).is_null()) && (((((rxseq) as u32)) != ((*(rx_tid)).curr_seq_num)))) {
            dp_rx_reorder_flush_frag(txrx_peer, ((tid) as u32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No list found for TID %d Seq# %d\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_add_last_frag\0".as_ptr()) as *const u8), ((tid) as i32), ((rxseq) as i32));
            dp_rx_nbuf_free(nbuf);
            break '__lbl_fail;
        }
        msdu_len = hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, qdf_nbuf_data(nbuf));
        qdf_nbuf_set_pktlen(nbuf, ((msdu_len).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32))));
        status = dp_rx_defrag_fraglist_insert(txrx_peer, ((tid) as u32), (((&raw mut (*(rx_reorder_array_elem)).head)) as *mut *mut sk_buff), (((&raw mut (*(rx_reorder_array_elem)).tail)) as *mut *mut sk_buff), nbuf, (((&raw mut (all_frag_present))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s Fragment insert failed\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_add_last_frag\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if ((((*(soc)).rx).flags).defrag_timeout_check) != 0 {
            dp_rx_defrag_waitlist_remove(txrx_peer, ((tid) as u32));
        }
        if (!((all_frag_present) != 0)) {
            now_ms = qdf_system_ticks_to_msecs(qdf_system_ticks());
            ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).defrag_timeout_ms = ((now_ms).wrapping_add((((*(soc)).rx).defrag).timeout_ms));
            dp_rx_defrag_waitlist_add(txrx_peer, ((tid) as u32));
            return (0 as u32);
        }
        status = dp_rx_defrag(txrx_peer, ((tid) as u32), (*(rx_reorder_array_elem)).head, (*(rx_reorder_array_elem)).tail);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s Fragment processing failed\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_add_last_frag\0".as_ptr()) as *const u8));
            dp_rx_return_head_frag_desc(txrx_peer, ((tid) as u32));
            dp_rx_defrag_cleanup(txrx_peer, ((tid) as u32));
            break '__lbl_fail;
        }
        status = dp_rx_defrag_reo_reinject(txrx_peer, ((tid) as u32), (*(rx_reorder_array_elem)).head);
        if (((0 as u32)) == (status)) {
            (*(rx_reorder_array_elem)).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (*(rx_reorder_array_elem)).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Frag seq successfully reinjected\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_add_last_frag\0".as_ptr()) as *const u8));
        } else {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frag seq reinjection failed\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_add_last_frag\0".as_ptr()) as *const u8));
            dp_rx_return_head_frag_desc(txrx_peer, ((tid) as u32));
        }
        dp_rx_defrag_cleanup(txrx_peer, ((tid) as u32));
        return (0 as u32);
    } // label: fail
    return (((45 as i32)) as u32);
    0 as u32
}

// source line 1818
unsafe extern "C" fn dp_rx_defrag_save_info_from_ring_desc(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc, mut txrx_peer: *mut dp_txrx_peer, mut tid: u32) -> u32 {
    let mut dst_ring_desc: *mut core::ffi::c_void = __qdf_mem_malloc(((hal_srng_get_entrysize((((*(soc)).hal_soc) as *mut core::ffi::c_void), (0 as i32))) as u64), ((b"dp_rx_defrag_save_info_from_ring_desc\0".as_ptr()) as *const u8), (((1827 as i32)) as u32));
    if (!(!(dst_ring_desc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory alloc failed !\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_save_info_from_ring_desc\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(dst_ring_desc, ((ring_desc) as *const core::ffi::c_void), hal_srng_get_entrysize((((*(soc)).hal_soc) as *mut core::ffi::c_void), (0 as i32)));
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc = ((dst_ring_desc) as *mut hal_ring_desc);
    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).head_frag_desc = rx_desc;
    return (0 as u32);
}

// source line 1859
unsafe extern "C" fn dp_rx_defrag_store_fragment(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut head: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut tid: u32, mut rx_desc: *mut dp_rx_desc, mut rx_bfs: *mut u32) -> u32 {
    let mut rx_reorder_array_elem: *mut dp_rx_reorder_array_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_reorder_array_elem);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut txrx_ref_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut peer_id: u16 = 0 as u16;
    let mut fragno: u8 = 0 as u8;
    let mut more_frag: u8 = 0 as u8;
    let mut all_frag_present: u8 = 0 as u8;
    let mut rxseq: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut rx_tid: *mut dp_rx_tid_defrag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tid_defrag);
    let mut mpdu_sequence_control_valid: u8 = 0 as u8;
    let mut mpdu_frame_control_valid: u8 = 0 as u8;
    let mut frag: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msdu_len: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut now_ms: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_err_free_desc: {
            '__lbl_discard_frag: {
                txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
                txrx_ref_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                all_frag_present = (0 as u8);
                rxseq = (*(mpdu_desc_info)).mpdu_seq;
                frag = (*(rx_desc)).nbuf;
                if ((qdf_nbuf_len(frag)) > ((0 as u64))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Dropping unexpected packet with skb_len: %d data len: %d cookie: %d\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8), ((qdf_nbuf_len(frag)) as u32), (*(frag)).data_len, (*(rx_desc)).cookie);
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frag_err_len_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_discard_frag;
                }
                if dp_rx_buffer_pool_refill(soc, frag, (*(rx_desc)).pool_id) {
                    break '__lbl_err_free_desc;
                }
                msdu_len = hal_rx_msdu_start_msdu_len_get((*(soc)).hal_soc, (*(rx_desc)).rx_buf_start);
                qdf_nbuf_set_pktlen(frag, ((msdu_len).wrapping_add((((*(soc)).rx_pkt_tlv_size) as u32))));
                qdf_nbuf_append_ext_list(frag, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), (0 as u64));
                peer_id = dp_rx_peer_metadata_peer_id_get(soc, (*(mpdu_desc_info)).peer_meta_data);
                txrx_peer = dp_txrx_peer_get_ref_by_id(soc, peer_id, (((&raw mut (txrx_ref_handle))) as *mut *mut core::ffi::c_void), (((4 as i32)) as u32));
                if (!(!(txrx_peer).is_null())) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unknown peer with peer_id %d, dropping fragment\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8), ((peer_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    {
                        if core::hint::likely(!(soc).is_null()) {
                            { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frag_err_no_peer)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    break '__lbl_discard_frag;
                }
                if ((tid) >= ((((17 as i32)) as u32))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TID out of bounds: %d\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8), tid);
                    {
                        {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_rx_defrag.c\0".as_ptr()) as *mut u8), (1920 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                    break '__lbl_discard_frag;
                }
                if (!(dp_rx_defrag_addr1_check(soc, (*(txrx_peer)).vdev, (*(rx_desc)).rx_buf_start))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Invalid address 1\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                    break '__lbl_discard_frag;
                }
                mpdu_sequence_control_valid = hal_rx_get_mpdu_sequence_control_valid((*(soc)).hal_soc, (*(rx_desc)).rx_buf_start);
                if (!((mpdu_sequence_control_valid) != 0)) {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid MPDU seq control field, dropping MPDU\0".as_ptr()) as *const u8));
                    break '__lbl_discard_frag;
                }
                mpdu_frame_control_valid = hal_rx_get_mpdu_frame_control_valid((*(soc)).hal_soc, (*(rx_desc)).rx_buf_start);
                if (!((mpdu_frame_control_valid) != 0)) {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid frame control field, dropping MPDU\0".as_ptr()) as *const u8));
                    break '__lbl_discard_frag;
                }
                more_frag = dp_rx_frag_get_more_frag_bit(soc, (*(rx_desc)).rx_buf_start);
                fragno = dp_rx_frag_get_mpdu_frag_number(soc, (*(rx_desc)).rx_buf_start);
                pdev = (*((*(txrx_peer)).vdev)).pdev;
                rx_tid = (((((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))) as *mut dp_rx_tid_defrag);
                dp_rx_err_send_pktlog(soc, pdev, mpdu_desc_info, frag, (((1 as i32)) as u32), ((0 as i32)) != 0);
                qdf_spin_lock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                rx_reorder_array_elem = ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).array;
                if (!(!(rx_reorder_array_elem).is_null())) {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rcvd Fragmented pkt before tid setup for peer %pK\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8), txrx_peer);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                    break '__lbl_discard_frag;
                }
                if (((((!((more_frag) != 0))) && ((!((fragno) != 0))))) && ((!(!((*(rx_reorder_array_elem)).head).is_null())))) {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Rcvd unfragmented pkt on REO Err srng, dropping\0".as_ptr()) as *const u8));
                    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                    break '__lbl_discard_frag;
                }
                __qdf_trace_noop((((69 as i32)) as u32), ((b"rx_tid %d\0".as_ptr()) as *const u8), tid);
                if !((*(rx_reorder_array_elem)).head).is_null() {
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"rxseq %d\0".as_ptr()) as *const u8), ((rxseq) as i32));
                    if ((((rxseq) as u32)) != ((*(rx_tid)).curr_seq_num)) {
                        __qdf_trace_noop((((69 as i32)) as u32), ((b"mismatch cur_seq %d rxseq %d\0".as_ptr()) as *const u8), (*(rx_tid)).curr_seq_num, ((rxseq) as i32));
                        dp_rx_reorder_flush_frag(txrx_peer, tid);
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frag_oor)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        __qdf_trace_noop((((69 as i32)) as u32), ((b"cur rxseq %d\0".as_ptr()) as *const u8), ((rxseq) as i32));
                        (*(rx_tid)).curr_seq_num = ((rxseq) as u32);
                    }
                } else {
                    if (fragno) != 0 {
                        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                        break '__lbl_discard_frag;
                    }
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"cur rxseq %d\0".as_ptr()) as *const u8), ((rxseq) as i32));
                    dp_rx_defrag_cleanup(txrx_peer, tid);
                    (*(rx_tid)).curr_seq_num = ((rxseq) as u32);
                }
                status = dp_rx_defrag_fraglist_insert(txrx_peer, tid, (((&raw mut (*(rx_reorder_array_elem)).head)) as *mut *mut sk_buff), (((&raw mut (*(rx_reorder_array_elem)).tail)) as *mut *mut sk_buff), frag, (((&raw mut (all_frag_present))) as *mut u8));
                if ((((((((fragno) as i32)) == ((0 as i32)))) && (((status) == ((0 as u32)))))) && ((((*(rx_reorder_array_elem)).head) == (frag)))) {
                    status = dp_rx_defrag_save_info_from_ring_desc(soc, ring_desc, rx_desc, txrx_peer, tid);
                    if ((status) != ((0 as u32))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to store ring desc !\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                        qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                        break '__lbl_discard_frag;
                    }
                } else {
                    __dp_rx_add_to_free_desc_list(head, tail, rx_desc, ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                    { let __lp = (rx_bfs) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if ((dp_rx_link_desc_return(soc, ring_desc, (0 as u8))) != ((0 as u32))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to return link desc\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                    }
                }
                if ((((*((*(pdev)).soc)).rx).flags).defrag_timeout_check) != 0 {
                    dp_rx_defrag_waitlist_remove(txrx_peer, tid);
                }
                if (!((all_frag_present) != 0)) {
                    now_ms = qdf_system_ticks_to_msecs(qdf_system_ticks());
                    ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).defrag_timeout_ms = ((now_ms).wrapping_add((((*((*(pdev)).soc)).rx).defrag).timeout_ms));
                    dp_rx_defrag_waitlist_add(txrx_peer, tid);
                    dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
                    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                    return (0 as u32);
                }
                qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"All fragments received for sequence: %d\0".as_ptr()) as *const u8), ((rxseq) as i32));
                status = dp_rx_defrag(txrx_peer, tid, (*(rx_reorder_array_elem)).head, (*(rx_reorder_array_elem)).tail);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Fragment processing failed\0".as_ptr()) as *const u8));
                    __dp_rx_add_to_free_desc_list(head, tail, ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).head_frag_desc, ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                    { let __lp = (rx_bfs) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if ((dp_rx_link_desc_return(soc, ((*((((&raw mut (*(txrx_peer)).rx_tid)) as *mut dp_rx_tid_defrag)).wrapping_offset((tid) as isize))).dst_ring_desc, (0 as u8))) != ((0 as u32))) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to return link desc\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
                    }
                    dp_rx_defrag_cleanup(txrx_peer, tid);
                    qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                    break '__lbl_end;
                }
                status = dp_rx_defrag_reo_reinject(txrx_peer, tid, (*(rx_reorder_array_elem)).head);
                if (((0 as u32)) == (status)) {
                    (*(rx_reorder_array_elem)).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    (*(rx_reorder_array_elem)).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"Fragmented sequence successfully reinjected\0".as_ptr()) as *const u8));
                } else {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Fragmented sequence reinjection failed\0".as_ptr()) as *const u8));
                    dp_rx_return_head_frag_desc(txrx_peer, tid);
                }
                dp_rx_defrag_cleanup(txrx_peer, tid);
                qdf_spin_unlock_bh((((&raw mut (*(rx_tid)).defrag_tid_lock)) as *mut qdf_spinlock));
                dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
                return (0 as u32);
            } // label: discard_frag
            dp_rx_nbuf_free(frag);
        } // label: err_free_desc
        __dp_rx_add_to_free_desc_list(head, tail, rx_desc, ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
        if ((dp_rx_link_desc_return(soc, ring_desc, (0 as u8))) != ((0 as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to return link desc\0".as_ptr()) as *const u8), ((b"dp_rx_defrag_store_fragment\0".as_ptr()) as *const u8));
        }
        { let __lp = (rx_bfs) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: end
    if !(txrx_peer).is_null() {
        dp_txrx_peer_unref_delete(txrx_ref_handle, (((4 as i32)) as u32));
    }
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).rx).rx_frag_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    return (((45 as i32)) as u32);
    0 as u32
}

// source line 2161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_frag_handle(mut soc: *mut dp_soc, mut ring_desc: *mut hal_ring_desc, mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info, mut rx_desc: *mut dp_rx_desc, mut mac_id: *mut u8, mut quota: u32) -> u32 {
    let mut rx_bufs_used: u32 = (0 as u32);
    let mut msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tid: u32 = 0 as u32;
    let mut rx_bfs: u32 = (0 as u32);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut status: u32 = (0 as u32);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Number of MSDUs to process, num_msdus: %d\0".as_ptr()) as *const u8), (((*(mpdu_desc_info)).msdu_count) as i32));
    if core::hint::unlikely((((((*(mpdu_desc_info)).msdu_count) as i32)) == ((0 as i32)))) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Not sufficient MSDUs to process\0".as_ptr()) as *const u8));
        return rx_bufs_used;
    }
    pdev = dp_get_pdev_for_lmac_id(soc, (((*(rx_desc)).pool_id) as u32));
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"pdev is null for pool_id = %d\0".as_ptr()) as *const u8), (((*(rx_desc)).pool_id) as i32));
        return rx_bufs_used;
    }
    (*(mac_id)) = (*(rx_desc)).pool_id;
    msdu = (*(rx_desc)).nbuf;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset(((*(rx_desc)).pool_id) as isize))) as *mut rx_desc_pool);
    if (dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0 {
        return rx_bufs_used;
    }
    dp_rx_buf_smmu_mapping_lock(soc);
    dp_rx_nbuf_unmap_pool(soc, rx_desc_pool, (*(rx_desc)).nbuf);
    dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
    dp_rx_buf_smmu_mapping_unlock(soc);
    (*(rx_desc)).rx_buf_start = qdf_nbuf_data(msdu);
    tid = hal_rx_mpdu_start_tid_get((*(soc)).hal_soc, (*(rx_desc)).rx_buf_start);
    status = dp_rx_defrag_store_fragment(soc, ring_desc, (((&raw mut (*(pdev)).free_list_head)) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (*(pdev)).free_list_tail)) as *mut *mut dp_rx_desc_list_elem_t), mpdu_desc_info, tid, rx_desc, (((&raw mut (rx_bfs))) as *mut u32));
    if (rx_bfs) != 0 {
        { let __old = rx_bufs_used; let __nv = __old.wrapping_add(rx_bfs); rx_bufs_used = __nv; __nv };
    }
    if (!((((0 as u32)) == (status)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx Defrag err seq#:0x%x msdu_count:%d flags:%d\0".as_ptr()) as *const u8), ((b"dp_rx_frag_handle\0".as_ptr()) as *const u8), (((*(mpdu_desc_info)).mpdu_seq) as i32), (((*(mpdu_desc_info)).msdu_count) as i32), (*(mpdu_desc_info)).mpdu_flags);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return rx_bufs_used;
}

