// ===========================================================================
// LAYER 1: Module Core Logic — ce_service_srng
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_service_srng.c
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
    pub static mut ce_service_srng: ce_ops = unsafe { { let mut __init: ce_ops = core::mem::zeroed();
__init.ce_get_desc_size = Some(ce_get_desc_size_srng);
__init.ce_ring_setup = Some(ce_ring_setup_srng);
__init.ce_srng_cleanup = Some(ce_ring_cleanup_srng);
__init.ce_sendlist_send = Some(ce_sendlist_send_srng);
__init.ce_completed_recv_next_nolock = Some(ce_completed_recv_next_nolock_srng);
__init.ce_revoke_recv_next = Some(ce_revoke_recv_next_srng);
__init.ce_cancel_send_next = Some(ce_cancel_send_next_srng);
__init.ce_recv_buf_enqueue = Some(ce_recv_buf_enqueue_srng);
__init.ce_per_engine_handler_adjust = Some(ce_per_engine_handler_adjust_srng);
__init.ce_send_nolock = Some(ce_send_nolock_srng);
__init.watermark_int = Some(ce_check_int_watermark_srng);
__init.ce_completed_send_next_nolock = Some(ce_completed_send_next_nolock_srng);
__init.ce_recv_entries_done_nolock = Some(ce_recv_entries_done_nolock_srng);
__init.ce_send_entries_done_nolock = Some(ce_send_entries_done_nolock_srng);
__init.ce_prepare_shadow_register_v2_cfg = Some(ce_prepare_shadow_register_v2_cfg_srng);
__init.ce_prepare_shadow_register_v3_cfg = Some(ce_prepare_shadow_register_v3_cfg_srng);
__init.ce_get_index_info = Some(ce_get_index_info_srng);
__init.ce_set_irq_config_by_ceid = Some(ce_set_srng_msi_irq_config_by_ceid);
__init.ce_get_direct_link_dest_buffers = Some(ce_get_direct_link_dest_srng_buffers);
__init.ce_get_direct_link_ring_info = Some(ce_get_direct_link_srng_info);
__init } };
}
use __globals::ce_service_srng;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_services_srng: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_services_srng ; .previous");

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_display_ctrl_traffic_pipes_state(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut CE_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut hp: u32 = (0 as u32);
    let mut tp: u32 = (0 as u32);
    CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset(((2 as i32)) as isize))) as *mut CE_state);
    hal_get_sw_hptp((*(scn)).hal_soc, (((*((*(CE_state)).status_ring)).srng_ctx) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: CE-2 Dest status ring current snapshot HP:%u TP:%u\0".as_ptr()) as *const u8), ((b"hif_display_ctrl_traffic_pipes_state\0".as_ptr()) as *const u8), hp, tp);
    hp = (0 as u32);
    tp = (0 as u32);
    CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset(((3 as i32)) as isize))) as *mut CE_state);
    hal_get_sw_hptp((*(scn)).hal_soc, (((*((*(CE_state)).src_ring)).srng_ctx) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: CE-3 Source ring current snapshot HP:%u TP:%u\0".as_ptr()) as *const u8), ((b"hif_display_ctrl_traffic_pipes_state\0".as_ptr()) as *const u8), hp, tp);
}

// source line 161
unsafe extern "C" fn ce_send_nolock_srng(mut copyeng: *mut CE_handle, mut per_transfer_context: *mut core::ffi::c_void, mut buffer: u64, mut nbytes: u32, mut transfer_id: u32, mut flags: u32, mut user_flags: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut src_ring: *mut CE_ring_state = (*(CE_state)).src_ring;
    let mut nentries_mask: u32 = (*(src_ring)).nentries_mask;
    let mut write_index: u32 = (*(src_ring)).write_index;
    let mut dma_addr: u64 = buffer;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    if core::hint::unlikely(((hal_srng_src_num_avail((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle), (0 as i32))) <= ((0 as u32)))) {
        {
            { let __lp = ((&raw mut ((*(scn)).pkt_stats).ce_ring_delta_fail_count)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
        }
        hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
        return (((16 as i32)) as u32);
    }
    {
        let mut event_type: u32 = (((35 as i32)) as u32);
        let mut src_desc: *mut ce_srng_src_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_src_desc);
        if (hal_srng_access_start((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) != 0 {
            hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
            return (((16 as i32)) as u32);
        }
        src_desc = ((hal_srng_src_get_next_reaped((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) as *mut ce_srng_src_desc);
        if (!(!(src_desc).is_null())) {
            hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
            return (((4 as i32)) as u32);
        }
        (*(src_desc)).buffer_addr_lo = ((((dma_addr) & ((((4294967295 as u32)) as u64)))) as u32);
        ce_srng_src_desc::__bf_set_buffer_addr_hi(((src_desc) as *mut ce_srng_src_desc), ((((((dma_addr) >> (((32 as i32)) as u32))) & ((((255 as i32)) as u64)))) as u32));
        ce_srng_src_desc::__bf_set_meta_data(((src_desc) as *mut ce_srng_src_desc), transfer_id);
        ce_srng_src_desc::__bf_set_byte_swap(((src_desc) as *mut ce_srng_src_desc), (((((((((((*(CE_state)).attr_flags) & ((((2 as i32)) as u32)))) != ((0 as u32)))) as i32)) & (((((((flags) & ((((1 as i32)) as u32)))) == ((0 as u32)))) as i32)))) as u32));
        ce_srng_src_desc::__bf_set_gather(((src_desc) as *mut ce_srng_src_desc), ((((((flags) & ((((65536 as i32)) as u32)))) != ((0 as u32)))) as u32));
        ce_srng_src_desc::__bf_set_nbytes(((src_desc) as *mut ce_srng_src_desc), nbytes);
        (*((*(src_ring)).per_transfer_context).wrapping_offset((write_index) as isize)) = per_transfer_context;
        write_index = ((((write_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
        hal_srng_access_end((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle));
        hif_record_ce_srng_desc_event(scn, (((*(CE_state)).id) as i32), event_type, ((src_desc) as *mut ce_srng_desc), per_transfer_context, (((*(src_ring)).write_index) as i32), ((nbytes) as i32), (*(src_ring)).srng_ctx);
        (*(src_ring)).write_index = write_index;
        status = (0 as u32);
    }
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
    return status;
}

// source line 244
unsafe extern "C" fn ce_sendlist_send_srng(mut copyeng: *mut CE_handle, mut per_transfer_context: *mut core::ffi::c_void, mut sendlist: *mut ce_sendlist, mut transfer_id: u32) -> u32 {
    let mut status: u32 = (((2 as i32)) as u32);
    let mut sl: *mut ce_sendlist_s = ((sendlist) as *mut ce_sendlist_s);
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut src_ring: *mut CE_ring_state = (*(CE_state)).src_ring;
    let mut num_items: u32 = (*(sl)).num_items;
    let mut sw_index: u32 = 0 as u32;
    let mut write_index: u32 = 0 as u32;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    {
        if (!(((((num_items) > ((0 as u32)))) && (((num_items) < ((*(src_ring)).nentries)))))) {
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_sendlist_send_srng\0".as_ptr()) as *const u8));
    sw_index = (*(src_ring)).sw_index;
    write_index = (*(src_ring)).write_index;
    if ((hal_srng_src_num_avail((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle), (0 as i32))) >= (num_items)) {
        let mut item: *mut ce_sendlist_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_sendlist_item);
        let mut i: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((num_items).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
                item = (((((((&raw mut (*(sl)).item)) as *mut ce_sendlist_item)).wrapping_offset((i) as isize))) as *mut ce_sendlist_item);
                {
                    if (!((((*(item)).send_type) == ((0 as u32))))) {
                    }
                }
                status = ce_send_nolock_srng(copyeng, (((3469655791 as u32)) as *mut core::ffi::c_void), (*(item)).data, ((*(item)).u).nbytes, transfer_id, (((*(item)).flags) | ((((65536 as i32)) as u32))), (*(item)).user_flags);
                {
                    if (!(((status) == ((0 as u32))))) {
                    }
                }
            }
        }
        item = (((((((&raw mut (*(sl)).item)) as *mut ce_sendlist_item)).wrapping_offset((i) as isize))) as *mut ce_sendlist_item);
        {
            if (!((((*(item)).send_type) == ((0 as u32))))) {
            }
        }
        status = ce_send_nolock_srng(copyeng, per_transfer_context, (*(item)).data, ((*(item)).u).nbytes, transfer_id, (*(item)).flags, (*(item)).user_flags);
        {
            if (!(((status) == ((0 as u32))))) {
            }
        }
        qdf_nbuf_set_state(((per_transfer_context) as *mut sk_buff), (((8 as i32)) as u8));
    } else {
    }
    qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 325
unsafe extern "C" fn ce_recv_buf_enqueue_srng(mut copyeng: *mut CE_handle, mut per_recv_context: *mut core::ffi::c_void, mut buffer: u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut dest_ring: *mut CE_ring_state = (*(CE_state)).dest_ring;
    let mut nentries_mask: u32 = (*(dest_ring)).nentries_mask;
    let mut write_index: u32 = 0 as u32;
    let mut sw_index: u32 = 0 as u32;
    let mut dma_addr: u64 = buffer;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    let mut dest_desc: *mut ce_srng_dest_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_dest_desc);
    qdf_spin_lock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_recv_buf_enqueue_srng\0".as_ptr()) as *const u8));
    write_index = (*(dest_ring)).write_index;
    sw_index = (*(dest_ring)).sw_index;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
        return (((23 as i32)) as u32);
    }
    hal_srng_check_and_update_hptp((((*(scn)).hal_soc) as *mut hal_soc), (((*(dest_ring)).srng_ctx) as *mut hal_srng), (!(((*(CE_state)).receive_count) != 0)));
    if (hal_srng_access_start((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(dest_ring)).srng_ctx) as *mut hal_ring_handle))) != 0 {
        qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
        return (((16 as i32)) as u32);
    }
    if ((hal_srng_src_num_avail((*(scn)).hal_soc, (((*(dest_ring)).srng_ctx) as *mut hal_ring_handle), (0 as i32))) > ((0 as u32))) {
        dest_desc = ((hal_srng_src_get_next((*(scn)).hal_soc, (((*(dest_ring)).srng_ctx) as *mut hal_ring_handle))) as *mut ce_srng_dest_desc);
        if (!(!(dest_desc).is_null())) {
            status = (((16 as i32)) as u32);
        } else {
            {
                (*(dest_desc)).buffer_addr_lo = ((((dma_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                ce_srng_dest_desc::__bf_set_buffer_addr_hi(((dest_desc) as *mut ce_srng_dest_desc), ((((((dma_addr) >> (((32 as i32)) as u32))) & ((((255 as i32)) as u64)))) as u32));
            }
            (*((*(dest_ring)).per_transfer_context).wrapping_offset((write_index) as isize)) = per_recv_context;
            write_index = ((((write_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
            status = (0 as u32);
        }
    } else {
        dest_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_dest_desc);
        status = (((16 as i32)) as u32);
    }
    (*(dest_ring)).write_index = write_index;
    hal_srng_access_end((*(scn)).hal_soc, (((*(dest_ring)).srng_ctx) as *mut hal_ring_handle));
    hif_record_ce_srng_desc_event(scn, (((*(CE_state)).id) as i32), (((36 as i32)) as u32), ((dest_desc) as *mut ce_srng_desc), per_recv_context, (((*(dest_ring)).write_index) as i32), (0 as i32), (*(dest_ring)).srng_ctx);
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
    qdf_spin_unlock_bh((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 401
unsafe extern "C" fn ce_recv_entries_done_nolock_srng(mut scn: *mut hif_softc, mut CE_state: *mut CE_state) -> u32 {
    let mut status_ring: *mut CE_ring_state = (*(CE_state)).status_ring;
    return hal_srng_dst_num_valid((*(scn)).hal_soc, (((*(status_ring)).srng_ctx) as *mut hal_ring_handle), (0 as i32));
}

// source line 415
unsafe extern "C" fn ce_send_entries_done_nolock_srng(mut scn: *mut hif_softc, mut CE_state: *mut CE_state) -> u32 {
    let mut src_ring: *mut CE_ring_state = (*(CE_state)).src_ring;
    let mut count: i32 = (0 as i32);
    if (hal_srng_access_start((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) != 0 {
        return (0 as u32);
    }
    count = ((hal_srng_src_done_val((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) as i32);
    hal_srng_access_end_reap((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle));
    return ((count) as u32);
}

// source line 437
unsafe extern "C" fn ce_completed_recv_next_nolock_srng(mut CE_state: *mut CE_state, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64, mut nbytesp: *mut u32, mut transfer_idp: *mut u32, mut flagsp: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dest_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    let mut status_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    let mut nentries_mask: u32 = 0 as u32;
    let mut sw_index: u32 = 0 as u32;
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut dest_status: *mut ce_srng_dest_status_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_dest_status_desc);
    let mut nbytes: i32 = 0 as i32;
    let mut dest_status_info: ce_srng_dest_status_desc = core::mem::zeroed::<ce_srng_dest_status_desc>();
    let mut hp: u32 = 0 as u32;
    let mut tp: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_done: {
        dest_ring = (*(CE_state)).dest_ring;
        status_ring = (*(CE_state)).status_ring;
        nentries_mask = (*(dest_ring)).nentries_mask;
        sw_index = (*(dest_ring)).sw_index;
        scn = (*(CE_state)).scn;
        dest_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_dest_status_desc);
        hal_srng_check_and_update_hptp((((*(scn)).hal_soc) as *mut hal_soc), (((*(status_ring)).srng_ctx) as *mut hal_srng), (!(((*(CE_state)).receive_count) != 0)));
        if (hal_srng_access_start((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(status_ring)).srng_ctx) as *mut hal_ring_handle))) != 0 {
            return (((16 as i32)) as u32);
        }
        dest_status = ((hal_srng_dst_peek((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(status_ring)).srng_ctx) as *mut hal_ring_handle))) as *mut ce_srng_dest_status_desc);
        if (!(!(dest_status).is_null())) {
            hal_srng_access_end_reap((*(scn)).hal_soc, (((*(status_ring)).srng_ctx) as *mut hal_ring_handle));
            return (((16 as i32)) as u32);
        }
        dest_status_info = (*(dest_status));
        nbytes = ((ce_srng_dest_status_desc::__bf_get_nbytes((((&raw mut (dest_status_info))) as *const ce_srng_dest_status_desc))) as i32);
        if ((nbytes) == ((0 as i32))) {
            hal_get_sw_hptp((*(scn)).hal_soc, (((*(status_ring)).srng_ctx) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: No data to reap, hp %d tp %d\0".as_ptr()) as *const u8), ((b"ce_completed_recv_next_nolock_srng\0".as_ptr()) as *const u8), hp, tp);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            status = (((16 as i32)) as u32);
            hal_srng_access_end_reap((*(scn)).hal_soc, (((*(status_ring)).srng_ctx) as *mut hal_ring_handle));
            break '__lbl_done;
        }
        hal_srng_dst_get_next((*(scn)).hal_soc, (((*(status_ring)).srng_ctx) as *mut hal_ring_handle));
        ce_srng_dest_status_desc::__bf_set_nbytes(((dest_status) as *mut ce_srng_dest_status_desc), (0 as u32));
        (*(nbytesp)) = ((nbytes) as u32);
        (*(transfer_idp)) = ce_srng_dest_status_desc::__bf_get_meta_data((((&raw mut (dest_status_info))) as *const ce_srng_dest_status_desc));
        (*(flagsp)) = (((if (((ce_srng_dest_status_desc::__bf_get_byte_swap((((&raw mut (dest_status_info))) as *const ce_srng_dest_status_desc))) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
        if !(per_CE_contextp).is_null() {
            (*(per_CE_contextp)) = (*(CE_state)).recv_context;
        }
        if !(per_transfer_contextp).is_null() {
            (*(per_transfer_contextp)) = (*((*(dest_ring)).per_transfer_context).wrapping_offset((sw_index) as isize));
        }
        (*((*(dest_ring)).per_transfer_context).wrapping_offset((sw_index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        sw_index = ((((sw_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
        (*(dest_ring)).sw_index = sw_index;
        status = (0 as u32);
        hal_srng_access_end((*(scn)).hal_soc, (((*(status_ring)).srng_ctx) as *mut hal_ring_handle));
        hif_record_ce_srng_desc_event(scn, (((*(CE_state)).id) as i32), (((37 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_desc), (*((*(dest_ring)).per_transfer_context).wrapping_offset((sw_index) as isize)), (((*(dest_ring)).sw_index) as i32), nbytes, (*(dest_ring)).srng_ctx);
    } // label: done
    hif_record_ce_srng_desc_event(scn, (((*(CE_state)).id) as i32), (((38 as i32)) as u32), ((dest_status) as *mut ce_srng_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (0 as i32), (*(status_ring)).srng_ctx);
    return status;
    0 as u32
}

// source line 544
unsafe extern "C" fn ce_revoke_recv_next_srng(mut copyeng: *mut CE_handle, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64) -> u32 {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut dest_ring: *mut CE_ring_state = (*(CE_state)).dest_ring;
    let mut sw_index: u32 = 0 as u32;
    if (!(!(dest_ring).is_null())) {
        return (((16 as i32)) as u32);
    }
    sw_index = (*(dest_ring)).sw_index;
    if !(per_CE_contextp).is_null() {
        (*(per_CE_contextp)) = (*(CE_state)).recv_context;
    }
    if !(per_transfer_contextp).is_null() {
        (*(per_transfer_contextp)) = (*((*(dest_ring)).per_transfer_context).wrapping_offset((sw_index) as isize));
    }
    if (!(!((*((*(dest_ring)).per_transfer_context).wrapping_offset((sw_index) as isize))).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*((*(dest_ring)).per_transfer_context).wrapping_offset((sw_index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    sw_index = ((((sw_index).wrapping_add((((1 as i32)) as u32)))) & ((*(dest_ring)).nentries_mask));
    (*(dest_ring)).sw_index = sw_index;
    return (0 as u32);
}

// source line 585
unsafe extern "C" fn ce_completed_send_next_nolock_srng(mut CE_state: *mut CE_state, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64, mut nbytesp: *mut u32, mut transfer_idp: *mut u32, mut sw_idx: *mut u32, mut hw_idx: *mut u32, mut toeplitz_hash_result: *mut u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut src_ring: *mut CE_ring_state = (*(CE_state)).src_ring;
    let mut nentries_mask: u32 = (*(src_ring)).nentries_mask;
    let mut sw_index: u32 = (*(src_ring)).sw_index;
    let mut swi: u32 = (*(src_ring)).sw_index;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    let mut src_desc: *mut ce_srng_src_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_src_desc);
    if (hal_srng_access_start((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) != 0 {
        status = (((16 as i32)) as u32);
        return status;
    }
    src_desc = ((hal_srng_src_reap_next((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) as *mut ce_srng_src_desc);
    if !(src_desc).is_null() {
        hif_record_ce_srng_desc_event(scn, (((*(CE_state)).id) as i32), (((5 as i32)) as u32), ((src_desc) as *mut ce_srng_desc), (*((*(src_ring)).per_transfer_context).wrapping_offset((swi) as isize)), ((swi) as i32), ((ce_srng_src_desc::__bf_get_nbytes(((src_desc) as *const ce_srng_src_desc))) as i32), (*(src_ring)).srng_ctx);
        (*(bufferp)) = (((((*(src_desc)).buffer_addr_lo) as u64)).wrapping_add(((((((((ce_srng_src_desc::__bf_get_buffer_addr_hi(((src_desc) as *const ce_srng_src_desc))) as i32)) & ((255 as i32)))) as u64)) << (((32 as i32)) as u32))));
        (*(nbytesp)) = ce_srng_src_desc::__bf_get_nbytes(((src_desc) as *const ce_srng_src_desc));
        (*(transfer_idp)) = ce_srng_src_desc::__bf_get_meta_data(((src_desc) as *const ce_srng_src_desc));
        (*(toeplitz_hash_result)) = (0 as u32);
        if !(per_CE_contextp).is_null() {
            (*(per_CE_contextp)) = (*(CE_state)).send_context;
        }
        if !(per_transfer_contextp).is_null() {
            (*(per_transfer_contextp)) = (*((*(src_ring)).per_transfer_context).wrapping_offset((sw_index) as isize));
        }
        (*((*(src_ring)).per_transfer_context).wrapping_offset((sw_index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        sw_index = ((((sw_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
        (*(src_ring)).sw_index = sw_index;
        status = (0 as u32);
    }
    hal_srng_access_end_reap((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle));
    return status;
}

// source line 649
unsafe extern "C" fn ce_cancel_send_next_srng(mut copyeng: *mut CE_handle, mut per_CE_contextp: *mut *mut core::ffi::c_void, mut per_transfer_contextp: *mut *mut core::ffi::c_void, mut bufferp: *mut u64, mut nbytesp: *mut u32, mut transfer_idp: *mut u32, mut toeplitz_hash_result: *mut u32) -> u32 {
    let mut CE_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut src_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    let mut nentries_mask: u32 = 0 as u32;
    let mut sw_index: u32 = 0 as u32;
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut src_desc: *mut ce_srng_src_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_srng_src_desc);
    CE_state = ((copyeng) as *mut CE_state);
    src_ring = (*(CE_state)).src_ring;
    if (!(!(src_ring).is_null())) {
        return (((16 as i32)) as u32);
    }
    nentries_mask = (*(src_ring)).nentries_mask;
    sw_index = (*(src_ring)).sw_index;
    scn = (*(CE_state)).scn;
    if (hal_srng_access_start((((*(scn)).hal_soc) as *mut hal_soc_handle), (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) != 0 {
        status = (((16 as i32)) as u32);
        return status;
    }
    src_desc = ((hal_srng_src_pending_reap_next((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle))) as *mut ce_srng_src_desc);
    if !(src_desc).is_null() {
        (*(bufferp)) = (((((*(src_desc)).buffer_addr_lo) as u64)).wrapping_add(((((((((ce_srng_src_desc::__bf_get_buffer_addr_hi(((src_desc) as *const ce_srng_src_desc))) as i32)) & ((255 as i32)))) as u64)) << (((32 as i32)) as u32))));
        (*(nbytesp)) = ce_srng_src_desc::__bf_get_nbytes(((src_desc) as *const ce_srng_src_desc));
        (*(transfer_idp)) = ce_srng_src_desc::__bf_get_meta_data(((src_desc) as *const ce_srng_src_desc));
        (*(toeplitz_hash_result)) = (0 as u32);
        if !(per_CE_contextp).is_null() {
            (*(per_CE_contextp)) = (*(CE_state)).send_context;
        }
        if !(per_transfer_contextp).is_null() {
            (*(per_transfer_contextp)) = (*((*(src_ring)).per_transfer_context).wrapping_offset((sw_index) as isize));
        }
        (*((*(src_ring)).per_transfer_context).wrapping_offset((sw_index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        sw_index = ((((sw_index).wrapping_add((((1 as i32)) as u32)))) & (nentries_mask));
        (*(src_ring)).sw_index = sw_index;
        status = (0 as u32);
    }
    hal_srng_access_end_reap((*(scn)).hal_soc, (((*(src_ring)).srng_ctx) as *mut hal_ring_handle));
    return status;
}

// source line 719
unsafe extern "C" fn ce_per_engine_handler_adjust_srng(mut CE_state: *mut CE_state, mut disable_copy_compl_intr: i32) {
}

// source line 724
unsafe extern "C" fn ce_check_int_watermark_srng(mut CE_state: *mut CE_state, mut flags: *mut u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 731
unsafe extern "C" fn ce_get_desc_size_srng(mut ring_type: u8) -> u32 {
    match ((((ring_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (((16u64)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((8u64)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((16u64)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 746
unsafe extern "C" fn ce_srng_msi_ring_params_setup(mut scn: *mut hif_softc, mut ce_id: u32, mut ring_params: *mut hal_srng_params) {
    let mut addr_low: u32 = 0 as u32;
    let mut addr_high: u32 = 0 as u32;
    let mut msi_data_start: u32 = 0 as u32;
    let mut msi_data_count: u32 = 0 as u32;
    let mut msi_irq_start: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut irq_id: i32 = 0 as i32;
    ret = pld_get_user_msi_assignment((*((*(scn)).qdf_dev)).dev, ((b"CE\0".as_ptr()) as *mut u8), (((((&raw mut (msi_data_count))) as *mut u32)) as *mut i32), (((&raw mut (msi_data_start))) as *mut u32), (((&raw mut (msi_irq_start))) as *mut u32));
    if (ret) != 0 {
        return;
    }
    irq_id = (((*((((&raw mut (*((*(scn)).int_assignment)).msi_idx)) as *mut u8)).wrapping_offset((ce_id) as isize))) as i32);
    pld_get_msi_address((*((*(scn)).qdf_dev)).dev, (((&raw mut (addr_low))) as *mut u32), (((&raw mut (addr_high))) as *mut u32));
    (*(ring_params)).msi_addr = ((addr_low) as u64);
    { let __lp = ((&raw mut (*(ring_params)).msi_addr)) as *mut u64; let __old = *__lp; let __nv = (__old | (((((addr_high) as u64)) << (((32 as i32)) as u32)))); *__lp = __nv; __nv };
    (*(ring_params)).msi_data = ((((irq_id) as u32)).wrapping_add(msi_data_start));
    { let __lp = ((&raw mut (*(ring_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
    __qdf_trace_noop((((61 as i32)) as u32), ((b"ce_id %d irq_id %d, msi_addr %pK, msi_data %d\0".as_ptr()) as *const u8), ce_id, irq_id, (((*(ring_params)).msi_addr) as *mut core::ffi::c_void), (*(ring_params)).msi_data);
}

// source line 777
unsafe extern "C" fn ce_srng_src_ring_setup(mut scn: *mut hif_softc, mut ce_id: u32, mut src_ring: *mut CE_ring_state, mut attr: *mut CE_attr) {
    let mut ring_params: hal_srng_params = { let mut __init: hal_srng_params = core::mem::zeroed();
__init.ring_base_paddr = (0 as u64);
__init };
    __qdf_trace_noop((((61 as i32)) as u32), ((b"%s: ce_id %d\0".as_ptr()) as *const u8), ((b"ce_srng_src_ring_setup\0".as_ptr()) as *const u8), ce_id);
    (ring_params).ring_base_paddr = (*(src_ring)).base_addr_CE_space;
    (ring_params).ring_base_vaddr = (*(src_ring)).base_addr_owner_space;
    (ring_params).num_entries = (*(src_ring)).nentries;
    if (!(((((((8 as i32)) as u32)) & ((*(attr)).flags))) != 0)) {
        ce_srng_msi_ring_params_setup(scn, ce_id, (((&raw mut (ring_params))) as *mut hal_srng_params));
        (ring_params).intr_timer_thres_us = (0 as u32);
        (ring_params).intr_batch_cntr_thres_entries = (((1 as i32)) as u32);
        (ring_params).prefetch_timer = (0 as u32);
    }
    (*(src_ring)).srng_ctx = hal_srng_setup((*(scn)).hal_soc, (8 as i32), ((ce_id) as i32), (0 as i32), (((&raw mut (ring_params))) as *mut hal_srng_params), ((0 as i32)) != 0);
}

// source line 809
unsafe extern "C" fn ce_srng_initialize_dest_ring_thresh(mut dest_ring: *mut CE_ring_state, mut ring_params: *mut hal_srng_params) {
    (*(ring_params)).low_threshold = (((*(dest_ring)).nentries) >> (((3 as i32)) as u32));
    (*(ring_params)).intr_timer_thres_us = (0 as u32);
    (*(ring_params)).intr_batch_cntr_thres_entries = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(ring_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 830
#[inline(always)]
unsafe extern "C" fn ce_is_status_ring_timer_thresh_war_needed() -> bool {
    return ((0 as i32)) != 0;
}

// source line 859
unsafe extern "C" fn ce_srng_initialize_dest_timer_interrupt_war(mut dest_ring: *mut CE_ring_state, mut ring_params: *mut hal_srng_params) {
    let mut num_buffers_when_fully_posted: i32 = (((((*(dest_ring)).nentries).wrapping_sub((((2 as i32)) as u32)))) as i32);
    (*(ring_params)).low_threshold = ((((num_buffers_when_fully_posted).wrapping_sub((1 as i32)))) as u32);
    (*(ring_params)).intr_timer_thres_us = (((1024 as i32)) as u32);
    (*(ring_params)).intr_batch_cntr_thres_entries = (0 as u32);
    { let __lp = ((&raw mut (*(ring_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 871
unsafe extern "C" fn ce_srng_dest_ring_setup(mut scn: *mut hif_softc, mut ce_id: u32, mut dest_ring: *mut CE_ring_state, mut attr: *mut CE_attr) {
    let mut ring_params: hal_srng_params = { let mut __init: hal_srng_params = core::mem::zeroed();
__init.ring_base_paddr = (0 as u64);
__init };
    __qdf_trace_noop((((61 as i32)) as u32), ((b"ce_id: %d\0".as_ptr()) as *const u8), ce_id);
    (ring_params).ring_base_paddr = (*(dest_ring)).base_addr_CE_space;
    (ring_params).ring_base_vaddr = (*(dest_ring)).base_addr_owner_space;
    (ring_params).num_entries = (*(dest_ring)).nentries;
    (ring_params).max_buffer_length = (((*(attr)).src_sz_max) as u16);
    if (!(((((((8 as i32)) as u32)) & ((*(attr)).flags))) != 0)) {
        ce_srng_msi_ring_params_setup(scn, ce_id, (((&raw mut (ring_params))) as *mut hal_srng_params));
        if ce_is_status_ring_timer_thresh_war_needed() {
            ce_srng_initialize_dest_timer_interrupt_war(dest_ring, (((&raw mut (ring_params))) as *mut hal_srng_params));
        } else {
            ce_srng_initialize_dest_ring_thresh(dest_ring, (((&raw mut (ring_params))) as *mut hal_srng_params));
        }
        (ring_params).prefetch_timer = (0 as u32);
    }
    (*(dest_ring)).srng_ctx = hal_srng_setup((*(scn)).hal_soc, (9 as i32), ((ce_id) as i32), (0 as i32), (((&raw mut (ring_params))) as *mut hal_srng_params), ((0 as i32)) != 0);
}

// source line 913
#[inline(always)]
unsafe extern "C" fn ce_status_ring_config_int_threshold(mut scn: *mut hif_softc, mut ring_params: *mut hal_srng_params) {
    (*(ring_params)).intr_timer_thres_us = ((((*(scn)).ini_cfg).ce_status_ring_timer_threshold) as u32);
    (*(ring_params)).intr_batch_cntr_thres_entries = ((((*(scn)).ini_cfg).ce_status_ring_batch_count_threshold) as u32);
}

// source line 931
unsafe extern "C" fn ce_srng_status_ring_setup(mut scn: *mut hif_softc, mut ce_id: u32, mut status_ring: *mut CE_ring_state, mut attr: *mut CE_attr) {
    let mut ring_params: hal_srng_params = { let mut __init: hal_srng_params = core::mem::zeroed();
__init.ring_base_paddr = (0 as u64);
__init };
    __qdf_trace_noop((((61 as i32)) as u32), ((b"ce_id: %d\0".as_ptr()) as *const u8), ce_id);
    (ring_params).ring_base_paddr = (*(status_ring)).base_addr_CE_space;
    (ring_params).ring_base_vaddr = (*(status_ring)).base_addr_owner_space;
    (ring_params).num_entries = (*(status_ring)).nentries;
    if (!(((((((8 as i32)) as u32)) & ((*(attr)).flags))) != 0)) {
        ce_srng_msi_ring_params_setup(scn, ce_id, (((&raw mut (ring_params))) as *mut hal_srng_params));
        ce_status_ring_config_int_threshold(scn, (((&raw mut (ring_params))) as *mut hal_srng_params));
    }
    (*(status_ring)).srng_ctx = hal_srng_setup((*(scn)).hal_soc, (10 as i32), ((ce_id) as i32), (0 as i32), (((&raw mut (ring_params))) as *mut hal_srng_params), ((0 as i32)) != 0);
}

// source line 952
unsafe extern "C" fn ce_ring_setup_srng(mut scn: *mut hif_softc, mut ring_type: u8, mut ce_id: u32, mut ring: *mut CE_ring_state, mut attr: *mut CE_attr) -> i32 {
    match ((((ring_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ce_srng_src_ring_setup(scn, ce_id, ring, attr);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ce_srng_dest_ring_setup(scn, ce_id, ring, attr);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ce_srng_status_ring_setup(scn, ce_id, ring, attr);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 974
unsafe extern "C" fn ce_ring_cleanup_srng(mut scn: *mut hif_softc, mut CE_state: *mut CE_state, mut ring_type: u8) {
    let mut hal_srng: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    match ((((ring_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            hal_srng = (((*((*(CE_state)).src_ring)).srng_ctx) as *mut hal_ring_handle);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hal_srng = (((*((*(CE_state)).dest_ring)).srng_ctx) as *mut hal_ring_handle);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            hal_srng = (((*((*(CE_state)).status_ring)).srng_ctx) as *mut hal_ring_handle);
            break '__kf_sw_1;
        },
        _ => {}
    }
    if !(hal_srng).is_null() {
        hal_srng_cleanup((*(scn)).hal_soc, hal_srng, ((0 as i32)) != 0);
    }
}

// source line 996
unsafe extern "C" fn ce_construct_shadow_config_srng(mut scn: *mut hif_softc) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_id: i32 = 0 as i32;
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            if (((*((*(hif_state)).host_ce_config).wrapping_offset((ce_id) as isize))).src_nentries) != 0 {
                hal_set_one_shadow_config((*(scn)).hal_soc, (8 as i32), ce_id);
            }
            if (((*((*(hif_state)).host_ce_config).wrapping_offset((ce_id) as isize))).dest_nentries) != 0 {
                hal_set_one_shadow_config((*(scn)).hal_soc, (9 as i32), ce_id);
                hal_set_one_shadow_config((*(scn)).hal_soc, (10 as i32), ce_id);
            }
        }
    }
}

// source line 1016
unsafe extern "C" fn ce_prepare_shadow_register_v2_cfg_srng(mut scn: *mut hif_softc, mut shadow_config: *mut *mut pld_shadow_reg_v2_cfg, mut num_shadow_registers_configured: *mut i32) {
    if (!(!((*(scn)).hal_soc).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal not initialized: not initializing shadow config\0".as_ptr()) as *const u8), ((b"ce_prepare_shadow_register_v2_cfg_srng\0".as_ptr()) as *const u8));
        return;
    }
    hal_get_shadow_config((*(scn)).hal_soc, shadow_config, num_shadow_registers_configured);
    if (((*(num_shadow_registers_configured))) != ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal shadow register configuration already constructed\0".as_ptr()) as *const u8), ((b"ce_prepare_shadow_register_v2_cfg_srng\0".as_ptr()) as *const u8));
        return;
    }
    hal_construct_srng_shadow_regs((*(scn)).hal_soc);
    ce_construct_shadow_config_srng(scn);
    hal_set_shadow_regs((*(scn)).hal_soc);
    hal_construct_shadow_regs((*(scn)).hal_soc);
    hal_get_shadow_config((*(scn)).hal_soc, shadow_config, num_shadow_registers_configured);
}

// source line 1044
unsafe extern "C" fn ce_prepare_shadow_register_v3_cfg_srng(mut scn: *mut hif_softc, mut shadow_config: *mut *mut pld_shadow_reg_v3_cfg, mut num_shadow_registers_configured: *mut i32) {
    if (!(!((*(scn)).hal_soc).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal not initialized: not initializing shadow config\0".as_ptr()) as *const u8), ((b"ce_prepare_shadow_register_v3_cfg_srng\0".as_ptr()) as *const u8));
        return;
    }
    hal_get_shadow_v3_config((*(scn)).hal_soc, shadow_config, num_shadow_registers_configured);
    if (((*(num_shadow_registers_configured))) != ((0 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal shadow register configuration already constructed\0".as_ptr()) as *const u8), ((b"ce_prepare_shadow_register_v3_cfg_srng\0".as_ptr()) as *const u8));
        return;
    }
    hal_construct_srng_shadow_regs((*(scn)).hal_soc);
    ce_construct_shadow_config_srng(scn);
    hal_set_shadow_regs((*(scn)).hal_soc);
    hal_construct_shadow_regs((*(scn)).hal_soc);
    hal_get_shadow_v3_config((*(scn)).hal_soc, shadow_config, num_shadow_registers_configured);
}

// source line 1082
unsafe extern "C" fn ce_get_index_info_srng(mut scn: *mut hif_softc, mut ce_state: *mut core::ffi::c_void, mut info: *mut ce_index) -> i32 {
    let mut CE_state: *mut CE_state = ((ce_state) as *mut CE_state);
    let mut tp: u32 = 0 as u32;
    let mut hp: u32 = 0 as u32;
    core::ptr::write_unaligned(((&raw mut (*(info)).id)) as *mut u8, (((*(CE_state)).id) as u8));
    if !((*(CE_state)).src_ring).is_null() {
        hal_get_sw_hptp((*(scn)).hal_soc, (((*((*(CE_state)).src_ring)).srng_ctx) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(info)).u)) as *mut __anon_rec_9ae27f332b66)).srng_info)) as *mut __anon_rec_31beb39ff487)).tp)) as *mut u16, ((tp) as u16));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(info)).u)) as *mut __anon_rec_9ae27f332b66)).srng_info)) as *mut __anon_rec_31beb39ff487)).hp)) as *mut u16, ((hp) as u16));
    } else {
        if ((!((*(CE_state)).dest_ring).is_null()) && (!((*(CE_state)).status_ring).is_null())) {
            hal_get_sw_hptp((*(scn)).hal_soc, (((*((*(CE_state)).status_ring)).srng_ctx) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(info)).u)) as *mut __anon_rec_9ae27f332b66)).srng_info)) as *mut __anon_rec_31beb39ff487)).status_tp)) as *mut u16, ((tp) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(info)).u)) as *mut __anon_rec_9ae27f332b66)).srng_info)) as *mut __anon_rec_31beb39ff487)).status_hp)) as *mut u16, ((hp) as u16));
            hal_get_sw_hptp((*(scn)).hal_soc, (((*((*(CE_state)).dest_ring)).srng_ctx) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(info)).u)) as *mut __anon_rec_9ae27f332b66)).srng_info)) as *mut __anon_rec_31beb39ff487)).tp)) as *mut u16, ((tp) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(info)).u)) as *mut __anon_rec_9ae27f332b66)).srng_info)) as *mut __anon_rec_31beb39ff487)).hp)) as *mut u16, ((hp) as u16));
        }
    }
    return (0 as i32);
}

// source line 1121
unsafe extern "C" fn ce_set_srng_msi_irq_config_by_ceid(mut scn: *mut hif_softc, mut ce_id: u8, mut addr: u64, mut data: u32) -> u32 {
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut ring_hdl: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut ring_params: hal_srng_params = { let mut __init: hal_srng_params = core::mem::zeroed();
__init.ring_base_paddr = (0 as u64);
__init };
    ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
    if (!(!(ce_state).is_null())) {
        return (((11 as i32)) as u32);
    }
    (ring_params).msi_addr = addr;
    (ring_params).msi_data = data;
    if !((*(ce_state)).src_ring).is_null() {
        ring_hdl = (((*((*(ce_state)).src_ring)).srng_ctx) as *mut hal_ring_handle);
        (ring_params).intr_timer_thres_us = (0 as u32);
        (ring_params).intr_batch_cntr_thres_entries = (((1 as i32)) as u32);
        (ring_params).prefetch_timer = (0 as u32);
    } else {
        if !((*(ce_state)).dest_ring).is_null() {
            ring_hdl = (((*((*(ce_state)).status_ring)).srng_ctx) as *mut hal_ring_handle);
            ce_status_ring_config_int_threshold(scn, (((&raw mut (ring_params))) as *mut hal_srng_params));
            hal_srng_set_msi_irq_config((((*(scn)).hal_soc) as *mut hal_soc_handle), ring_hdl, (((&raw mut (ring_params))) as *mut hal_srng_params));
            if ce_is_status_ring_timer_thresh_war_needed() {
                ce_srng_initialize_dest_timer_interrupt_war((*(ce_state)).dest_ring, (((&raw mut (ring_params))) as *mut hal_srng_params));
            } else {
                ce_srng_initialize_dest_ring_thresh((*(ce_state)).dest_ring, (((&raw mut (ring_params))) as *mut hal_srng_params));
            }
            (ring_params).prefetch_timer = (0 as u32);
            ring_hdl = (((*((*(ce_state)).dest_ring)).srng_ctx) as *mut hal_ring_handle);
        } else {
            return (((16 as i32)) as u32);
        }
    }
    hal_srng_set_msi_irq_config((((*(scn)).hal_soc) as *mut hal_soc_handle), ring_hdl, (((&raw mut (ring_params))) as *mut hal_srng_params));
    return (0 as u32);
}

// source line 1168
unsafe extern "C" fn ce_get_direct_link_dest_srng_buffers(mut scn: *mut hif_softc, mut dma_addr: *mut *mut u64, mut buf_size: *mut u32) -> u16 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut tgt_svc_cfg: *mut service_to_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut service_to_pipe);
    let mut dma_addr_arr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    tgt_svc_cfg = (*(hif_state)).tgt_svc_map;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(hif_state)).sz_tgt_svc_map) as u32)))) { break '__kf_loop_1; }
            if ((((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).service_id) != ((((1792 as i32)) as u32)))) || (((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipedir) != ((((1 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipenum) as isize))) as *mut CE_state);
            if (((!(!(ce_state).is_null()))) || ((!(!((*(ce_state)).dest_ring).is_null())))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Direct Link CE pipe %d not initialized\0".as_ptr()) as *const u8), ((b"ce_get_direct_link_dest_srng_buffers\0".as_ptr()) as *const u8), ((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipenum);
                return (((16 as i32)) as u16);
            }
            {
                if (!(!(((*(scn)).dl_recv_pages).dma_pages).is_null())) {
                }
            }
            dma_addr_arr = ((__qdf_mem_malloc((((8u64)).wrapping_mul(((((*(scn)).dl_recv_pages).num_pages) as u64))), ((b"ce_get_direct_link_dest_srng_buffers\0".as_ptr()) as *const u8), (((1196 as i32)) as u32))) as *mut u64);
            if (!(!(dma_addr_arr).is_null())) {
                return (0 as u16);
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((((*(scn)).dl_recv_pages).num_pages) as u32)))) { break '__kf_loop_2; }
                    (*(dma_addr_arr).wrapping_offset((j) as isize)) = ((*(((*(scn)).dl_recv_pages).dma_pages).wrapping_offset((j) as isize))).page_p_addr;
                }
            }
            (*(buf_size)) = (*(ce_state)).src_sz_max;
            break '__kf_loop_1;
        }
    }
    (*(dma_addr)) = dma_addr_arr;
    return ((j) as u16);
}

// source line 1223
unsafe extern "C" fn ce_save_srng_info(mut hif_ctx: *mut hif_softc, mut srng_info: *mut hif_ce_ring_info, mut srng_ctx: *mut core::ffi::c_void) {
    let mut params: hal_srng_params = core::mem::zeroed::<hal_srng_params>();
    hal_get_srng_params((((*(hif_ctx)).hal_soc) as *mut hal_soc_handle), ((srng_ctx) as *mut hal_ring_handle), (((&raw mut (params))) as *mut hal_srng_params));
    (*(srng_info)).ring_id = (params).ring_id;
    (*(srng_info)).ring_dir = (((params).ring_dir) as u8);
    (*(srng_info)).num_entries = (params).num_entries;
    (*(srng_info)).entry_size = (params).entry_size;
    (*(srng_info)).ring_base_paddr = (params).ring_base_paddr;
    (*(srng_info)).hp_paddr = hal_srng_get_hp_addr((*(hif_ctx)).hal_soc, ((srng_ctx) as *mut hal_ring_handle));
    (*(srng_info)).tp_paddr = hal_srng_get_tp_addr((*(hif_ctx)).hal_soc, ((srng_ctx) as *mut hal_ring_handle));
}

// source line 1242
unsafe extern "C" fn ce_get_direct_link_srng_info(mut scn: *mut hif_softc, mut info: *mut hif_direct_link_ce_info, mut max_ce_info_len: u8) -> u32 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut tgt_svc_cfg: *mut service_to_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut service_to_pipe);
    let mut ce_info_idx: u8 = (0 as u8);
    let mut i: u32 = 0 as u32;
    tgt_svc_cfg = (*(hif_state)).tgt_svc_map;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(hif_state)).sz_tgt_svc_map) as u32)))) { break '__kf_loop_1; }
            if ((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).service_id) != ((((1792 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipenum) as isize))) as *mut CE_state);
            if (!(!(ce_state).is_null())) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Direct Link CE pipe %d not initialized\0".as_ptr()) as *const u8), ((b"ce_get_direct_link_srng_info\0".as_ptr()) as *const u8), ((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipenum);
                return (((16 as i32)) as u32);
            }
            if ((((ce_info_idx) as i32)) > (((max_ce_info_len) as i32))) {
                return (((16 as i32)) as u32);
            }
            ((*(info).wrapping_offset((ce_info_idx) as isize))).ce_id = (((*(ce_state)).id) as u8);
            ((*(info).wrapping_offset((ce_info_idx) as isize))).pipe_dir = ((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipedir) as u8);
            if !((*(ce_state)).src_ring).is_null() {
                ce_save_srng_info(scn, (((&raw mut ((*(info).wrapping_offset((ce_info_idx) as isize))).ring_info)) as *mut hif_ce_ring_info), (*((*(ce_state)).src_ring)).srng_ctx);
            } else {
                ce_save_srng_info(scn, (((&raw mut ((*(info).wrapping_offset((ce_info_idx) as isize))).ring_info)) as *mut hif_ce_ring_info), (*((*(ce_state)).dest_ring)).srng_ctx);
            }
            { let __old = ce_info_idx; let __nv = (__old).wrapping_add(1); ce_info_idx = __nv; __old };
            if (!(!((*(ce_state)).status_ring).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((ce_info_idx) as i32)) > (((max_ce_info_len) as i32))) {
                return (((16 as i32)) as u32);
            }
            ((*(info).wrapping_offset((ce_info_idx) as isize))).ce_id = (((*(ce_state)).id) as u8);
            ((*(info).wrapping_offset((ce_info_idx) as isize))).pipe_dir = ((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipedir) as u8);
            ce_save_srng_info(scn, (((&raw mut ((*(info).wrapping_offset((ce_info_idx) as isize))).ring_info)) as *mut hif_ce_ring_info), (*((*(ce_state)).status_ring)).srng_ctx);
            { let __old = ce_info_idx; let __nv = (__old).wrapping_add(1); ce_info_idx = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_services_srng() -> *mut ce_ops {
    return (((&raw mut (ce_service_srng))) as *mut ce_ops);
}

// source line 1336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_service_srng_init() {
    ce_service_register_module((((1 as i32)) as u32), Some(ce_services_srng));
}

