// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_spm
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_spm.c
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
    pub static mut flow_guid_gen: u32 = 0 as u32;
}
use __globals::flow_guid_gen;

// source line 758
#[inline(always)]
unsafe extern "C" fn wlan_dp_spm_get_context() -> *mut wlan_dp_spm_context {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_context);
}

// source line 764
#[inline(always)]
unsafe extern "C" fn wlan_dp_spm_event_post(mut r#type: u32, mut data: *mut core::ffi::c_void) {
}

// source line 768
unsafe extern "C" fn wlan_dp_spm_flow_retire(mut spm_intf: *mut wlan_dp_spm_intf_context, mut clear_tbl: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut cursor: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut curr_ts: u64 = qdf_sched_clock();
    let mut i: i32 = 0 as i32;
    qdf_spinlock_acquire((((&raw mut (*(spm_intf)).flow_list_lock)) as *mut qdf_spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old } }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cursor = (*((((&raw mut (*(spm_intf)).origin_aft)) as *mut *mut wlan_dp_spm_flow_info)).wrapping_offset((i) as isize));
            if (!(!(cursor).is_null())) {
                continue '__kf_loop_1;
            }
            if clear_tbl {
                wlan_dp_stc_tx_flow_retire_ind(dp_ctx, (*(cursor)).classified, (*(cursor)).c_flow_id);
                qdf_mem_zero(((cursor) as *mut core::ffi::c_void), (((144u64)) as u32));
                qdf_list_insert_back((((&raw mut (*(spm_intf)).o_flow_rec_freelist)) as *mut qdf_list_s), (((&raw mut (*(cursor)).node)) as *mut list_head));
                (*((((&raw mut (*(spm_intf)).origin_aft)) as *mut *mut wlan_dp_spm_flow_info)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
            } else {
                if ((((curr_ts).wrapping_sub((*(cursor)).active_ts))) > ((((5000000000 as i64)) as u64))) {
                    wlan_dp_stc_tx_flow_retire_ind(dp_ctx, (*(cursor)).classified, (*(cursor)).c_flow_id);
                    qdf_mem_zero(((cursor) as *mut core::ffi::c_void), (((144u64)) as u32));
                    (*(cursor)).id = ((i) as u16);
                    qdf_list_insert_back((((&raw mut (*(spm_intf)).o_flow_rec_freelist)) as *mut qdf_list_s), (((&raw mut (*(cursor)).node)) as *mut list_head));
                    { let __lp = ((&raw mut ((*(spm_intf)).o_stats).active)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut ((*(spm_intf)).o_stats).deleted)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*((((&raw mut (*(spm_intf)).origin_aft)) as *mut *mut wlan_dp_spm_flow_info)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
                }
            }
        }
    }
    qdf_spinlock_release((((&raw mut (*(spm_intf)).flow_list_lock)) as *mut qdf_spinlock));
}

// source line 809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_svc_get_metadata(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff, mut flow_id: u16, mut cookie: u64) -> u16 {
    let mut spm_intf: *mut wlan_dp_spm_intf_context = (*(dp_intf)).spm_intf_ctx;
    let mut flow: *mut wlan_dp_spm_flow_info = (*((((&raw mut (*(spm_intf)).origin_aft)) as *mut *mut wlan_dp_spm_flow_info)).wrapping_offset((flow_id) as isize));
    if core::hint::unlikely((!(!(flow).is_null()))) {
        return (((64 as i32)) as u16);
    }
    if core::hint::unlikely((((*(flow)).cookie) != (cookie))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flow cookie %llu mismatch against table %llu\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_svc_get_metadata\0".as_ptr()) as *const u8), cookie, (*(flow)).cookie);
        return (((64 as i32)) as u16);
    }
    (*(flow)).active_ts = qdf_sched_clock();
    wlan_dp_stc_check_n_track_tx_flow_features((*(dp_intf)).dp_ctx, nbuf, (((*(flow)).track_flow_stats) as u32), (*(flow)).id, (*((*(dp_intf)).def_link)).link_id, (*(flow)).peer_id, (((*(flow)).guid) as u32));
    return (0 as u16);
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_intf_ctx_init(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut spm_ctx: *mut wlan_dp_spm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_context);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut spm_intf: *mut wlan_dp_spm_intf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_intf_context);
    let mut flow_rec: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut i: i32 = 0 as i32;
    '__lbl_fail_intf_alloc: {
        '__lbl_fail_flow_rec_freelist: {
            spm_ctx = wlan_dp_spm_get_context();
            dp_ctx = (*(dp_intf)).dp_ctx;
            if (((!(!((*(dp_ctx)).gl_flow_recs).is_null()))) || ((((*(dp_intf)).device_mode) != ((0 as u32))))) {
                return (((11 as i32)) as u32);
            }
            if !((*(dp_intf)).spm_intf_ctx).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Module already initialized!\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_intf_ctx_init\0".as_ptr()) as *const u8));
                return (((6 as i32)) as u32);
            }
            spm_intf = ((__qdf_mem_malloc((576u64), ((b"wlan_dp_spm_intf_ctx_init\0".as_ptr()) as *const u8), (((859 as i32)) as u32))) as *mut wlan_dp_spm_intf_context);
            if (!(!(spm_intf).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate spm interface\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_intf_ctx_init\0".as_ptr()) as *const u8));
                break '__lbl_fail_intf_alloc;
            }
            qdf_list_create((((&raw mut (*(spm_intf)).o_flow_rec_freelist)) as *mut qdf_list_s), (((64 as i32)) as u32));
            qdf_spinlock_create((((&raw mut (*(spm_intf)).flow_list_lock)) as *mut qdf_spinlock), ((b"wlan_dp_spm_intf_ctx_init\0".as_ptr()) as *const u8), (867 as i32));
            (*(spm_intf)).flow_rec_base = (((((*(dp_ctx)).gl_flow_recs).wrapping_offset(((((((*(dp_intf)).id) as i32)).wrapping_mul((64 as i32)))) as isize))) as *mut wlan_dp_spm_flow_info);
            if (!(!((*(spm_intf)).flow_rec_base).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate origin freelist\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_intf_ctx_init\0".as_ptr()) as *const u8));
                break '__lbl_fail_flow_rec_freelist;
            }
            flow_rec = (*(spm_intf)).flow_rec_base;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
                    qdf_mem_zero(((flow_rec) as *mut core::ffi::c_void), (((144u64)) as u32));
                    (*(flow_rec)).id = ((i) as u16);
                    if (i) != 0 {
                        qdf_list_insert_back((((&raw mut (*(spm_intf)).o_flow_rec_freelist)) as *mut qdf_list_s), (((&raw mut (*(flow_rec)).node)) as *mut list_head));
                    }
                    { let __old = flow_rec; let __nv = (__old).wrapping_offset(1); flow_rec = __nv; __old };
                }
            }
            (*(dp_intf)).spm_intf_ctx = spm_intf;
            if !(spm_ctx).is_null() {
                (*(spm_ctx)).spm_intf = spm_intf;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: SPM interface created\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_intf_ctx_init\0".as_ptr()) as *const u8));
            return (0 as u32);
        } // label: fail_flow_rec_freelist
        __qdf_mem_free(((spm_intf) as *mut core::ffi::c_void));
        spm_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_intf_context);
    } // label: fail_intf_alloc
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_intf_ctx_deinit(mut dp_intf: *mut wlan_dp_intf) {
    let mut spm_ctx: *mut wlan_dp_spm_context = wlan_dp_spm_get_context();
    let mut spm_intf: *mut wlan_dp_spm_intf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_intf_context);
    if (((*(dp_intf)).device_mode) != ((0 as u32))) {
        return;
    }
    if (!(!((*(dp_intf)).spm_intf_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Module already uninitialized!\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_intf_ctx_deinit\0".as_ptr()) as *const u8));
        return;
    }
    spm_intf = (*(dp_intf)).spm_intf_ctx;
    wlan_dp_spm_flow_retire(spm_intf, ((1 as i32)) != 0);
    qdf_spinlock_destroy((((&raw mut (*(spm_intf)).flow_list_lock)) as *mut qdf_spinlock));
    qdf_mem_zero((((*(spm_intf)).flow_rec_base) as *mut core::ffi::c_void), (((9216 as u64)) as u32));
    __qdf_mem_free(((spm_intf) as *mut core::ffi::c_void));
    (*(dp_intf)).spm_intf_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_intf_context);
    if !(spm_ctx).is_null() {
        (*(spm_ctx)).spm_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_intf_context);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: SPM interface deinitialized!\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_intf_ctx_deinit\0".as_ptr()) as *const u8));
}

// source line 938
#[inline(always)]
unsafe extern "C" fn wlan_dp_spm_update_tx_flow_hash(mut dp_ctx: *mut wlan_dp_psoc_context, mut flow_rec: *mut wlan_dp_spm_flow_info) {
    let mut flow_info_reverse: flow_info = { let mut __init: flow_info = core::mem::zeroed();
__init };
    let mut flow_info: *mut flow_info = (((&raw mut (*(flow_rec)).info)) as *mut flow_info);
    if ((((((*(flow_info)).flags) as u64)) & ((8 as u64)))) != 0 {
        ((flow_info_reverse).src_ip).ipv4_addr = ((*(flow_info)).dst_ip).ipv4_addr;
        ((flow_info_reverse).dst_ip).ipv4_addr = ((*(flow_info)).src_ip).ipv4_addr;
        (*(flow_rec)).is_ipv4 = ((1 as i32)) != 0;
    } else {
        if ((((((*(flow_info)).flags) as u64)) & ((32 as u64)))) != 0 {
            (*((((&raw mut ((flow_info_reverse).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            (*((((&raw mut ((flow_info_reverse).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(flow_info)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
        }
    }
    (flow_info_reverse).src_port = (*(flow_info)).dst_port;
    (flow_info_reverse).dst_port = (*(flow_info)).src_port;
    (flow_info_reverse).proto = wlan_dp_ip_proto_to_stc_proto((((*(flow_info)).proto) as u16));
    (flow_info_reverse).flags = (0 as u32);
    (*(flow_rec)).flow_tuple_hash = wlan_dp_get_flow_hash(dp_ctx, (((&raw mut (flow_info_reverse))) as *mut flow_info));
}

// source line 989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_flow_table_attach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    (*(dp_ctx)).gl_flow_recs = ((__qdf_mem_malloc((55296 as u64), ((b"wlan_dp_spm_flow_table_attach\0".as_ptr()) as *const u8), (((994 as i32)) as u32))) as *mut wlan_dp_spm_flow_info);
    if (!(!((*(dp_ctx)).gl_flow_recs).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to SPM Tx flow table\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_flow_table_attach\0".as_ptr()) as *const u8));
    }
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_flow_table_detach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    __qdf_mem_free((((*(dp_ctx)).gl_flow_recs) as *mut core::ffi::c_void));
    (*(dp_ctx)).gl_flow_recs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
}

// source line 1006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_get_flow_id_origin(mut dp_intf: *mut wlan_dp_intf, mut flow_id: *mut u16, mut flow_info: *mut flow_info, mut cookie_sk: u64, mut peer_id: u16) -> u32 {
    let mut spm_intf: *mut wlan_dp_spm_intf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_intf_context);
    let mut flow_rec: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if (!(!((*(dp_intf)).spm_intf_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Feature not supported\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_get_flow_id_origin\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    spm_intf = (*(dp_intf)).spm_intf_ctx;
    qdf_spinlock_acquire((((&raw mut (*(spm_intf)).flow_list_lock)) as *mut qdf_spinlock));
    qdf_list_remove_front((((&raw mut (*(spm_intf)).o_flow_rec_freelist)) as *mut qdf_list_s), (((((&raw mut (flow_rec))) as *mut *mut wlan_dp_spm_flow_info)) as *mut *mut list_head));
    qdf_spinlock_release((((&raw mut (*(spm_intf)).flow_list_lock)) as *mut qdf_spinlock));
    if (!(!(flow_rec).is_null())) {
        (*(flow_id)) = (((255 as i32)) as u16);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: records freelist size: %u, Active flow table full!\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_get_flow_id_origin\0".as_ptr()) as *const u8), ((*(spm_intf)).o_flow_rec_freelist).count);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        wlan_dp_spm_flow_retire((*(dp_intf)).spm_intf_ctx, ((0 as i32)) != 0);
        return (((13 as i32)) as u32);
    }
    (*(flow_rec)).flow_add_ts = qdf_sched_clock();
    (*(flow_rec)).guid = (({ let __old = flow_guid_gen; let __nv = (__old).wrapping_add(1); flow_guid_gen = __nv; __old }) as u64);
    (*(flow_rec)).peer_id = peer_id;
    (*(flow_rec)).vdev_id = (*((*(dp_intf)).def_link)).link_id;
    qdf_mem_copy((((((&raw mut (*(flow_rec)).info)) as *mut flow_info)) as *mut core::ffi::c_void), ((flow_info) as *const core::ffi::c_void), (((48u64)) as u32));
    (*(flow_rec)).svc_id = (((255 as i32)) as u16);
    (*(flow_rec)).svc_metadata = (((255 as i32)) as u8);
    { let __lp = ((&raw mut (*(flow_rec)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    (*(flow_rec)).cookie = cookie_sk;
    wlan_dp_spm_update_tx_flow_hash(dp_ctx, flow_rec);
    wlan_dp_indicate_rx_flow_add(dp_ctx);
    (*((((&raw mut (*(spm_intf)).origin_aft)) as *mut *mut wlan_dp_spm_flow_info)).wrapping_offset(((*(flow_rec)).id) as isize)) = flow_rec;
    { let __lp = ((&raw mut ((*(spm_intf)).o_stats).active)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(flow_id)) = (*(flow_rec)).id;
    (*(flow_rec)).is_populated = ((1 as i32)) != 0;
    (*(flow_rec)).active_ts = qdf_sched_clock();
    if core::hint::unlikely(((((*(spm_intf)).o_flow_rec_freelist).count) < ((((5 as i32)) as u32)))) {
        if (!(!(wlan_dp_spm_get_context()).is_null())) {
            wlan_dp_spm_flow_retire((*(dp_intf)).spm_intf_ctx, ((0 as i32)) != 0);
        } else {
            wlan_dp_spm_event_post((((1 as i32)) as u32), (((*(dp_intf)).spm_intf_ctx) as *mut core::ffi::c_void));
        }
    }
    return (0 as u32);
}

// source line 1071
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_spm_set_flow_active(mut spm_intf: *mut wlan_dp_spm_intf_context, mut flow_id: u16, mut flow_guid: u64) {
    let mut flow_rec: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    if ((((flow_id) as i32)) >= ((64 as i32))) {
        return;
    }
    flow_rec = (*((((&raw mut (*(spm_intf)).origin_aft)) as *mut *mut wlan_dp_spm_flow_info)).wrapping_offset((flow_id) as isize));
    if ((!(flow_rec).is_null()) && ((((*(flow_rec)).guid) == (flow_guid)))) {
        (*(flow_rec)).active_ts = qdf_sched_clock();
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flow %u with guid %llu not found\0".as_ptr()) as *const u8), ((b"wlan_dp_spm_set_flow_active\0".as_ptr()) as *const u8), ((flow_id) as i32), flow_guid);
    }
}

