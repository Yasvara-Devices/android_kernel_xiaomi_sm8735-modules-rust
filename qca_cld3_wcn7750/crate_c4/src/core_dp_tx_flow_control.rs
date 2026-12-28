// ===========================================================================
// LAYER 1: Module Core Logic — dp_tx_flow_control
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_flow_control.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 48
#[inline(always)]
unsafe extern "C" fn dp_tx_initialize_threshold(mut pool: *mut dp_tx_desc_pool_s, mut start_threshold: u32, mut stop_threshold: u32, mut flow_pool_size: u16) {
    (*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (({ let __a: u32 = ((start_threshold).wrapping_mul(((flow_pool_size) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (({ let __a: u32 = ((stop_threshold).wrapping_mul(((flow_pool_size) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (({ let __a: i32 = (((((*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((80 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (({ let __a: i32 = (((((*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((80 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (({ let __a: i32 = (((((*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((60 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (({ let __a: i32 = (((((*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((60 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (({ let __a: i32 = (((((*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((40 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (({ let __a: i32 = (((((*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_mul((40 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"tx flow control threshold is set, pool size is %d\0".as_ptr()) as *const u8), ((flow_pool_size) as i32));
}

// source line 88
#[inline(always)]
unsafe extern "C" fn dp_tx_flow_pool_reattach(mut pool: *mut dp_tx_desc_pool_s) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flow pool already allocated, attached %d times\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_reattach\0".as_ptr()) as *const u8), (((*(pool)).pool_create_cnt) as i32));
    (*(pool)).status = (((7 as i32)) as u32);
    { let __lp = ((&raw mut (*(pool)).pool_create_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 105
#[inline(always)]
unsafe extern "C" fn dp_tx_flow_pool_dump_threshold(mut pool: *mut dp_tx_desc_pool_s) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Level %d :: Start threshold %d :: Stop threshold %d\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(pool)).start_th)) as *mut u16)).wrapping_offset((i) as isize))) as i32), (((*((((&raw mut (*(pool)).stop_th)) as *mut u16)).wrapping_offset((i) as isize))) as i32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Level %d :: Maximum pause time %lu ms\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(pool)).max_pause_time)) as *mut u64)).wrapping_offset((i) as isize)));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Level %d :: Latest pause timestamp %lu\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(pool)).latest_pause_time)) as *mut u64)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 131
#[inline(always)]
unsafe extern "C" fn dp_tx_flow_ctrl_reset_subqueues(mut soc: *mut dp_soc, mut pool: *mut dp_tx_desc_pool_s, mut pool_status: u32) {
    let __kf_sw_s_1: usize = match ((pool_status) as i128) {
        1 => 0,
        4 => 1,
        3 => 2,
        2 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            (((*(soc)).pause_cb).unwrap_unchecked())((*(pool)).flow_pool_id, (((10 as i32)) as u32), (((12 as i32)) as u32));
        }
        if __kf_sw_s_1 <= 1 {
            (((*(soc)).pause_cb).unwrap_unchecked())((*(pool)).flow_pool_id, (((12 as i32)) as u32), (((11 as i32)) as u32));
        }
        if __kf_sw_s_1 <= 2 {
            (((*(soc)).pause_cb).unwrap_unchecked())((*(pool)).flow_pool_id, (((14 as i32)) as u32), (((10 as i32)) as u32));
        }
        if __kf_sw_s_1 <= 3 {
            (((*(soc)).pause_cb).unwrap_unchecked())((*(pool)).flow_pool_id, (((17 as i32)) as u32), (((9 as i32)) as u32));
        }
        if __kf_sw_s_1 <= 4 {
            break '__kf_sw_1;
        }
    }
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_dump_flow_pool_info(mut soc_hdl: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pool_stats: *mut dp_txrx_pool_stats = (((&raw mut (*(soc)).pool_stats)) as *mut dp_txrx_pool_stats);
    let mut pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut tmp_pool: dp_tx_desc_pool_s = core::mem::zeroed::<dp_tx_desc_pool_s>();
    let mut i: i32 = 0 as i32;
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"No of pool map received %d\0".as_ptr()) as *const u8), (((*(pool_stats)).pool_map_count) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"No of pool unmap received %d\0".as_ptr()) as *const u8), (((*(pool_stats)).pool_unmap_count) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Pkt dropped due to unavailablity of pool %d\0".as_ptr()) as *const u8), (((*(pool_stats)).pkt_drop_no_pool) as i32));
    qdf_spin_lock_bh((((&raw mut (*(soc)).flow_pool_array_lock)) as *mut qdf_spinlock), ((b"dp_tx_dump_flow_pool_info\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            pool = (((((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))) as *mut dp_tx_desc_pool_s);
            if (((*(pool)).status) > ((((5 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            qdf_spin_lock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock), ((b"dp_tx_dump_flow_pool_info\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (tmp_pool))) as *mut dp_tx_desc_pool_s)) as *mut core::ffi::c_void), ((pool) as *const core::ffi::c_void), (((200u64)) as u32));
            qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
            qdf_spin_unlock_bh((((&raw mut (*(soc)).flow_pool_array_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"\n\0".as_ptr()) as *const u8));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Flow_pool_id %d :: status %d\0".as_ptr()) as *const u8), (((tmp_pool).flow_pool_id) as i32), (tmp_pool).status);
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Total %d :: Available %d\0".as_ptr()) as *const u8), (((tmp_pool).pool_size) as i32), (((tmp_pool).avail_desc) as i32));
            dp_tx_flow_pool_dump_threshold((((&raw mut (tmp_pool))) as *mut dp_tx_desc_pool_s));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Member flow_id  %d :: flow_type %d\0".as_ptr()) as *const u8), (((tmp_pool).flow_pool_id) as i32), (tmp_pool).flow_type);
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Pkt dropped due to unavailablity of descriptors %d\0".as_ptr()) as *const u8), (((tmp_pool).pkt_drop_no_desc) as i32));
            qdf_spin_lock_bh((((&raw mut (*(soc)).flow_pool_array_lock)) as *mut qdf_spinlock), ((b"dp_tx_dump_flow_pool_info\0".as_ptr()) as *const u8));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).flow_pool_array_lock)) as *mut qdf_spinlock));
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_dump_flow_pool_info_compact(mut soc: *mut dp_soc) {
    let mut pool_stats: *mut dp_txrx_pool_stats = (((&raw mut (*(soc)).pool_stats)) as *mut dp_txrx_pool_stats);
    let mut pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut comb_log_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut comb_log_str_size: u32 = 0 as u32;
    let mut bytes_written: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    comb_log_str_size = (((326 as i32)) as u32);
    comb_log_str = ((__qdf_mem_malloc(((comb_log_str_size) as u64), ((b"dp_tx_dump_flow_pool_info_compact\0".as_ptr()) as *const u8), (((268 as i32)) as u32))) as *mut u8);
    if (!(!(comb_log_str).is_null())) {
        return;
    }
    bytes_written = qdf_snprintf(((((comb_log_str).wrapping_offset((bytes_written) as isize))) as *mut u8), comb_log_str_size, ((b"G:(%d,%d,%d) \0".as_ptr()) as *mut u8), (((*(pool_stats)).pool_map_count) as i32), (((*(pool_stats)).pool_unmap_count) as i32), (((*(pool_stats)).pkt_drop_no_pool) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            pool = (((((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))) as *mut dp_tx_desc_pool_s);
            if (((*(pool)).status) > ((((5 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            { let __old = bytes_written; let __nv = __old.wrapping_add(qdf_snprintf(((((comb_log_str).wrapping_offset((bytes_written) as isize))) as *mut u8), (if ((((bytes_written) as u32)) >= (comb_log_str_size)) { (0 as u32) } else { ((comb_log_str_size).wrapping_sub(((bytes_written) as u32))) }), ((b"| %d %d: (%d,%d,%d)\0".as_ptr()) as *mut u8), (((*(pool)).flow_pool_id) as i32), (*(pool)).status, (((*(pool)).pool_size) as i32), (((*(pool)).avail_desc) as i32), (((*(pool)).pkt_drop_no_desc) as i32))); bytes_written = __nv; __nv };
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"FLOW_POOL_STATS %s\0".as_ptr()) as *const u8), comb_log_str);
    __qdf_mem_free(((comb_log_str) as *mut core::ffi::c_void));
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_clear_flow_pool_stats(mut soc: *mut dp_soc) {
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is null\0".as_ptr()) as *const u8), ((b"dp_tx_clear_flow_pool_stats\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(soc)).pool_stats)) as *mut dp_txrx_pool_stats)) as *mut core::ffi::c_void), (((6u64)) as u32));
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_create_flow_pool(mut soc: *mut dp_soc, mut flow_pool_id: u8, mut flow_pool_size: u32) -> *mut dp_tx_desc_pool_s {
    let mut pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut stop_threshold: u32 = 0 as u32;
    let mut start_threshold: u32 = 0 as u32;
    if ((((flow_pool_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid flow_pool_id %d\0".as_ptr()) as *const u8), ((b"dp_tx_create_flow_pool\0".as_ptr()) as *const u8), ((flow_pool_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    }
    pool = (((((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((flow_pool_id) as isize))) as *mut dp_tx_desc_pool_s);
    qdf_spin_lock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock), ((b"dp_tx_create_flow_pool\0".as_ptr()) as *const u8));
    if (((((*(pool)).status) != ((((6 as i32)) as u32)))) || (((((*(pool)).pool_create_cnt) as i32)) != 0)) {
        dp_tx_flow_pool_reattach(pool);
        qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot alloc desc, status=%d, create_cnt=%d\0".as_ptr()) as *const u8), ((b"dp_tx_create_flow_pool\0".as_ptr()) as *const u8), (*(pool)).status, (((*(pool)).pool_create_cnt) as i32));
        return pool;
    }
    if (dp_tx_desc_pool_alloc(soc, flow_pool_id, flow_pool_size, ((0 as i32)) != 0)) != 0 {
        qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_tx_desc_pool_alloc failed flow_pool_id: %d\0".as_ptr()) as *const u8), ((b"dp_tx_create_flow_pool\0".as_ptr()) as *const u8), ((flow_pool_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    }
    if (dp_tx_desc_pool_init(soc, flow_pool_id, flow_pool_size, ((0 as i32)) != 0)) != 0 {
        dp_tx_desc_pool_free(soc, flow_pool_id, ((0 as i32)) != 0);
        qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_tx_desc_pool_init failed flow_pool_id: %d\0".as_ptr()) as *const u8), ((b"dp_tx_create_flow_pool\0".as_ptr()) as *const u8), ((flow_pool_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    }
    stop_threshold = ((wlan_cfg_get_tx_flow_stop_queue_th((*(soc)).wlan_cfg_ctx)) as u32);
    start_threshold = ((stop_threshold).wrapping_add(((wlan_cfg_get_tx_flow_start_queue_offset((*(soc)).wlan_cfg_ctx)) as u32)));
    (*(pool)).flow_pool_id = flow_pool_id;
    (*(pool)).pool_size = ((flow_pool_size) as u16);
    (*(pool)).avail_desc = ((flow_pool_size) as u16);
    (*(pool)).status = (0 as u32);
    dp_tx_initialize_threshold(pool, start_threshold, stop_threshold, ((flow_pool_size) as u16));
    { let __lp = ((&raw mut (*(pool)).pool_create_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
    return pool;
}

// source line 386
unsafe extern "C" fn dp_is_tx_flow_pool_delete_allowed(mut soc: *mut dp_soc, mut vdev_id: u8) -> bool {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut tmp_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut is_allow: bool = false;
    '__lbl_comp_ret: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        is_allow = ((1 as i32)) != 0;
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((21 as i32)) as u32));
        if (((!(!(vdev).is_null()))) || ((((*(vdev)).opmode) != ((((3 as i32)) as u32))))) {
            break '__lbl_comp_ret;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_is_tx_flow_pool_delete_allowed\0".as_ptr()) as *const u8));
        {
            peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = tmp_peer; peer = __v; __v }; }
                if !(((!(peer).is_null()) && (({ { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; tmp_peer = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
                if ((dp_peer_get_ref(soc, peer, (((12 as i32)) as u32))) == ((0 as u32))) {
                    if (((((dp_peer::__bf_get_valid(((peer) as *const dp_peer))) as i32)) != 0) && ((!((dp_peer::__bf_get_sta_self_peer(((peer) as *const dp_peer))) != 0)))) {
                        is_allow = ((0 as i32)) != 0;
                    }
                    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
    } // label: comp_ret
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((21 as i32)) as u32));
    }
    return is_allow;
    false
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_delete_flow_pool(mut soc: *mut dp_soc, mut pool: *mut dp_tx_desc_pool_s, mut force: bool) -> i32 {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut pool_status: u32 = 0 as u32;
    if (((!(!(soc).is_null()))) || ((!(!(pool).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pool or soc is NULL\0".as_ptr()) as *const u8), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (12 as i32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pool_id %d create_cnt=%d, avail_desc=%d, size=%d, status=%d\0".as_ptr()) as *const u8), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8), (((*(pool)).flow_pool_id) as i32), (((*(pool)).pool_create_cnt) as i32), (((*(pool)).avail_desc) as i32), (((*(pool)).pool_size) as i32), (*(pool)).status);
    if (!(dp_is_tx_flow_pool_delete_allowed(soc, (*(pool)).flow_pool_id))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: skip pool id %d delete as it's not allowed\0".as_ptr()) as *const u8), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8), (((*(pool)).flow_pool_id) as i32));
        return ((11 as i32)).wrapping_neg();
    }
    qdf_spin_lock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8));
    if (!(((*(pool)).pool_create_cnt) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flow pool either not created or already deleted\0".as_ptr()) as *const u8), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8));
        return ((2 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(pool)).pool_create_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(pool)).pool_create_cnt) != 0 {
        qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pool is still attached, pending detach %d\0".as_ptr()) as *const u8), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8), (((*(pool)).pool_create_cnt) as i32));
        return ((11 as i32)).wrapping_neg();
    }
    if (((((*(pool)).avail_desc) as i32)) < ((((*(pool)).pool_size) as i32))) {
        pool_status = (*(pool)).status;
        (*(pool)).status = (((5 as i32)) as u32);
        dp_tx_flow_ctrl_reset_subqueues(soc, pool, pool_status);
        qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
        vdev = dp_vdev_get_ref_by_id(soc, (*(pool)).flow_pool_id, (((21 as i32)) as u32));
        if !(vdev).is_null() {
            dp_tx_desc_flush((*(vdev)).pdev, vdev, ((0 as i32)) != 0);
            dp_vdev_unref_delete(soc, vdev, (((21 as i32)) as u32));
        }
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: avail desc less than pool size\0".as_ptr()) as *const u8), ((b"dp_tx_delete_flow_pool\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    dp_tx_desc_pool_deinit(soc, (*(pool)).flow_pool_id, ((0 as i32)) != 0);
    dp_tx_desc_pool_free(soc, (*(pool)).flow_pool_id, ((0 as i32)) != 0);
    qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
    return (0 as i32);
}

// source line 708
#[inline(always)]
unsafe extern "C" fn dp_tx_page_pool_vdev_attach(mut pdev: *mut dp_pdev, mut vdev_id: u8, mut pool_size: u32) {
}

// source line 714
#[inline(always)]
unsafe extern "C" fn dp_tx_page_pool_vdev_detach(mut pdev: *mut dp_pdev, mut vdev_id: u8) {
}

// source line 727
unsafe extern "C" fn dp_tx_flow_pool_vdev_map(mut pdev: *mut dp_pdev, mut pool: *mut dp_tx_desc_pool_s, mut vdev_id: u8) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_vdev_map\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    (*(vdev)).pool = pool;
    qdf_spin_lock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock), ((b"dp_tx_flow_pool_vdev_map\0".as_ptr()) as *const u8));
    (*(pool)).pool_owner_ctx = ((soc) as *mut core::ffi::c_void);
    (*(pool)).flow_pool_id = vdev_id;
    qdf_spin_unlock_bh((((&raw mut (*(pool)).flow_pool_lock)) as *mut qdf_spinlock));
    ((((*(soc)).arch_ops).dp_mlo_tx_pool_map).unwrap_unchecked())(soc, (*(vdev)).vdev_id, (((30 as i32)) as u32));
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
}

// source line 762
unsafe extern "C" fn dp_tx_flow_pool_vdev_unmap(mut pdev: *mut dp_pdev, mut pool: *mut dp_tx_desc_pool_s, mut vdev_id: u8) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_vdev_unmap\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    (*(vdev)).pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_flow_pool_map_handler(mut pdev: *mut dp_pdev, mut flow_id: u8, mut flow_type: u8, mut flow_pool_id: u8, mut flow_pool_size: u32) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut r#type: u32 = ((flow_type) as u32);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow_id %d flow_type %d flow_pool_id %d flow_pool_size %d\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_map_handler\0".as_ptr()) as *const u8), ((flow_id) as i32), ((flow_type) as i32), ((flow_pool_id) as i32), flow_pool_size);
    if core::hint::unlikely((!(!(soc).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_map_handler\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    { let __lp = ((&raw mut ((*(soc)).pool_stats).pool_map_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((*(soc)).arch_ops).dp_mlo_tx_pool_map).unwrap_unchecked())(soc, flow_id, (((30 as i32)) as u32)) {
        return (0 as u32);
    }
    pool = dp_tx_create_flow_pool(soc, flow_pool_id, flow_pool_size);
    if (!(!(pool).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: creation of flow_pool %d size %d failed\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_map_handler\0".as_ptr()) as *const u8), ((flow_pool_id) as i32), flow_pool_size);
        return (((1 as i32)) as u32);
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            dp_tx_flow_pool_vdev_map(pdev, pool, flow_id);
            dp_tx_page_pool_vdev_attach(pdev, flow_id, flow_pool_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flow type %d not supported\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_map_handler\0".as_ptr()) as *const u8), r#type);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_flow_pool_unmap_handler(mut pdev: *mut dp_pdev, mut flow_id: u8, mut flow_type: u8, mut flow_pool_id: u8) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut r#type: u32 = ((flow_type) as u32);
    let mut new_flow_id: u8 = (((6 as i32)) as u8);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow_id %d flow_type %d flow_pool_id %d\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_unmap_handler\0".as_ptr()) as *const u8), ((flow_id) as i32), ((flow_type) as i32), ((flow_pool_id) as i32));
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_unmap_handler\0".as_ptr()) as *const u8));
        return;
    }
    { let __lp = ((&raw mut ((*(soc)).pool_stats).pool_unmap_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((*(soc)).arch_ops).dp_mlo_tx_pool_unmap).unwrap_unchecked())(soc, flow_id, (((&raw mut (new_flow_id))) as *mut u8), (((30 as i32)) as u32)) {
        return;
    }
    if ((((new_flow_id) as i32)) < ((6 as i32))) {
        flow_pool_id = new_flow_id;
        flow_id = new_flow_id;
    }
    pool = (((((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((flow_pool_id) as isize))) as *mut dp_tx_desc_pool_s);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pool status: %d\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_unmap_handler\0".as_ptr()) as *const u8), (*(pool)).status);
    if (((*(pool)).status) == ((((6 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flow pool id: %d is inactive, ignore unmap\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_unmap_handler\0".as_ptr()) as *const u8), ((flow_pool_id) as i32));
        return;
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            dp_tx_page_pool_vdev_detach(pdev, flow_id);
            dp_tx_flow_pool_vdev_unmap(pdev, pool, flow_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flow type %d not supported !!!\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_unmap_handler\0".as_ptr()) as *const u8), r#type);
            return;
        },
    }
    dp_tx_delete_flow_pool(soc, pool, ((0 as i32)) != 0);
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_flow_control_init(mut soc: *mut dp_soc) {
    qdf_spinlock_create((((&raw mut (*(soc)).flow_pool_array_lock)) as *mut qdf_spinlock), ((b"dp_tx_flow_control_init\0".as_ptr()) as *const u8), (916 as i32));
}

// source line 925
#[inline(always)]
unsafe extern "C" fn dp_tx_desc_pool_dealloc(mut soc: *mut dp_soc) {
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            tx_desc_pool = (((((((&raw mut (*(soc)).tx_desc)) as *mut dp_tx_desc_pool_s)).wrapping_offset((i) as isize))) as *mut dp_tx_desc_pool_s);
            if (!((((*(tx_desc_pool)).desc_pages).num_pages) != 0)) {
                continue '__kf_loop_1;
            }
            dp_tx_desc_pool_deinit(soc, ((i) as u8), ((0 as i32)) != 0);
            dp_tx_desc_pool_free(soc, ((i) as u8), ((0 as i32)) != 0);
        }
    }
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_flow_control_deinit(mut soc: *mut dp_soc) {
    dp_tx_desc_pool_dealloc(soc);
    qdf_spinlock_destroy((((&raw mut (*(soc)).flow_pool_array_lock)) as *mut qdf_spinlock));
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_register_pause_cb(mut handle: *mut cdp_soc_t, mut pause_cb: Option<unsafe extern "C" fn(u8, u32, u32)>) -> u32 {
    let mut soc: *mut dp_soc = ((handle) as *mut dp_soc);
    if (((!(!(soc).is_null()))) || ((!((pause_cb).is_some())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc or pause_cb is NULL\0".as_ptr()) as *const u8), ((b"dp_txrx_register_pause_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(soc)).pause_cb = pause_cb;
    return (0 as u32);
}

// source line 975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_flow_pool_map(mut handle: *mut cdp_soc_t, mut pdev_id: u8, mut vdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(handle);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut tx_ring_size: i32 = wlan_cfg_get_num_tx_desc((*(soc)).wlan_cfg_ctx, (65535 as i32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_map\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return dp_tx_flow_pool_map_handler(pdev, vdev_id, (0 as u8), vdev_id, ((tx_ring_size) as u32));
}

// source line 993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_flow_pool_unmap(mut handle: *mut cdp_soc_t, mut pdev_id: u8, mut vdev_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(handle);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_tx_flow_pool_unmap\0".as_ptr()) as *const u8));
        return;
    }
    dp_tx_flow_pool_unmap_handler(pdev, vdev_id, (0 as u8), vdev_id);
    return;
}

