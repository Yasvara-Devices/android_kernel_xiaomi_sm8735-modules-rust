// ===========================================================================
// LAYER 1: Module Core Logic — wcd939x_regulator
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd939x/wcd939x-regulator.c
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
    pub static wcd_reg_mb_ops: regulator_ops = unsafe { { let mut __init: regulator_ops = core::mem::zeroed();
__init.enable = Some(wcd_reg_enable_mb);
__init.disable = Some(wcd_reg_disable_mb);
__init.is_enabled = Some(wcd_reg_is_enabled_mb);
__init } };
    pub static mut wcd_reg_mb_rdesc: [regulator_desc; 4] = unsafe { { let mut __init: [regulator_desc; 4] = core::mem::zeroed();
__init[0].owner = (((&raw mut (__this_module))) as *mut module);
__init[0].of_match = ((b"qcom,wcd-mb1-reg\0".as_ptr()) as *const u8);
__init[0].name = ((b"wcd-mb1-reg\0".as_ptr()) as *const u8);
__init[0].r#type = (0 as u32);
__init[0].ops = (((&raw const (wcd_reg_mb_ops))) as *const regulator_ops);
__init[1].owner = (((&raw mut (__this_module))) as *mut module);
__init[1].of_match = ((b"qcom,wcd-mb2-reg\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd-mb2-reg\0".as_ptr()) as *const u8);
__init[1].r#type = (0 as u32);
__init[1].ops = (((&raw const (wcd_reg_mb_ops))) as *const regulator_ops);
__init[2].owner = (((&raw mut (__this_module))) as *mut module);
__init[2].of_match = ((b"qcom,wcd-mb3-reg\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd-mb3-reg\0".as_ptr()) as *const u8);
__init[2].r#type = (0 as u32);
__init[2].ops = (((&raw const (wcd_reg_mb_ops))) as *const regulator_ops);
__init[3].owner = (((&raw mut (__this_module))) as *mut module);
__init[3].of_match = ((b"qcom,wcd-mb4-reg\0".as_ptr()) as *const u8);
__init[3].name = ((b"wcd-mb4-reg\0".as_ptr()) as *const u8);
__init[3].r#type = (0 as u32);
__init[3].ops = (((&raw const (wcd_reg_mb_ops))) as *const regulator_ops);
__init } };
}
use __globals::wcd_reg_mb_ops;
use __globals::wcd_reg_mb_rdesc;

// source line 21
#[inline(always)]
unsafe extern "C" fn is_valid_micb(mut micb: i32) -> bool {
    if ((((((((micb) == ((1 as i32)))) || (((micb) == ((2 as i32)))))) || (((micb) == ((3 as i32)))))) || (((micb) == ((4 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 30
unsafe extern "C" fn get_micb_num(mut rdev: *mut regulator_dev) -> i32 {
    let mut r#priv: *mut wcd_reg_priv = ((rdev_get_drvdata(rdev)) as *mut wcd_reg_priv);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((rdev) == ((*((((&raw mut (*(r#priv)).wcd_reg_rdev)) as *mut *mut regulator_dev)).wrapping_offset((i) as isize)))) {
                return ((i).wrapping_add((1 as i32)));
            }
        }
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 42
unsafe extern "C" fn wcd_reg_enable_mb(mut rdev: *mut regulator_dev) -> i32 {
    let mut r#priv: *mut wcd_reg_priv = ((rdev_get_drvdata(rdev)) as *mut wcd_reg_priv);
    let mut micb: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    micb = get_micb_num(rdev);
    if is_valid_micb(micb) {
        ret = wcd939x_micb_external_event((*(r#priv)).dev, micb, ((1 as i32)) != 0);
        if (!((ret) != 0)) {
            (*((((&raw mut (*(r#priv)).mb_enabled_count)) as *mut bool)).wrapping_offset((((micb).wrapping_sub((1 as i32)))) as isize)) = ((1 as i32)) != 0;
        }
        return ret;
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 59
unsafe extern "C" fn wcd_reg_disable_mb(mut rdev: *mut regulator_dev) -> i32 {
    let mut r#priv: *mut wcd_reg_priv = ((rdev_get_drvdata(rdev)) as *mut wcd_reg_priv);
    let mut micb: i32 = (0 as i32);
    micb = get_micb_num(rdev);
    if is_valid_micb(micb) {
        wcd939x_micb_external_event((*(r#priv)).dev, micb, ((0 as i32)) != 0);
        (*((((&raw mut (*(r#priv)).mb_enabled_count)) as *mut bool)).wrapping_offset((((micb).wrapping_sub((1 as i32)))) as isize)) = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 73
unsafe extern "C" fn wcd_reg_is_enabled_mb(mut rdev: *mut regulator_dev) -> i32 {
    let mut r#priv: *mut wcd_reg_priv = ((rdev_get_drvdata(rdev)) as *mut wcd_reg_priv);
    let mut micb: i32 = (0 as i32);
    micb = get_micb_num(rdev);
    if is_valid_micb(micb) {
        return (((*((((&raw mut (*(r#priv)).mb_enabled_count)) as *mut bool)).wrapping_offset((((micb).wrapping_sub((1 as i32)))) as isize))) as i32);
    }
    return (0 as i32);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_init_mb_regulator(mut dev: *mut device) -> i32 {
    let mut cfg: regulator_config = core::mem::zeroed::<regulator_config>();
    let mut wcd_regltr: *mut wcd_reg_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_reg_priv);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    wcd_regltr = ((devm_kzalloc(dev, (48u64), (3264 as u32))) as *mut wcd_reg_priv);
    if (!(!(wcd_regltr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(wcd_regltr)).dev = dev;
    (cfg).dev = dev;
    (cfg).driver_data = ((wcd_regltr) as *mut core::ffi::c_void);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(wcd_regltr)).mb_enabled_count)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
            (*((((&raw mut (*(wcd_regltr)).wcd_reg_rdev)) as *mut *mut regulator_dev)).wrapping_offset((i) as isize)) = devm_regulator_register((*(wcd_regltr)).dev, (((((((((&raw mut (wcd_reg_mb_rdesc))) as *mut regulator_desc)).wrapping_offset((i) as isize))) as *mut regulator_desc)) as *const regulator_desc), (((((&raw mut (cfg))) as *mut regulator_config)) as *const regulator_config));
            if __kforge_is_err((((*((((&raw mut (*(wcd_regltr)).wcd_reg_rdev)) as *mut *mut regulator_dev)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*((((&raw mut (*(wcd_regltr)).wcd_reg_rdev)) as *mut *mut regulator_dev)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                (*((((&raw mut (*(wcd_regltr)).wcd_reg_rdev)) as *mut *mut regulator_dev)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator_dev);
            }
            if (((rc) != 0) && (((rc) != (((517 as i32)).wrapping_neg())))) {
                { {
}
_dev_err(((dev) as *const device), ((b"register wcd-reg-mb%d regulator failed, rc=%d\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), rc);
 };
            }
        }
    }
    return rc;
}

