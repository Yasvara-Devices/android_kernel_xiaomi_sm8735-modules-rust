// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_soc_common
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/icp_common/cam_icp_soc_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn __ubwc_config_get(mut np: *mut device_node, mut name: *mut u8, mut cfg: *mut u32, mut ubwc_listed: *mut bool) -> i32 {
    let mut nconfig: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    nconfig = of_property_count_u32_elems(((np) as *const device_node), ((name) as *const u8));
    if ((nconfig) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"__ubwc_config_get\0".as_ptr()) as *const u8), (22 as i32), ((b"prop: %s is not listed\0".as_ptr()) as *const u8), name);
 };
}
 };
        (*(ubwc_listed)) = ((0 as i32)) != 0;
        return (0 as i32);
    }
    (*(ubwc_listed)) = ((1 as i32)) != 0;
    if ((nconfig) > ((2 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__ubwc_config_get\0".as_ptr()) as *const u8), (30 as i32), ((b"Invalid number of UBWC configs[=%d] MAX UBWC=%d\0".as_ptr()) as *const u8), nconfig, (2 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (nconfig))) { break '__kf_loop_1; }
            rc = of_property_read_u32_index(((np) as *const device_node), ((name) as *const u8), ((i) as u32), ((((cfg).wrapping_offset((i) as isize))) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__ubwc_config_get\0".as_ptr()) as *const u8), (39 as i32), ((b"Node %pOF has no valid %s prop at index=%d\0".as_ptr()) as *const u8), np, name, i);
 };
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 47
unsafe extern "C" fn cam_icp_soc_ubwc_config_get(mut np: *mut device_node, mut icp_soc_info: *mut cam_icp_soc_info) -> i32 {
    let mut ubwc_cfg_ext: *mut cam_icp_ubwc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_ubwc_cfg);
    let mut rc: i32 = 0 as i32;
    let mut dev_type: u32 = 0 as u32;
    let mut ubwc_listed: bool = false;
    let mut ubwc_fetch_found: bool = false;
    let mut ubwc_write_found: bool = false;
    dev_type = (*(icp_soc_info)).dev_type;
    rc = __ubwc_config_get(np, ((b"ubwc-cfg\0".as_ptr()) as *mut u8), (((&raw mut ((*(icp_soc_info)).uconfig).ubwc_cfg)) as *mut u32), (((&raw mut (ubwc_listed))) as *mut bool));
    if ubwc_listed {
        if ((dev_type) == ((0 as u32))) {
            (*(icp_soc_info)).is_ubwc_cfg = ((1 as i32)) != 0;
        }
        return rc;
    }
    ubwc_cfg_ext = (((&raw mut ((*(icp_soc_info)).uconfig).ubwc_cfg_ext)) as *mut cam_icp_ubwc_cfg);
    rc = __ubwc_config_get(np, ((b"ubwc-ipe-fetch-cfg\0".as_ptr()) as *mut u8), (((&raw mut (*(ubwc_cfg_ext)).ipe_fetch)) as *mut u32), (((&raw mut (ubwc_fetch_found))) as *mut bool));
    if (rc) != 0 {
        return rc;
    }
    rc = __ubwc_config_get(np, ((b"ubwc-ipe-write-cfg\0".as_ptr()) as *mut u8), (((&raw mut (*(ubwc_cfg_ext)).ipe_write)) as *mut u32), (((&raw mut (ubwc_write_found))) as *mut bool));
    if (rc) != 0 {
        return rc;
    }
    if (((((ubwc_fetch_found) as i32)) != 0) && ((((ubwc_write_found) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(ubwc_cfg_ext)).found_ubwc_cfg_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        if (((((ubwc_fetch_found) as i32)) ^ (((ubwc_write_found) as i32)))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_ubwc_config_get\0".as_ptr()) as *const u8), (81 as i32), ((b"Missing %s ipe ubwc config\0".as_ptr()) as *const u8), (if (((ubwc_fetch_found) as i32)) != 0 { ((b"write\0".as_ptr()) as *mut u8) } else { ((b"fetch\0".as_ptr()) as *mut u8) }));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = __ubwc_config_get(np, ((b"ubwc-bps-fetch-cfg\0".as_ptr()) as *mut u8), (((&raw mut (*(ubwc_cfg_ext)).bps_fetch)) as *mut u32), (((&raw mut (ubwc_fetch_found))) as *mut bool));
    if (rc) != 0 {
        return rc;
    }
    rc = __ubwc_config_get(np, ((b"ubwc-bps-write-cfg\0".as_ptr()) as *mut u8), (((&raw mut (*(ubwc_cfg_ext)).bps_write)) as *mut u32), (((&raw mut (ubwc_write_found))) as *mut bool));
    if (rc) != 0 {
        return rc;
    }
    if (((((ubwc_fetch_found) as i32)) != 0) && ((((ubwc_write_found) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(ubwc_cfg_ext)).found_ubwc_cfg_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        if (((((ubwc_fetch_found) as i32)) ^ (((ubwc_write_found) as i32)))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_ubwc_config_get\0".as_ptr()) as *const u8), (101 as i32), ((b"Missing %s bps ubwc config\0".as_ptr()) as *const u8), (if (((ubwc_fetch_found) as i32)) != 0 { ((b"write\0".as_ptr()) as *mut u8) } else { ((b"fetch\0".as_ptr()) as *mut u8) }));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = __ubwc_config_get(np, ((b"ubwc-ofe-fetch-cfg\0".as_ptr()) as *mut u8), (((&raw mut (*(ubwc_cfg_ext)).ofe_fetch)) as *mut u32), (((&raw mut (ubwc_fetch_found))) as *mut bool));
    if (rc) != 0 {
        return rc;
    }
    rc = __ubwc_config_get(np, ((b"ubwc-ofe-write-cfg\0".as_ptr()) as *mut u8), (((&raw mut (*(ubwc_cfg_ext)).ofe_write)) as *mut u32), (((&raw mut (ubwc_write_found))) as *mut bool));
    if (rc) != 0 {
        return rc;
    }
    if (((((ubwc_fetch_found) as i32)) != 0) && ((((ubwc_write_found) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(ubwc_cfg_ext)).found_ubwc_cfg_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        if (((((ubwc_fetch_found) as i32)) ^ (((ubwc_write_found) as i32)))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_ubwc_config_get\0".as_ptr()) as *const u8), (121 as i32), ((b"Missing %s ofe ubwc config\0".as_ptr()) as *const u8), (if (((ubwc_fetch_found) as i32)) != 0 { ((b"write\0".as_ptr()) as *mut u8) } else { ((b"fetch\0".as_ptr()) as *mut u8) }));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 129
#[inline(always)]
unsafe extern "C" fn cam_icp_soc_qos_get(mut np: *mut device_node, mut icp_soc_info: *mut cam_icp_soc_info) {
    if (of_property_read_u32(((np) as *const device_node), ((b"qos-val\0".as_ptr()) as *const u8), (((&raw mut (*(icp_soc_info)).qos_val)) as *mut u32))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_soc_qos_get\0".as_ptr()) as *const u8), (134 as i32), ((b"QoS not set for device: %d\0".as_ptr()) as *const u8), (*(icp_soc_info)).dev_type);
 };
        (*(icp_soc_info)).qos_val = (0 as u32);
    }
}

// source line 139
unsafe extern "C" fn cam_icp_soc_get_hw_version(mut np: *mut device_node, mut icp_soc_info: *mut cam_icp_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut version: u32 = 0 as u32;
    rc = of_property_read_u32(((np) as *const device_node), ((b"icp-version\0".as_ptr()) as *const u8), (((&raw mut (version))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_get_hw_version\0".as_ptr()) as *const u8), (147 as i32), ((b"read icp-version failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return ((19 as i32)).wrapping_neg();
    }
    match ((version) as i128) {
        256 | 512 | 513 => '__kf_sw_1: {
            (*(icp_soc_info)).hw_version = version;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_get_hw_version\0".as_ptr()) as *const u8), (158 as i32), ((b"Invalid ICP version: %u\0".as_ptr()) as *const u8), version);
 };
            rc = ((19 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 164
unsafe extern "C" fn cam_icp_soc_get_fw_pas_id(mut np: *mut device_node, mut icp_soc_info: *mut cam_icp_soc_info) {
    if (of_property_read_u32(((np) as *const device_node), ((b"fw-pas-id\0".as_ptr()) as *const u8), (((&raw mut (*(icp_soc_info)).fw_pas_id)) as *mut u32))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_soc_get_fw_pas_id\0".as_ptr()) as *const u8), (169 as i32), ((b"PAS_ID is not passed from DTSI and use default value: %d\0".as_ptr()) as *const u8), (33 as i32));
 };
        (*(icp_soc_info)).fw_pas_id = (((33 as i32)) as u32);
    }
}

// source line 174
unsafe extern "C" fn cam_icp_soc_dt_properties_get(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut icp_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    let mut num_pid: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        if (!(!((*(soc_info)).soc_private).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (181 as i32), ((b"soc private is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        icp_soc_info = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
        np = ((*((*(soc_info)).pdev)).dev).of_node;
        rc = cam_soc_util_get_dt_properties(soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (191 as i32), ((b"failed to get DT properties rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rc = cam_icp_soc_ubwc_config_get(np, icp_soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (197 as i32), ((b"failed to get UBWC config props rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        cam_icp_soc_qos_get(np, icp_soc_info);
        cam_icp_soc_get_fw_pas_id(np, icp_soc_info);
        rc = cam_icp_soc_get_hw_version(np, icp_soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (207 as i32), ((b"Get ICP HW version failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        num_pid = of_property_count_u32_elems(((np) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (212 as i32), ((b"ICP pid count: %d\0".as_ptr()) as *const u8), num_pid);
 };
}
 };
        if ((num_pid) <= ((0 as i32))) {
            break '__lbl_end;
        }
        (*(icp_soc_info)).pid = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_pid) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (217 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut u32);
        if (!(!((*(icp_soc_info)).pid).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_dt_properties_get\0".as_ptr()) as *const u8), (219 as i32), ((b"Failed at allocating memory for OFE hw pids\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_pid))) { break '__kf_loop_1; }
                of_property_read_u32_index(((np) as *const device_node), ((b"cam_hw_pid\0".as_ptr()) as *const u8), ((i) as u32), (((((*(icp_soc_info)).pid).wrapping_offset((i) as isize))) as *mut u32));
            }
        }
        (*(icp_soc_info)).num_pid = ((num_pid) as u32);
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_soc_resources_init(mut soc_info: *mut cam_hw_soc_info, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut irq_data: [*mut core::ffi::c_void; 2] = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    rc = cam_icp_soc_dt_properties_get(soc_info);
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = data;
        }
    }
    rc = cam_soc_util_request_platform_resource(soc_info, handler, (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_resources_init\0".as_ptr()) as *const u8), (248 as i32), ((b"request for soc platform resource failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_soc_resources_deinit(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = cam_soc_util_release_platform_resource(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_resources_deinit\0".as_ptr()) as *const u8), (262 as i32), ((b"release of soc platform resource failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_soc_resources_enable(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*(soc_info)).lowest_clk_level, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_resources_enable\0".as_ptr()) as *const u8), (274 as i32), ((b"failed to enable soc resources rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_soc_resources_disable(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_resources_disable\0".as_ptr()) as *const u8), (285 as i32), ((b"failed to disable soc resources rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_soc_update_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut clk_level: i32, mut hfi_handle: i32) -> i32 {
    let mut src_clk_idx: i32 = (0 as i32);
    let mut clk_rate: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_update_clk_rate\0".as_ptr()) as *const u8), (298 as i32), ((b"Invalid soc_info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((clk_level) < ((0 as i32)))) || (((clk_level) >= ((9 as i32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_update_clk_rate\0".as_ptr()) as *const u8), (304 as i32), ((b"clock level %d is not valid\0".as_ptr()) as *const u8), clk_level);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((clk_level) as isize)))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_soc_update_clk_rate\0".as_ptr()) as *const u8), (311 as i32), ((b"Clock level %d not supported\0".as_ptr()) as *const u8), clk_level);
 };
        return ((22 as i32)).wrapping_neg();
    }
    src_clk_idx = (*(soc_info)).src_clk_idx;
    if ((((src_clk_idx) < ((0 as i32)))) || (((src_clk_idx) >= ((32 as i32))))) {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_soc_update_clk_rate\0".as_ptr()) as *const u8), (318 as i32), ((b"src_clk not defined for %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
        return ((22 as i32)).wrapping_neg();
    }
    clk_rate = (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((clk_level) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize));
    if ((((((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset(((8 as i32)) as isize))) as i32)) != 0) && ((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) != ((0 as i32)))))) && (((clk_rate) > ((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize)))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_soc_update_clk_rate\0".as_ptr()) as *const u8), (328 as i32), ((b"clk_rate %d greater than max, reset to %d\0".as_ptr()) as *const u8), clk_rate, (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize)));
 };
}
 };
        clk_rate = (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((8 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize));
    }
    rc = cam_soc_util_set_src_clk_rate(soc_info, ((1 as i32)).wrapping_neg(), ((clk_rate) as u64), (0 as u64));
    if (rc) != 0 {
        return rc;
    }
    hfi_send_freq_info(hfi_handle, clk_rate);
    return (0 as i32);
}

