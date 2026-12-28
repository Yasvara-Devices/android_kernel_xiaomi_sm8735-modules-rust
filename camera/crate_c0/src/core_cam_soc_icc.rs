// ===========================================================================
// LAYER 1: Module Core Logic — cam_soc_icc
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_soc_icc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t37_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

// source line 17
#[inline(always)]
unsafe extern "C" fn cam_wrapper_icc_get(mut dev: *mut device, mut src_id: i32, mut dst_id: i32, mut name: *const u8, mut use_path_name: bool) -> *mut icc_path {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: *mut icc_path = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
    if (((((cam_vmrm_proxy_icc_voting_enable()) as i32)) != 0) || ((((debug_bypass_drivers) & ((((16 as i32)) as u32)))) != 0)) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_icc_get\0".as_ptr()) as *const u8), (25 as i32), ((b"Bypass icc get for %d %d\0".as_ptr()) as *const u8), src_id, dst_id);
 };
        return (((3735928559 as u32)) as *mut icc_path);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = cam_icc_get_path(dev, src_id, dst_id, name, use_path_name);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile\0".as_ptr()) as *const u8), ((b"icc_get (time taken in usec)\0".as_ptr()) as *const u8), ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 39
#[inline(always)]
unsafe extern "C" fn cam_wrapper_icc_put(mut path: *mut icc_path) {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    if (((((cam_vmrm_proxy_icc_voting_enable()) as i32)) != 0) || ((((debug_bypass_drivers) & ((((16 as i32)) as u32)))) != 0)) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_icc_put\0".as_ptr()) as *const u8), (45 as i32), ((b"Bypass icc put\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    icc_put(path);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile\0".as_ptr()) as *const u8), ((b"icc_put (time taken in usec)\0".as_ptr()) as *const u8), ((usec) as u64), (0 as u64));
}
 };
}

// source line 57
#[inline(always)]
unsafe extern "C" fn cam_wrapper_icc_set_bw(mut path: *mut icc_path, mut avg_bw: u32, mut peak_bw: u32) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((((cam_vmrm_proxy_icc_voting_enable()) as i32)) != 0) || ((((debug_bypass_drivers) & ((((16 as i32)) as u32)))) != 0)) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_icc_set_bw\0".as_ptr()) as *const u8), (65 as i32), ((b"Bypass icc set bw\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = icc_set_bw(path, avg_bw, peak_bw);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile\0".as_ptr()) as *const u8), ((b"icc_set_bw (time taken in usec)\0".as_ptr()) as *const u8), ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 79
#[inline(always)]
unsafe extern "C" fn cam_wrapper_icc_set_tag(mut path: *mut icc_path, mut tag: u32) {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    if (((((cam_vmrm_proxy_icc_voting_enable()) as i32)) != 0) || ((((debug_bypass_drivers) & ((((16 as i32)) as u32)))) != 0)) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_icc_set_tag\0".as_ptr()) as *const u8), (86 as i32), ((b"Bypass icc set tag\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    icc_set_tag(path, tag);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile\0".as_ptr()) as *const u8), ((b"icc_set_tag (time taken in usec)\0".as_ptr()) as *const u8), ((usec) as u64), (0 as u64));
}
 };
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_bus_path_data_to_str(mut bus_path_data: u32) -> *const u8 {
    match ((bus_path_data) as i128) {
        0 => '__kf_sw_1: {
            return ((b"BUS_PATH_HLOS\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"BUS_PATH_DRV_HIGH\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"BUS_PATH_DRV_LOW\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"BUS_PATH_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_bus_client_update_request(mut client: *mut core::ffi::c_void, mut idx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ab: u64 = 0 as u64;
    let mut ib: u64 = 0 as u64;
    let mut bus_client: *mut cam_soc_bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client);
    let mut bus_client_data: *mut cam_soc_bus_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client_data);
    '__lbl_end: {
        rc = (0 as i32);
        ab = (0 as u64);
        ib = (0 as u64);
        bus_client = ((client) as *mut cam_soc_bus_client);
        bus_client_data = (((*(bus_client)).client_data) as *mut cam_soc_bus_client_data);
        if (((debug_bypass_drivers) & ((((16 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_bus_client_update_request\0".as_ptr()) as *const u8), (130 as i32), ((b"Bypass icc set bw\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        if ((idx) >= ((((*((*(bus_client)).common_data)).num_usecases) as u32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_update_request\0".as_ptr()) as *const u8), (136 as i32), ((b"Invalid vote level=%d, usecases=%d\0".as_ptr()) as *const u8), idx, (*((*(bus_client)).common_data)).num_usecases);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ab = ((*((((&raw mut (*((*(bus_client)).common_data)).bw_pair)) as *mut cam_soc_bus_client_ab_ib)).wrapping_offset((idx) as isize))).ab;
        ib = ((*((((&raw mut (*((*(bus_client)).common_data)).bw_pair)) as *mut cam_soc_bus_client_ab_ib)).wrapping_offset((idx) as isize))).ib;
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_soc_bus_client_update_request\0".as_ptr()) as *const u8), (145 as i32), ((b"Bus client=[%s] index[%d] ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, idx, ab, ib);
 };
}
 };
        if cam_vmrm_proxy_icc_voting_enable() {
            rc = cam_vmrm_icc_vote((*((*(bus_client)).common_data)).name, ab, ib);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_soc_bus_client_update_request\0".as_ptr()) as *const u8), (152 as i32), ((b"Bus client=[%s] index[%d] ab[%llu] ib[%llu] vmrm icc vote failed\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, idx, ab, ib);
 };
            }
            break '__lbl_end;
        }
        rc = cam_wrapper_icc_set_bw((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize)), (({ let __a: u64 = ab; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = ib; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_update_request\0".as_ptr()) as *const u8), (163 as i32), ((b"Update request failed, client[%s], idx: %d\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, idx);
 };
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_bus_client_update_bw(mut client: *mut core::ffi::c_void, mut ab: u64, mut ib: u64, mut bus_path_data: u32) -> i32 {
    let mut bus_client: *mut cam_soc_bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client);
    let mut bus_client_data: *mut cam_soc_bus_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client_data);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        bus_client = ((client) as *mut cam_soc_bus_client);
        bus_client_data = (((*(bus_client)).client_data) as *mut cam_soc_bus_client_data);
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_soc_bus_client_update_bw\0".as_ptr()) as *const u8), (182 as i32), ((b"Bus client=[%s] [%s] :ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, cam_soc_bus_path_data_to_str(bus_path_data), ab, ib);
 };
}
 };
        if cam_vmrm_proxy_icc_voting_enable() {
            rc = cam_vmrm_icc_vote((*((*(bus_client)).common_data)).name, ab, ib);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_soc_bus_client_update_bw\0".as_ptr()) as *const u8), (190 as i32), ((b"Bus client=[%s] [%s] :ab[%llu] ib[%llu] vmrm icc vote failed\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, cam_soc_bus_path_data_to_str(bus_path_data), ab, ib);
 };
            }
            break '__lbl_end;
        }
        rc = cam_wrapper_icc_set_bw((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset((bus_path_data) as isize)), (({ let __a: u64 = ab; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = ib; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_update_bw\0".as_ptr()) as *const u8), (199 as i32), ((b"Update request failed, client[%s]\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name);
 };
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_bus_client_register(mut pdev: *mut platform_device, mut dev_node: *mut device_node, mut client: *mut *mut core::ffi::c_void, mut common_data: *mut cam_soc_bus_client_common_data, mut use_path_name: bool) -> i32 {
    let mut bus_client: *mut cam_soc_bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client);
    let mut bus_client_data: *mut cam_soc_bus_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client_data);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_error: {
            '__lbl_fail_unregister_client: {
                bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client);
                bus_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_bus_client_data);
                rc = (0 as i32);
                bus_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((16u64), (3264 as u32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (216 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_soc_bus_client);
                if (!(!(bus_client).is_null())) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (218 as i32), ((b"soc bus client is NULL\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(client)) = ((bus_client) as *mut core::ffi::c_void);
                bus_client_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (225 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_soc_bus_client_data);
                if (!(!(bus_client_data).is_null())) {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((bus_client) as *const core::ffi::c_void)); } } else { { kvfree(((bus_client) as *const core::ffi::c_void)); } });
                    (*(client)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(bus_client)).client_data = ((bus_client_data) as *mut core::ffi::c_void);
                (*(bus_client)).common_data = common_data;
                if (*((*(bus_client)).common_data)).is_drv_port {
                    (*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((1 as i32)) as isize)) = cam_wrapper_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), (((*((*(bus_client)).common_data)).src_id) as i32), (((*((*(bus_client)).common_data)).dst_id) as i32), (*((*(bus_client)).common_data)).name, use_path_name);
                    if IS_ERR_OR_NULL((((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((1 as i32)) as isize))) as *const core::ffi::c_void)) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (244 as i32), ((b"Failed to register DRV bus client Bus Client=[%s] : src=%d, dst=%d bus_path:%d\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).src_id, (*((*(bus_client)).common_data)).dst_id, (1 as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    (*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((2 as i32)) as isize)) = cam_wrapper_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), (((*((*(bus_client)).common_data)).src_id) as i32), (((*((*(bus_client)).common_data)).dst_id) as i32), (*((*(bus_client)).common_data)).name, use_path_name);
                    if IS_ERR_OR_NULL((((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((2 as i32)) as isize))) as *const core::ffi::c_void)) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (257 as i32), ((b"Failed to register DRV bus client Bus Client=[%s] : src=%d, dst=%d bus_path:%d\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).src_id, (*((*(bus_client)).common_data)).dst_id, (2 as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    cam_wrapper_icc_set_tag((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((1 as i32)) as isize)), (((3 as i32)) as u32));
                    cam_wrapper_icc_set_tag((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((2 as i32)) as isize)), (((4 as i32)) as u32));
                    rc = cam_wrapper_icc_set_bw((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((1 as i32)) as isize)), (0 as u32), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (274 as i32), ((b"Bus client[%s] update request failed, rc = %d\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, rc);
 };
                        break '__lbl_fail_unregister_client;
                    }
                    rc = cam_wrapper_icc_set_bw((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((2 as i32)) as isize)), (0 as u32), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (282 as i32), ((b"Bus client[%s] update request failed, rc = %d\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, rc);
 };
                        break '__lbl_fail_unregister_client;
                    }
                } else {
                    (*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize)) = cam_wrapper_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), (((*((*(bus_client)).common_data)).src_id) as i32), (((*((*(bus_client)).common_data)).dst_id) as i32), (*((*(bus_client)).common_data)).name, use_path_name);
                    if IS_ERR_OR_NULL((((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void)) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (291 as i32), ((b"failed to register HLOS bus client\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    rc = cam_wrapper_icc_set_bw((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (300 as i32), ((b"Bus client[%s] update request failed, rc = %d\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, rc);
 };
                        break '__lbl_fail_unregister_client;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_soc_bus_client_register\0".as_ptr()) as *const u8), (308 as i32), ((b"Register Bus Client=[%s] : src=%d, dst=%d is_drv_port:%s\0".as_ptr()) as *const u8), (*((*(bus_client)).common_data)).name, (*((*(bus_client)).common_data)).src_id, (*((*(bus_client)).common_data)).dst_id, (if ((((*((*(bus_client)).common_data)).is_drv_port) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
                return (0 as i32);
            } // label: fail_unregister_client
            if (*((*(bus_client)).common_data)).is_drv_port {
                cam_wrapper_icc_put((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((1 as i32)) as isize)));
                cam_wrapper_icc_put((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((2 as i32)) as isize)));
            } else {
                cam_wrapper_icc_put((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize)));
            }
        } // label: error
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((bus_client_data) as *const core::ffi::c_void)); } } else { { kvfree(((bus_client_data) as *const core::ffi::c_void)); } });
        (*(bus_client)).client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((bus_client) as *const core::ffi::c_void)); } } else { { kvfree(((bus_client) as *const core::ffi::c_void)); } });
        (*(client)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: end
    return rc;
    0 as i32
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_bus_client_unregister(mut client: *mut *mut core::ffi::c_void) {
    let mut bus_client: *mut cam_soc_bus_client = (((*(client))) as *mut cam_soc_bus_client);
    let mut bus_client_data: *mut cam_soc_bus_client_data = (((*(bus_client)).client_data) as *mut cam_soc_bus_client_data);
    if (*((*(bus_client)).common_data)).is_drv_port {
        cam_wrapper_icc_put((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((1 as i32)) as isize)));
        cam_wrapper_icc_put((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((2 as i32)) as isize)));
    } else {
        cam_wrapper_icc_put((*((((&raw mut (*(bus_client_data)).icc_data)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize)));
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((bus_client_data) as *const core::ffi::c_void)); } } else { { kvfree(((bus_client_data) as *const core::ffi::c_void)); } });
    (*(bus_client)).client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((bus_client) as *const core::ffi::c_void)); } } else { { kvfree(((bus_client) as *const core::ffi::c_void)); } });
    (*(client)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

