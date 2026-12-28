// ===========================================================================
// LAYER 1: Module Core Logic — dp_pll
// Source: qcom/opensource/display-drivers/msm/dp/dp_pll.c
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
    pub static dp_pll_5nm_v1: dp_pll_ver_spec_info = unsafe { { let mut __init: dp_pll_ver_spec_info = core::mem::zeroed();
__init.revision = (((1 as i32)) as u32);
__init } };
    pub static dp_pll_5nm_v2: dp_pll_ver_spec_info = unsafe { { let mut __init: dp_pll_ver_spec_info = core::mem::zeroed();
__init.revision = (((2 as i32)) as u32);
__init } };
    pub static dp_pll_4nm_v1: dp_pll_ver_spec_info = unsafe { { let mut __init: dp_pll_ver_spec_info = core::mem::zeroed();
__init.revision = (((3 as i32)) as u32);
__init } };
    pub static dp_pll_4nm_v1_1: dp_pll_ver_spec_info = unsafe { { let mut __init: dp_pll_ver_spec_info = core::mem::zeroed();
__init.revision = (((4 as i32)) as u32);
__init } };
    pub static edp_pll_5nm: dp_pll_ver_spec_info = unsafe { { let mut __init: dp_pll_ver_spec_info = core::mem::zeroed();
__init.revision = (((5 as i32)) as u32);
__init } };
    pub static dp_pll_3nm_v1: dp_pll_ver_spec_info = unsafe { { let mut __init: dp_pll_ver_spec_info = core::mem::zeroed();
__init.revision = (((6 as i32)) as u32);
__init } };
    pub static dp_pll_of_match: [of_device_id; 7] = unsafe { { let mut __init: [of_device_id; 7] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 100u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 45u8;
__init[0].compatible[8] = 112u8;
__init[0].compatible[9] = 108u8;
__init[0].compatible[10] = 108u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 53u8;
__init[0].compatible[13] = 110u8;
__init[0].compatible[14] = 109u8;
__init[0].compatible[15] = 45u8;
__init[0].compatible[16] = 118u8;
__init[0].compatible[17] = 49u8;
__init[0].data = (((((&raw const (dp_pll_5nm_v1))) as *const dp_pll_ver_spec_info)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 100u8;
__init[1].compatible[6] = 112u8;
__init[1].compatible[7] = 45u8;
__init[1].compatible[8] = 112u8;
__init[1].compatible[9] = 108u8;
__init[1].compatible[10] = 108u8;
__init[1].compatible[11] = 45u8;
__init[1].compatible[12] = 53u8;
__init[1].compatible[13] = 110u8;
__init[1].compatible[14] = 109u8;
__init[1].compatible[15] = 45u8;
__init[1].compatible[16] = 118u8;
__init[1].compatible[17] = 50u8;
__init[1].data = (((((&raw const (dp_pll_5nm_v2))) as *const dp_pll_ver_spec_info)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 100u8;
__init[2].compatible[6] = 112u8;
__init[2].compatible[7] = 45u8;
__init[2].compatible[8] = 112u8;
__init[2].compatible[9] = 108u8;
__init[2].compatible[10] = 108u8;
__init[2].compatible[11] = 45u8;
__init[2].compatible[12] = 52u8;
__init[2].compatible[13] = 110u8;
__init[2].compatible[14] = 109u8;
__init[2].compatible[15] = 45u8;
__init[2].compatible[16] = 118u8;
__init[2].compatible[17] = 49u8;
__init[2].data = (((((&raw const (dp_pll_4nm_v1))) as *const dp_pll_ver_spec_info)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 100u8;
__init[3].compatible[6] = 112u8;
__init[3].compatible[7] = 45u8;
__init[3].compatible[8] = 112u8;
__init[3].compatible[9] = 108u8;
__init[3].compatible[10] = 108u8;
__init[3].compatible[11] = 45u8;
__init[3].compatible[12] = 52u8;
__init[3].compatible[13] = 110u8;
__init[3].compatible[14] = 109u8;
__init[3].compatible[15] = 45u8;
__init[3].compatible[16] = 118u8;
__init[3].compatible[17] = 49u8;
__init[3].compatible[18] = 46u8;
__init[3].compatible[19] = 49u8;
__init[3].data = (((((&raw const (dp_pll_4nm_v1_1))) as *const dp_pll_ver_spec_info)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 101u8;
__init[4].compatible[6] = 100u8;
__init[4].compatible[7] = 112u8;
__init[4].compatible[8] = 45u8;
__init[4].compatible[9] = 112u8;
__init[4].compatible[10] = 108u8;
__init[4].compatible[11] = 108u8;
__init[4].compatible[12] = 45u8;
__init[4].compatible[13] = 53u8;
__init[4].compatible[14] = 110u8;
__init[4].compatible[15] = 109u8;
__init[4].data = (((((&raw const (edp_pll_5nm))) as *const dp_pll_ver_spec_info)) as *const core::ffi::c_void);
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 100u8;
__init[5].compatible[6] = 112u8;
__init[5].compatible[7] = 45u8;
__init[5].compatible[8] = 112u8;
__init[5].compatible[9] = 108u8;
__init[5].compatible[10] = 108u8;
__init[5].compatible[11] = 45u8;
__init[5].compatible[12] = 51u8;
__init[5].compatible[13] = 110u8;
__init[5].compatible[14] = 109u8;
__init[5].compatible[15] = 45u8;
__init[5].compatible[16] = 118u8;
__init[5].compatible[17] = 49u8;
__init[5].data = (((((&raw const (dp_pll_3nm_v1))) as *const dp_pll_ver_spec_info)) as *const core::ffi::c_void);
__init } };
    pub static mut dp_pll_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(dp_pll_driver_probe);
__init.remove = Some(dp_pll_driver_remove);
__init.driver.name = ((b"dp_pll\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (dp_pll_of_match))) as *const of_device_id);
__init } };
}
use __globals::dp_pll_5nm_v1;
use __globals::dp_pll_5nm_v2;
use __globals::dp_pll_4nm_v1;
use __globals::dp_pll_4nm_v1_1;
use __globals::edp_pll_5nm;
use __globals::dp_pll_3nm_v1;
use __globals::dp_pll_of_match;
use __globals::dp_pll_platform_driver;

// source line 17
unsafe extern "C" fn dp_pll_fill_io(mut pll: *mut dp_pll) -> i32 {
    let mut parser: *mut dp_parser = (*(pll)).parser;
    ((*(pll)).io).dp_phy = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_phy\0".as_ptr()) as *mut u8));
    if (!(!(((*(pll)).io).dp_phy).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_phy resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_phy resource\n\0".as_ptr()) as *const u8), ((b"dp_pll_fill_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    ((*(pll)).io).dp_pll = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_pll\0".as_ptr()) as *mut u8));
    if (!(!(((*(pll)).io).dp_pll).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_pll resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_pll resource\n\0".as_ptr()) as *const u8), ((b"dp_pll_fill_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    ((*(pll)).io).dp_ln_tx0 = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_ln_tx0\0".as_ptr()) as *mut u8));
    if (!(!(((*(pll)).io).dp_ln_tx0).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_ln_tx1 resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_ln_tx1 resource\n\0".as_ptr()) as *const u8), ((b"dp_pll_fill_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    ((*(pll)).io).dp_ln_tx1 = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_ln_tx1\0".as_ptr()) as *mut u8));
    if (!(!(((*(pll)).io).dp_ln_tx1).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_ln_tx1 resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_ln_tx1 resource\n\0".as_ptr()) as *const u8), ((b"dp_pll_fill_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    ((*(pll)).io).gdsc = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"gdsc\0".as_ptr()) as *mut u8));
    if (!(!(((*(pll)).io).gdsc).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid gdsc resource\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid gdsc resource\n\0".as_ptr()) as *const u8), ((b"dp_pll_fill_io\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 54
unsafe extern "C" fn dp_pll_clock_register(mut pll: *mut dp_pll) -> i32 {
    let mut rc: i32 = 0 as i32;
    match (((*(pll)).revision) as i128) {
        1 | 2 => '__kf_sw_1: {
            rc = dp_pll_clock_register_5nm(pll);
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            rc = dp_pll_clock_register_4nm(pll);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = dp_pll_clock_register_3nm(pll);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((524 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 78
unsafe extern "C" fn dp_pll_clock_unregister(mut pll: *mut dp_pll) {
    match (((*(pll)).revision) as i128) {
        1 | 2 | 5 => '__kf_sw_1: {
            dp_pll_clock_unregister_5nm(pll);
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            dp_pll_clock_unregister_4nm(pll);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dp_pll_clock_unregister_3nm(pll);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_clock_register_helper(mut pll: *mut dp_pll, mut clks: *mut dp_pll_vco_clk, mut num_clks: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (((!(!(pll).is_null()))) || ((!(!(clks).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]input not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]input not initialized\n\0".as_ptr()) as *const u8), ((b"dp_pll_clock_register_helper\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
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
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s registration failed for DP: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, clk_hw_get_name((((((&raw mut ((*(clks).wrapping_offset((i) as isize))).hw)) as *mut clk_hw)) as *const clk_hw)), (*(pll)).index);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s registration failed for DP: %d\n\0".as_ptr()) as *const u8), ((b"dp_pll_clock_register_helper\0".as_ptr()) as *const u8), (*(get_current())).pid, clk_hw_get_name((((((&raw mut ((*(clks).wrapping_offset((i) as isize))).hw)) as *mut clk_hw)) as *const clk_hw)), (*(pll)).index) };
                }
                return ((22 as i32)).wrapping_neg();
            }
            (*((*((*(pll)).clk_data)).clks).wrapping_offset((i) as isize)) = clk;
        }
    }
    return rc;
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_get(mut r#in: *mut dp_pll_in) -> *mut dp_pll {
    let mut pll: *mut dp_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    if (((((((!(!(r#in).is_null()))) || ((!(!((*(r#in)).pdev).is_null()))))) || ((!(!(((*((*(r#in)).pdev)).dev).of_node).is_null()))))) || ((!(!((*(r#in)).parser).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid resource pointers\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid resource pointers\n\0".as_ptr()) as *const u8), ((b"dp_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_pll);
    }
    node = of_parse_phandle(((((*((*(r#in)).pdev)).dev).of_node) as *const device_node), ((b"qcom,dp-pll\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(node).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]couldn't find dp-pll node\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]couldn't find dp-pll node\n\0".as_ptr()) as *const u8), ((b"dp_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_pll);
    }
    pdev = of_find_device_by_node(node);
    if (!(!(pdev).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]couldn't find dp-pll device\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]couldn't find dp-pll device\n\0".as_ptr()) as *const u8), ((b"dp_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_pll);
    }
    pll = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dp_pll);
    if (!(!(pll).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]couldn't find pll\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]couldn't find pll\n\0".as_ptr()) as *const u8), ((b"dp_pll_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_pll);
    }
    (*(pll)).parser = (*(r#in)).parser;
    (*(pll)).aux = (*(r#in)).aux;
    rc = dp_pll_fill_io(pll);
    if (rc) != 0 {
        return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_pll);
    }
    return pll;
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_put(mut pll: *mut dp_pll) {
}

// source line 210
unsafe extern "C" fn dp_pll_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut pll: *mut dp_pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut ver_info: *const dp_pll_ver_spec_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_pll_ver_spec_info);
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]pdev not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]pdev not found\n\0".as_ptr()) as *const u8), ((b"dp_pll_driver_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((19 as i32)).wrapping_neg();
        }
        id = of_match_node((((&raw const (dp_pll_of_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
        if (!(!(id).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        ver_info = (((*(id)).data) as *const dp_pll_ver_spec_info);
        pll = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((424u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((424u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_pll);
        if (!(!(pll).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(pll)).pdev = pdev;
        (*(pll)).revision = (*(ver_info)).revision;
        (*(pll)).name = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!((*(pll)).name).is_null())) {
            (*(pll)).name = ((b"dp0\0".as_ptr()) as *const u8);
        }
        (*(pll)).ssc_en = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,ssc-feature-enable\0".as_ptr()) as *const u8));
        (*(pll)).bonding_en = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,bonding-feature-enable\0".as_ptr()) as *const u8));
        rc = dp_pll_clock_register(pll);
        if (rc) != 0 {
            break '__lbl_error;
        }
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[i][%-4d]revision=%s, ssc_en=%d, bonding_en=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_pll_get_revision((*(pll)).revision), (((*(pll)).ssc_en) as i32), (((*(pll)).bonding_en) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]revision=%s, ssc_en=%d, bonding_en=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_pll_get_revision((*(pll)).revision), (((*(pll)).ssc_en) as i32), (((*(pll)).bonding_en) as i32)) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]revision=%s, ssc_en=%d, bonding_en=%d\n\0".as_ptr()) as *const u8), ((b"dp_pll_driver_probe\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_pll_get_revision((*(pll)).revision), (((*(pll)).ssc_en) as i32), (((*(pll)).bonding_en) as i32)) };
                }
            }
        }
        platform_set_drvdata(pdev, ((pll) as *mut core::ffi::c_void));
        return (0 as i32);
    } // label: error
    kfree(((pll) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 259
unsafe extern "C" fn dp_pll_driver_remove(mut pdev: *mut platform_device) {
    let mut pll: *mut dp_pll = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dp_pll);
    dp_pll_clock_unregister(pll);
    kfree(((pll) as *const core::ffi::c_void));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_drv_register() {
    __platform_driver_register((((&raw mut (dp_pll_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pll_drv_unregister() {
    platform_driver_unregister((((&raw mut (dp_pll_platform_driver))) as *mut platform_driver));
}

