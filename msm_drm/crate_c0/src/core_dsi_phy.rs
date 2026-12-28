// ===========================================================================
// LAYER 1: Module Core Logic — dsi_phy
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_phy.c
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
    pub static mut dsi_phy_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (dsi_phy_list))) as *mut list_head);
__init.prev = (((&raw mut (dsi_phy_list))) as *mut list_head);
__init } };
    pub static mut dsi_phy_list_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static dsi_phy_v3_0: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((1 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((12 as i32)) as u32);
__init } };
    pub static dsi_phy_v4_0: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((2 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static dsi_phy_v4_1: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((3 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static dsi_phy_v4_2: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((4 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static dsi_phy_v4_3: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((5 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static dsi_phy_v4_3_2: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((6 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static dsi_phy_v5_2: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((7 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static dsi_phy_v7_2: dsi_ver_spec_info = unsafe { { let mut __init: dsi_ver_spec_info = core::mem::zeroed();
__init.version = (((8 as i32)) as u32);
__init.lane_cfg_count = (((4 as i32)) as u32);
__init.strength_cfg_count = (((2 as i32)) as u32);
__init.regulator_cfg_count = (0 as u32);
__init.timing_cfg_count = (((14 as i32)) as u32);
__init } };
    pub static msm_dsi_phy_of_match: [of_device_id; 9] = unsafe { { let mut __init: [of_device_id; 9] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 100u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 105u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 112u8;
__init[0].compatible[10] = 104u8;
__init[0].compatible[11] = 121u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 118u8;
__init[0].compatible[14] = 51u8;
__init[0].compatible[15] = 46u8;
__init[0].compatible[16] = 48u8;
__init[0].data = (((((&raw const (dsi_phy_v3_0))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 100u8;
__init[1].compatible[6] = 115u8;
__init[1].compatible[7] = 105u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 112u8;
__init[1].compatible[10] = 104u8;
__init[1].compatible[11] = 121u8;
__init[1].compatible[12] = 45u8;
__init[1].compatible[13] = 118u8;
__init[1].compatible[14] = 52u8;
__init[1].compatible[15] = 46u8;
__init[1].compatible[16] = 48u8;
__init[1].data = (((((&raw const (dsi_phy_v4_0))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 100u8;
__init[2].compatible[6] = 115u8;
__init[2].compatible[7] = 105u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 112u8;
__init[2].compatible[10] = 104u8;
__init[2].compatible[11] = 121u8;
__init[2].compatible[12] = 45u8;
__init[2].compatible[13] = 118u8;
__init[2].compatible[14] = 52u8;
__init[2].compatible[15] = 46u8;
__init[2].compatible[16] = 49u8;
__init[2].data = (((((&raw const (dsi_phy_v4_1))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 100u8;
__init[3].compatible[6] = 115u8;
__init[3].compatible[7] = 105u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 112u8;
__init[3].compatible[10] = 104u8;
__init[3].compatible[11] = 121u8;
__init[3].compatible[12] = 45u8;
__init[3].compatible[13] = 118u8;
__init[3].compatible[14] = 52u8;
__init[3].compatible[15] = 46u8;
__init[3].compatible[16] = 50u8;
__init[3].data = (((((&raw const (dsi_phy_v4_2))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 100u8;
__init[4].compatible[6] = 115u8;
__init[4].compatible[7] = 105u8;
__init[4].compatible[8] = 45u8;
__init[4].compatible[9] = 112u8;
__init[4].compatible[10] = 104u8;
__init[4].compatible[11] = 121u8;
__init[4].compatible[12] = 45u8;
__init[4].compatible[13] = 118u8;
__init[4].compatible[14] = 52u8;
__init[4].compatible[15] = 46u8;
__init[4].compatible[16] = 51u8;
__init[4].data = (((((&raw const (dsi_phy_v4_3))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 100u8;
__init[5].compatible[6] = 115u8;
__init[5].compatible[7] = 105u8;
__init[5].compatible[8] = 45u8;
__init[5].compatible[9] = 112u8;
__init[5].compatible[10] = 104u8;
__init[5].compatible[11] = 121u8;
__init[5].compatible[12] = 45u8;
__init[5].compatible[13] = 118u8;
__init[5].compatible[14] = 52u8;
__init[5].compatible[15] = 46u8;
__init[5].compatible[16] = 51u8;
__init[5].compatible[17] = 46u8;
__init[5].compatible[18] = 50u8;
__init[5].data = (((((&raw const (dsi_phy_v4_3_2))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[6].compatible[0] = 113u8;
__init[6].compatible[1] = 99u8;
__init[6].compatible[2] = 111u8;
__init[6].compatible[3] = 109u8;
__init[6].compatible[4] = 44u8;
__init[6].compatible[5] = 100u8;
__init[6].compatible[6] = 115u8;
__init[6].compatible[7] = 105u8;
__init[6].compatible[8] = 45u8;
__init[6].compatible[9] = 112u8;
__init[6].compatible[10] = 104u8;
__init[6].compatible[11] = 121u8;
__init[6].compatible[12] = 45u8;
__init[6].compatible[13] = 118u8;
__init[6].compatible[14] = 53u8;
__init[6].compatible[15] = 46u8;
__init[6].compatible[16] = 50u8;
__init[6].data = (((((&raw const (dsi_phy_v5_2))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init[7].compatible[0] = 113u8;
__init[7].compatible[1] = 99u8;
__init[7].compatible[2] = 111u8;
__init[7].compatible[3] = 109u8;
__init[7].compatible[4] = 44u8;
__init[7].compatible[5] = 100u8;
__init[7].compatible[6] = 115u8;
__init[7].compatible[7] = 105u8;
__init[7].compatible[8] = 45u8;
__init[7].compatible[9] = 112u8;
__init[7].compatible[10] = 104u8;
__init[7].compatible[11] = 121u8;
__init[7].compatible[12] = 45u8;
__init[7].compatible[13] = 118u8;
__init[7].compatible[14] = 55u8;
__init[7].compatible[15] = 46u8;
__init[7].compatible[16] = 50u8;
__init[7].data = (((((&raw const (dsi_phy_v7_2))) as *const dsi_ver_spec_info)) as *const core::ffi::c_void);
__init } };
    pub static mut dsi_phy_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(dsi_phy_driver_probe);
__init.remove = Some(dsi_phy_driver_remove);
__init.driver.name = ((b"dsi_phy\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_dsi_phy_of_match))) as *const of_device_id);
__init } };
}
use __globals::dsi_phy_list;
use __globals::dsi_phy_list_lock;
use __globals::dsi_phy_v3_0;
use __globals::dsi_phy_v4_0;
use __globals::dsi_phy_v4_1;
use __globals::dsi_phy_v4_2;
use __globals::dsi_phy_v4_3;
use __globals::dsi_phy_v4_3_2;
use __globals::dsi_phy_v5_2;
use __globals::dsi_phy_v7_2;
use __globals::msm_dsi_phy_of_match;
use __globals::dsi_phy_platform_driver;

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_get_version(mut phy: *mut msm_dsi_phy) -> i32 {
    return (((*((*(phy)).ver_info)).version) as i32);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_get_io_resources(mut io_res: *mut msm_io_res) -> i32 {
    let mut dsi_phy: *mut dsi_phy_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_list_item);
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    {
        dsi_phy = { {
}
((((((((*((((&raw mut (dsi_phy_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_phy_list_item) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsi_phy_list_item = { {
}
(((((((((*(dsi_phy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_phy_list_item) }; dsi_phy = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(dsi_phy)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (dsi_phy_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rc = msm_dss_get_io_mem((*((*(dsi_phy)).phy)).pdev, (((&raw mut (*(io_res)).mem)) as *mut list_head));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to get io mem, rc = %d\n\0".as_ptr()) as *const u8), (if !((*(dsi_phy)).phy).is_null() { (*((*(dsi_phy)).phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                return rc;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    return rc;
}

// source line 145
unsafe extern "C" fn dsi_phy_regmap_init(mut pdev: *mut platform_device, mut phy: *mut msm_dsi_phy) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ptr: *mut core::ffi::c_void = msm_ioremap(pdev, ((b"dsi_phy\0".as_ptr()) as *const u8), (*(phy)).name);
    if __kforge_is_err(((ptr) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((ptr) as *const core::ffi::c_void))) as i32);
        return rc;
    }
    ((*(phy)).hw).base = ptr;
    ptr = msm_ioremap(pdev, ((b"dyn_refresh_base\0".as_ptr()) as *const u8), (*(phy)).name);
    ((*(phy)).hw).dyn_pll_base = ptr;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: map dsi_phy registers to %pK\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ((*(phy)).hw).base);
    return rc;
}

// source line 167
unsafe extern "C" fn dsi_phy_regmap_deinit(mut phy: *mut msm_dsi_phy) -> i32 {
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: unmap registers\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
    return (0 as i32);
}

// source line 173
unsafe extern "C" fn dsi_phy_supplies_init(mut pdev: *mut platform_device, mut phy: *mut msm_dsi_phy) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut regs: *mut dsi_regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_regulator_info);
    let mut vreg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    '__lbl_error: {
        '__lbl_error_digital: {
            '__lbl_error_host_pwr: {
                '__lbl_error_digital_put: {
                    rc = (0 as i32);
                    i = (0 as i32);
                    vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                    regs = (((&raw mut ((*(phy)).pwr_info).digital)) as *mut dsi_regulator_info);
                    (*(regs)).vregs = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (80u64), (3264 as u32))) as *mut dsi_vreg);
                    if (!(!((*(regs)).vregs).is_null())) {
                        break '__lbl_error;
                    }
                    (*(regs)).count = (((1 as i32)) as u32);
                    snprintf((((&raw mut (*((*(regs)).vregs)).vreg_name)) as *mut u8), (32 as u64), ((b"%s\0".as_ptr()) as *const u8), ((b"gdsc\0".as_ptr()) as *mut u8));
                    rc = dsi_pwr_get_dt_vreg_data((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut ((*(phy)).pwr_info).phy_pwr)) as *mut dsi_regulator_info), ((b"qcom,phy-supply-entries\0".as_ptr()) as *mut u8));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to get host power supplies, rc = %d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                        break '__lbl_error_digital;
                    }
                    regs = (((&raw mut ((*(phy)).pwr_info).digital)) as *mut dsi_regulator_info);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
                            vreg = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8));
                            rc = PTR_ERR_OR_ZERO(((vreg) as *const core::ffi::c_void));
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to get %s regulator\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), (((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8));
                                break '__lbl_error_host_pwr;
                            }
                            ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg = vreg;
                        }
                    }
                    regs = (((&raw mut ((*(phy)).pwr_info).phy_pwr)) as *mut dsi_regulator_info);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_2; }
                            vreg = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8));
                            rc = PTR_ERR_OR_ZERO(((vreg) as *const core::ffi::c_void));
                            if (rc) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to get %s regulator\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), (((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8));
                                {
                                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                                    let mut __kf_first_3: bool = true;
                                    '__kf_loop_3: loop {
                                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                                        devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
                                    }
                                }
                                break '__lbl_error_digital_put;
                            }
                            ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg = vreg;
                        }
                    }
                    return rc;
                } // label: error_digital_put
                regs = (((&raw mut ((*(phy)).pwr_info).digital)) as *mut dsi_regulator_info);
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_4; }
                        devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
                    }
                }
            } // label: error_host_pwr
            devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((((*(phy)).pwr_info).phy_pwr).vregs) as *const core::ffi::c_void));
            (((*(phy)).pwr_info).phy_pwr).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
            (((*(phy)).pwr_info).phy_pwr).count = (0 as u32);
        } // label: error_digital
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((((*(phy)).pwr_info).digital).vregs) as *const core::ffi::c_void));
        (((*(phy)).pwr_info).digital).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (((*(phy)).pwr_info).digital).count = (0 as u32);
    } // label: error
    return rc;
    0 as i32
}

// source line 245
unsafe extern "C" fn dsi_phy_supplies_deinit(mut phy: *mut msm_dsi_phy) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut regs: *mut dsi_regulator_info = (((&raw mut ((*(phy)).pwr_info).digital)) as *mut dsi_regulator_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
            if (!(!(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: vreg is NULL, should not reach here\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
            } else {
                devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
            }
        }
    }
    regs = (((&raw mut ((*(phy)).pwr_info).phy_pwr)) as *mut dsi_regulator_info);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_2; }
            if (!(!(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: vreg is NULL, should not reach here\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
            } else {
                devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
            }
        }
    }
    if !((((*(phy)).pwr_info).phy_pwr).vregs).is_null() {
        devm_kfree((((&raw mut (*((*(phy)).pdev)).dev)) as *mut device), (((((*(phy)).pwr_info).phy_pwr).vregs) as *const core::ffi::c_void));
        (((*(phy)).pwr_info).phy_pwr).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (((*(phy)).pwr_info).phy_pwr).count = (0 as u32);
    }
    if !((((*(phy)).pwr_info).digital).vregs).is_null() {
        devm_kfree((((&raw mut (*((*(phy)).pdev)).dev)) as *mut device), (((((*(phy)).pwr_info).digital).vregs) as *const core::ffi::c_void));
        (((*(phy)).pwr_info).digital).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (((*(phy)).pwr_info).digital).count = (0 as u32);
    }
    return rc;
}

// source line 281
unsafe extern "C" fn dsi_phy_parse_dt_per_lane_cfgs(mut pdev: *mut platform_device, mut cfg: *mut dsi_phy_per_lane_cfgs, mut property: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut len: u32 = (0 as u32);
    data = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((property) as *const u8), (((((&raw mut (len))) as *mut u32)) as *mut i32))) as *const u8);
    if (!(!(data).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unable to read Phy %s settings\n\0".as_ptr()) as *const u8), property);
        return ((22 as i32)).wrapping_neg();
    }
    if ((len) != ((((((5 as i32)) as u32)).wrapping_mul((*(cfg)).count_per_lane)))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: incorrect phy %s settings, exp=%d, act=%d\n\0".as_ptr()) as *const u8), property, (((((5 as i32)) as u32)).wrapping_mul((*(cfg)).count_per_lane)), len);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(cfg)).count_per_lane))) { break '__kf_loop_2; }
                    (*((((((((&raw mut (*(cfg)).lane)) as *mut [u8; 8])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset((j) as isize)) = (*(data));
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    return rc;
}

// source line 311
unsafe extern "C" fn dsi_phy_settings_init(mut pdev: *mut platform_device, mut phy: *mut msm_dsi_phy) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut lane: *mut dsi_phy_per_lane_cfgs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_per_lane_cfgs);
    let mut strength: *mut dsi_phy_per_lane_cfgs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_per_lane_cfgs);
    let mut timing: *mut dsi_phy_per_lane_cfgs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_per_lane_cfgs);
    let mut regs: *mut dsi_phy_per_lane_cfgs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_per_lane_cfgs);
    '__lbl_err: {
        rc = (0 as i32);
        lane = (((&raw mut ((*(phy)).cfg).lanecfg)) as *mut dsi_phy_per_lane_cfgs);
        strength = (((&raw mut ((*(phy)).cfg).strength)) as *mut dsi_phy_per_lane_cfgs);
        timing = (((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs);
        regs = (((&raw mut ((*(phy)).cfg).regulators)) as *mut dsi_phy_per_lane_cfgs);
        (*(lane)).count_per_lane = (*((*(phy)).ver_info)).lane_cfg_count;
        rc = dsi_phy_parse_dt_per_lane_cfgs(pdev, lane, ((b"qcom,platform-lane-config\0".as_ptr()) as *mut u8));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to parse lane cfgs, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
            break '__lbl_err;
        }
        (*(strength)).count_per_lane = (*((*(phy)).ver_info)).strength_cfg_count;
        rc = dsi_phy_parse_dt_per_lane_cfgs(pdev, strength, ((b"qcom,platform-strength-ctrl\0".as_ptr()) as *mut u8));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to parse lane cfgs, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
            break '__lbl_err;
        }
        (*(regs)).count_per_lane = (*((*(phy)).ver_info)).regulator_cfg_count;
        if (((*(regs)).count_per_lane) > ((0 as u32))) {
            rc = dsi_phy_parse_dt_per_lane_cfgs(pdev, regs, ((b"qcom,platform-regulator-settings\0".as_ptr()) as *mut u8));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to parse lane cfgs, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                break '__lbl_err;
            }
        }
        (*(timing)).count_per_lane = (*((*(phy)).ver_info)).timing_cfg_count;
        (*(phy)).allow_phy_power_off = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,panel-allow-phy-poweroff\0".as_ptr()) as *const u8));
        of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-phy-regulator-min-datarate-bps\0".as_ptr()) as *const u8), (((&raw mut (*(phy)).regulator_min_datarate_bps)) as *mut u32));
        (*(phy)).dsi_phy_shared = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-phy-shared\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: err
    (*(lane)).count_per_lane = (0 as u32);
    (*(strength)).count_per_lane = (0 as u32);
    (*(regs)).count_per_lane = (0 as u32);
    (*(timing)).count_per_lane = (0 as u32);
    return rc;
    0 as i32
}

// source line 369
unsafe extern "C" fn dsi_phy_settings_deinit(mut phy: *mut msm_dsi_phy) -> i32 {
    memset((((((&raw mut ((*(phy)).cfg).lanecfg)) as *mut dsi_phy_per_lane_cfgs)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    memset((((((&raw mut ((*(phy)).cfg).strength)) as *mut dsi_phy_per_lane_cfgs)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    memset((((((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    memset((((((&raw mut ((*(phy)).cfg).regulators)) as *mut dsi_phy_per_lane_cfgs)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    return (0 as i32);
}

// source line 378
unsafe extern "C" fn dsi_phy_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut dsi_phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut item: *mut dsi_phy_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_list_item);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut ver_info: *const dsi_ver_spec_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const dsi_ver_spec_info);
    let mut rc: i32 = 0 as i32;
    let mut index: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        '__lbl_fail_regmap: {
            '__lbl_fail_supplies: {
                '__lbl_fail_settings: {
                    rc = (0 as i32);
                    index = (0 as u32);
                    if (((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null())))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: pdev not found\n\0".as_ptr()) as *const u8));
                        return ((19 as i32)).wrapping_neg();
                    }
                    id = of_match_node((((&raw const (msm_dsi_phy_of_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
                    if (!(!(id).is_null())) {
                        return ((19 as i32)).wrapping_neg();
                    }
                    ver_info = (((*(id)).data) as *const dsi_ver_spec_info);
                    item = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (24u64), (3264 as u32))) as *mut dsi_phy_list_item);
                    if (!(!(item).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    dsi_phy = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (944u64), (3264 as u32))) as *mut msm_dsi_phy);
                    if (!(!(dsi_phy).is_null())) {
                        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((item) as *const core::ffi::c_void));
                        return ((12 as i32)).wrapping_neg();
                    }
                    rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
                    if (rc) != 0 {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: cell index not set, default to 0\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                        index = (0 as u32);
                    }
                    (*(dsi_phy)).index = ((index) as i32);
                    (*(dsi_phy)).name = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
                    if (!(!((*(dsi_phy)).name).is_null())) {
                        (*(dsi_phy)).name = ((b"MDSS PHY CTRL\0".as_ptr()) as *const u8);
                    }
                    ((*(dsi_phy)).hw).phy_pll_bypass = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-phy-pll-bypass\0".as_ptr()) as *const u8));
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Probing device\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                    (*(dsi_phy)).ver_info = ver_info;
                    rc = dsi_phy_regmap_init(pdev, dsi_phy);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Failed to parse register information, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                        break '__lbl_fail;
                    }
                    rc = dsi_phy_supplies_init(pdev, dsi_phy);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to parse voltage supplies, rc = %d\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                        break '__lbl_fail_regmap;
                    }
                    rc = dsi_catalog_phy_setup((((&raw mut (*(dsi_phy)).hw)) as *mut dsi_phy_hw), (*(ver_info)).version, (((*(dsi_phy)).index) as u32));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Catalog does not support version (%d)\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), (*(ver_info)).version);
                        break '__lbl_fail_supplies;
                    }
                    rc = dsi_phy_settings_init(pdev, dsi_phy);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Failed to parse phy setting, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                        break '__lbl_fail_supplies;
                    }
                    rc = dsi_pll_init(pdev, (((&raw mut (*(dsi_phy)).pll)) as *mut *mut dsi_pll_resource));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Failed to initialize DSI PLL, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
                        break '__lbl_fail_settings;
                    }
                    rc = dsi_catalog_phy_pll_setup((((&raw mut (*(dsi_phy)).hw)) as *mut dsi_phy_hw), (*((*(dsi_phy)).pll)).pll_revision);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Catalog does not support PLL version (%d)\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), (*((*(dsi_phy)).pll)).pll_revision);
                        break '__lbl_fail_settings;
                    }
                    (*(item)).phy = dsi_phy;
                    mutex_lock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
                    list_add((((&raw mut (*(item)).list)) as *mut list_head), (((&raw mut (dsi_phy_list))) as *mut list_head));
                    mutex_unlock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
                    {
                        __mutex_init((((&raw mut (*(dsi_phy)).phy_lock)) as *mut mutex), ((b"&dsi_phy->phy_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    (*(dsi_phy)).pdev = pdev;
                    platform_set_drvdata(pdev, ((dsi_phy) as *mut core::ffi::c_void));
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_%d: Probe successful\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                    return (0 as i32);
                } // label: fail_settings
                dsi_phy_settings_deinit(dsi_phy);
            } // label: fail_supplies
            dsi_phy_supplies_deinit(dsi_phy);
        } // label: fail_regmap
        dsi_phy_regmap_deinit(dsi_phy);
    } // label: fail
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((dsi_phy) as *const core::ffi::c_void));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((item) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 496
unsafe extern "C" fn dsi_phy_driver_remove(mut pdev: *mut platform_device) {
    let mut rc: i32 = (0 as i32);
    let mut phy: *mut msm_dsi_phy = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_dsi_phy);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (((!(!(pdev).is_null()))) || ((!(!(phy).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid device\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return;
    }
    mutex_lock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (dsi_phy_list))) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (dsi_phy_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut n: *mut dsi_phy_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_list_item);
            n = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_phy_list_item) };
            if (((*(n)).phy) == (phy)) {
                list_del((((&raw mut (*(n)).list)) as *mut list_head));
                devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((n) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    rc = dsi_phy_settings_deinit(phy);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to deinitialize phy settings, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
    }
    rc = dsi_phy_supplies_deinit(phy);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to deinitialize voltage supplies, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
    }
    rc = dsi_phy_regmap_deinit(phy);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to deinitialize regmap, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((phy) as *const core::ffi::c_void));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 552
unsafe extern "C" fn dsi_phy_enable_hw(mut phy: *mut msm_dsi_phy) {
    if ((((*(phy)).hw).ops).regulator_enable).is_some() {
        (((((*(phy)).hw).ops).regulator_enable).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut ((*(phy)).cfg).regulators)) as *mut dsi_phy_per_lane_cfgs));
    }
    if ((((*(phy)).hw).ops).enable).is_some() {
        (((((*(phy)).hw).ops).enable).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg));
    }
}

// source line 561
unsafe extern "C" fn dsi_phy_disable_hw(mut phy: *mut msm_dsi_phy) {
    if ((((*(phy)).hw).ops).disable).is_some() {
        (((((*(phy)).hw).ops).disable).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg));
    }
    if ((((*(phy)).hw).ops).regulator_disable).is_some() {
        (((((*(phy)).hw).ops).regulator_disable).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
    }
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_check_resource(mut of_node: *mut device_node) -> bool {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    mutex_lock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (dsi_phy_list))) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (dsi_phy_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut n: *mut dsi_phy_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_list_item);
            n = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_phy_list_item) };
            if (((!(!((*(n)).phy).is_null()))) || ((!(!((*((*(n)).phy)).pdev).is_null())))) {
                break '__kf_loop_1;
            }
            if ((((*((*((*(n)).phy)).pdev)).dev).of_node) == (of_node)) {
                phy = (*(n)).phy;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    return ((if !(phy).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_get(mut of_node: *mut device_node) -> *mut msm_dsi_phy {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    mutex_lock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (dsi_phy_list))) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (dsi_phy_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut n: *mut dsi_phy_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_list_item);
            n = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_phy_list_item) };
            if ((((*((*((*(n)).phy)).pdev)).dev).of_node) == (of_node)) {
                phy = (*(n)).phy;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_phy_list_lock))) as *mut mutex));
    if (!(!(phy).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Device with of node not found rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ((517 as i32)).wrapping_neg());
        phy = ((__kforge_err_ptr((((((517 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_dsi_phy);
        return phy;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if ((((((((*(phy)).dsi_phy_shared) as i32)) != 0) && ((((*(phy)).refcount) == ((((2 as i32)) as u32)))))) || ((((!((*(phy)).dsi_phy_shared))) && ((((*(phy)).refcount) == ((((1 as i32)) as u32))))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Device under use\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        phy = ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_dsi_phy);
    } else {
        { let __lp = ((&raw mut (*(phy)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(phy)).sync_en_refcount = (0 as u32);
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return phy;
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_put(mut dsi_phy: *mut msm_dsi_phy) {
    mutex_lock((((&raw mut (*(dsi_phy)).phy_lock)) as *mut mutex));
    if (((*(dsi_phy)).refcount) == ((0 as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Unbalanced %s call\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }), ((b"dsi_phy_put\0".as_ptr()) as *const u8));
    } else {
        { let __lp = ((&raw mut (*(dsi_phy)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    mutex_unlock((((&raw mut (*(dsi_phy)).phy_lock)) as *mut mutex));
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_drv_init(mut dsi_phy: *mut msm_dsi_phy) -> i32 {
    let mut dbg_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    snprintf((((&raw mut (dbg_name))) as *mut u8), (((32 as i32)) as u64), ((b"dsi%d_phy\0".as_ptr()) as *const u8), (*(dsi_phy)).index);
    sde_dbg_reg_register_base((((((&raw mut (dbg_name))) as *mut u8)) as *const u8), ((*(dsi_phy)).hw).base, msm_iomap_size((*(dsi_phy)).pdev, ((b"dsi_phy\0".as_ptr()) as *const u8)), msm_get_phys_addr((*(dsi_phy)).pdev, ((b"dsi_phy\0".as_ptr()) as *const u8)), (32 as u64));
    return (0 as i32);
}

// source line 698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_drv_deinit(mut dsi_phy: *mut msm_dsi_phy) -> i32 {
    return (0 as i32);
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_clk_cb_register(mut dsi_phy: *mut msm_dsi_phy, mut clk_cb: *mut clk_ctrl_cb) -> i32 {
    if (((!(!(dsi_phy).is_null()))) || ((!(!(clk_cb).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(dsi_phy)).clk_cb).r#priv = (*(clk_cb)).r#priv;
    ((*(dsi_phy)).clk_cb).dsi_clk_cb = (*(clk_cb)).dsi_clk_cb;
    return (0 as i32);
}

// source line 726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_validate_mode(mut dsi_phy: *mut msm_dsi_phy, mut mode: *mut dsi_mode_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(dsi_phy).is_null()))) || ((!(!(mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: Skipping validation\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
    return rc;
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_set_power_state(mut dsi_phy: *mut msm_dsi_phy, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_phy).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_phy)).phy_lock)) as *mut mutex));
        if ((((enable) as i32)) == ((((*(dsi_phy)).power_state) as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: No state change\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
            break '__lbl_error;
        }
        if enable {
            rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_phy)).pwr_info).digital)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to enable digital regulator\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                break '__lbl_error;
            }
            if (((((*(dsi_phy)).dsi_phy_state) == ((0 as u32)))) && (((((*(dsi_phy)).regulator_required) as i32)) != 0)) {
                rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_phy)).pwr_info).phy_pwr)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to enable phy power\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                    dsi_pwr_enable_regulator((((&raw mut ((*(dsi_phy)).pwr_info).digital)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
                    break '__lbl_error;
                }
            }
        } else {
            if (((((*(dsi_phy)).dsi_phy_state) == ((0 as u32)))) && (((((*(dsi_phy)).regulator_required) as i32)) != 0)) {
                rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_phy)).pwr_info).phy_pwr)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to enable digital regulator\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                    break '__lbl_error;
                }
            }
            rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_phy)).pwr_info).digital)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to enable phy power\n\0".as_ptr()) as *const u8), (if !(dsi_phy).is_null() { (*(dsi_phy)).index } else { ((1 as i32)).wrapping_neg() }));
                break '__lbl_error;
            }
        }
        (*(dsi_phy)).power_state = enable;
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_phy)).phy_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 813
#[inline(always)]
unsafe extern "C" fn dsi_phy_get_data_lanes_count(mut phy: *mut msm_dsi_phy) -> i32 {
    let mut num_of_lanes: i32 = (0 as i32);
    let mut dlanes: u32 = ((*(phy)).cfg).data_lanes;
    if (((*(phy)).cfg).split_link).enabled {
        return (((((*(phy)).cfg).split_link).lanes_per_sublink) as i32);
    }
    if (((dlanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    if (((dlanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    if (((dlanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    if (((dlanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
    }
    return num_of_lanes;
}

// source line 850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_configure(mut phy: *mut msm_dsi_phy, mut commit: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    (*((*(phy)).pll)).r#type = ((*(phy)).cfg).phy_type;
    (*((*(phy)).pll)).bpp = dsi_pixel_format_to_bpp((*(phy)).dst_format);
    (*((*(phy)).pll)).lanes = dsi_phy_get_data_lanes_count(phy);
    if ((((*(phy)).hw).ops).configure).is_some() {
        rc = (((((*(phy)).hw).ops).configure).unwrap_unchecked())((((*(phy)).pll) as *mut core::ffi::c_void), commit);
    }
    return rc;
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_pll_toggle(mut phy: *mut msm_dsi_phy, mut prepare: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((*(phy)).hw).ops).pll_toggle).is_some() {
        rc = (((((*(phy)).hw).ops).pll_toggle).unwrap_unchecked())((((*(phy)).pll) as *mut core::ffi::c_void), prepare);
    }
    return rc;
}

// source line 881
unsafe extern "C" fn dsi_phy_enable_ulps(mut phy: *mut msm_dsi_phy, mut config: *mut dsi_host_config, mut clamp_enabled: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut lanes: u32 = (0 as u32);
    let mut ulps_lanes: u32 = 0 as u32;
    lanes = ((*(config)).common_config).data_lanes;
    if (!(dsi_is_type_cphy((((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg)))) {
        { let __old = lanes; let __nv = (__old | ((((16 as i32)) as u32))); lanes = __nv; __nv };
    }
    if (!(clamp_enabled)) {
        rc = ((((((*(phy)).hw).ops).ulps_ops).wait_for_lane_idle).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), lanes);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: lanes not entering idle, skip ULPS\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
            return rc;
        }
    }
    ((((((*(phy)).hw).ops).ulps_ops).ulps_request).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg), lanes);
    ulps_lanes = ((((((*(phy)).hw).ops).ulps_ops).get_lanes_in_ulps).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
    if (!(((((((*(phy)).hw).ops).ulps_ops).is_lanes_in_ulps).unwrap_unchecked())(lanes, ulps_lanes))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Failed to enter ULPS, request=0x%x, actual=0x%x\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), lanes, ulps_lanes);
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 919
unsafe extern "C" fn dsi_phy_disable_ulps(mut phy: *mut msm_dsi_phy, mut config: *mut dsi_host_config) -> i32 {
    let mut ulps_lanes: u32 = 0 as u32;
    let mut lanes: u32 = (0 as u32);
    lanes = ((*(config)).common_config).data_lanes;
    if (!(dsi_is_type_cphy((((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg)))) {
        { let __old = lanes; let __nv = (__old | ((((16 as i32)) as u32))); lanes = __nv; __nv };
    }
    ulps_lanes = ((((((*(phy)).hw).ops).ulps_ops).get_lanes_in_ulps).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
    if (!(((((((*(phy)).hw).ops).ulps_ops).is_lanes_in_ulps).unwrap_unchecked())(lanes, ulps_lanes))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Mismatch in ULPS: lanes:%d, ulps_lanes:%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), lanes, ulps_lanes);
        return ((5 as i32)).wrapping_neg();
    }
    ((((((*(phy)).hw).ops).ulps_ops).ulps_exit).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg), lanes);
    ulps_lanes = ((((((*(phy)).hw).ops).ulps_ops).get_lanes_in_ulps).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
    if ((((((*(phy)).hw).ops).ulps_ops).is_lanes_in_ulps).unwrap_unchecked())(lanes, ulps_lanes) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Lanes (0x%x) stuck in ULPS\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ulps_lanes);
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_toggle_resync_fifo(mut phy: *mut msm_dsi_phy) {
    if (!(!(phy).is_null())) {
        return;
    }
    if (!(((((*(phy)).hw).ops).toggle_resync_fifo).is_some())) {
        return;
    }
    (((((*(phy)).hw).ops).toggle_resync_fifo).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_reset_clk_en_sel(mut phy: *mut msm_dsi_phy) {
    if (!(!(phy).is_null())) {
        return;
    }
    if (!(((((*(phy)).hw).ops).reset_clk_en_sel).is_some())) {
        return;
    }
    (((((*(phy)).hw).ops).reset_clk_en_sel).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
}

// source line 971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_set_ulps(mut phy: *mut msm_dsi_phy, mut config: *mut dsi_host_config, mut enable: bool, mut clamp_enabled: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(phy).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
            return (2 as i32);
        }
        if (((((((((!((((((*(phy)).hw).ops).ulps_ops).ulps_request).is_some()))) || ((!((((((*(phy)).hw).ops).ulps_ops).ulps_exit).is_some()))))) || ((!((((((*(phy)).hw).ops).ulps_ops).get_lanes_in_ulps).is_some()))))) || ((!((((((*(phy)).hw).ops).ulps_ops).is_lanes_in_ulps).is_some()))))) || ((!((((((*(phy)).hw).ops).ulps_ops).wait_for_lane_idle).is_some())))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: DSI PHY ULPS ops not present\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
            return (1 as i32);
        }
        mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
        if enable {
            rc = dsi_phy_enable_ulps(phy, config, clamp_enabled);
        } else {
            rc = dsi_phy_disable_ulps(phy, config);
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Ulps state change(%d) failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ((enable) as i32), rc);
            rc = (2 as i32);
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: ULPS state = %d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ((enable) as i32));
    } // label: error
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_enable(mut phy: *mut msm_dsi_phy, mut config: *mut dsi_host_config, mut pll_source: u32, mut skip_validation: bool, mut skip_op: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(phy).is_null()))) || ((!(!(config).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
        if (!(skip_validation)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: TODO: perform validation\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        }
        memcpy((((((&raw mut (*(phy)).mode)) as *mut dsi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).video_timing)) as *mut dsi_mode_info)) as *const core::ffi::c_void), (152u64));
        memcpy((((((&raw mut ((*(phy)).cfg).lane_map)) as *mut dsi_lane_map)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).lane_map)) as *mut dsi_lane_map)) as *const core::ffi::c_void), (8u64));
        (*(phy)).dst_format = ((*(config)).common_config).dst_format;
        ((*(phy)).cfg).data_lanes = ((*(config)).common_config).data_lanes;
        ((*(phy)).cfg).pll_source = pll_source;
        ((*(phy)).cfg).bit_clk_rate_hz = (*(config)).bit_clk_rate_hz;
        ((*(phy)).cfg).clk_strength = ((((*(config)).common_config).clk_strength) as u64);
        ((*(phy)).cfg).deemph_eq_strength = ((((*(config)).common_config).deemph_eq_strength) as u64);
        if (!(((*(phy)).cfg).is_phy_timing_present)) {
            rc = (((((*(phy)).hw).ops).calculate_timing_params).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).mode)) as *mut dsi_mode_info), (((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg), (((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs), ((0 as i32)) != 0);
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to set timing, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
            break '__lbl_error;
        }
        if (!(skip_op)) {
            dsi_phy_enable_hw(phy);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: cont splash not enabled, phy enable required\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        }
        (*(phy)).dsi_phy_state = (((1 as i32)) as u32);
    } // label: error
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_update_phy_timings(mut phy: *mut msm_dsi_phy, mut config: *mut dsi_host_config, mut use_mode_bit_clk: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(phy).is_null()))) || ((!(!(config).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: invalid argument\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(phy)).mode)) as *mut dsi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).video_timing)) as *mut dsi_mode_info)) as *const core::ffi::c_void), (152u64));
    rc = (((((*(phy)).hw).ops).calculate_timing_params).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).mode)) as *mut dsi_mode_info), (((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg), (((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs), use_mode_bit_clk);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to calculate phy timings %d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
    } else {
        ((*(phy)).cfg).is_phy_timing_present = ((1 as i32)) != 0;
    }
    return rc;
}

// source line 1101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_lane_reset(mut phy: *mut msm_dsi_phy) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(phy).is_null())) {
        return ret;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if ((((*(phy)).hw).ops).phy_lane_reset).is_some() {
        ret = (((((*(phy)).hw).ops).phy_lane_reset).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw));
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return ret;
}

// source line 1124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_disable(mut phy: *mut msm_dsi_phy, mut skip_op: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(phy).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if (!(skip_op)) {
        dsi_phy_disable_hw(phy);
    }
    (*(phy)).dsi_phy_state = (0 as u32);
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return rc;
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_set_clamp_state(mut phy: *mut msm_dsi_phy, mut enable: bool) -> i32 {
    if (!(!(phy).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: enable=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ((enable) as i32));
    if ((((*(phy)).hw).ops).clamp_ctrl).is_some() {
        (((((*(phy)).hw).ops).clamp_ctrl).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), enable);
    }
    return (0 as i32);
}

// source line 1170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_idle_ctrl(mut phy: *mut msm_dsi_phy, mut enable: bool) -> i32 {
    if (!(!(phy).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: enable=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), ((enable) as i32));
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if enable {
        if ((((*(phy)).hw).ops).phy_idle_on).is_some() {
            (((((*(phy)).hw).ops).phy_idle_on).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg));
        }
        if ((((*(phy)).hw).ops).regulator_enable).is_some() {
            (((((*(phy)).hw).ops).regulator_enable).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut ((*(phy)).cfg).regulators)) as *mut dsi_phy_per_lane_cfgs));
        }
        if ((((*(phy)).hw).ops).enable).is_some() {
            (((((*(phy)).hw).ops).enable).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg));
        }
        (*(phy)).dsi_phy_state = (((1 as i32)) as u32);
    } else {
        (*(phy)).dsi_phy_state = (0 as u32);
        if ((((*(phy)).hw).ops).phy_idle_off).is_some() {
            (((((*(phy)).hw).ops).phy_idle_off).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg));
        }
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_set_clk_freq(mut phy: *mut msm_dsi_phy, mut clk_freq: *mut link_clk_freq) -> i32 {
    if (((!(!(phy).is_null()))) || ((!(!(clk_freq).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    (*(phy)).regulator_required = (((*(clk_freq)).byte_clk_rate) > ({ let __a: u32 = (*(phy)).regulator_min_datarate_bps; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    (*(phy)).regulator_required = ((1 as i32)) != 0;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: lane_datarate=%u min_datarate=%u required=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), (((*(clk_freq)).byte_clk_rate).wrapping_mul((((8 as i32)) as u32))), (*(phy)).regulator_min_datarate_bps, (((*(phy)).regulator_required) as i32));
    return (0 as i32);
}

// source line 1250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_set_timing_params(mut phy: *mut msm_dsi_phy, mut timing: *mut u32, mut size: u32, mut commit: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(phy).is_null()))) || ((!(!(timing).is_null()))))) || ((!((size) != 0)))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Invalid params\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if ((((*(phy)).hw).ops).phy_timing_val).is_some() {
        rc = (((((*(phy)).hw).ops).phy_timing_val).unwrap_unchecked())((((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs), timing, size);
    }
    if (!((rc) != 0)) {
        ((*(phy)).cfg).is_phy_timing_present = ((1 as i32)) != 0;
    }
    if ((((((*(phy)).hw).ops).commit_phy_timing).is_some()) && ((((commit) as i32)) != 0)) {
        (((((*(phy)).hw).ops).commit_phy_timing).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs));
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    return rc;
}

// source line 1282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_conv_phy_to_logical_lane(mut lane_map: *mut dsi_lane_map, mut phy_lane: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((phy_lane) > ((((8 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset((i) as isize))) as u32)) == (phy_lane)) {
                break '__kf_loop_1;
            }
        }
    }
    return i;
}

// source line 1304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_conv_logical_to_phy_lane(mut lane_map: *mut dsi_lane_map, mut lane: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((lane) > ((((4 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((1 as u64)) << ((i) as u32))) == ((((*((((&raw mut (*(lane_map)).lane_map_v2)) as *mut u8)).wrapping_offset((lane) as isize))) as u64))) {
                break '__kf_loop_1;
            }
        }
    }
    return i;
}

// source line 1325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_config_dynamic_refresh(mut phy: *mut msm_dsi_phy, mut delay: *mut dsi_dyn_clk_delay, mut is_master: bool) {
    let mut cfg: *mut dsi_phy_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_cfg);
    if (!(!(phy).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    cfg = (((&raw mut (*(phy)).cfg)) as *mut dsi_phy_cfg);
    if (((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_config).is_some() {
        ((((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_config).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), cfg, is_master);
    }
    if (((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_pipe_delay).is_some() {
        ((((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_pipe_delay).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), delay);
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
}

// source line 1353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_dynamic_refresh_trigger_sel(mut phy: *mut msm_dsi_phy, mut is_master: bool) {
    if (!(!(phy).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if (((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_trigger_sel).is_some() {
        ((((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_trigger_sel).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), is_master);
    }
    (*(phy)).dfps_trigger_mdpintf_flush = ((1 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_phy_dynamic_refresh_trigger_sel\0".as_ptr()) as *const u8), (1368 as i32), ((-1i128) as i32), ((is_master) as i32), (*(phy)).index, (3235823343 as u32));
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
}

// source line 1378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_dynamic_refresh_trigger(mut phy: *mut msm_dsi_phy, mut is_master: bool, mut prog_dr: bool) {
    let mut off: u32 = 0 as u32;
    if (!(!(phy).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if is_master {
        off = (((26 as u64)) as u32);
        if prog_dr {
            { let __old = off; let __nv = (__old | ((((32 as u64)) as u32))); off = __nv; __nv };
        }
    } else {
        off = (((20 as u64)) as u32);
    }
    if (((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_helper).is_some() {
        ((((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_helper).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), off);
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
}

// source line 1413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_dyn_refresh_cache_phy_timings(mut phy: *mut msm_dsi_phy, mut dst: *mut u32, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(phy).is_null()))) || ((!(!(dst).is_null()))))) || ((!((size) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(phy)).hw).ops).dyn_refresh_ops).cache_phy_timings).is_some() {
        rc = ((((((*(phy)).hw).ops).dyn_refresh_ops).cache_phy_timings).unwrap_unchecked())((((&raw mut ((*(phy)).cfg).timing)) as *mut dsi_phy_per_lane_cfgs), dst, size);
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: failed to cache phy timings %d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() }), rc);
    }
    return rc;
}

// source line 1435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_dynamic_refresh_clear(mut phy: *mut msm_dsi_phy) {
    if (!(!(phy).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if (((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_helper).is_some() {
        ((((((*(phy)).hw).ops).dyn_refresh_ops).dyn_refresh_helper).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), (0 as u32));
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
}

// source line 1453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_set_continuous_clk(mut phy: *mut msm_dsi_phy, mut enable: bool) {
    if (!(!(phy).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
    if ((((*(phy)).hw).ops).set_continuous_clk).is_some() {
        (((((*(phy)).hw).ops).set_continuous_clk).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), enable);
    } else {
        { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: DSI_%d: set_continuous_clk ops not present\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((1 as i32)).wrapping_neg() })) };
    }
    mutex_unlock((((&raw mut (*(phy)).phy_lock)) as *mut mutex));
}

// source line 1473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_pll_parse_dfps_data(mut phy: *mut msm_dsi_phy) {
    dsi_pll_parse_dfps_data((*(phy)).pdev, (*(phy)).pll);
}

// source line 1478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_drv_register() {
    __platform_driver_register((((&raw mut (dsi_phy_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 1483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_drv_unregister() {
    platform_driver_unregister((((&raw mut (dsi_phy_platform_driver))) as *mut platform_driver));
}

