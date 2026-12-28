// ===========================================================================
// LAYER 1: Module Core Logic — msm_cooling_device
// Source: qcom/opensource/display-drivers/msm/msm_cooling_device.c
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
    pub static mut sde_cdev_ops: thermal_cooling_device_ops = unsafe { { let mut __init: thermal_cooling_device_ops = core::mem::zeroed();
__init.get_max_state = Some(sde_cdev_get_max_brightness);
__init.get_cur_state = Some(sde_cdev_get_cur_brightness);
__init.set_cur_state = Some(sde_cdev_set_cur_brightness);
__init } };
}
use __globals::sde_cdev_ops;

// source line 11
unsafe extern "C" fn sde_cdev_get_max_brightness(mut cdev: *mut thermal_cooling_device, mut state: *mut u64) -> i32 {
    let mut disp_cdev: *mut sde_cdev = (((*(cdev)).devdata) as *mut sde_cdev);
    (*(state)) = (({ let __a: u32 = ((((*((*(disp_cdev)).bd)).props).max_brightness) as u32); let __b: u32 = (*(disp_cdev)).cdev_sf; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    return (0 as i32);
}

// source line 21
unsafe extern "C" fn sde_cdev_get_cur_brightness(mut cdev: *mut thermal_cooling_device, mut state: *mut u64) -> i32 {
    let mut disp_cdev: *mut sde_cdev = (((*(cdev)).devdata) as *mut sde_cdev);
    (*(state)) = { let __a: u64 = ((((((*((*(disp_cdev)).bd)).props).max_brightness) as u64)).wrapping_sub((*(disp_cdev)).thermal_state)); let __b: u64 = (((*(disp_cdev)).cdev_sf) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return (0 as i32);
}

// source line 32
unsafe extern "C" fn sde_cdev_set_cur_brightness(mut cdev: *mut thermal_cooling_device, mut state: u64) -> i32 {
    let mut disp_cdev: *mut sde_cdev = (((*(cdev)).devdata) as *mut sde_cdev);
    let mut brightness_lvl: u64 = (0 as u64);
    if ((state) > ((({ let __a: u32 = ((((*((*(disp_cdev)).bd)).props).max_brightness) as u32); let __b: u32 = (*(disp_cdev)).cdev_sf; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    brightness_lvl = ((((((*((*(disp_cdev)).bd)).props).max_brightness) as u64)).wrapping_sub(((state).wrapping_mul((((*(disp_cdev)).cdev_sf) as u64)))));
    if ((brightness_lvl) == ((*(disp_cdev)).thermal_state)) {
        return (0 as i32);
    }
    (*(disp_cdev)).thermal_state = brightness_lvl;
    blocking_notifier_call_chain((((&raw mut (*(disp_cdev)).notifier_head)) as *mut blocking_notifier_head), brightness_lvl, (((*(disp_cdev)).bd) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn backlight_cdev_register(mut dev: *mut device, mut bd: *mut backlight_device, mut n: *mut notifier_block) -> *mut sde_cdev {
    let mut disp_cdev: *mut sde_cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cdev);
    if (((((!(!(dev).is_null()))) || ((!(!(bd).is_null()))))) || ((!(!(n).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_cdev);
    }
    if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((b"#cooling-cells\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())) {
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_cdev);
    }
    disp_cdev = ((devm_kzalloc(dev, (72u64), (3264 as u32))) as *mut sde_cdev);
    if (!(!(disp_cdev).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_cdev);
    }
    (*(disp_cdev)).thermal_state = (0 as u64);
    (*(disp_cdev)).bd = bd;
    if ((((*(bd)).props).max_brightness) > ((255 as i32))) {
        (*(disp_cdev)).cdev_sf = (({ let __a: i32 = ((*(bd)).props).max_brightness; let __b: i32 = (255 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    } else {
        (*(disp_cdev)).cdev_sf = (((1 as i32)) as u32);
    }
    (*(disp_cdev)).cdev = thermal_of_cooling_device_register((*(dev)).of_node, (0 as u32), ((((dev_name((((((&raw mut (*(bd)).dev)) as *mut device)) as *const device))) as *mut u8)) as *const u8), ((disp_cdev) as *mut core::ffi::c_void), (((((&raw mut (sde_cdev_ops))) as *mut thermal_cooling_device_ops)) as *const thermal_cooling_device_ops));
    if IS_ERR_OR_NULL((((*(disp_cdev)).cdev) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013cooling device register failed\n\0".as_ptr()) as *const u8)) };
        return (((((*(disp_cdev)).cdev) as *mut core::ffi::c_void)) as *mut sde_cdev);
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __init_rwsem((((&raw mut (*((((&raw mut (*(disp_cdev)).notifier_head)) as *mut blocking_notifier_head))).rwsem)) as *mut rw_semaphore), ((b"&(&disp_cdev->notifier_head)->rwsem\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*((((&raw mut (*(disp_cdev)).notifier_head)) as *mut blocking_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    }
    blocking_notifier_chain_register((((&raw mut (*(disp_cdev)).notifier_head)) as *mut blocking_notifier_head), n);
    return disp_cdev;
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn backlight_cdev_unregister(mut cdev: *mut sde_cdev) {
    if (!(!(cdev).is_null())) {
        return;
    }
    thermal_cooling_device_unregister((*(cdev)).cdev);
}

