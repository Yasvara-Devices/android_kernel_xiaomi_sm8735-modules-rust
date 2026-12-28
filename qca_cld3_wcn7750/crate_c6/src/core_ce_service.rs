// ===========================================================================
// LAYER 1: Module Core Logic — ce_service
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_service.c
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
    pub static mut war1_allow_sleep: i32 = 0 as i32;
    pub static mut hif_ce_war1: i32 = 0 as i32;
}
use __globals::war1_allow_sleep;
use __globals::hif_ce_war1;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_record_ce_desc_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_record_ce_desc_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_ce_service_should_yield: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_ce_service_should_yield ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_war_ce_src_ring_write_idx_set: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad war_ce_src_ring_write_idx_set ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_recv_buf_enqueue: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_recv_buf_enqueue ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_cancel_send_next: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_cancel_send_next ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_per_engine_service: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_per_engine_service ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_send_cb_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_send_cb_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_recv_cb_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_recv_cb_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_check_rx_pending: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_check_rx_pending ; .previous");

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_war_disable() {
    hif_ce_war1 = (0 as i32);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_war_enable() {
    hif_ce_war1 = (1 as i32);
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_record_ce_desc_event(mut scn: *mut hif_softc, mut ce_id: i32, mut r#type: u32, mut descriptor: *mut ce_desc, mut memory: *mut core::ffi::c_void, mut index: i32, mut len: i32) {
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_init_ce_desc_event_log(mut scn: *mut hif_softc, mut ce_id: i32, mut size: i32) {
}

// source line 358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_deinit_ce_desc_event_log(mut scn: *mut hif_softc, mut ce_id: i32) {
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_service_should_yield(mut scn: *mut hif_softc, mut ce_state: *mut CE_state) -> bool {
    let mut r#yield: bool = false;
    let mut time_limit_reached: bool = false;
    let mut rxpkt_thresh_reached: bool = ((0 as i32)) != 0;
    time_limit_reached = ((if ((qdf_time_sched_clock()) > ((*(ce_state)).ce_service_yield_time)) { (1 as i32) } else { (0 as i32) })) != 0;
    if (!(time_limit_reached)) {
        rxpkt_thresh_reached = hif_max_num_receives_reached(scn, (*(ce_state)).receive_count);
    }
    if rxpkt_thresh_reached {
        (*(ce_state)).receive_count = (((1024 as i32)) as u32);
    }
    r#yield = (((((time_limit_reached) as i32)) != 0) || ((((rxpkt_thresh_reached) as i32)) != 0));
    if (((((((r#yield) as i32)) != 0) && (((((*(ce_state)).htt_rx_data) as i32)) != 0))) && ((hif_napi_enabled(((scn) as *mut hif_opaque_softc), (((*(ce_state)).id) as i32))) != 0)) {
        hif_napi_update_yield_stats(ce_state, time_limit_reached, rxpkt_thresh_reached);
    }
    return r#yield;
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_flush_tx_ring_write_idx(mut ce_tx_hdl: *mut CE_handle, mut force_flush: bool) {
    let mut ce_state: *mut CE_state = ((ce_tx_hdl) as *mut CE_state);
    let mut src_ring: *mut CE_ring_state = (*(ce_state)).src_ring;
    let mut scn: *mut hif_softc = (*(ce_state)).scn;
    if force_flush {
        ce_ring_set_event(src_ring, (((1 as u64)) as i32));
    }
    if (ce_ring_get_clear_event(src_ring, (((1 as u64)) as i32))) != 0 {
        qdf_spin_lock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_flush_tx_ring_write_idx\0".as_ptr()) as *const u8));
        iowrite32((*(src_ring)).write_index, ((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*(ce_state)).ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        qdf_spin_unlock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock));
        (*(src_ring)).last_flush_ts = qdf_get_log_timestamp();
        __qdf_trace_noop((((61 as i32)) as u32), ((b"flushed\0".as_ptr()) as *const u8));
    }
}

// source line 443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_tx_ring_write_idx_update_wrapper(mut ce_tx_hdl: *mut CE_handle, mut coalesce: i32) {
    let mut ce_state: *mut CE_state = ((ce_tx_hdl) as *mut CE_state);
    let mut src_ring: *mut CE_ring_state = (*(ce_state)).src_ring;
    let mut scn: *mut hif_softc = (*(ce_state)).scn;
    if (!((coalesce) != 0)) {
        iowrite32((*(src_ring)).write_index, ((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*(ce_state)).ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn war_ce_src_ring_write_idx_set(mut scn: *mut hif_softc, mut ctrl_addr: u32, mut write_index: u32) {
    if (hif_ce_war1) != 0 {
        let mut indicator_addr: *mut core::ffi::c_void = (((((((*(scn)).mem) as *mut u8).wrapping_offset((ctrl_addr) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((*((*(scn)).targetdef)).d_DST_WATERMARK_ADDRESS) as isize) as *mut core::ffi::c_void);
        if (((!((war1_allow_sleep) != 0))) && (((ctrl_addr) == ((((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS).wrapping_add((((((*((*(scn)).target_ce_def)).d_CE1_BASE_ADDRESS).wrapping_sub((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS))).wrapping_mul((((4 as i32)) as u32))))))))) {
            iowrite32((((3471769600 as u32)) | (write_index)), ((indicator_addr) as *mut core::ffi::c_void));
        } else {
            let mut irq_flags: u64 = 0 as u64;
            {
                {
                    (1 as i32);
                    irq_flags = arch_local_irq_save();
                }
            }
            iowrite32((((1 as i32)) as u32), ((indicator_addr) as *mut core::ffi::c_void));
            ioread32(((indicator_addr) as *const core::ffi::c_void));
            ioread32(((indicator_addr) as *const core::ffi::c_void));
            iowrite32(write_index, ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            iowrite32((0 as u32), ((indicator_addr) as *mut core::ffi::c_void));
            {
                {
                    (1 as i32);
                    {
                    }
                    arch_local_irq_restore(irq_flags);
                }
            }
        }
    } else {
        iowrite32(write_index, ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_send(mut copyeng: *mut CE_handle, mut per_transfer_context: *mut core::ffi::c_void, mut buffer: u64, mut nbytes: u32, mut transfer_id: u32, mut flags: u32, mut user_flag: u32) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut status: u32 = 0 as u32;
    let mut hif_state: *mut HIF_CE_state = (((*(CE_state)).scn) as *mut HIF_CE_state);
    qdf_spin_lock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_send\0".as_ptr()) as *const u8));
    status = (((*((*(hif_state)).ce_services)).ce_send_nolock).unwrap_unchecked())(copyeng, per_transfer_context, buffer, nbytes, transfer_id, flags, user_flag);
    qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_sendlist_sizeof() -> u32 {
    return (((248u64)) as u32);
}

// source line 527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_sendlist_init(mut sendlist: *mut ce_sendlist) {
    let mut sl: *mut ce_sendlist_s = ((sendlist) as *mut ce_sendlist_s);
    (*(sl)).num_items = (0 as u32);
}

// source line 535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_sendlist_buf_add(mut sendlist: *mut ce_sendlist, mut buffer: u64, mut nbytes: u32, mut flags: u32, mut user_flags: u32) -> u32 {
    let mut sl: *mut ce_sendlist_s = ((sendlist) as *mut ce_sendlist_s);
    let mut num_items: u32 = (*(sl)).num_items;
    let mut item: *mut ce_sendlist_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sendlist_item);
    if ((num_items) >= ((((12 as i32)) as u32))) {
        {
            if (!(((num_items) < ((((12 as i32)) as u32))))) {
            }
        }
        return (((1 as i32)) as u32);
    }
    item = (((((((&raw mut (*(sl)).item)) as *mut ce_sendlist_item)).wrapping_offset((num_items) as isize))) as *mut ce_sendlist_item);
    (*(item)).send_type = (0 as u32);
    (*(item)).data = buffer;
    ((*(item)).u).nbytes = nbytes;
    (*(item)).flags = flags;
    (*(item)).user_flags = user_flags;
    (*(sl)).num_items = ((num_items).wrapping_add((((1 as i32)) as u32)));
    return (0 as u32);
}

// source line 561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_sendlist_send(mut copyeng: *mut CE_handle, mut per_transfer_context: *mut core::ffi::c_void, mut sendlist: *mut ce_sendlist, mut transfer_id: u32) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut hif_state: *mut HIF_CE_state = (((*(CE_state)).scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_sendlist_send).unwrap_unchecked())(copyeng, per_transfer_context, sendlist, transfer_id);
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_batch_send(mut ce_tx_hdl: *mut CE_handle, mut msdu: *mut sk_buff, mut transfer_id: u32, mut len: u32, mut sendhead: u32) -> *mut sk_buff {
    let mut ce_state: *mut CE_state = ((ce_tx_hdl) as *mut CE_state);
    let mut scn: *mut hif_softc = (*(ce_state)).scn;
    let mut src_ring: *mut CE_ring_state = (*(ce_state)).src_ring;
    let mut ctrl_addr: u32 = (*(ce_state)).ctrl_addr;
    let mut nentries_mask: u32 = (*(src_ring)).nentries_mask;
    let mut sw_index: u32 = 0 as u32;
    let mut write_index: u32 = 0 as u32;
    let mut src_desc_base: *mut CE_src_desc = (((*(src_ring)).base_addr_owner_space) as *mut CE_src_desc);
    let mut src_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut lsrc_desc: CE_src_desc = { let mut __init: CE_src_desc = core::mem::zeroed();
__init.buffer_addr = (0 as u32);
__init };
    let mut deltacount: i32 = (0 as i32);
    let mut freelist: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hfreelist: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tempnext: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(src_ring)).sw_index = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_CURRENT_SRRI_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    sw_index = (*(src_ring)).sw_index;
    write_index = (*(src_ring)).write_index;
    deltacount = ((((((((((((sw_index).wrapping_sub((((1 as i32)) as u32)))) as i32)).wrapping_sub(((write_index) as i32)))) as u32)) & (nentries_mask))) as i32);
    '__kf_loop_1: while !(msdu).is_null() {
        tempnext = qdf_nbuf_next(msdu);
        if ((deltacount) < ((2 as i32))) {
            if (sendhead) != 0 {
                return msdu;
            }
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Out of descriptors\0".as_ptr()) as *const u8), ((b"ce_batch_send\0".as_ptr()) as *const u8));
            (*(src_ring)).write_index = write_index;
            war_ce_src_ring_write_idx_set(scn, ctrl_addr, write_index);
            sw_index = (*(src_ring)).sw_index;
            write_index = (*(src_ring)).write_index;
            deltacount = ((((((((((((sw_index).wrapping_sub((((1 as i32)) as u32)))) as i32)).wrapping_sub(((write_index) as i32)))) as u32)) & (nentries_mask))) as i32);
            if (!(!(freelist).is_null())) {
                freelist = msdu;
                hfreelist = msdu;
            } else {
                qdf_nbuf_set_next(freelist, msdu);
                freelist = msdu;
            }
            qdf_nbuf_set_next(msdu, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            msdu = tempnext;
            continue '__kf_loop_1;
        }
        src_desc = ((((((src_desc_base).wrapping_offset((write_index) as isize))) as *mut CE_src_desc)) as *mut u32);
        (*(src_desc).wrapping_offset(((0 as i32)) as isize)) = ((qdf_nbuf_get_frag_paddr(msdu, (0 as u32))) as u32);
        CE_src_desc::__bf_set_meta_data((((&raw mut (lsrc_desc))) as *mut CE_src_desc), transfer_id);
        if ((len) > ((*(msdu)).len)) {
            len = (*(msdu)).len;
        }
        CE_src_desc::__bf_set_nbytes((((&raw mut (lsrc_desc))) as *mut CE_src_desc), len);
        CE_src_desc::__bf_set_byte_swap((((&raw mut (lsrc_desc))) as *mut CE_src_desc), (0 as u32));
        CE_src_desc::__bf_set_gather((((&raw mut (lsrc_desc))) as *mut CE_src_desc), (0 as u32));
        (*(src_desc).wrapping_offset(((1 as i32)) as isize)) = (*((((((&raw mut (lsrc_desc))) as *mut CE_src_desc)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((*(src_ring)).per_transfer_context).wrapping_offset((write_index) as isize)) = ((msdu) as *mut core::ffi::c_void);
        write_index = ((((write_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
        if (sendhead) != 0 {
            break '__kf_loop_1;
        }
        qdf_nbuf_set_next(msdu, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        msdu = tempnext;
    }
    (*(src_ring)).write_index = write_index;
    war_ce_src_ring_write_idx_set(scn, ctrl_addr, write_index);
    return hfreelist;
}

// source line 706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_update_tx_ring(mut ce_tx_hdl: *mut CE_handle, mut num_htt_cmpls: u32) {
}

// source line 723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_send_single(mut ce_tx_hdl: *mut CE_handle, mut msdu: *mut sk_buff, mut transfer_id: u32, mut len: u32) -> u32 {
    let mut ce_state: *mut CE_state = ((ce_tx_hdl) as *mut CE_state);
    let mut scn: *mut hif_softc = (*(ce_state)).scn;
    let mut src_ring: *mut CE_ring_state = (*(ce_state)).src_ring;
    let mut ctrl_addr: u32 = (*(ce_state)).ctrl_addr;
    let mut nentries_mask: u32 = (*(src_ring)).nentries_mask;
    let mut sw_index: u32 = 0 as u32;
    let mut write_index: u32 = 0 as u32;
    let mut src_desc_base: *mut CE_src_desc = (((*(src_ring)).base_addr_owner_space) as *mut CE_src_desc);
    let mut src_desc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut lsrc_desc: CE_src_desc = { let mut __init: CE_src_desc = core::mem::zeroed();
__init.buffer_addr = (0 as u32);
__init };
    let mut event_type: u32 = 0 as u32;
    (*(src_ring)).sw_index = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_CURRENT_SRRI_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    sw_index = (*(src_ring)).sw_index;
    write_index = (*(src_ring)).write_index;
    if core::hint::unlikely(((((((((((((sw_index).wrapping_sub((((1 as i32)) as u32)))) as i32)).wrapping_sub(((write_index) as i32)))) as u32)) & (nentries_mask))) < ((((1 as i32)) as u32)))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce send fail %d %d %d\0".as_ptr()) as *const u8), ((b"ce_send_single\0".as_ptr()) as *const u8), nentries_mask, write_index, sw_index);
        return (((1 as i32)) as u32);
    }
    src_desc = ((((((src_desc_base).wrapping_offset((write_index) as isize))) as *mut CE_src_desc)) as *mut u32);
    (*(src_desc).wrapping_offset(((0 as i32)) as isize)) = ((qdf_nbuf_get_frag_paddr(msdu, (0 as u32))) as u32);
    CE_src_desc::__bf_set_meta_data((((&raw mut (lsrc_desc))) as *mut CE_src_desc), transfer_id);
    CE_src_desc::__bf_set_nbytes((((&raw mut (lsrc_desc))) as *mut CE_src_desc), len);
    CE_src_desc::__bf_set_byte_swap((((&raw mut (lsrc_desc))) as *mut CE_src_desc), (0 as u32));
    CE_src_desc::__bf_set_gather((((&raw mut (lsrc_desc))) as *mut CE_src_desc), (0 as u32));
    (*(src_desc).wrapping_offset(((1 as i32)) as isize)) = (*((((((&raw mut (lsrc_desc))) as *mut CE_src_desc)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((*(src_ring)).per_transfer_context).wrapping_offset((write_index) as isize)) = ((msdu) as *mut core::ffi::c_void);
    if (CE_src_desc::__bf_get_gather(((((src_desc) as *mut CE_src_desc)) as *const CE_src_desc))) != 0 {
        event_type = (((2 as i32)) as u32);
    } else {
        if core::hint::unlikely((((*(ce_state)).state) != ((((2 as i32)) as u32)))) {
            event_type = (((4 as i32)) as u32);
        } else {
            event_type = (((3 as i32)) as u32);
        }
    }
    hif_record_ce_desc_event(scn, (((*(ce_state)).id) as i32), event_type, ((src_desc) as *mut ce_desc), ((msdu) as *mut core::ffi::c_void), ((write_index) as i32), ((len) as i32));
    write_index = ((((write_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
    (*(src_ring)).write_index = write_index;
    war_ce_src_ring_write_idx_set(scn, ctrl_addr, write_index);
    return (0 as u32);
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_recv_buf_enqueue(mut copyeng: *mut CE_handle, mut per_recv_context: *mut core::ffi::c_void, mut buffer: u64) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut hif_state: *mut HIF_CE_state = (((*(CE_state)).scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_recv_buf_enqueue).unwrap_unchecked())(copyeng, per_recv_context, buffer);
}

// source line 809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_send_watermarks_set(mut copyeng: *mut CE_handle, mut low_alert_nentries: u32, mut high_alert_nentries: u32) {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut ctrl_addr: u32 = (*(CE_state)).ctrl_addr;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    iowrite32(((((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_LOW_MASK))))) | (((((low_alert_nentries) << (((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_LOW_LSB) as u32))) & ((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_LOW_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    iowrite32(((((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_HIGH_MASK))))) | (((((high_alert_nentries) << (((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_HIGH_LSB) as u32))) & ((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_HIGH_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_SRC_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_recv_watermarks_set(mut copyeng: *mut CE_handle, mut low_alert_nentries: u32, mut high_alert_nentries: u32) {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut ctrl_addr: u32 = (*(CE_state)).ctrl_addr;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    iowrite32(((((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_DST_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((*((*(scn)).target_ce_def)).d_DST_WATERMARK_LOW_MASK))))) | (((((low_alert_nentries) << (((*((*(scn)).target_ce_def)).d_DST_WATERMARK_LOW_LSB) as u32))) & ((*((*(scn)).target_ce_def)).d_DST_WATERMARK_LOW_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_DST_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    iowrite32(((((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_DST_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((*((*(scn)).target_ce_def)).d_DST_WATERMARK_HIGH_MASK))))) | (((((high_alert_nentries) << (((*((*(scn)).target_ce_def)).d_DST_WATERMARK_HIGH_LSB) as u32))) & ((*((*(scn)).target_ce_def)).d_DST_WATERMARK_HIGH_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_DST_WATERMARK_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_send_entries_avail(mut copyeng: *mut CE_handle) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut src_ring: *mut CE_ring_state = (*(CE_state)).src_ring;
    let mut nentries_mask: u32 = (*(src_ring)).nentries_mask;
    let mut sw_index: u32 = 0 as u32;
    let mut write_index: u32 = 0 as u32;
    qdf_spin_lock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_send_entries_avail\0".as_ptr()) as *const u8));
    sw_index = (*(src_ring)).sw_index;
    write_index = (*(src_ring)).write_index;
    qdf_spin_unlock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return ((((((((((sw_index).wrapping_sub((((1 as i32)) as u32)))) as i32)).wrapping_sub(((write_index) as i32)))) as u32)) & (nentries_mask));
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_recv_entries_avail(mut copyeng: *mut CE_handle) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut dest_ring: *mut CE_ring_state = (*(CE_state)).dest_ring;
    let mut nentries_mask: u32 = (*(dest_ring)).nentries_mask;
    let mut sw_index: u32 = 0 as u32;
    let mut write_index: u32 = 0 as u32;
    qdf_spin_lock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_recv_entries_avail\0".as_ptr()) as *const u8));
    sw_index = (*(dest_ring)).sw_index;
    write_index = (*(dest_ring)).write_index;
    qdf_spin_unlock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return ((((((((((sw_index).wrapping_sub((((1 as i32)) as u32)))) as i32)).wrapping_sub(((write_index) as i32)))) as u32)) & (nentries_mask));
}

// source line 873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_completed_recv_next(mut copyeng: *mut CE_handle, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64, mut nbytesp: *mut u32, mut transfer_idp: *mut u32, mut flagsp: *mut u32) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut status: u32 = 0 as u32;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_services: *mut ce_ops = (*(hif_state)).ce_services;
    qdf_spin_lock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_completed_recv_next\0".as_ptr()) as *const u8));
    status = (((*(ce_services)).ce_completed_recv_next_nolock).unwrap_unchecked())(CE_state, per_CE_contextp, per_transfer_contextp, bufferp, nbytesp, transfer_idp, flagsp);
    qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_revoke_recv_next(mut copyeng: *mut CE_handle, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut hif_state: *mut HIF_CE_state = (((*(CE_state)).scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_revoke_recv_next).unwrap_unchecked())(copyeng, per_CE_contextp, per_transfer_contextp, bufferp);
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_cancel_send_next(mut copyeng: *mut CE_handle, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64, mut nbytesp: *mut u32, mut transfer_idp: *mut u32, mut toeplitz_hash_result: *mut u32) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut hif_state: *mut HIF_CE_state = (((*(CE_state)).scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_cancel_send_next).unwrap_unchecked())(copyeng, per_CE_contextp, per_transfer_contextp, bufferp, nbytesp, transfer_idp, toeplitz_hash_result);
}

// source line 928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_completed_send_next(mut copyeng: *mut CE_handle, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64, mut nbytesp: *mut u32, mut transfer_idp: *mut u32, mut sw_idx: *mut u32, mut hw_idx: *mut u32, mut toeplitz_hash_result: *mut u32) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_services: *mut ce_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_ops);
    let mut status: u32 = 0 as u32;
    ce_services = (*(hif_state)).ce_services;
    qdf_spin_lock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_completed_send_next\0".as_ptr()) as *const u8));
    status = (((*(ce_services)).ce_completed_send_next_nolock).unwrap_unchecked())(CE_state, per_CE_contextp, per_transfer_contextp, bufferp, nbytesp, transfer_idp, sw_idx, hw_idx, toeplitz_hash_result);
    qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 1075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_engine_service_reg(mut scn: *mut hif_softc, mut CE_id: i32) {
    let mut CE_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut ctrl_addr: u32 = 0 as u32;
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut CE_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut transfer_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buf: u64 = 0 as u64;
    let mut nbytes: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut flags: u32 = 0 as u32;
    let mut more_comp_cnt: u32 = 0 as u32;
    let mut more_snd_comp_cnt: u32 = 0 as u32;
    let mut sw_idx: u32 = 0 as u32;
    let mut hw_idx: u32 = 0 as u32;
    let mut toeplitz_hash_result: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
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
                CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
                ctrl_addr = (*(CE_state)).ctrl_addr;
                hif_state = ((scn) as *mut HIF_CE_state);
                more_comp_cnt = (0 as u32);
                more_snd_comp_cnt = (0 as u32);
                mode = hif_get_conparam(scn);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: more_completions
            1 => {
                if ((*(CE_state)).recv_cb).is_some() {
                    '__kf_loop_1: while (((((*((*(hif_state)).ce_services)).ce_completed_recv_next_nolock).unwrap_unchecked())(CE_state, (((&raw mut (CE_context))) as *mut *mut core::ffi::c_void), (((&raw mut (transfer_context))) as *mut *mut core::ffi::c_void), (((&raw mut (buf))) as *mut u64), (((&raw mut (nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (((&raw mut (flags))) as *mut u32))) == ((0 as u32))) {
                        qdf_spin_unlock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
                        (((*(CE_state)).recv_cb).unwrap_unchecked())(((CE_state) as *mut CE_handle), CE_context, transfer_context, buf, nbytes, id, flags);
                        qdf_spin_lock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8));
                        if core::hint::unlikely((*(CE_state)).force_break) {
                            qdf_atomic_set((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t), (1 as i32));
                            return;
                        }
                    }
                }
                if ((*(CE_state)).send_cb).is_some() {
                    '__kf_loop_2: while (((((*((*(hif_state)).ce_services)).ce_completed_send_next_nolock).unwrap_unchecked())(CE_state, (((&raw mut (CE_context))) as *mut *mut core::ffi::c_void), (((&raw mut (transfer_context))) as *mut *mut core::ffi::c_void), (((&raw mut (buf))) as *mut u64), (((&raw mut (nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (((&raw mut (sw_idx))) as *mut u32), (((&raw mut (hw_idx))) as *mut u32), (((&raw mut (toeplitz_hash_result))) as *mut u32))) == ((0 as u32))) {
                        qdf_spin_unlock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
                        (((*(CE_state)).send_cb).unwrap_unchecked())(((CE_state) as *mut CE_handle), CE_context, transfer_context, buf, nbytes, id, sw_idx, hw_idx, toeplitz_hash_result);
                        qdf_spin_lock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8));
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: more_watermarks
            2 => {
                if ((*(CE_state)).misc_cbs) != 0 {
                    if ((((*(CE_state)).watermark_cb).is_some()) && (((((((*((*(hif_state)).ce_services)).watermark_int).unwrap_unchecked())(CE_state, (((&raw mut (flags))) as *mut u32))) as i32)) != 0)) {
                        qdf_spin_unlock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
                        (((*(CE_state)).watermark_cb).unwrap_unchecked())(((CE_state) as *mut CE_handle), (*(CE_state)).wm_context, flags);
                        qdf_spin_lock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8));
                    }
                }
                if (((!(ce_srng_based(scn)))) && ((!((*(CE_state)).msi_supported)))) {
                    if hif_is_target_register_access_allowed(scn) {
                        iowrite32((((((((((*((*(scn)).target_ce_def)).d_HOST_IS_SRC_RING_LOW_WATERMARK_MASK) | ((*((*(scn)).target_ce_def)).d_HOST_IS_SRC_RING_HIGH_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_DST_RING_LOW_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_DST_RING_HIGH_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_COPY_COMPLETE_MASK)), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IS_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                    } else {
                        qdf_atomic_set((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t), (0 as i32));
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: target access is not allowed\0".as_ptr()) as *const u8), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return;
                    }
                }
                if ((((*(CE_state)).recv_cb).is_some()) && (((((*((*(hif_state)).ce_services)).ce_recv_entries_done_nolock).unwrap_unchecked())(scn, CE_state)) != 0)) {
                    if ((((mode) == ((((8 as i32)) as u32)))) || ((({ let __old = more_comp_cnt; let __nv = (__old).wrapping_add(1); more_comp_cnt = __nv; __old }) < ((((20 as i32)) as u32))))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        if (((!(ce_srng_based(scn)))) && ((!((*(CE_state)).batch_intr_supported)))) {
                            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Potential infinite loop detected during Rx processing id:%u nentries_mask:0x%x sw read_idx:0x%x hw read_idx:0x%x\0".as_ptr()) as *const u8), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8), (*(CE_state)).id, (*((*(CE_state)).dest_ring)).nentries_mask, (*((*(CE_state)).dest_ring)).sw_index, ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*(CE_state)).ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_CURRENT_DRRI_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                        }
                    }
                }
                if ((((*(CE_state)).send_cb).is_some()) && (((((*((*(hif_state)).ce_services)).ce_send_entries_done_nolock).unwrap_unchecked())(scn, CE_state)) != 0)) {
                    if ((((mode) == ((((8 as i32)) as u32)))) || ((({ let __old = more_snd_comp_cnt; let __nv = (__old).wrapping_add(1); more_snd_comp_cnt = __nv; __old }) < ((((20 as i32)) as u32))))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        if (((!(ce_srng_based(scn)))) && ((!((*(CE_state)).batch_intr_supported)))) {
                            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Potential infinite loop detected during send completion id:%u mask:0x%x sw read_idx:0x%x hw_index:0x%x write_index: 0x%x hw read_idx:0x%x\0".as_ptr()) as *const u8), ((b"ce_engine_service_reg\0".as_ptr()) as *const u8), (*(CE_state)).id, (*((*(CE_state)).src_ring)).nentries_mask, (*((*(CE_state)).src_ring)).sw_index, (*((*(CE_state)).src_ring)).hw_index, (*((*(CE_state)).src_ring)).write_index, ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*(CE_state)).ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_CURRENT_SRRI_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                        }
                    }
                }
                if ((((((*(CE_state)).misc_cbs) as i32)) != 0) && (((*(CE_state)).watermark_cb).is_some())) {
                    if (((*((*(hif_state)).ce_services)).watermark_int).unwrap_unchecked())(CE_state, (((&raw mut (flags))) as *mut u32)) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                qdf_atomic_set((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t), (0 as i32));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1283
#[inline(always)]
unsafe extern "C" fn ce_trace_tasklet_sched_latency(mut ce_state: *mut CE_state) {
    qdf_trace_dp_ce_tasklet_sched_latency((((*(ce_state)).id) as u8), (((*(ce_state)).ce_service_start_time).wrapping_sub((*(ce_state)).ce_tasklet_sched_time)));
}

// source line 1304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_per_engine_service(mut scn: *mut hif_softc, mut CE_id: u32) -> i32 {
    let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
    if (((((hif_is_nss_wifi_enabled(scn)) as i32)) != 0) && (((((*(CE_state)).htt_rx_data) as i32)) != 0)) {
        return (((*(CE_state)).receive_count) as i32);
    }
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [premature rc=0]\0".as_ptr()) as *const u8), ((b"ce_per_engine_service\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (*(CE_state)).receive_count = (0 as u32);
    (*(CE_state)).force_break = ((0 as i32)) != 0;
    (*(CE_state)).ce_service_start_time = qdf_time_sched_clock();
    (*(CE_state)).ce_service_yield_time = (((*(CE_state)).ce_service_start_time).wrapping_add(hif_get_ce_service_max_yield_time(((scn) as *mut hif_opaque_softc))));
    ce_trace_tasklet_sched_latency(CE_state);
    qdf_spin_lock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_per_engine_service\0".as_ptr()) as *const u8));
    (((*(CE_state)).service).unwrap_unchecked())(scn, ((CE_id) as i32));
    qdf_spin_unlock((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: <--[premature rc=%d]\0".as_ptr()) as *const u8), ((b"ce_per_engine_service\0".as_ptr()) as *const u8), (*(CE_state)).receive_count);
    }
    return (((*(CE_state)).receive_count) as i32);
}

// source line 1345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_per_engine_service_any(mut irq: i32, mut scn: *mut hif_softc) {
    let mut CE_id: i32 = 0 as i32;
    let mut intr_summary: u32 = 0 as u32;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(scn)).tasklet_from_intr)) as *mut atomic_t))) != 0)) {
        {
            CE_id = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = CE_id; let __nv = (__old).wrapping_add(1); CE_id = __nv; __old }; }
                if !(((((CE_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
                let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
                if (qdf_atomic_read((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t))) != 0 {
                    qdf_atomic_set((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t), (0 as i32));
                    ce_per_engine_service(scn, ((CE_id) as u32));
                }
            }
        }
        hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
        return;
    }
    intr_summary = ((((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*((*(scn)).target_ce_def)).d_CE_WRAPPER_BASE_ADDRESS).wrapping_add((*((*(scn)).target_ce_def)).d_CE_WRAPPER_INTERRUPT_SUMMARY_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((*((*(scn)).target_ce_def)).d_CE_WRAPPER_INTERRUPT_SUMMARY_HOST_MSI_MASK))) >> (((*((*(scn)).target_ce_def)).d_CE_WRAPPER_INTERRUPT_SUMMARY_HOST_MSI_LSB) as u32));
    {
        CE_id = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = CE_id; let __nv = (__old).wrapping_add(1); CE_id = __nv; __old }; }
            if !((((intr_summary) != 0) && (((((CE_id) as u32)) < ((*(scn)).ce_count))))) { break '__kf_loop_2; }
            if (((intr_summary) & ((((((1 as i32)) << ((CE_id) as u32))) as u32)))) != 0 {
                { let __old = intr_summary; let __nv = (__old & ((((!((((1 as i32)) << ((CE_id) as u32))))) as u32))); intr_summary = __nv; __nv };
            } else {
                continue '__kf_loop_2;
            }
            ce_per_engine_service(scn, ((CE_id) as u32));
        }
    }
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
}

// source line 1384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_disable_any_copy_compl_intr_nolock(mut scn: *mut hif_softc) {
    let mut CE_id: i32 = 0 as i32;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return;
    }
    {
        CE_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = CE_id; let __nv = (__old).wrapping_add(1); CE_id = __nv; __old }; }
            if !(((((CE_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
            let mut ctrl_addr: u32 = (*(CE_state)).ctrl_addr;
            if (((!(((*(CE_state)).disable_copy_compl_intr) != 0))) && (((((*(CE_state)).send_cb).is_some()) || (((*(CE_state)).recv_cb).is_some())))) {
                iowrite32(((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((*((*(scn)).target_ce_def)).d_HOST_IE_COPY_COMPLETE_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            if ((*(CE_state)).watermark_cb).is_some() {
                iowrite32(((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((((((((*((*(scn)).target_ce_def)).d_HOST_IS_SRC_RING_LOW_WATERMARK_MASK) | ((*((*(scn)).target_ce_def)).d_HOST_IS_SRC_RING_HIGH_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_DST_RING_LOW_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_DST_RING_HIGH_WATERMARK_MASK)))))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
}

// source line 1406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_enable_any_copy_compl_intr_nolock(mut scn: *mut hif_softc) {
    let mut CE_id: i32 = 0 as i32;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return;
    }
    {
        CE_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = CE_id; let __nv = (__old).wrapping_add(1); CE_id = __nv; __old }; }
            if !(((((CE_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
            let mut ctrl_addr: u32 = (*(CE_state)).ctrl_addr;
            if (((!(((*(CE_state)).disable_copy_compl_intr) != 0))) && (((((*(CE_state)).send_cb).is_some()) || (((*(CE_state)).recv_cb).is_some())))) {
                iowrite32(((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) | ((*((*(scn)).target_ce_def)).d_HOST_IE_COPY_COMPLETE_MASK)), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
            if ((*(CE_state)).watermark_cb).is_some() {
                iowrite32(((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) | ((((((((*((*(scn)).target_ce_def)).d_HOST_IS_SRC_RING_LOW_WATERMARK_MASK) | ((*((*(scn)).target_ce_def)).d_HOST_IS_SRC_RING_HIGH_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_DST_RING_LOW_WATERMARK_MASK))) | ((*((*(scn)).target_ce_def)).d_HOST_IS_DST_RING_HIGH_WATERMARK_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
}

// source line 1448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_send_cb_register(mut copyeng: *mut CE_handle, mut fn_ptr: Option<unsafe extern "C" fn(*mut CE_handle, *mut core::ffi::c_void, *mut core::ffi::c_void, u64, u32, u32, u32, u32, u32)>, mut ce_send_context: *mut core::ffi::c_void, mut disable_interrupts: i32) {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    if (!(!(CE_state).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error CE state = NULL\0".as_ptr()) as *const u8), ((b"ce_send_cb_register\0".as_ptr()) as *const u8));
        return;
    }
    scn = (*(CE_state)).scn;
    hif_state = ((scn) as *mut HIF_CE_state);
    if (!(!(hif_state).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error HIF state = NULL\0".as_ptr()) as *const u8), ((b"ce_send_cb_register\0".as_ptr()) as *const u8));
        return;
    }
    (*(CE_state)).send_context = ce_send_context;
    (*(CE_state)).send_cb = fn_ptr;
    (((*((*(hif_state)).ce_services)).ce_per_engine_handler_adjust).unwrap_unchecked())(CE_state, disable_interrupts);
}

// source line 1487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_recv_cb_register(mut copyeng: *mut CE_handle, mut fn_ptr: Option<unsafe extern "C" fn(*mut CE_handle, *mut core::ffi::c_void, *mut core::ffi::c_void, u64, u32, u32, u32)>, mut CE_recv_context: *mut core::ffi::c_void, mut disable_interrupts: i32) {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    if (!(!(CE_state).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR CE state = NULL\0".as_ptr()) as *const u8), ((b"ce_recv_cb_register\0".as_ptr()) as *const u8));
        return;
    }
    scn = (*(CE_state)).scn;
    hif_state = ((scn) as *mut HIF_CE_state);
    if (!(!(hif_state).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error HIF state = NULL\0".as_ptr()) as *const u8), ((b"ce_recv_cb_register\0".as_ptr()) as *const u8));
        return;
    }
    (*(CE_state)).recv_context = CE_recv_context;
    (*(CE_state)).recv_cb = fn_ptr;
    (((*((*(hif_state)).ce_services)).ce_per_engine_handler_adjust).unwrap_unchecked())(CE_state, disable_interrupts);
}

// source line 1522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_watermark_cb_register(mut copyeng: *mut CE_handle, mut fn_ptr: Option<unsafe extern "C" fn(*mut CE_handle, *mut core::ffi::c_void, u32)>, mut CE_wm_context: *mut core::ffi::c_void) {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    (*(CE_state)).watermark_cb = fn_ptr;
    (*(CE_state)).wm_context = CE_wm_context;
    (((*((*(hif_state)).ce_services)).ce_per_engine_handler_adjust).unwrap_unchecked())(CE_state, (0 as i32));
    if (fn_ptr).is_some() {
        (*(CE_state)).misc_cbs = (((1 as i32)) as u8);
    }
}

// source line 1584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_get_rx_pending(mut scn: *mut hif_softc) -> bool {
    let mut CE_id: i32 = 0 as i32;
    {
        CE_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = CE_id; let __nv = (__old).wrapping_add(1); CE_id = __nv; __old }; }
            if !(((((CE_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
            if (qdf_atomic_read((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_check_rx_pending(mut CE_state: *mut CE_state) -> bool {
    if (qdf_atomic_read((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t))) != 0 {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

