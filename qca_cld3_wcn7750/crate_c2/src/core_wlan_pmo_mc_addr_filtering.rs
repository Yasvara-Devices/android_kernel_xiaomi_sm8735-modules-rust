// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_mc_addr_filtering
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_mc_addr_filtering.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn pmo_core_fill_mc_list(mut vdev_ctx: *mut *mut pmo_vdev_priv_obj, mut ip: *mut pmo_mc_addr_list_params) {
    let mut op_list: *mut pmo_mc_addr_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_mc_addr_list);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    static ipv6_rs: [u8; 6] = unsafe { { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((51 as i32)) as u8);
__init[1] = (((51 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (((2 as i32)) as u8);
__init } };
    let mut temp_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut addr_fp: u8 = 0 as u8;
    temp_ctx = (*(vdev_ctx));
    addr_fp = (*(temp_ctx)).addr_filter_pattern;
    op_list = (((&raw mut (*(temp_ctx)).vdev_mc_list_req)) as *mut pmo_mc_addr_list);
    qdf_spin_lock_bh((((&raw mut (*(temp_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_fill_mc_list\0".as_ptr()) as *const u8));
    (*(op_list)).mc_cnt = (((*(ip)).count) as u8);
    qdf_spin_unlock_bh((((&raw mut (*(temp_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ip)).count))) { break '__kf_loop_1; }
            if (((!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(ip)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw const (ipv6_rs))) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0))) || ((((((addr_fp) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(ip)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (addr_fp))) as *mut u8)) as *const core::ffi::c_void), (((1 as i32)) as u64))) != 0)))))) {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"MC/BC filtering Skip addr %pM\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (*(ip)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8));
                qdf_spin_lock_bh((((&raw mut (*(temp_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_fill_mc_list\0".as_ptr()) as *const u8));
                { let __lp = ((&raw mut (*(op_list)).mc_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                qdf_spin_unlock_bh((((&raw mut (*(temp_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
                continue '__kf_loop_1;
            }
            qdf_spin_lock_bh((((&raw mut (*(temp_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_fill_mc_list\0".as_ptr()) as *const u8));
            qdf_mem_zero((((((&raw mut ((*((((&raw mut (*(op_list)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((j) as isize))).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(op_list)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((j) as isize))).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(ip)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_spin_unlock_bh((((&raw mut (*(temp_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Index = %d, mac[%pM]\0".as_ptr()) as *const u8), j, (((&raw mut ((*((((&raw mut (*(op_list)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((j) as isize))).bytes)) as *mut u8));
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        }
    }
}

// source line 80
unsafe extern "C" fn pmo_core_cache_mc_addr_list_in_vdev_priv(mut mc_list_config: *mut pmo_mc_addr_list_params, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = pmo_vdev_get_priv(vdev);
    pmo_core_fill_mc_list((((&raw mut (vdev_ctx))) as *mut *mut pmo_vdev_priv_obj), mc_list_config);
    return (0 as u32);
}

// source line 92
unsafe extern "C" fn pmo_core_flush_mc_addr_list_from_vdev_priv(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_flush_mc_addr_list_from_vdev_priv\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut (*(vdev_ctx)).vdev_mc_list_req)) as *mut pmo_mc_addr_list)) as *mut core::ffi::c_void), (((194u64)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enhanced_mc_filter_enable(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_exit_with_status: {
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_exit_with_status;
        }
        pmo_tgt_send_enhance_multicast_offload_req(vdev, (((1 as i32)) as u8));
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: exit_with_status
    return status;
    0 as u32
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enhanced_mc_filter_disable(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_exit_with_status: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_exit_with_status;
        }
        pmo_tgt_send_enhance_multicast_offload_req(vdev, (0 as u8));
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: exit_with_status
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_set_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut mc_list: *mut pmo_mc_addr_list) -> u32 {
    let mut i: i32 = 0 as i32;
    if pmo_tgt_get_multiple_mc_filter_support(vdev) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"FW supports multiple mcast filter\0".as_ptr()) as *const u8));
        pmo_tgt_set_multiple_mc_filter_req(vdev, mc_list);
    } else {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"FW does not support multiple mcast filter\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(mc_list)).mc_cnt) as i32)))) { break '__kf_loop_1; }
                pmo_tgt_set_mc_filter_req(vdev, (*((((&raw mut (*(mc_list)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize)));
            }
        }
    }
    return (0 as u32);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_clear_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut mc_list: *mut pmo_mc_addr_list) -> u32 {
    let mut i: i32 = 0 as i32;
    if pmo_tgt_get_multiple_mc_filter_support(vdev) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"FW supports multiple mcast filter\0".as_ptr()) as *const u8));
        pmo_tgt_clear_multiple_mc_filter_req(vdev, mc_list);
    } else {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"FW does not support multiple mcast filter\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(mc_list)).mc_cnt) as i32)))) { break '__kf_loop_1; }
                pmo_tgt_clear_mc_filter_req(vdev, (*((((&raw mut (*(mc_list)).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize)));
            }
        }
    }
    return (0 as u32);
}

// source line 178
unsafe extern "C" fn pmo_core_do_enable_mc_addr_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj, mut op_mc_list_req: *mut pmo_mc_addr_list) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_do_enable_mc_addr_list\0".as_ptr()) as *const u8));
        if (!((((*(vdev_ctx)).vdev_mc_list_req).mc_cnt) != 0)) {
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mc_cnt is zero so skip to add mc list\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_mc_addr_list\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_mem_copy(((op_mc_list_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_mc_list_req)) as *mut pmo_mc_addr_list)) as *const core::ffi::c_void), (((194u64)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        status = pmo_core_set_mc_filter_req(vdev, op_mc_list_req);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot apply mc filter request\0".as_ptr()) as *const u8), ((b"pmo_core_do_enable_mc_addr_list\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_do_enable_mc_addr_list\0".as_ptr()) as *const u8));
        ((*(vdev_ctx)).vdev_mc_list_req).is_filter_applied = (((1 as i32)) as u8);
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    } // label: out
    return status;
    0 as u32
}

// source line 210
unsafe extern "C" fn pmo_core_do_disable_mc_addr_list(mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj, mut op_mc_list_req: *mut pmo_mc_addr_list) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_do_disable_mc_addr_list\0".as_ptr()) as *const u8));
        if (!((((*(vdev_ctx)).vdev_mc_list_req).is_filter_applied) != 0)) {
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"mc filter is not applied in fwr\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_mem_copy(((op_mc_list_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_mc_list_req)) as *mut pmo_mc_addr_list)) as *const core::ffi::c_void), (((194u64)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        status = pmo_core_clear_mc_filter_req(vdev, op_mc_list_req);
        if ((status) != ((0 as u32))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"cannot apply mc filter request\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_do_disable_mc_addr_list\0".as_ptr()) as *const u8));
        ((*(vdev_ctx)).vdev_mc_list_req).is_filter_applied = (0 as u8);
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    } // label: out
    return status;
    0 as u32
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_max_mc_addr_supported(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    return (((32 as i32)) as u8);
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_mc_addr_list_count(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut mc_cnt: u8 = 0 as u8;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_get_mc_addr_list_count\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_get_mc_addr_list_count\0".as_ptr()) as *const u8));
    mc_cnt = ((*(vdev_ctx)).vdev_mc_list_req).mc_cnt;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    return ((mc_cnt) as i32);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_set_mc_addr_list_count(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut count: u8) {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_set_mc_addr_list_count\0".as_ptr()) as *const u8));
        return;
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_set_mc_addr_list_count\0".as_ptr()) as *const u8));
    ((*(vdev_ctx)).vdev_mc_list_req).mc_cnt = count;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
}

// source line 292
unsafe extern "C" fn pmo_core_mc_addr_flitering_sanity(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_mc_addr_flitering_sanity\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).enable_mc_list)) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"user disabled mc_addr_list using INI\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(pmo_core_is_vdev_supports_offload(vdev))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev in invalid opmode for mc addr filtering %d\0".as_ptr()) as *const u8), pmo_get_vdev_opmode(vdev));
        return (((4 as i32)) as u32);
    }
    if ((((((*(vdev_ctx)).vdev_mc_list_req).mc_cnt) as i32)) > ((32 as i32))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Passed more than max supported MC address count :%d\0".as_ptr()) as *const u8), ((((*(vdev_ctx)).vdev_mc_list_req).mc_cnt) as i32));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_cache_mc_addr_list(mut mc_list_config: *mut pmo_mc_addr_list_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_dec_ref: {
            if (!(!((*(mc_list_config)).psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_mc_addr_list\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(mc_list_config)).psoc, (*(mc_list_config)).vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_cache_mc_addr_list\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_core_mc_addr_flitering_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Cache mc addr list for vdev id: %d psoc: %pK\0".as_ptr()) as *const u8), (((*(mc_list_config)).vdev_id) as i32), (*(mc_list_config)).psoc);
            status = pmo_core_cache_mc_addr_list_in_vdev_priv(mc_list_config, vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_flush_mc_addr_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_dec_ref: {
            status = (0 as u32);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_flush_mc_addr_list\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_flush_mc_addr_list\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_core_mc_addr_flitering_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_dec_ref;
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Flush mc addr list for vdev id: %d psoc: %pK\0".as_ptr()) as *const u8), ((vdev_id) as i32), psoc);
            status = pmo_core_flush_mc_addr_list_from_vdev_priv(vdev);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 396
unsafe extern "C" fn pmo_core_handle_enable_mc_list_trigger(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut op_mc_list_req: *mut pmo_mc_addr_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_mc_addr_list);
    '__lbl_exit_with_status: {
        '__lbl_free_req: {
            status = (0 as u32);
            vdev_ctx = pmo_vdev_get_priv(vdev);
            op_mc_list_req = ((__qdf_mem_malloc((194u64), ((b"pmo_core_handle_enable_mc_list_trigger\0".as_ptr()) as *const u8), (((406 as i32)) as u32))) as *mut pmo_mc_addr_list);
            if (!(!(op_mc_list_req).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_exit_with_status;
            }
            match ((trigger) as i128) {
                6 => '__kf_sw_1: {
                    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).active_mode_offload)) {
                        __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is disabled, skip in mode %d\0".as_ptr()) as *const u8), trigger);
                        break '__lbl_free_req;
                    }
                    status = pmo_core_do_enable_mc_addr_list(vdev, vdev_ctx, op_mc_list_req);
                    break '__kf_sw_1;
                },
                0 => '__kf_sw_1: {
                    if ((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).active_mode_offload {
                        __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is enabled, skip in mode %d\0".as_ptr()) as *const u8), trigger);
                        break '__lbl_free_req;
                    }
                    status = pmo_core_do_enable_mc_addr_list(vdev, vdev_ctx, op_mc_list_req);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    status = (((4 as i32)) as u32);
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pmo trigger for enable mc list\0".as_ptr()) as *const u8), ((b"pmo_core_handle_enable_mc_list_trigger\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
            }
        } // label: free_req
        __qdf_mem_free(((op_mc_list_req) as *mut core::ffi::c_void));
    } // label: exit_with_status
    return status;
    0 as u32
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_mc_addr_filtering_in_fwr(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_exit_with_status: {
        '__lbl_put_psoc: {
            '__lbl_put_vdev: {
                status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    break '__lbl_exit_with_status;
                }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_enable_mc_addr_filtering_in_fwr\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_put_psoc;
                }
                status = pmo_core_mc_addr_flitering_sanity(vdev);
                if ((status) != ((0 as u32))) {
                    break '__lbl_put_vdev;
                }
                if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
                    status = (((4 as i32)) as u32);
                    break '__lbl_put_vdev;
                }
                __qdf_trace_noop((((77 as i32)) as u32), ((b"enable mclist trigger: %d\0".as_ptr()) as *const u8), trigger);
                status = pmo_core_handle_enable_mc_list_trigger(vdev, trigger);
            } // label: put_vdev
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        } // label: put_psoc
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: exit_with_status
    return status;
    0 as u32
}

// source line 487
unsafe extern "C" fn pmo_core_handle_disable_mc_list_trigger(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut op_mc_list_req: *mut pmo_mc_addr_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_mc_addr_list);
    '__lbl_out: {
        '__lbl_free_req: {
            status = (0 as u32);
            vdev_ctx = pmo_vdev_get_priv(vdev);
            op_mc_list_req = ((__qdf_mem_malloc((194u64), ((b"pmo_core_handle_disable_mc_list_trigger\0".as_ptr()) as *const u8), (((497 as i32)) as u32))) as *mut pmo_mc_addr_list);
            if (!(!(op_mc_list_req).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_out;
            }
            match ((trigger) as i128) {
                8 | 6 => '__kf_sw_1: {
                    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).active_mode_offload)) {
                        __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is disabled, skip in mode %d\0".as_ptr()) as *const u8), trigger);
                        break '__lbl_free_req;
                    }
                    status = pmo_core_do_disable_mc_addr_list(vdev, vdev_ctx, op_mc_list_req);
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    if ((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).active_mode_offload {
                        __qdf_trace_noop((((77 as i32)) as u32), ((b"active offload is enabled, skip in mode %d\0".as_ptr()) as *const u8), trigger);
                        break '__lbl_free_req;
                    }
                    status = pmo_core_do_disable_mc_addr_list(vdev, vdev_ctx, op_mc_list_req);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    status = (((4 as i32)) as u32);
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pmo trigger for disable mc list\0".as_ptr()) as *const u8), ((b"pmo_core_handle_disable_mc_list_trigger\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
            }
        } // label: free_req
        __qdf_mem_free(((op_mc_list_req) as *mut core::ffi::c_void));
    } // label: out
    return status;
    0 as u32
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_disable_mc_addr_filtering_in_fwr(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut trigger: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        '__lbl_put_ref: {
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_disable_mc_addr_filtering_in_fwr\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_out;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_disable_mc_addr_filtering_in_fwr\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_out;
            }
            status = pmo_core_mc_addr_flitering_sanity(vdev);
            if ((status) != ((0 as u32))) {
                break '__lbl_put_ref;
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"disable mclist trigger: %d\0".as_ptr()) as *const u8), trigger);
            status = pmo_core_handle_disable_mc_list_trigger(vdev, trigger);
        } // label: put_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_mc_addr_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut mc_list_req: *mut pmo_mc_addr_list) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    '__lbl_exit_with_status: {
        '__lbl_put_psoc: {
            '__lbl_put_vdev: {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                if (!(!(mc_list_req).is_null())) {
                    return (((4 as i32)) as u32);
                }
                qdf_mem_zero(((mc_list_req) as *mut core::ffi::c_void), (((194u64)) as u32));
                status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    break '__lbl_exit_with_status;
                }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_get_mc_addr_list\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_put_psoc;
                }
                status = pmo_core_mc_addr_flitering_sanity(vdev);
                if ((status) != ((0 as u32))) {
                    break '__lbl_put_vdev;
                }
                vdev_ctx = pmo_vdev_get_priv(vdev);
                qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_get_mc_addr_list\0".as_ptr()) as *const u8));
                (*(mc_list_req)) = (*(vdev_ctx)).vdev_mc_list_req;
                qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            } // label: put_vdev
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        } // label: put_psoc
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: exit_with_status
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

