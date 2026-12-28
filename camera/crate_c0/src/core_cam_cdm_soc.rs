// ===========================================================================
// LAYER 1: Module Core Logic — cam_cdm_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_read_hw_reg(mut cdm_hw: *mut cam_hw_info, mut reg: u32, mut value: *mut u32) -> bool {
    let mut reg_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mem_len: u64 = 0 as u64;
    '__lbl_permission_error: {
        base = ((*((((&raw mut ((*(cdm_hw)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        mem_len = ((*((((&raw mut ((*(cdm_hw)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).size;
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_read_hw_reg\0".as_ptr()) as *const u8), (35 as i32), ((b"E: b=%pK blen=%d off=%x\0".as_ptr()) as *const u8), base, ((mem_len) as i32), reg);
 };
}
 };
        reg_addr = (((base) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void);
        if ((reg_addr) > ((((base) as *mut u8).wrapping_offset((mem_len) as isize) as *mut core::ffi::c_void))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_read_hw_reg\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (1 as i32), ((b"cam_cdm_read_hw_reg\0".as_ptr()) as *const u8), (40 as i32), ((b"Invalid mapped region %d\0".as_ptr()) as *const u8), reg);
 };
 };
            break '__lbl_permission_error;
        }
        (*(value)) = cam_io_r_mb(reg_addr);
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_read_hw_reg\0".as_ptr()) as *const u8), (46 as i32), ((b"X b=%pK off=%x val=%x\0".as_ptr()) as *const u8), base, reg, (*(value)));
 };
}
 };
        return ((0 as i32)) != 0;
    } // label: permission_error
    (*(value)) = (0 as u32);
    return ((1 as i32)) != 0;
    false
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_hw_reg(mut cdm_hw: *mut cam_hw_info, mut reg: u32, mut value: u32) -> bool {
    let mut reg_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mem_len: u64 = 0 as u64;
    '__lbl_permission_error: {
        base = ((*((((&raw mut ((*(cdm_hw)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        mem_len = ((*((((&raw mut ((*(cdm_hw)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).size;
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_write_hw_reg\0".as_ptr()) as *const u8), (65 as i32), ((b"E: b=%pK off=%x val=%x\0".as_ptr()) as *const u8), base, reg, value);
 };
}
 };
        reg_addr = (((base) as *mut u8).wrapping_offset((reg) as isize) as *mut core::ffi::c_void);
        if ((reg_addr) > ((((base) as *mut u8).wrapping_offset((mem_len) as isize) as *mut core::ffi::c_void))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_write_hw_reg\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (1 as i32), ((b"cam_cdm_write_hw_reg\0".as_ptr()) as *const u8), (71 as i32), ((b"Accessing invalid region:%d\n\0".as_ptr()) as *const u8), reg);
 };
 };
            break '__lbl_permission_error;
        }
        cam_io_w_mb(value, reg_addr);
        return ((0 as i32)) != 0;
    } // label: permission_error
    return ((1 as i32)) != 0;
    false
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_soc_load_dt_private(mut pdev: *mut platform_device, mut cdm_pvt_data: *mut cam_cdm_private_dt_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_fifo_entries: i32 = 0 as i32;
    let mut num_clients: i32 = 0 as i32;
    '__lbl_end: {
        rc = ((22 as i32)).wrapping_neg();
        num_fifo_entries = (0 as i32);
        num_clients = (0 as i32);
        num_clients = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"cdm-client-names\0".as_ptr()) as *const u8));
        if ((((num_clients) <= ((0 as i32)))) || (((num_clients) > ((256 as i32))))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (92 as i32), ((b"Invalid count of client names count=%d\0".as_ptr()) as *const u8), num_clients);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(cdm_pvt_data)).dt_num_supported_clients = ((num_clients) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (100 as i32), ((b"Num supported cdm_client = %u\0".as_ptr()) as *const u8), (*(cdm_pvt_data)).dt_num_supported_clients);
 };
}
 };
        (*(cdm_pvt_data)).dt_cdm_shared = ((1 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cdm_pvt_data)).dt_num_supported_clients))) { break '__kf_loop_1; }
                rc = of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"cdm-client-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(cdm_pvt_data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (109 as i32), ((b"cdm-client-names[%d] = %s\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cdm_pvt_data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (113 as i32), ((b"Reading cdm-client-names failed for client: %d\0".as_ptr()) as *const u8), i);
 };
                    break '__lbl_end;
                }
            }
        }
        (*(cdm_pvt_data)).is_single_ctx_cdm = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"single-context-cdm\0".as_ptr()) as *const u8));
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_pvt_data)).pid)) as *mut u32));
        if (rc) != 0 {
            (*(cdm_pvt_data)).pid = ((((1 as i32)).wrapping_neg()) as u32);
        }
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cam-hw-mid\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_pvt_data)).mid)) as *mut u32));
        if (rc) != 0 {
            (*(cdm_pvt_data)).mid = ((((1 as i32)).wrapping_neg()) as u32);
        }
        rc = of_property_read_u8(((((*(pdev)).dev).of_node) as *const device_node), ((b"cdm-priority-group\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_pvt_data)).priority_group)) as *mut u8));
        if ((rc) < ((0 as i32))) {
            (*(cdm_pvt_data)).priority_group = (0 as u8);
            rc = (0 as i32);
        }
        (*(cdm_pvt_data)).config_fifo = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"config-fifo\0".as_ptr()) as *const u8));
        if (*(cdm_pvt_data)).config_fifo {
            num_fifo_entries = of_property_count_u32_elems(((((*(pdev)).dev).of_node) as *const device_node), ((b"fifo-depths\0".as_ptr()) as *const u8));
            if ((num_fifo_entries) != ((4 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (146 as i32), ((b"Wrong number of configurable FIFOs %d\0".as_ptr()) as *const u8), num_fifo_entries);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_fifo_entries))) { break '__kf_loop_2; }
                    rc = of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"fifo-depths\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(cdm_pvt_data)).fifo_depth)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (156 as i32), ((b"Unable to read fifo-depth rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_end;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (160 as i32), ((b"FIFO%d depth is %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cdm_pvt_data)).fifo_depth)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
                }
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                    (*((((&raw mut (*(cdm_pvt_data)).fifo_depth)) as *mut u32)).wrapping_offset((i) as isize)) = (((64 as i32)) as u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_soc_load_dt_private\0".as_ptr()) as *const u8), (167 as i32), ((b"FIFO%d depth is %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cdm_pvt_data)).fifo_depth)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_soc_get_dt_properties(mut cdm_hw: *mut cam_hw_info, mut table: *const of_device_id) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_ptr: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_error: {
            cdm_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
            if (((((!(!(cdm_hw).is_null()))) || (!(((*(cdm_hw)).soc_info).soc_private).is_null()))) || ((!(!(((*(cdm_hw)).soc_info).pdev).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
            soc_ptr = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
            rc = cam_soc_util_get_dt_properties(soc_ptr);
            if ((rc) != ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_soc_get_dt_properties\0".as_ptr()) as *const u8), (191 as i32), ((b"Failed to retrieve the CDM dt properties\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
            (*(soc_ptr)).soc_private = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2080u64), (3264 as u32), ((b"cam_hw_cdm_soc_get_dt_properties\0".as_ptr()) as *const u8), (197 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((2080u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((2080u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
            if (!(!((*(soc_ptr)).soc_private).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            rc = cam_cdm_soc_load_dt_private((*(soc_ptr)).pdev, (((*(soc_ptr)).soc_private) as *mut cam_cdm_private_dt_data));
            if ((rc) != ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_soc_get_dt_properties\0".as_ptr()) as *const u8), (204 as i32), ((b"Failed to load CDM dt private data\0".as_ptr()) as *const u8));
 };
                break '__lbl_error;
            }
            id = of_match_node(table, ((((*((*(soc_ptr)).pdev)).dev).of_node) as *const device_node));
            if (((!(!(id).is_null()))) || ((!(!((*(id)).data).is_null())))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_soc_get_dt_properties\0".as_ptr()) as *const u8), (210 as i32), ((b"Failed to retrieve the CDM id table\0".as_ptr()) as *const u8));
 };
                break '__lbl_error;
            }
            (*(cdm_core)).offsets = (((*(id)).data) as *mut cam_cdm_hw_reg_offset);
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_soc_get_dt_properties\0".as_ptr()) as *const u8), (216 as i32), ((b"name %s\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_core)).name)) as *mut u8));
 };
}
 };
            snprintf((((&raw mut (*(cdm_core)).name)) as *mut u8), (128u64), ((b"%s%d\0".as_ptr()) as *const u8), (((&raw const (*(id)).compatible)) as *const u8), (*(soc_ptr)).index);
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_soc_get_dt_properties\0".as_ptr()) as *const u8), (221 as i32), ((b"name %s\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_core)).name)) as *mut u8));
 };
}
 };
            break '__lbl_end;
        } // label: error
        rc = ((22 as i32)).wrapping_neg();
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_ptr)).soc_private) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_ptr)).soc_private) as *const core::ffi::c_void)); } });
        (*(soc_ptr)).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: end
    return rc;
    0 as i32
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_intf_mgr_soc_get_dt_properties(mut pdev: *mut platform_device, mut mgr: *mut cam_cdm_intf_mgr) -> i32 {
    let mut rc: i32 = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"num-hw-cdm\0".as_ptr()) as *const u8), (((&raw mut (*(mgr)).dt_supported_hw_cdm)) as *mut u32));
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_intf_mgr_soc_get_dt_properties\0".as_ptr()) as *const u8), (241 as i32), ((b"Number of HW cdm supported =%d\0".as_ptr()) as *const u8), (*(mgr)).dt_supported_hw_cdm);
 };
}
 };
    return rc;
}

