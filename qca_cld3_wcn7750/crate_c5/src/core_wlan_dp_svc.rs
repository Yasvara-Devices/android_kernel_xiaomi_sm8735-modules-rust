// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_svc
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_svc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
unsafe extern "C" fn dp_svc_is_matched(mut svc: *mut dp_svc_data, mut tsvc: *mut dp_svc_data) -> bool {
    if ((((((((*(svc)).flags) as u64)) & ((1 as u64)))) != 0) && ((((*(svc)).buffer_latency_tolerance) != ((*(tsvc)).buffer_latency_tolerance)))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((*(svc)).flags) as u64)) & ((2 as u64)))) != 0) && ((((((*(svc)).app_ind_default_dscp) as i32)) != ((((*(tsvc)).app_ind_default_dscp) as i32))))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((*(svc)).flags) as u64)) & ((4 as u64)))) != 0) && ((((((*(svc)).app_ind_special_dscp) as i32)) != ((((*(tsvc)).app_ind_special_dscp) as i32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 39
unsafe extern "C" fn dp_svc_is_duplicate(mut svc_ctx: *mut dp_svc_ctx, mut data: *mut dp_svc_data) -> bool {
    let mut svc_id: u8 = 0 as u8;
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    let mut ret: bool = ((0 as i32)) != 0;
    qdf_rcu_read_lock_bh();
    {
        svc_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = svc_id; let __nv = (__old).wrapping_add(1); svc_id = __nv; __old }; }
            if !(((((svc_id) as i32)) < ((32 as i32)))) { break '__kf_loop_1; }
            svc_data = { let mut __UNIQUE_ID_rcu_1190: *mut dp_svc_data = { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data)) as *const *mut dp_svc_data)) as *const *mut dp_svc_data) };
{
}
__UNIQUE_ID_rcu_1190 };
            if (!(!(svc_data).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((*(data)).svc_id) as i32)) == (((svc_id) as i32))) {
                ret = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            if (((((*(svc_data)).flags) == ((*(data)).flags))) && ((((dp_svc_is_matched(svc_data, data)) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_rcu_read_unlock_bh();
    return ret;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_svc_add(mut data: *mut dp_svc_data) -> u32 {
    let mut svc_ctx: *mut dp_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_ctx);
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    let mut temp: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    let mut lock: *mut qdf_spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_spinlock);
    if (!(!(data).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: service class add: svc_id:%u buffer_latency_tolerance:%u app_ind_default_dscp:%u app_ind_special_dscp:%u\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8), (((*(data)).svc_id) as i32), (*(data)).buffer_latency_tolerance, (((*(data)).app_ind_default_dscp) as i32), (((*(data)).app_ind_special_dscp) as i32));
    if (((((*(data)).svc_id) as i32)) >= ((32 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid svc_id\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    svc_ctx = dp_get_svc_ctx();
    if (!(!(svc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_ctx is not initialised\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if dp_svc_is_duplicate(svc_ctx, data) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: duplicate svc_id/entry is not allowed\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    svc_data = ((__qdf_mem_malloc((32u64), ((b"dp_svc_add\0".as_ptr()) as *const u8), (((97 as i32)) as u32))) as *mut dp_svc_data);
    if (!(!(svc_data).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failure\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(svc_data)).buffer_latency_tolerance = (*(data)).buffer_latency_tolerance;
    (*(svc_data)).app_ind_default_dscp = (*(data)).app_ind_default_dscp;
    (*(svc_data)).app_ind_special_dscp = (*(data)).app_ind_special_dscp;
    (*(svc_data)).flags = (*(data)).flags;
    (*(svc_data)).policy_ref_count = (0 as u8);
    lock = (((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock);
    qdf_spin_lock_bh(lock, ((b"dp_svc_add\0".as_ptr()) as *const u8));
    if (((*(svc_ctx)).valid_svc_count) == ((((32 as i32)) as u32))) {
        qdf_spin_unlock_bh(lock);
        __qdf_mem_free(((svc_data) as *mut core::ffi::c_void));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: maximum service_class limit:%u reached\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8), (32 as i32));
        return (((16 as i32)) as u32);
    }
    temp = { {
}
(*((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset(((*(data)).svc_id) as isize)) };
    if (!(!(temp).is_null())) {
        (*(svc_data)).svc_id = (*(data)).svc_id;
        { let mut _r_a_p__v: u64 = ((svc_data) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut dp_svc_data = (((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset(((*(svc_data)).svc_id) as isize))) as *mut *mut dp_svc_data);
        let mut __u: __anon_rec_624283ec92da = { let mut __init: __anon_rec_624283ec92da = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut dp_svc_data);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_1(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
    } else {
        qdf_spin_unlock_bh(lock);
        __qdf_mem_free(((svc_data) as *mut core::ffi::c_void));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_id:%u is already in use\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8), (((*(data)).svc_id) as i32));
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(svc_ctx)).valid_svc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh(lock);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: new svc added: svc_id:%u\0".as_ptr()) as *const u8), ((b"dp_svc_add\0".as_ptr()) as *const u8), (((*(svc_data)).svc_id) as i32));
    return (0 as u32);
}

// source line 138
unsafe extern "C" fn dp_svc_delete_all(mut svc_ctx: *mut dp_svc_ctx) {
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    let mut lock: *mut qdf_spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_spinlock);
    let mut tmp_list: qdf_list_s = core::mem::zeroed::<qdf_list_s>();
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: u8 = 0 as u8;
    if (!(!(svc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_ctx is not initialised\0".as_ptr()) as *const u8), ((b"dp_svc_delete_all\0".as_ptr()) as *const u8));
        return;
    }
    qdf_list_create((((&raw mut (tmp_list))) as *mut qdf_list_s), (0 as u32));
    qdf_spin_lock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock), ((b"dp_svc_delete_all\0".as_ptr()) as *const u8));
    lock = (((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((32 as i32)))) { break '__kf_loop_1; }
            svc_data = { {
}
(*((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((i) as isize)) };
            if !(svc_data).is_null() {
                { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((i) as isize))) as *mut *mut dp_svc_data)) as *mut *mut dp_svc_data)) as *mut *mut dp_svc_data, ((_r_a_p__v) as *mut dp_svc_data));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut dp_svc_data = (((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((i) as isize))) as *mut *mut dp_svc_data);
        let mut __u: __anon_rec_06429726ecc9 = { let mut __init: __anon_rec_06429726ecc9 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut dp_svc_data);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_2(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
                { let __lp = ((&raw mut (*(svc_ctx)).valid_svc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                qdf_list_insert_back((((&raw mut (tmp_list))) as *mut qdf_list_s), (((&raw mut (*(svc_data)).node)) as *mut list_head));
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock));
    synchronize_rcu();
    '__kf_loop_2: while (!(qdf_list_empty((((&raw mut (tmp_list))) as *mut qdf_list_s)))) {
        qdf_list_remove_front((((&raw mut (tmp_list))) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        svc_data = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_svc_data) };
        __qdf_mem_free(((svc_data) as *mut core::ffi::c_void));
    }
    qdf_list_destroy((((&raw mut (tmp_list))) as *mut qdf_list_s));
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_svc_remove(mut svc_id: u8) -> u32 {
    let mut svc_ctx: *mut dp_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_ctx);
    let mut ret: i32 = 0 as i32;
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    let mut lock: *mut qdf_spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_spinlock);
    let mut _r_a_p__v: u64 = 0 as u64;
    let mut __p: *mut *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_svc_data);
    let mut __u: __anon_rec_772ab5f77965 = core::mem::zeroed::<__anon_rec_772ab5f77965>();
    '__lbl_fail: {
        ret = (0 as i32);
        if ((((svc_id) as i32)) >= ((32 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid svc_id:%u for delete\0".as_ptr()) as *const u8), ((b"dp_svc_remove\0".as_ptr()) as *const u8), ((svc_id) as i32));
            return (((4 as i32)) as u32);
        }
        svc_ctx = dp_get_svc_ctx();
        if (!(!(svc_ctx).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_ctx is not initialised\0".as_ptr()) as *const u8), ((b"dp_svc_remove\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        qdf_spin_lock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock), ((b"dp_svc_remove\0".as_ptr()) as *const u8));
        lock = (((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock);
        svc_data = { {
}
(*((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize)) };
        if (!(!(svc_data).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: no service class with svc_id:%u\0".as_ptr()) as *const u8), ((b"dp_svc_remove\0".as_ptr()) as *const u8), ((svc_id) as i32));
            ret = (4 as i32);
            break '__lbl_fail;
        }
        if ((*(svc_data)).policy_ref_count) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_id:%u is in use with ref:%u\0".as_ptr()) as *const u8), ((b"dp_svc_remove\0".as_ptr()) as *const u8), ((svc_id) as i32), (((*(svc_data)).policy_ref_count) as i32));
            ret = (4 as i32);
            break '__lbl_fail;
        }
        { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data)) as *mut *mut dp_svc_data)) as *mut *mut dp_svc_data, ((_r_a_p__v) as *mut dp_svc_data));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut dp_svc_data = (((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data);
        let mut __u: __anon_rec_772ab5f77965 = { let mut __init: __anon_rec_772ab5f77965 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut dp_svc_data);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_3(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
        { let __lp = ((&raw mut (*(svc_ctx)).valid_svc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        qdf_spin_unlock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: service class deleted for svc_id:%d\0".as_ptr()) as *const u8), ((b"dp_svc_remove\0".as_ptr()) as *const u8), ((svc_id) as i32));
        synchronize_rcu();
        __qdf_mem_free(((svc_data) as *mut core::ffi::c_void));
        return ((ret) as u32);
    } // label: fail
    qdf_spin_unlock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock));
    return ((ret) as u32);
    0 as u32
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_svc_dump() {
    let mut svc_id: u8 = (((255 as i32)) as u8);
    let mut svc_ctx: *mut dp_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_ctx);
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    svc_ctx = dp_get_svc_ctx();
    if (!(!(svc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_ctx is not initialised\0".as_ptr()) as *const u8), ((b"dp_svc_dump\0".as_ptr()) as *const u8));
        return;
    }
    qdf_rcu_read_lock_bh();
    {
        svc_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = svc_id; let __nv = (__old).wrapping_add(1); svc_id = __nv; __old }; }
            if !(((((svc_id) as i32)) < ((32 as i32)))) { break '__kf_loop_1; }
            svc_data = { let mut __UNIQUE_ID_rcu_1198: *mut dp_svc_data = { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data)) as *const *mut dp_svc_data)) as *const *mut dp_svc_data) };
{
}
__UNIQUE_ID_rcu_1198 };
            if !(svc_data).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: svc_id:%d buffer_latency_tolerance:%d app_ind_default_dscp:%d app_ind_special_dscp:%d policy_ref_count:%d\0".as_ptr()) as *const u8), ((b"dp_svc_dump\0".as_ptr()) as *const u8), (((*(svc_data)).svc_id) as i32), (*(svc_data)).buffer_latency_tolerance, (((*(svc_data)).app_ind_default_dscp) as i32), (((*(svc_data)).app_ind_special_dscp) as i32), (((*(svc_data)).policy_ref_count) as i32));
            }
        }
    }
    qdf_rcu_read_unlock_bh();
}

// source line 256
#[inline(always)]
unsafe extern "C" fn dp_svc_copy(mut dst_svc: *mut dp_svc_data, mut src_svc: *mut dp_svc_data) {
    (*(dst_svc)).svc_id = (*(src_svc)).svc_id;
    (*(dst_svc)).buffer_latency_tolerance = (*(src_svc)).buffer_latency_tolerance;
    (*(dst_svc)).app_ind_default_dscp = (*(src_svc)).app_ind_default_dscp;
    (*(dst_svc)).app_ind_special_dscp = (*(src_svc)).app_ind_special_dscp;
    (*(dst_svc)).flags = (*(src_svc)).flags;
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_svc_get(mut svc_id: u8, mut svc_table: *mut dp_svc_data, mut table_size: u16) -> u8 {
    let mut count: u16 = (0 as u16);
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    let mut svc_ctx: *mut dp_svc_ctx = dp_get_svc_ctx();
    if (!(!(svc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_ctx is not initialised\0".as_ptr()) as *const u8), ((b"dp_svc_get\0".as_ptr()) as *const u8));
        return ((count) as u8);
    }
    qdf_rcu_read_lock_bh();
    if ((((svc_id) as i32)) != ((255 as i32))) {
        if ((((svc_id) as i32)) < ((32 as i32))) {
            svc_data = { let mut __UNIQUE_ID_rcu_1200: *mut dp_svc_data = { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data)) as *const *mut dp_svc_data)) as *const *mut dp_svc_data) };
{
}
__UNIQUE_ID_rcu_1200 };
            if ((!(svc_data).is_null()) && (((((((count) as i32)).wrapping_add((1 as i32)))) < (((table_size) as i32))))) {
                dp_svc_copy(((((svc_table).wrapping_offset((count) as isize))) as *mut dp_svc_data), svc_data);
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    } else {
        {
            svc_id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = svc_id; let __nv = (__old).wrapping_add(1); svc_id = __nv; __old }; }
                if !(((((svc_id) as i32)) < ((32 as i32)))) { break '__kf_loop_1; }
                svc_data = { let mut __UNIQUE_ID_rcu_1202: *mut dp_svc_data = { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data)) as *const *mut dp_svc_data)) as *const *mut dp_svc_data) };
{
}
__UNIQUE_ID_rcu_1202 };
                if ((!(svc_data).is_null()) && (((((((count) as i32)).wrapping_add((1 as i32)))) < (((table_size) as i32))))) {
                    dp_svc_copy(((((svc_table).wrapping_offset((count) as isize))) as *mut dp_svc_data), svc_data);
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    }
    qdf_rcu_read_unlock_bh();
    return ((count) as u8);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_svc_get_meta_data_by_id(mut svc_id: u8, mut nbuf: *mut sk_buff, mut metadata: *mut u32) -> u32 {
    let mut svc_ctx: *mut dp_svc_ctx = dp_get_svc_ctx();
    let mut status: u32 = (((4 as i32)) as u32);
    let mut svc_data: *mut dp_svc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_data);
    if (!(!(svc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_ctx is not initialised\0".as_ptr()) as *const u8), ((b"dp_svc_get_meta_data_by_id\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_rcu_read_lock_bh();
    if ((((svc_id) as i32)) < ((32 as i32))) {
        svc_data = { let mut __UNIQUE_ID_rcu_1204: *mut dp_svc_data = { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((svc_id) as isize))) as *mut *mut dp_svc_data)) as *const *mut dp_svc_data)) as *const *mut dp_svc_data) };
{
}
__UNIQUE_ID_rcu_1204 };
        if !(svc_data).is_null() {
            (*(metadata)) = (((((184549376 as i32)) | (((((((svc_id) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))))) as u32);
            status = (0 as u32);
        }
    }
    qdf_rcu_read_unlock_bh();
    return status;
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_svc_init(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut svc_ctx: *mut dp_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_ctx);
    let mut i: u32 = 0 as u32;
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"wlan_dp_svc_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    svc_ctx = ((__qdf_mem_malloc((280u64), ((b"wlan_dp_svc_init\0".as_ptr()) as *const u8), (((342 as i32)) as u32))) as *mut dp_svc_ctx);
    if (!(!(svc_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock), ((b"wlan_dp_svc_init\0".as_ptr()) as *const u8), (346 as i32));
    qdf_spin_lock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock), ((b"wlan_dp_svc_init\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((i) as isize))) as *mut *mut dp_svc_data)) as *mut *mut dp_svc_data)) as *mut *mut dp_svc_data, ((_r_a_p__v) as *mut dp_svc_data));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut dp_svc_data = (((((((&raw mut (*(svc_ctx)).svc_table)) as *mut *mut dp_svc_data)).wrapping_offset((i) as isize))) as *mut *mut dp_svc_data);
        let mut __u: __anon_rec_bf313f627703 = { let mut __init: __anon_rec_bf313f627703 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut dp_svc_data);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_qca_cld3_wcn7750_c5_wlan_dp_svc_4(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock));
    (*(dp_ctx)).svc_ctx = svc_ctx;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: service_class init successful\0".as_ptr()) as *const u8), ((b"wlan_dp_svc_init\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_svc_deinit(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut svc_ctx: *mut dp_svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_ctx);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"wlan_dp_svc_deinit\0".as_ptr()) as *const u8));
        return;
    }
    svc_ctx = (*(dp_ctx)).svc_ctx;
    dp_svc_delete_all(svc_ctx);
    qdf_spinlock_destroy((((&raw mut (*(svc_ctx)).dp_svc_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((svc_ctx) as *mut core::ffi::c_void));
    (*(dp_ctx)).svc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_svc_ctx);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: service_class deinit successful\0".as_ptr()) as *const u8), ((b"wlan_dp_svc_deinit\0".as_ptr()) as *const u8));
}

