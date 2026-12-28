// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_phy
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_phy.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
#[inline(always)]
unsafe extern "C" fn hdmi_phy_register(mut phy: *mut hdmi_phy) {
    let mut version: i32 = (((*(phy)).version) as i32);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            hdmi_phy_snps_register(phy);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid phy version\0".as_ptr()) as *const u8), ((b"hdmi_phy_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__kf_sw_1;
        },
    }
}

// source line 33
#[inline(always)]
unsafe extern "C" fn hdmi_phy_unregister(mut phy: *mut hdmi_phy) {
    let mut version: i32 = (((*(phy)).version) as i32);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            hdmi_phy_snps_unregister(phy);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid phy version\0".as_ptr()) as *const u8), ((b"hdmi_phy_unregister\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__kf_sw_1;
        },
    }
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_phy_get(mut pdev: *mut platform_device, mut parser: *mut hdmi_parser) -> *mut hdmi_phy {
    let mut phy: *mut hdmi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_phy);
    if (((!(!(pdev).is_null()))) || ((!(!(parser).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_phy_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_phy);
    }
    phy = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_phy);
    if (!(!(phy).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]phy allocation failed\0".as_ptr()) as *const u8), ((b"hdmi_phy_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_phy);
    }
    (*(phy)).version = (((*(parser)).phy_version) as u32);
    (*(phy)).parser = parser;
    (*(phy)).io_data = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdmi_phy\0".as_ptr()) as *mut u8));
    (*((*(phy)).parser)).alternate_pll = ((0 as i32)) != 0;
    hdmi_phy_register(phy);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]success\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    return phy;
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_phy_put(mut phy: *mut hdmi_phy) {
    if (!(!(phy).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\0".as_ptr()) as *const u8), ((b"hdmi_phy_put\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi_phy_unregister(phy);
    kfree(((phy) as *const core::ffi::c_void));
}

