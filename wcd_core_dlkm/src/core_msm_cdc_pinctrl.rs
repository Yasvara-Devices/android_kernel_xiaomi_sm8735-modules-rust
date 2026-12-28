// ===========================================================================
// LAYER 1: Module Core Logic — msm_cdc_pinctrl
// Source: qcom/opensource/audio-kernel/asoc/codecs/msm-cdc-pinctrl.c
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
    pub static msm_cdc_pinctrl_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 100u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 112u8;
__init[0].compatible[14] = 105u8;
__init[0].compatible[15] = 110u8;
__init[0].compatible[16] = 99u8;
__init[0].compatible[17] = 116u8;
__init[0].compatible[18] = 114u8;
__init[0].compatible[19] = 108u8;
__init } };
    pub static mut msm_cdc_pinctrl_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"msm-cdc-pinctrl\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_cdc_pinctrl_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(msm_cdc_pinctrl_probe);
__init.remove = Some(msm_cdc_pinctrl_remove);
__init } };
}
use __globals::msm_cdc_pinctrl_match;
use __globals::msm_cdc_pinctrl_driver;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_get_gpio_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_get_gpio_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_pinctrl_select_sleep_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_pinctrl_select_sleep_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_pinctrl_select_alt_active_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_pinctrl_select_alt_active_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_pinctrl_select_active_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_pinctrl_select_active_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_pinctrl_get_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_pinctrl_get_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cdc_pinctrl_set_wakeup_capable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cdc_pinctrl_set_wakeup_capable ; .previous");

// source line 39
unsafe extern "C" fn msm_cdc_pinctrl_get_gpiodata(mut np: *mut device_node) -> *mut msm_cdc_pinctrl_info {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut gpio_data: *mut msm_cdc_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cdc_pinctrl_info);
    if (!(!(np).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_pinctrl_get_gpiodata\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: device node is null\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_get_gpiodata\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cdc_pinctrl_info);
    }
    pdev = of_find_device_by_node(np);
    if (!(!(pdev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_pinctrl_get_gpiodata\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: platform device not found!\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_get_gpiodata\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cdc_pinctrl_info);
    }
    gpio_data = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut msm_cdc_pinctrl_info);
    if (!(!(gpio_data).is_null())) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_pinctrl_get_gpiodata\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: cannot find cdc gpio info\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_get_gpiodata\0".as_ptr()) as *const u8));
 };
        }
    }
    return gpio_data;
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_get_gpio_state(mut np: *mut device_node) -> i32 {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cdc_pinctrl_info);
    let mut value: i32 = ((22 as i32)).wrapping_neg();
    gpio_data = msm_cdc_pinctrl_get_gpiodata(np);
    if (!(!(gpio_data).is_null())) {
        return value;
    }
    if gpio_is_valid((*(gpio_data)).gpio) {
        value = gpio_get_value_cansleep((((*(gpio_data)).gpio) as u32));
    }
    return value;
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_select_sleep_state(mut np: *mut device_node) -> i32 {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = msm_cdc_pinctrl_get_gpiodata(np);
    if (!(!(gpio_data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(gpio_data)).pinctrl_sleep).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_pinctrl_select_sleep_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: pinctrl sleep state is null\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_select_sleep_state\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(gpio_data)).state = ((0 as i32)) != 0;
    return pinctrl_select_state((*(gpio_data)).pinctrl, (*(gpio_data)).pinctrl_sleep);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_select_alt_active_state(mut np: *mut device_node) -> i32 {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = msm_cdc_pinctrl_get_gpiodata(np);
    if (!(!(gpio_data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(gpio_data)).pinctrl_alt_active).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_pinctrl_select_alt_active_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: pinctrl alt_active state is null\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_select_alt_active_state\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(gpio_data)).state = ((1 as i32)) != 0;
    return pinctrl_select_state((*(gpio_data)).pinctrl, (*(gpio_data)).pinctrl_alt_active);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_select_active_state(mut np: *mut device_node) -> i32 {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = msm_cdc_pinctrl_get_gpiodata(np);
    if (!(!(gpio_data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(gpio_data)).pinctrl_active).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cdc_pinctrl_select_active_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: pinctrl active state is null\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_select_active_state\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(gpio_data)).state = ((1 as i32)) != 0;
    return pinctrl_select_state((*(gpio_data)).pinctrl, (*(gpio_data)).pinctrl_active);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_get_state(mut np: *mut device_node) -> i32 {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = msm_cdc_pinctrl_get_gpiodata(np);
    if (!(!(gpio_data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(gpio_data)).state) as i32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_set_wakeup_capable(mut np: *mut device_node, mut enable: bool) -> i32 {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cdc_pinctrl_info);
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    '__lbl_exit: {
        ret = (0 as i32);
        i = (0 as u32);
        temp = (0 as u32);
        gpio_data = msm_cdc_pinctrl_get_gpiodata(np);
        if (!(!(gpio_data).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (*(gpio_data)).wakeup_capable {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(gpio_data)).count))) { break '__kf_loop_1; }
                    ret = msm_gpio_mpm_wake_set((*((((&raw mut (*(gpio_data)).tlmm_gpio)) as *mut u32)).wrapping_offset((i) as isize)), enable);
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_exit;
                    }
                }
            }
        }
        if (*(gpio_data)).chip_wakeup_reg {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(gpio_data)).wakeup_reg_count))) { break '__kf_loop_2; }
                    temp = ioread32((((*((((&raw mut (*(gpio_data)).chip_wakeup_register)) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
                    if enable {
                        { let __old = temp; let __nv = (__old | ((((((1 as i32)) << (((*((((&raw mut (*(gpio_data)).chip_wakeup_maskbit)) as *mut u32)).wrapping_offset((i) as isize))) as u32))) as u32))); temp = __nv; __nv };
                    } else {
                        { let __old = temp; let __nv = (__old & ((((!((((1 as i32)) << (((*((((&raw mut (*(gpio_data)).chip_wakeup_maskbit)) as *mut u32)).wrapping_offset((i) as isize))) as u32))))) as u32))); temp = __nv; __nv };
                    }
                    iowrite32(temp, (((*((((&raw mut (*(gpio_data)).chip_wakeup_register)) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 222
unsafe extern "C" fn msm_cdc_pinctrl_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut gpio_data: *mut msm_cdc_pinctrl_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cdc_pinctrl_info);
    let mut tlmm_gpio: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut chip_wakeup_reg: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut chip_wakeup_default_val: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut i: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    let mut count: i32 = 0 as i32;
    '__lbl_err_pctrl_get: {
        '__lbl_err_lookup_state: {
            '__lbl_cdc_rst: {
                '__lbl_cdc_tlmm_gpio: {
                    ret = (0 as i32);
                    tlmm_gpio = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
                    chip_wakeup_reg = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
                    chip_wakeup_default_val = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
                    i = (0 as u32);
                    temp = (0 as u32);
                    count = (0 as i32);
                    gpio_data = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (312u64), (3264 as u32))) as *mut msm_cdc_pinctrl_info);
                    if (!(!(gpio_data).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(gpio_data)).pinctrl = devm_pinctrl_get((((&raw mut (*(pdev)).dev)) as *mut device));
                    if IS_ERR_OR_NULL((((*(gpio_data)).pinctrl) as *const core::ffi::c_void)) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot get cdc gpio pinctrl:%ld\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(gpio_data)).pinctrl) as *const core::ffi::c_void)));
 };
                        ret = ((__kforge_ptr_err((((*(gpio_data)).pinctrl) as *const core::ffi::c_void))) as i32);
                        break '__lbl_err_pctrl_get;
                    }
                    (*(gpio_data)).pinctrl_active = pinctrl_lookup_state((*(gpio_data)).pinctrl, ((b"aud_active\0".as_ptr()) as *const u8));
                    if IS_ERR_OR_NULL((((*(gpio_data)).pinctrl_active) as *const core::ffi::c_void)) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot get aud_active pinctrl state:%ld\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(gpio_data)).pinctrl_active) as *const core::ffi::c_void)));
 };
                        ret = ((__kforge_ptr_err((((*(gpio_data)).pinctrl_active) as *const core::ffi::c_void))) as i32);
                        break '__lbl_err_lookup_state;
                    }
                    (*(gpio_data)).pinctrl_sleep = pinctrl_lookup_state((*(gpio_data)).pinctrl, ((b"aud_sleep\0".as_ptr()) as *const u8));
                    if IS_ERR_OR_NULL((((*(gpio_data)).pinctrl_sleep) as *const core::ffi::c_void)) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot get aud_sleep pinctrl state:%ld\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_probe\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(gpio_data)).pinctrl_sleep) as *const core::ffi::c_void)));
 };
                        ret = ((__kforge_ptr_err((((*(gpio_data)).pinctrl_sleep) as *const core::ffi::c_void))) as i32);
                        break '__lbl_err_lookup_state;
                    }
                    (*(gpio_data)).pinctrl_alt_active = pinctrl_lookup_state((*(gpio_data)).pinctrl, ((b"aud_alt_active\0".as_ptr()) as *const u8));
                    if IS_ERR_OR_NULL((((*(gpio_data)).pinctrl_alt_active) as *const core::ffi::c_void)) {
                        {  };
                    }
                    if (!(of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,lpi-gpios\0".as_ptr()) as *const u8)))) {
                        ret = pinctrl_select_state((*(gpio_data)).pinctrl, (*(gpio_data)).pinctrl_sleep);
                        if (ret) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: set cdc gpio sleep state fail: %d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_probe\0".as_ptr()) as *const u8), ret);
 };
                        }
                    }
                    count = of_property_count_u32_elems(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,chip-wakeup-reg\0".as_ptr()) as *const u8));
                    if ((count) <= ((0 as i32))) {
                        break '__lbl_cdc_tlmm_gpio;
                    }
                    if (!((of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,chip-wakeup-reg\0".as_ptr()) as *const u8), (((&raw mut (chip_wakeup_reg))) as *mut u32), ((count) as u64))) != 0)) {
                        if (of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,chip-wakeup-maskbit\0".as_ptr()) as *const u8), (((&raw mut (*(gpio_data)).chip_wakeup_maskbit)) as *mut u32), ((count) as u64))) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"chip-wakeup-maskbit needed if chip-wakeup-reg is defined!\n\0".as_ptr()) as *const u8));
 };
                            break '__lbl_cdc_tlmm_gpio;
                        }
                        (*(gpio_data)).chip_wakeup_reg = ((1 as i32)) != 0;
                        {
                            i = (0 as u32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (((count) as u32)))) { break '__kf_loop_1; }
                                (*((((&raw mut (*(gpio_data)).chip_wakeup_register)) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (((*((((&raw mut (chip_wakeup_reg))) as *mut u32)).wrapping_offset((i) as isize))) as u64), (((4 as i32)) as u64))) as *mut u8);
                            }
                        }
                        if (!((of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,chip-wakeup-default-val\0".as_ptr()) as *const u8), (((&raw mut (chip_wakeup_default_val))) as *mut u32), ((count) as u64))) != 0)) {
                            {
                                i = (0 as u32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (((count) as u32)))) { break '__kf_loop_2; }
                                    temp = ioread32((((*((((&raw mut (*(gpio_data)).chip_wakeup_register)) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
                                    if ((*((((&raw mut (chip_wakeup_default_val))) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                                        { let __old = temp; let __nv = (__old | ((((((1 as i32)) << (((*((((&raw mut (*(gpio_data)).chip_wakeup_maskbit)) as *mut u32)).wrapping_offset((i) as isize))) as u32))) as u32))); temp = __nv; __nv };
                                    } else {
                                        { let __old = temp; let __nv = (__old & ((((!((((1 as i32)) << (((*((((&raw mut (*(gpio_data)).chip_wakeup_maskbit)) as *mut u32)).wrapping_offset((i) as isize))) as u32))))) as u32))); temp = __nv; __nv };
                                    }
                                    iowrite32(temp, (((*((((&raw mut (*(gpio_data)).chip_wakeup_register)) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                                }
                            }
                        }
                        (*(gpio_data)).wakeup_reg_count = ((count) as u32);
                    }
                } // label: cdc_tlmm_gpio
                count = of_property_count_u32_elems(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,tlmm-pins\0".as_ptr()) as *const u8));
                if ((count) <= ((0 as i32))) {
                    break '__lbl_cdc_rst;
                }
                if (!((of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,tlmm-pins\0".as_ptr()) as *const u8), (((&raw mut (tlmm_gpio))) as *mut u32), ((count) as u64))) != 0)) {
                    (*(gpio_data)).wakeup_capable = ((1 as i32)) != 0;
                    {
                        i = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (((count) as u32)))) { break '__kf_loop_3; }
                            (*((((&raw mut (*(gpio_data)).tlmm_gpio)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (tlmm_gpio))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                    (*(gpio_data)).count = ((count) as u32);
                }
            } // label: cdc_rst
            (*(gpio_data)).gpio = of_get_named_gpio(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,cdc-rst-n-gpio\0".as_ptr()) as *const u8), (0 as i32));
            if gpio_is_valid((*(gpio_data)).gpio) {
                ret = gpio_request((((*(gpio_data)).gpio) as u32), ((b"MSM_CDC_RESET\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to request gpio %d\n\0".as_ptr()) as *const u8), ((b"msm_cdc_pinctrl_probe\0".as_ptr()) as *const u8), (*(gpio_data)).gpio);
 };
                    break '__lbl_err_lookup_state;
                }
            }
            dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((gpio_data) as *mut core::ffi::c_void));
            return (0 as i32);
        } // label: err_lookup_state
        devm_pinctrl_put((*(gpio_data)).pinctrl);
    } // label: err_pctrl_get
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((gpio_data) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 350
unsafe extern "C" fn msm_cdc_pinctrl_remove(mut pdev: *mut platform_device) {
    let mut gpio_data: *mut msm_cdc_pinctrl_info = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut msm_cdc_pinctrl_info);
    if !(gpio_data).is_null() {
        if gpio_is_valid((*(gpio_data)).gpio) {
            gpio_free((((*(gpio_data)).gpio) as u32));
        }
        if !((*(gpio_data)).pinctrl).is_null() {
            devm_pinctrl_put((*(gpio_data)).pinctrl);
        }
    }
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((gpio_data) as *const core::ffi::c_void));
}

// source line 385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_drv_init() -> i32 {
    return __platform_driver_register((((&raw mut (msm_cdc_pinctrl_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"wcd_core_dlkm\0".as_ptr()) as *const u8));
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cdc_pinctrl_drv_exit() {
    platform_driver_unregister((((&raw mut (msm_cdc_pinctrl_driver))) as *mut platform_driver));
}

