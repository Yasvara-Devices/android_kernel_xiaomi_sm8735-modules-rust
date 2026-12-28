// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_pll
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_pll.c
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
    pub static hdmi_pll_snps_4nm: hdmi_pll_verspec_info = unsafe { { let mut __init: hdmi_pll_verspec_info = core::mem::zeroed();
__init.revision = (((1 as i32)) as u32);
__init } };
    pub static hdmi_pll_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 104u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 105u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 108u8;
__init[0].compatible[12] = 108u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 115u8;
__init[0].compatible[15] = 110u8;
__init[0].compatible[16] = 112u8;
__init[0].compatible[17] = 115u8;
__init[0].compatible[18] = 45u8;
__init[0].compatible[19] = 52u8;
__init[0].compatible[20] = 110u8;
__init[0].compatible[21] = 109u8;
__init[0].data = (((((&raw const (hdmi_pll_snps_4nm))) as *const hdmi_pll_verspec_info)) as *const core::ffi::c_void);
__init } };
    pub static mut hdmi_pll_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(hdmi_pll_driver_probe);
__init.remove = Some(hdmi_pll_driver_remove);
__init.driver.name = ((b"hdmi_pll\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (hdmi_pll_of_match))) as *const of_device_id);
__init } };
}
use __globals::hdmi_pll_snps_4nm;
use __globals::hdmi_pll_of_match;
use __globals::hdmi_pll_platform_driver;

// source line 30
unsafe extern "C" fn hdmi_pll_clock_register(mut pll: *mut hdmi_pll) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(pll)).revision) as i128) {
        1 => '__kf_sw_1: {
            rc = hdmi_pll_snps_register(pll);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((95 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 47
unsafe extern "C" fn hdmi_pll_clock_unregister(mut pll: *mut hdmi_pll) {
    match (((*(pll)).revision) as i128) {
        1 => '__kf_sw_1: {
            hdmi_pll_snps_unregister(pll);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid pll type\0".as_ptr()) as *const u8), ((b"hdmi_pll_clock_unregister\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__kf_sw_1;
        },
    }
}

// source line 60
unsafe extern "C" fn hdmi_pll_get_io_handle(mut pll: *mut hdmi_pll) -> *mut hdmi_io_data {
    let mut name: [u8; 20] = { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    match (((*(pll)).revision) as i128) {
        1 => '__kf_sw_1: {
            memcpy((((((&raw mut (name))) as *mut u8)) as *mut core::ffi::c_void), ((b"hdmi_phy\0".as_ptr()) as *const core::ffi::c_void), (9u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid pll type\0".as_ptr()) as *const u8), ((b"hdmi_pll_get_io_handle\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_io_data);
        },
    }
    return (((*((*(pll)).parser)).get_io).unwrap_unchecked())((*(pll)).parser, (((&raw mut (name))) as *mut u8));
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_pll_clock_register_helper(mut pll: *mut hdmi_pll, mut clks: *mut hdmi_pll_vco_clk, mut num_clks: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (((!(!(pll).is_null()))) || ((!(!(clks).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]input not initialized\0".as_ptr()) as *const u8), ((b"hdmi_pll_clock_register_helper\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    pdev = (*(pll)).pdev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_clks))) { break '__kf_loop_1; }
            ((*(clks).wrapping_offset((i) as isize))).r#priv = ((pll) as *mut core::ffi::c_void);
            clk = clk_register((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut ((*(clks).wrapping_offset((i) as isize))).hw)) as *mut clk_hw));
            if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s registration failed for HDMI: %i\0".as_ptr()) as *const u8), ((b"hdmi_pll_clock_register_helper\0".as_ptr()) as *const u8), (*(get_current())).pid, clk_hw_get_name((((((&raw mut ((*(clks).wrapping_offset((i) as isize))).hw)) as *mut clk_hw)) as *const clk_hw)), (*(pll)).index) };
                return ((22 as i32)).wrapping_neg();
            }
            (*((*((*(pll)).clk_data)).clks).wrapping_offset((i) as isize)) = clk;
        }
    }
    return (0 as i32);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_pll_get(mut pdev: *mut platform_device, mut parser: *mut hdmi_parser) -> *mut hdmi_pll {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut lpdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut pll: *mut hdmi_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll);
    if (!(!(pdev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid source pdev\0".as_ptr()) as *const u8), ((b"hdmi_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_pll);
    }
    node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,hdmi-pll\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(node).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]unable to find hdmi-pll node\0".as_ptr()) as *const u8), ((b"hdmi_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_pll);
    }
    lpdev = of_find_device_by_node(node);
    if (!(!(lpdev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]unable to find hdmi-pll device\0".as_ptr()) as *const u8), ((b"hdmi_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_pll);
    }
    pll = ((platform_get_drvdata(((lpdev) as *const platform_device))) as *mut hdmi_pll);
    if (!(!(pll).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]unable to find pll\0".as_ptr()) as *const u8), ((b"hdmi_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_pll);
    }
    (*(pll)).parser = parser;
    rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,pll-clk-factor\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut i32)) as *mut u32));
    if (!((rc) != 0)) {
        (*(pll)).clk_factor = val;
    } else {
        (*(pll)).clk_factor = (1000 as i32);
    }
    (*(pll)).io_data = hdmi_pll_get_io_handle(pll);
    if (!(!((*(pll)).io_data).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid pll i/o\0".as_ptr()) as *const u8), ((b"hdmi_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_pll);
    }
    return pll;
}

// source line 160
unsafe extern "C" fn hdmi_pll_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pll: *mut hdmi_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut ver_info: *const hdmi_pll_verspec_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const hdmi_pll_verspec_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]Probing\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        if (((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pdev not found\0".as_ptr()) as *const u8), ((b"hdmi_pll_driver_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((19 as i32)).wrapping_neg();
        }
        id = of_match_node((((&raw const (hdmi_pll_of_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
        if (!(!(id).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        ver_info = (((*(id)).data) as *const hdmi_pll_verspec_info);
        pll = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_pll);
        if (!(!(pll).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pll allocation failed\0".as_ptr()) as *const u8), ((b"hdmi_pll_driver_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((12 as i32)).wrapping_neg();
        }
        (*(pll)).revision = (*(ver_info)).revision;
        (*(pll)).name = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        (*(pll)).pdev = pdev;
        rc = hdmi_pll_clock_register(pll);
        if (rc) != 0 {
            break '__lbl_error;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-hdmi-info][%-4d]revision=%s\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_pll_get_revision((*(pll)).revision)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-hdmi-info][%-4d]revision=%s\0".as_ptr()) as *const u8), ((b"hdmi_pll_driver_probe\0".as_ptr()) as *const u8), (*(get_current())).pid, hdmi_pll_get_revision((*(pll)).revision)) };
            }
        }
        platform_set_drvdata(pdev, ((pll) as *mut core::ffi::c_void));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]Probe success\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    } // label: error
    { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pll clock registration failed: %i\0".as_ptr()) as *const u8), ((b"hdmi_pll_driver_probe\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
    kfree(((pll) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 206
unsafe extern "C" fn hdmi_pll_driver_remove(mut pdev: *mut platform_device) {
    let mut rc: i32 = 0 as i32;
    let mut pll: *mut hdmi_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_pll);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(pdev).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        pll = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut hdmi_pll);
        hdmi_pll_clock_unregister(pll);
        kfree(((pll) as *const core::ffi::c_void));
        platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: end
    return;
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_pll_drv_register() {
    __platform_driver_register((((&raw mut (hdmi_pll_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_pll_drv_unregister() {
    platform_driver_unregister((((&raw mut (hdmi_pll_platform_driver))) as *mut platform_driver));
}

