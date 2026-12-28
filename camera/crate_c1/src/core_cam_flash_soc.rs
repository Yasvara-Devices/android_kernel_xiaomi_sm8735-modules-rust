// ===========================================================================
// LAYER 1: Module Core Logic — cam_flash_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_flash/cam_flash_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 13
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_put_source_node_data(mut fctrl: *mut cam_flash_ctrl) {
    let mut count: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut soc_private: *mut cam_flash_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_private_soc);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_put_source_node_data\0".as_ptr()) as *const u8), (19 as i32), ((b"NULL flash control structure\0".as_ptr()) as *const u8));
 };
        return;
    }
    soc_private = ((((*(fctrl)).soc_info).soc_private) as *mut cam_flash_private_soc);
    if !((*(fctrl)).switch_trigger).is_null() {
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_put_source_node_data\0".as_ptr()) as *const u8), (27 as i32), ((b"switch trigger: %s\0".as_ptr()) as *const u8), (*(soc_private)).switch_trigger_name);
 };
}
 };
        cam_res_mgr_led_trigger_unregister((*(fctrl)).switch_trigger);
    }
    if ((*(fctrl)).flash_num_sources) != 0 {
        if (((*(fctrl)).flash_num_sources) > ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_put_source_node_data\0".as_ptr()) as *const u8), (33 as i32), ((b"Invalid LED count: %d\0".as_ptr()) as *const u8), count);
 };
            return;
        }
        count = (*(fctrl)).flash_num_sources;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_put_source_node_data\0".as_ptr()) as *const u8), (41 as i32), ((b"Flash default trigger %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_private)).flash_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                cam_res_mgr_led_trigger_unregister((*((((&raw mut (*(fctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)));
            }
        }
    }
    if ((*(fctrl)).torch_num_sources) != 0 {
        if (((*(fctrl)).torch_num_sources) > ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_put_source_node_data\0".as_ptr()) as *const u8), (49 as i32), ((b"Invalid LED count: %d\0".as_ptr()) as *const u8), count);
 };
            return;
        }
        count = (*(fctrl)).torch_num_sources;
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_2; }
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_put_source_node_data\0".as_ptr()) as *const u8), (57 as i32), ((b"Flash default trigger %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_private)).flash_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                cam_res_mgr_led_trigger_unregister((*((((&raw mut (*(fctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 66
unsafe extern "C" fn cam_get_source_node_info(mut of_node: *mut device_node, mut fctrl: *mut cam_flash_ctrl, mut soc_private: *mut cam_flash_private_soc) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut count: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut flash_src_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut torch_src_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut switch_src_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    (*(soc_private)).is_wled_flash = of_property_read_bool(((of_node) as *const device_node), ((b"wled-flash-support\0".as_ptr()) as *const u8));
    switch_src_node = of_parse_phandle(((of_node) as *const device_node), ((b"switch-source\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(switch_src_node).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (82 as i32), ((b"switch_src_node NULL\0".as_ptr()) as *const u8));
 };
    } else {
        rc = of_property_read_string(((switch_src_node) as *const device_node), ((b"qcom,default-led-trigger\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).switch_trigger_name)) as *mut *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (89 as i32), ((b"default-led-trigger read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (92 as i32), ((b"switch trigger %s\0".as_ptr()) as *const u8), (*(soc_private)).switch_trigger_name);
 };
}
 };
            cam_res_mgr_led_trigger_register((*(soc_private)).switch_trigger_name, (((&raw mut (*(fctrl)).switch_trigger)) as *mut *mut led_trigger));
        }
        of_node_put(switch_src_node);
    }
    if !(of_get_property(((of_node) as *const device_node), ((b"flash-source\0".as_ptr()) as *const u8), (((((&raw mut (count))) as *mut u32)) as *mut i32))).is_null() {
        { let __old = count; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; count = __nv; __nv };
        if ((count) > ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (105 as i32), ((b"Invalid LED count: %d\0".as_ptr()) as *const u8), count);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(fctrl)).flash_num_sources = count;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                flash_src_node = of_parse_phandle(((of_node) as *const device_node), ((b"flash-source\0".as_ptr()) as *const u8), ((i) as i32));
                if (!(!(flash_src_node).is_null())) {
                    { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (115 as i32), ((b"flash_src_node NULL\0".as_ptr()) as *const u8));
 };
                    continue '__kf_loop_1;
                }
                rc = of_property_read_string(((flash_src_node) as *const device_node), ((b"qcom,default-led-trigger\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).flash_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (124 as i32), ((b"defalut-led-trigger read failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    of_node_put(flash_src_node);
                    continue '__kf_loop_1;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (130 as i32), ((b"Flash default trigger %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_private)).flash_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                cam_res_mgr_led_trigger_register((*((((&raw mut (*(soc_private)).flash_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (((((((&raw mut (*(fctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))) as *mut *mut led_trigger));
                if (*(soc_private)).is_wled_flash {
                    rc = cam_flash_led_prepare((*((((&raw mut (*(fctrl)).flash_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), (((4 as u64)) as i32), (((((((((&raw mut (*(soc_private)).flash_max_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)) as *mut i32), ((1 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (144 as i32), ((b"WLED FLASH max_current read fail: %d\0".as_ptr()) as *const u8), rc);
 };
                        of_node_put(flash_src_node);
                        rc = (0 as i32);
                        continue '__kf_loop_1;
                    }
                } else {
                    rc = of_property_read_u32(((flash_src_node) as *const device_node), ((b"qcom,max-current\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).flash_max_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                    { let __old = rc; let __nv = (__old & (of_property_read_u32(((flash_src_node) as *const device_node), ((b"qcom,max-current-ma\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).flash_max_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)))); rc = __nv; __nv };
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (159 as i32), ((b"LED FLASH max-current read fail: %d\0".as_ptr()) as *const u8), rc);
 };
                        of_node_put(flash_src_node);
                        continue '__kf_loop_1;
                    }
                }
                if (of_property_read_u32(((flash_src_node) as *const device_node), ((b"qcom,current-ma\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).flash_op_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32))) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (169 as i32), ((b"op-current: read failed\0".as_ptr()) as *const u8));
 };
}
 };
                }
                rc = of_property_read_u32(((flash_src_node) as *const device_node), ((b"qcom,duration-ms\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).flash_max_duration)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (179 as i32), ((b"max-duration prop unavailable: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    rc = (0 as i32);
                }
                of_node_put(flash_src_node);
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (185 as i32), ((b"MainFlashMaxCurrent[%d]: %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_private)).flash_max_current)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
    }
    if !(of_get_property(((of_node) as *const device_node), ((b"torch-source\0".as_ptr()) as *const u8), (((((&raw mut (count))) as *mut u32)) as *mut i32))).is_null() {
        { let __old = count; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; count = __nv; __nv };
        if ((count) > ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (192 as i32), ((b"Invalid LED count : %d\0".as_ptr()) as *const u8), count);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(fctrl)).torch_num_sources = count;
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (199 as i32), ((b"torch_num_sources = %d\0".as_ptr()) as *const u8), (*(fctrl)).torch_num_sources);
 };
}
 };
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_2; }
                torch_src_node = of_parse_phandle(((of_node) as *const device_node), ((b"torch-source\0".as_ptr()) as *const u8), ((i) as i32));
                if (!(!(torch_src_node).is_null())) {
                    { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (204 as i32), ((b"torch_src_node NULL\0".as_ptr()) as *const u8));
 };
                    continue '__kf_loop_2;
                }
                rc = of_property_read_string(((torch_src_node) as *const device_node), ((b"qcom,default-led-trigger\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).torch_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (213 as i32), ((b"default-trigger read failed\0".as_ptr()) as *const u8));
 };
                    of_node_put(torch_src_node);
                    continue '__kf_loop_2;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (219 as i32), ((b"Torch default trigger %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_private)).torch_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                cam_res_mgr_led_trigger_register((*((((&raw mut (*(soc_private)).torch_trigger_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (((((((&raw mut (*(fctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize))) as *mut *mut led_trigger));
                if (*(soc_private)).is_wled_flash {
                    rc = cam_flash_led_prepare((*((((&raw mut (*(fctrl)).torch_trigger)) as *mut *mut led_trigger)).wrapping_offset((i) as isize)), (((4 as u64)) as i32), (((((((((&raw mut (*(soc_private)).torch_max_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)) as *mut i32), ((1 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (233 as i32), ((b"WLED TORCH max_current read fail: %d\0".as_ptr()) as *const u8), rc);
 };
                        of_node_put(torch_src_node);
                        continue '__kf_loop_2;
                    }
                } else {
                    rc = of_property_read_u32(((torch_src_node) as *const device_node), ((b"qcom,max-current\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).torch_max_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                    { let __old = rc; let __nv = (__old & (of_property_read_u32(((torch_src_node) as *const device_node), ((b"qcom,max-current-ma\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).torch_max_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)))); rc = __nv; __nv };
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (247 as i32), ((b"LED-TORCH max-current read failed: %d\0".as_ptr()) as *const u8), rc);
 };
                        of_node_put(torch_src_node);
                        continue '__kf_loop_2;
                    }
                }
                rc = of_property_read_u32(((torch_src_node) as *const device_node), ((b"qcom,current-ma\0".as_ptr()) as *const u8), (((((((&raw mut (*(soc_private)).torch_op_current)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (259 as i32), ((b"op-current prop unavailable: %d\0".as_ptr()) as *const u8), rc);
 };
                    rc = (0 as i32);
                }
                of_node_put(torch_src_node);
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_get_source_node_info\0".as_ptr()) as *const u8), (266 as i32), ((b"TorchMaxCurrent[%d]: %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_private)).torch_max_current)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
    }
    return rc;
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_get_dt_data(mut fctrl: *mut cam_flash_ctrl, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_release_soc_res: {
        '__lbl_free_soc_private: {
            rc = (0 as i32);
            of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            if (!(!(fctrl).is_null())) {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_get_dt_data\0".as_ptr()) as *const u8), (281 as i32), ((b"NULL flash control structure\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(soc_info)).soc_private = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_flash_get_dt_data\0".as_ptr()) as *const u8), (286 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
            if (!(!((*(soc_info)).soc_private).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_release_soc_res;
            }
            if (((*(fctrl)).of_node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_get_dt_data\0".as_ptr()) as *const u8), (293 as i32), ((b"device node is NULL\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_soc_private;
            }
            of_node = (*(fctrl)).of_node;
            rc = cam_soc_util_get_dt_properties(soc_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_get_dt_data\0".as_ptr()) as *const u8), (302 as i32), ((b"Get_dt_properties failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            rc = cam_get_source_node_info(of_node, fctrl, (((*(soc_info)).soc_private) as *mut cam_flash_private_soc));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_get_dt_data\0".as_ptr()) as *const u8), (311 as i32), ((b"cam_flash_get_pmic_source_info failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_soc_private;
            }
            return rc;
        } // label: free_soc_private
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } });
        (*(soc_info)).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: release_soc_res
    cam_soc_util_release_platform_resource(soc_info);
    return rc;
    0 as i32
}

