// ===========================================================================
// LAYER 1: Module Core Logic — pinctrl_lpi
// Source: qcom/opensource/audio-kernel/soc/pinctrl-lpi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut lpi_dev_up: bool = false;
    pub static mut lpi_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    pub static mut initial_boot: bool = ((0 as i32)) != 0;
    pub static mut lpi_gpio_groups: [*const u8; 32] = unsafe { { let mut __init: [*const u8; 32] = core::mem::zeroed();
__init[0] = ((b"gpio0\0".as_ptr()) as *const u8);
__init[1] = ((b"gpio1\0".as_ptr()) as *const u8);
__init[2] = ((b"gpio2\0".as_ptr()) as *const u8);
__init[3] = ((b"gpio3\0".as_ptr()) as *const u8);
__init[4] = ((b"gpio4\0".as_ptr()) as *const u8);
__init[5] = ((b"gpio5\0".as_ptr()) as *const u8);
__init[6] = ((b"gpio6\0".as_ptr()) as *const u8);
__init[7] = ((b"gpio7\0".as_ptr()) as *const u8);
__init[8] = ((b"gpio8\0".as_ptr()) as *const u8);
__init[9] = ((b"gpio9\0".as_ptr()) as *const u8);
__init[10] = ((b"gpio10\0".as_ptr()) as *const u8);
__init[11] = ((b"gpio11\0".as_ptr()) as *const u8);
__init[12] = ((b"gpio12\0".as_ptr()) as *const u8);
__init[13] = ((b"gpio13\0".as_ptr()) as *const u8);
__init[14] = ((b"gpio14\0".as_ptr()) as *const u8);
__init[15] = ((b"gpio15\0".as_ptr()) as *const u8);
__init[16] = ((b"gpio16\0".as_ptr()) as *const u8);
__init[17] = ((b"gpio17\0".as_ptr()) as *const u8);
__init[18] = ((b"gpio18\0".as_ptr()) as *const u8);
__init[19] = ((b"gpio19\0".as_ptr()) as *const u8);
__init[20] = ((b"gpio20\0".as_ptr()) as *const u8);
__init[21] = ((b"gpio21\0".as_ptr()) as *const u8);
__init[22] = ((b"gpio22\0".as_ptr()) as *const u8);
__init[23] = ((b"gpio23\0".as_ptr()) as *const u8);
__init[24] = ((b"gpio24\0".as_ptr()) as *const u8);
__init[25] = ((b"gpio25\0".as_ptr()) as *const u8);
__init[26] = ((b"gpio26\0".as_ptr()) as *const u8);
__init[27] = ((b"gpio27\0".as_ptr()) as *const u8);
__init[28] = ((b"gpio28\0".as_ptr()) as *const u8);
__init[29] = ((b"gpio29\0".as_ptr()) as *const u8);
__init[30] = ((b"gpio30\0".as_ptr()) as *const u8);
__init[31] = ((b"gpio31\0".as_ptr()) as *const u8);
__init } };
    pub static mut lpi_offset: [u32; 100] = [0 as u32; 100];
    pub static mut lpi_slew_offset: [u32; 100] = [0 as u32; 100];
    pub static mut lpi_slew_base: [u32; 100] = [0 as u32; 100];
    pub static mut lpi_gpio_functions: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"gpio\0".as_ptr()) as *const u8);
__init[1] = ((b"func1\0".as_ptr()) as *const u8);
__init[2] = ((b"func2\0".as_ptr()) as *const u8);
__init[3] = ((b"func3\0".as_ptr()) as *const u8);
__init[4] = ((b"func4\0".as_ptr()) as *const u8);
__init[5] = ((b"func5\0".as_ptr()) as *const u8);
__init } };
    pub static lpi_gpio_pinctrl_ops: pinctrl_ops = unsafe { { let mut __init: pinctrl_ops = core::mem::zeroed();
__init.get_groups_count = Some(lpi_gpio_get_groups_count);
__init.get_group_name = Some(lpi_gpio_get_group_name);
__init.get_group_pins = Some(lpi_gpio_get_group_pins);
__init.dt_node_to_map = Some(pinconf_generic_dt_node_to_map_group);
__init.dt_free_map = Some(pinctrl_utils_free_map);
__init } };
    pub static lpi_gpio_pinmux_ops: pinmux_ops = unsafe { { let mut __init: pinmux_ops = core::mem::zeroed();
__init.get_functions_count = Some(lpi_gpio_get_functions_count);
__init.get_function_name = Some(lpi_gpio_get_function_name);
__init.get_function_groups = Some(lpi_gpio_get_function_groups);
__init.set_mux = Some(lpi_gpio_set_mux);
__init } };
    pub static lpi_gpio_pinconf_ops: pinconf_ops = unsafe { { let mut __init: pinconf_ops = core::mem::zeroed();
__init.is_generic = ((1 as i32)) != 0;
__init.pin_config_group_get = Some(lpi_config_get);
__init.pin_config_group_set = Some(lpi_config_set);
__init } };
    pub static mut service_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(lpi_notifier_service_cb);
__init.priority = ((((2147483647 as u32)) as i32)).wrapping_neg();
__init } };
    pub static lpi_pinctrl_ssr_ops: snd_event_ops = unsafe { { let mut __init: snd_event_ops = core::mem::zeroed();
__init.disable = Some(lpi_pinctrl_ssr_disable);
__init.enable = Some(lpi_pinctrl_ssr_enable);
__init } };
    pub static lpi_gpio_template: gpio_chip = unsafe { { let mut __init: gpio_chip = core::mem::zeroed();
__init.direction_input = Some(lpi_gpio_direction_input);
__init.direction_output = Some(lpi_gpio_direction_output);
__init.get = Some(lpi_gpio_get);
__init.set = Some(lpi_gpio_set);
__init.request = Some(gpiochip_generic_request);
__init.free = Some(gpiochip_generic_free);
__init.dbg_show = Some(lpi_gpio_dbg_show);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static lpi_pinctrl_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 108u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 105u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 112u8;
__init[0].compatible[10] = 105u8;
__init[0].compatible[11] = 110u8;
__init[0].compatible[12] = 99u8;
__init[0].compatible[13] = 116u8;
__init[0].compatible[14] = 114u8;
__init[0].compatible[15] = 108u8;
__init } };
    pub static lpi_pinctrl_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(lpi_pinctrl_suspend);
__init.resume = Some(lpi_pinctrl_resume);
__init.freeze = Some(lpi_pinctrl_suspend);
__init.thaw = Some(lpi_pinctrl_resume);
__init.poweroff = Some(lpi_pinctrl_suspend);
__init.restore = Some(lpi_pinctrl_resume);
__init.runtime_suspend = Some(lpi_pinctrl_runtime_suspend);
__init.runtime_resume = Some(lpi_pinctrl_runtime_resume);
__init.runtime_idle = (Option::<unsafe extern "C" fn(*mut device) -> i32>::None);
__init } };
    pub static mut lpi_pinctrl_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"qcom-lpi-pinctrl\0".as_ptr()) as *const u8);
__init.driver.pm = (((&raw const (lpi_pinctrl_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (lpi_pinctrl_of_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpi_pinctrl_probe);
__init.remove = Some(lpi_pinctrl_remove);
__init } };
}
use __globals::lpi_dev_up;
use __globals::lpi_dev;
use __globals::initial_boot;
use __globals::lpi_gpio_groups;
use __globals::lpi_offset;
use __globals::lpi_slew_offset;
use __globals::lpi_slew_base;
use __globals::lpi_gpio_functions;
use __globals::lpi_gpio_pinctrl_ops;
use __globals::lpi_gpio_pinmux_ops;
use __globals::lpi_gpio_pinconf_ops;
use __globals::service_nb;
use __globals::lpi_pinctrl_ssr_ops;
use __globals::lpi_gpio_template;
use __globals::lpi_pinctrl_of_match;
use __globals::lpi_pinctrl_dev_pm_ops;
use __globals::lpi_pinctrl_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_pinctrl_lpi_dlkm__of__lpi_pinctrl_of_match\n.set __mod_device_table__kmod_pinctrl_lpi_dlkm__of__lpi_pinctrl_of_match, lpi_pinctrl_of_match\n.type __mod_device_table__kmod_pinctrl_lpi_dlkm__of__lpi_pinctrl_of_match, %object\n.size __mod_device_table__kmod_pinctrl_lpi_dlkm__of__lpi_pinctrl_of_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, lpi_pinctrl_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpi_pinctrl_driver_exit");

// source line 160
unsafe extern "C" fn lpi_gpio_read(mut pad: *mut lpi_gpio_pad, mut addr: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut state: *mut lpi_gpio_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
    static mut rtl: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        ret = (0 as i32);
        state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
        if (!(!(lpi_dev).is_null())) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: lpi_dev is NULL, return\n\0".as_ptr()) as *const u8), ((b"lpi_gpio_read\0".as_ptr()) as *const u8)) };
}
 };
            }
            return ((22 as i32)).wrapping_neg();
        }
        state = ((dev_get_drvdata(((lpi_dev) as *const device))) as *mut lpi_gpio_state);
        if (!(lpi_dev_up)) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: ADSP is down due to SSR, return\n\0".as_ptr()) as *const u8), ((b"lpi_gpio_read\0".as_ptr()) as *const u8)) };
}
 };
            }
            return (0 as i32);
        }
        pm_runtime_get_sync(lpi_dev);
        mutex_lock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
        if (!((*(state)).core_hw_vote_status)) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: core hw vote clk is not enabled\n\0".as_ptr()) as *const u8), ((b"lpi_gpio_read\0".as_ptr()) as *const u8)) };
}
 };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ret = ((ioread32((((((*(pad)).base).wrapping_offset(((*(pad)).offset) as isize)).wrapping_offset((addr) as isize)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"lpi_gpio_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: read 0x%x failed\n\0".as_ptr()) as *const u8), ((b"lpi_gpio_read\0".as_ptr()) as *const u8), addr) };
}
 };
        }
    } // label: err
    mutex_unlock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
    pm_runtime_mark_last_busy(lpi_dev);
    pm_runtime_put_autosuspend(lpi_dev);
    return ret;
    0 as i32
}

// source line 202
unsafe extern "C" fn lpi_gpio_write(mut pad: *mut lpi_gpio_pad, mut addr: u32, mut val: u32) -> i32 {
    let mut state: *mut lpi_gpio_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
    let mut ret: i32 = 0 as i32;
    static mut rtl: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
        ret = (0 as i32);
        if (!(!(lpi_dev).is_null())) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpi_gpio_write\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpi_gpio_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: lpi_dev is NULL, return\n\0".as_ptr()) as *const u8), ((b"lpi_gpio_write\0".as_ptr()) as *const u8)) };
}
 };
            }
            return ((22 as i32)).wrapping_neg();
        }
        state = ((dev_get_drvdata(((lpi_dev) as *const device))) as *mut lpi_gpio_state);
        if (!(lpi_dev_up)) {
            return (0 as i32);
        }
        pm_runtime_get_sync(lpi_dev);
        mutex_lock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
        if (!((*(state)).core_hw_vote_status)) {
            if (___ratelimit((((&raw mut (rtl))) as *mut ratelimit_state), ((b"lpi_gpio_write\0".as_ptr()) as *const u8))) != 0 {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpi_gpio_write\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: core hw vote clk is not enabled\n\0".as_ptr()) as *const u8), ((b"lpi_gpio_write\0".as_ptr()) as *const u8)) };
}
 };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        iowrite32(val, (((((*(pad)).base).wrapping_offset(((*(pad)).offset) as isize)).wrapping_offset((addr) as isize)) as *mut core::ffi::c_void));
    } // label: err
    mutex_unlock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
    pm_runtime_mark_last_busy(lpi_dev);
    pm_runtime_put_autosuspend(lpi_dev);
    return ret;
    0 as i32
}

// source line 239
unsafe extern "C" fn lpi_gpio_get_groups_count(mut pctldev: *mut pinctrl_dev) -> i32 {
    return (((*((*(pctldev)).desc)).npins) as i32);
}

// source line 245
unsafe extern "C" fn lpi_gpio_get_group_name(mut pctldev: *mut pinctrl_dev, mut pin: u32) -> *const u8 {
    return ((*((*((*(pctldev)).desc)).pins).wrapping_offset((pin) as isize))).name;
}

// source line 251
unsafe extern "C" fn lpi_gpio_get_group_pins(mut pctldev: *mut pinctrl_dev, mut pin: u32, mut pins: *mut *const u32, mut num_pins: *mut u32) -> i32 {
    (*(pins)) = (((&raw const ((*((*((*(pctldev)).desc)).pins).wrapping_offset((pin) as isize))).number)) as *const u32);
    (*(num_pins)) = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 269
unsafe extern "C" fn lpi_gpio_get_functions_count(mut pctldev: *mut pinctrl_dev) -> i32 {
    return (((6 as u64)) as i32);
}

// source line 274
unsafe extern "C" fn lpi_gpio_get_function_name(mut pctldev: *mut pinctrl_dev, mut function: u32) -> *const u8 {
    return (*((((&raw mut (lpi_gpio_functions))) as *const *const u8)).wrapping_offset((function) as isize));
}

// source line 280
unsafe extern "C" fn lpi_gpio_get_function_groups(mut pctldev: *mut pinctrl_dev, mut function: u32, mut groups: *mut *const *const u8, mut num_qgroups: *mut u32) -> i32 {
    (*(groups)) = (((&raw mut (lpi_gpio_groups))) as *const *const u8);
    (*(num_qgroups)) = (*((*(pctldev)).desc)).npins;
    return (0 as i32);
}

// source line 290
unsafe extern "C" fn lpi_gpio_set_mux(mut pctldev: *mut pinctrl_dev, mut function: u32, mut pin: u32) -> i32 {
    let mut pad: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut val: u32 = 0 as u32;
    pad = ((((*((*((*(pctldev)).desc)).pins).wrapping_offset((pin) as isize))).drv_data) as *mut lpi_gpio_pad);
    if ((pad) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad))) {
        (*(pad)).function = function;
        val = ((lpi_gpio_read(pad, (0 as u32))) as u32);
        { let __old = val; let __nv = (__old & ((((!((60 as i32)))) as u32))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((*(pad)).function) << (((2 as i32)) as u32)))); val = __nv; __nv };
        lpi_gpio_write(pad, (0 as u32), val);
    }
    return (0 as i32);
}

// source line 315
unsafe extern "C" fn lpi_config_get(mut pctldev: *mut pinctrl_dev, mut pin: u32, mut config: *mut u64) -> i32 {
    let mut param: u32 = pinconf_to_config_param((*(config)));
    let mut pad: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut arg: u32 = 0 as u32;
    pad = ((((*((*((*(pctldev)).desc)).pins).wrapping_offset((pin) as isize))).drv_data) as *mut lpi_gpio_pad);
    match ((param) as i128) {
        1 => '__kf_sw_1: {
            arg = { let __lp = ((&raw mut (*(pad)).pullup)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            arg = (((((*(pad)).pullup) == ((((1 as i32)) as u32)))) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            arg = { let __lp = ((&raw mut (*(pad)).pullup)) as *mut u32; let __v: u32 = (((2 as i32)) as u32); *__lp = __v; __v };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            arg = (((((*(pad)).pullup) == ((((3 as i32)) as u32)))) as u32);
            break '__kf_sw_1;
        },
        13 | 20 => '__kf_sw_1: {
            arg = (((*(pad)).output_enabled) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(config)) = pinconf_to_config_packed(param, arg);
    return (0 as i32);
}

// source line 349
unsafe extern "C" fn lpi_drive_to_regval(mut arg: u32) -> u32 {
    if ((arg) < ((((2 as i32)) as u32))) {
        arg = (((2 as i32)) as u32);
    }
    if ((arg) > ((((16 as i32)) as u32))) {
        arg = (((16 as i32)) as u32);
    }
    return (({ let __a: u32 = arg; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)));
}

// source line 359
unsafe extern "C" fn lpi_config_set(mut pctldev: *mut pinctrl_dev, mut pin: u32, mut configs: *mut u64, mut nconfs: u32) -> i32 {
    let mut pad: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut param: u32 = 0 as u32;
    let mut arg: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut val: u64 = 0 as u64;
    let mut state: *mut lpi_gpio_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                state = ((dev_get_drvdata((((*(pctldev)).dev) as *const device))) as *mut lpi_gpio_state);
                pad = ((((*((*((*(pctldev)).desc)).pins).wrapping_offset((pin) as isize))).drv_data) as *mut lpi_gpio_pad);
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as u32)) < (nconfs)))) {
                    __kforge_lbl = 14; continue '__kforge_sm;
                }
                param = pinconf_to_config_param((*(configs).wrapping_offset((i) as isize)));
                arg = pinconf_to_config_argument((*(configs).wrapping_offset((i) as isize)));
                {  };
                match ((param) as i128) {
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    3 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    0 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    5 => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                    13 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    20 => '__kf_sw_1: {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    },
                    9 => '__kf_sw_1: {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    },
                    29 => '__kf_sw_1: {
                        __kforge_lbl = 9; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 11; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_0
            2 => {
                (*(pad)).pullup = (0 as u32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_1
            3 => {
                (*(pad)).pullup = (((1 as i32)) as u32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_2
            4 => {
                (*(pad)).pullup = (((2 as i32)) as u32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_3
            5 => {
                (*(pad)).pullup = (((3 as i32)) as u32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_4
            6 => {
                (*(pad)).output_enabled = ((0 as i32)) != 0;
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_5
            7 => {
                (*(pad)).output_enabled = ((1 as i32)) != 0;
                (*(pad)).value = (arg) != 0;
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_6
            8 => {
                (*(pad)).strength = arg;
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_7
            9 => {
                if (((((*(pad)).slew_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || ((((*(pad)).slew_offset) == ((4294967295 as u32))))) {
                    {  };
                    __kforge_lbl = 15; continue '__kforge_sm;
                }
                if ((arg) > ((((3 as i32)) as u32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpi_config_set\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(pctldev)).dev) as *const device), ((b"%s: invalid slew rate %u for \t\t\t\t\tpin: %d\n\0".as_ptr()) as *const u8), ((b"lpi_config_set\0".as_ptr()) as *const u8), arg, pin);
 };
                        }
                    }
                    __kforge_lbl = 15; continue '__kforge_sm;
                }
                (*(pad)).base = (*(pad)).slew_base;
                (*(pad)).offset = (0 as u32);
                mutex_lock((((&raw mut (*(state)).slew_access_lock)) as *mut mutex));
                if (((*(pad)).lpi_slew_reg) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    (*(pad)).base = (*(pad)).lpi_slew_reg;
                    if (((*(pad)).slew_offset) != ((4294967295 as u32))) {
                        core::ptr::write_volatile(((&raw mut (val))) as *mut u64, ((lpi_gpio_read(pad, (0 as u32))) as u64));
                        (*(pad)).offset = (*(pad)).slew_offset;
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                                if (((arg) & ((((1 as i32)) as u32)))) != 0 {
                                    set_bit((((*(pad)).offset) as i64), (((&raw mut (val))) as *mut u64));
                                } else {
                                    clear_bit((((*(pad)).offset) as i64), (((&raw mut (val))) as *mut u64));
                                }
                                { let __lp = ((&raw mut (*(pad)).offset)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                arg = ((arg) >> (((1 as i32)) as u32));
                            }
                        }
                        (*(pad)).offset = (0 as u32);
                        lpi_gpio_write(pad, (0 as u32), ((core::ptr::read_volatile(((&raw mut (val))) as *const u64)) as u32));
                    } else {
                        lpi_gpio_write(pad, (0 as u32), arg);
                    }
                    (*(pad)).base = (*(pad)).slew_base;
                    __kforge_lbl = 10; continue '__kforge_sm;
                }
                core::ptr::write_volatile(((&raw mut (val))) as *mut u64, ((lpi_gpio_read(pad, (0 as u32))) as u64));
                (*(pad)).offset = (*(pad)).slew_offset;
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_3; }
                        if (((arg) & ((((1 as i32)) as u32)))) != 0 {
                            set_bit((((*(pad)).offset) as i64), (((&raw mut (val))) as *mut u64));
                        } else {
                            clear_bit((((*(pad)).offset) as i64), (((&raw mut (val))) as *mut u64));
                        }
                        { let __lp = ((&raw mut (*(pad)).offset)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        arg = ((arg) >> (((1 as i32)) as u32));
                    }
                }
                (*(pad)).offset = (0 as u32);
                lpi_gpio_write(pad, (0 as u32), ((core::ptr::read_volatile(((&raw mut (val))) as *const u64)) as u32));
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: slew_exit
            10 => {
                mutex_unlock((((&raw mut (*(state)).slew_access_lock)) as *mut mutex));
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: __kf_swc_1_8
            11 => {
                ret = ((22 as i32)).wrapping_neg();
                __kforge_lbl = 16; continue '__kforge_sm;
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_swend_1
            12 => {
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            13 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 14;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            14 => {
                __kforge_lbl = 15;
                continue '__kforge_sm;
            }
            // label: set_gpio
            15 => {
                (*(pad)).base = (*(pad)).gpio_base;
                (*(pad)).offset = (*(pad)).gpio_offset;
                core::ptr::write_volatile(((&raw mut (val))) as *mut u64, ((lpi_gpio_read(pad, (0 as u32))) as u64));
                { let __vp = ((&raw mut (val))) as *mut u64; let __old = core::ptr::read_volatile(__vp); let __nv = (__old & ((((!((963 as i32)))) as u64))); core::ptr::write_volatile(__vp, __nv); __nv };
                { let __vp = ((&raw mut (val))) as *mut u64; let __old = core::ptr::read_volatile(__vp); let __nv = (__old | ((((*(pad)).pullup) as u64))); core::ptr::write_volatile(__vp, __nv); __nv };
                { let __vp = ((&raw mut (val))) as *mut u64; let __old = core::ptr::read_volatile(__vp); let __nv = (__old | (((((lpi_drive_to_regval((*(pad)).strength)) << (((6 as i32)) as u32))) as u64))); core::ptr::write_volatile(__vp, __nv); __nv };
                if (*(pad)).output_enabled {
                    { let __vp = ((&raw mut (val))) as *mut u64; let __old = core::ptr::read_volatile(__vp); let __nv = (__old | ((((((((*(pad)).value) as i32)) << (((9 as i32)) as u32))) as u64))); core::ptr::write_volatile(__vp, __nv); __nv };
                }
                lpi_gpio_write(pad, (0 as u32), ((core::ptr::read_volatile(((&raw mut (val))) as *const u64)) as u32));
                lpi_gpio_write(pad, (((4 as i32)) as u32), (((((((*(pad)).output_enabled) as i32)) << (((1 as i32)) as u32))) as u32));
                __kforge_lbl = 16;
                continue '__kforge_sm;
            }
            // label: done
            16 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 482
unsafe extern "C" fn lpi_gpio_direction_input(mut chip: *mut gpio_chip, mut pin: u32) -> i32 {
    let mut state: *mut lpi_gpio_state = ((gpiochip_get_data(chip)) as *mut lpi_gpio_state);
    let mut config: u64 = pinconf_to_config_packed((((13 as i32)) as u32), (((1 as i32)) as u32));
    return lpi_config_set((*(state)).ctrl, pin, (((&raw mut (config))) as *mut u64), (((1 as i32)) as u32));
}

// source line 492
unsafe extern "C" fn lpi_gpio_direction_output(mut chip: *mut gpio_chip, mut pin: u32, mut val: i32) -> i32 {
    let mut state: *mut lpi_gpio_state = ((gpiochip_get_data(chip)) as *mut lpi_gpio_state);
    let mut config: u64 = pinconf_to_config_packed((((20 as i32)) as u32), ((val) as u32));
    return lpi_config_set((*(state)).ctrl, pin, (((&raw mut (config))) as *mut u64), (((1 as i32)) as u32));
}

// source line 503
unsafe extern "C" fn lpi_gpio_get(mut chip: *mut gpio_chip, mut pin: u32) -> i32 {
    let mut state: *mut lpi_gpio_state = ((gpiochip_get_data(chip)) as *mut lpi_gpio_state);
    let mut pad: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut value: i32 = 0 as i32;
    pad = ((((*((*((*((*(state)).ctrl)).desc)).pins).wrapping_offset((pin) as isize))).drv_data) as *mut lpi_gpio_pad);
    value = lpi_gpio_read(pad, (0 as u32));
    return value;
}

// source line 515
unsafe extern "C" fn lpi_gpio_set(mut chip: *mut gpio_chip, mut pin: u32, mut value: i32) -> i32 {
    let mut state: *mut lpi_gpio_state = ((gpiochip_get_data(chip)) as *mut lpi_gpio_state);
    let mut config: u64 = pinconf_to_config_packed((((20 as i32)) as u32), ((value) as u32));
    return lpi_config_set((*(state)).ctrl, pin, (((&raw mut (config))) as *mut u64), (((1 as i32)) as u32));
}

// source line 525
unsafe extern "C" fn lpi_notifier_service_cb(mut this: *mut notifier_block, mut opcode: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    (0 as i32);
    match ((opcode) as i128) {
        0 => '__kf_sw_1: {
            if initial_boot {
                initial_boot = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
            lpi_dev_up = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if initial_boot {
                initial_boot = ((0 as i32)) != 0;
            }
            lpi_dev_up = ((1 as i32)) != 0;
            snd_event_notify(lpi_dev, (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (1 as i32);
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpi_pinctrl_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    {  };
    if (((!(pm_runtime_enabled(dev)))) || ((!(pm_runtime_suspended(dev))))) {
        ret = lpi_pinctrl_runtime_suspend(dev);
        if (!((ret) != 0)) {
            pm_runtime_disable(dev);
            pm_runtime_set_suspended(dev);
            pm_runtime_enable(dev);
        }
    }
    return ret;
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpi_pinctrl_resume(mut dev: *mut device) -> i32 {
    return (0 as i32);
}

// source line 589
unsafe extern "C" fn lpi_pinctrl_ssr_disable(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    lpi_dev_up = ((0 as i32)) != 0;
    lpi_pinctrl_suspend(dev);
}

// source line 595
unsafe extern "C" fn lpi_pinctrl_ssr_enable(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut state: *mut lpi_gpio_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
    {  };
    if (!(!(lpi_dev).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: lpi_dev is NULL, return\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_ssr_enable\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    state = ((dev_get_drvdata(((lpi_dev) as *const device))) as *mut lpi_gpio_state);
    if (!(initial_boot)) {
        if (!(lpi_dev_up)) {
            msleep((((100 as i32)) as u32));
            if !((*(state)).lpass_core_hw_vote).is_null() {
                digital_cdc_rsc_mgr_hw_vote_reset((*(state)).lpass_core_hw_vote);
            }
            if !((*(state)).lpass_audio_hw_vote).is_null() {
                digital_cdc_rsc_mgr_hw_vote_reset((*(state)).lpass_audio_hw_vote);
            }
        }
        lpi_dev_up = ((1 as i32)) != 0;
    }
    {  };
    return (0 as i32);
}

// source line 633
unsafe extern "C" fn lpi_regval_to_drive(mut val: u32) -> u32 {
    return ((((val).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)));
}

// source line 638
unsafe extern "C" fn lpi_gpio_dbg_show_one(mut s: *mut seq_file, mut pctldev: *mut pinctrl_dev, mut chip: *mut gpio_chip, mut offset: u32, mut gpio: u32) {
    let mut state: *mut lpi_gpio_state = ((gpiochip_get_data(chip)) as *mut lpi_gpio_state);
    let mut pindesc: pinctrl_pin_desc = core::mem::zeroed::<pinctrl_pin_desc>();
    let mut pad: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut func: u32 = 0 as u32;
    let mut is_out: i32 = 0 as i32;
    let mut drive: i32 = 0 as i32;
    let mut pull: i32 = 0 as i32;
    let mut ctl_reg: u32 = 0 as u32;
    static mut pulls: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"no pull\0".as_ptr()) as *const u8);
__init[1] = ((b"pull down\0".as_ptr()) as *const u8);
__init[2] = ((b"keeper\0".as_ptr()) as *const u8);
__init[3] = ((b"pull up\0".as_ptr()) as *const u8);
__init } };
    pctldev = { let __kf_elvis = pctldev; if !(__kf_elvis).is_null() { __kf_elvis } else { (*(state)).ctrl } };
    pindesc = (*((*((*(pctldev)).desc)).pins).wrapping_offset((offset) as isize));
    pad = ((((*((*((*(pctldev)).desc)).pins).wrapping_offset((offset) as isize))).drv_data) as *mut lpi_gpio_pad);
    ctl_reg = ((lpi_gpio_read(pad, (((4 as i32)) as u32))) as u32);
    is_out = ((((((ctl_reg) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) as i32);
    ctl_reg = ((lpi_gpio_read(pad, (0 as u32))) as u32);
    func = ((((ctl_reg) & ((((60 as i32)) as u32)))) >> (((2 as i32)) as u32));
    drive = ((((((ctl_reg) & ((((448 as i32)) as u32)))) >> (((6 as i32)) as u32))) as i32);
    pull = ((((ctl_reg) & ((((3 as i32)) as u32)))) as i32);
    seq_printf(s, ((b" %-8s: %-3s %d\0".as_ptr()) as *const u8), (pindesc).name, (if (is_out) != 0 { ((b"out\0".as_ptr()) as *mut u8) } else { ((b"in\0".as_ptr()) as *mut u8) }), func);
    seq_printf(s, ((b" %dmA\0".as_ptr()) as *const u8), lpi_regval_to_drive(((drive) as u32)));
    seq_printf(s, ((b" %s\0".as_ptr()) as *const u8), (*((((&raw mut (pulls))) as *const *const u8)).wrapping_offset((pull) as isize)));
}

// source line 679
unsafe extern "C" fn lpi_gpio_dbg_show(mut s: *mut seq_file, mut chip: *mut gpio_chip) {
    let mut gpio: u32 = (((*(chip)).base) as u32);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = gpio; let __nv = (__old).wrapping_add(1); gpio = __nv; __old } }; }
            if !(((i) < ((((*(chip)).ngpio) as u32)))) { break '__kf_loop_1; }
            lpi_gpio_dbg_show_one(s, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_dev), chip, i, gpio);
            seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
}

// source line 704
unsafe extern "C" fn lpi_pinctrl_probe(mut pdev: *mut platform_device) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut pindesc: *mut pinctrl_pin_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_pin_desc);
    let mut pctrldesc: *mut pinctrl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_desc);
    let mut pad: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut pads: *mut lpi_gpio_pad = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_pad);
    let mut state: *mut lpi_gpio_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
    let mut ret: i32 = 0 as i32;
    let mut npins: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut lpi_base: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut slew_base: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg: u32 = 0 as u32;
    let mut slew_reg: u32 = 0 as u32;
    let mut lpass_core_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut lpass_audio_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut __ret_warn_on: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_io: {
        '__lbl_err_chip: {
            '__lbl_err_range: {
                dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                lpass_core_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                if (!(audio_notifier_probe_status())) {
                    { {
}
_printk(((b"\x013%s: Audio notify probe not completed, defer lpi pinctrl probe\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_probe\0".as_ptr()) as *const u8)) };
                    return ((517 as i32)).wrapping_neg();
                }
                ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (reg))) as *mut u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"missing base address\n\0".as_ptr()) as *const u8));
 };
                    return ret;
                }
                ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,gpios-count\0".as_ptr()) as *const u8), (((((&raw mut (npins))) as *mut i32)) as *mut u32));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                { let mut __ret_warn_on: i32 = (((!((!(((((npins) as u64)) > ((32 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_pinctrl_lpi_dlkm_pinctrl_lpi_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"qcom,lpi-offset-tbl\0".as_ptr()) as *const u8), (((&raw mut (lpi_offset))) as *mut u32), ((npins) as u64));
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"error in reading lpi offset table: %d\n\0".as_ptr()) as *const u8), ret);
 };
                    return ret;
                }
                ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"qcom,lpi-slew-offset-tbl\0".as_ptr()) as *const u8), (((&raw mut (lpi_slew_offset))) as *mut u32), ((npins) as u64));
                if ((ret) < ((0 as i32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (npins))) { break '__kf_loop_1; }
                            (*((((&raw mut (lpi_slew_offset))) as *mut u32)).wrapping_offset((i) as isize)) = (4294967295 as u32);
                        }
                    }
                    {  };
                }
                ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((b"qcom,lpi-slew-base-tbl\0".as_ptr()) as *const u8), (((&raw mut (lpi_slew_base))) as *mut u32), ((npins) as u64));
                if ((ret) < ((0 as i32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (npins))) { break '__kf_loop_2; }
                            (*((((&raw mut (lpi_slew_base))) as *mut u32)).wrapping_offset((i) as isize)) = (4294967295 as u32);
                        }
                    }
                    {  };
                }
                state = ((devm_kzalloc(dev, (608u64), (3264 as u32))) as *mut lpi_gpio_state);
                if (!(!(state).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                platform_set_drvdata(pdev, ((state) as *mut core::ffi::c_void));
                (*(state)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                slew_reg = (0 as u32);
                ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,slew-reg\0".as_ptr()) as *const u8), (((&raw mut (slew_reg))) as *mut u32));
                if (!((ret) != 0)) {
                    slew_base = ((devm_ioremap(dev, ((slew_reg) as u64), (((4096 as i32)) as u64))) as *mut u8);
                    if ((slew_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s devm_ioremap failed for slew rate reg\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_probe\0".as_ptr()) as *const u8));
 };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_io;
                    }
                } else {
                    slew_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    {  };
                }
                pindesc = ((devm_kcalloc(dev, ((npins) as u64), (24u64), (3264 as u32))) as *mut pinctrl_pin_desc);
                if (!(!(pindesc).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                pads = ((devm_kcalloc(dev, ((npins) as u64), (64u64), (3264 as u32))) as *mut lpi_gpio_pad);
                if (!(!(pads).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                pctrldesc = ((devm_kzalloc(dev, (88u64), (3264 as u32))) as *mut pinctrl_desc);
                if (!(!(pctrldesc).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(pctrldesc)).pctlops = (((&raw const (lpi_gpio_pinctrl_ops))) as *const pinctrl_ops);
                (*(pctrldesc)).pmxops = (((&raw const (lpi_gpio_pinmux_ops))) as *const pinmux_ops);
                (*(pctrldesc)).confops = (((&raw const (lpi_gpio_pinconf_ops))) as *const pinconf_ops);
                (*(pctrldesc)).owner = (((&raw mut (__this_module))) as *mut module);
                (*(pctrldesc)).name = dev_name(((dev) as *const device));
                (*(pctrldesc)).pins = ((pindesc) as *const pinctrl_pin_desc);
                (*(pctrldesc)).npins = ((npins) as u32);
                lpi_base = ((devm_ioremap(dev, ((reg) as u64), (((131072 as i32)) as u64))) as *mut u8);
                if ((lpi_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s devm_ioremap failed\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_probe\0".as_ptr()) as *const u8));
 };
                    return ((12 as i32)).wrapping_neg();
                }
                (*(state)).base = lpi_base;
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pindesc; let __nv = (__old).wrapping_offset(1); pindesc = __nv; __old } }; }
                        if !(((i) < (npins))) { break '__kf_loop_3; }
                        pad = ((((pads).wrapping_offset((i) as isize))) as *mut lpi_gpio_pad);
                        (*(pindesc)).drv_data = ((pad) as *mut core::ffi::c_void);
                        (*(pindesc)).number = ((i) as u32);
                        (*(pindesc)).name = (*((((&raw mut (lpi_gpio_groups))) as *const *const u8)).wrapping_offset((i) as isize));
                        (*(pad)).gpio_base = lpi_base;
                        (*(pad)).slew_base = slew_base;
                        (*(pad)).base = (*(pad)).gpio_base;
                        (*(pad)).gpio_offset = (*((((&raw mut (lpi_offset))) as *mut u32)).wrapping_offset((i) as isize));
                        (*(pad)).slew_offset = (*((((&raw mut (lpi_slew_offset))) as *mut u32)).wrapping_offset((i) as isize));
                        (*(pad)).offset = (*(pad)).gpio_offset;
                        (*(pad)).lpi_slew_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        if (((((*((((&raw mut (lpi_slew_base))) as *mut u32)).wrapping_offset((i) as isize))) != ((4294967295 as u32)))) && (((*((((&raw mut (lpi_slew_base))) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                            (*(pad)).lpi_slew_reg = ((devm_ioremap(dev, (((*((((&raw mut (lpi_slew_base))) as *mut u32)).wrapping_offset((i) as isize))) as u64), (((4 as i32)) as u64))) as *mut u8);
                        }
                    }
                }
                (*(state)).chip = lpi_gpio_template;
                ((*(state)).chip).parent = dev;
                ((*(state)).chip).base = ((1 as i32)).wrapping_neg();
                ((*(state)).chip).ngpio = ((npins) as u16);
                ((*(state)).chip).label = dev_name(((dev) as *const device));
                ((*(state)).chip).of_gpio_n_cells = (((2 as i32)) as u32);
                ((*(state)).chip).can_sleep = ((0 as i32)) != 0;
                {
                    __mutex_init((((&raw mut (*(state)).slew_access_lock)) as *mut mutex), ((b"&state->slew_access_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                {
                    __mutex_init((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex), ((b"&state->core_hw_vote_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                }
                (*(state)).ctrl = devm_pinctrl_register(dev, ((pctrldesc) as *const pinctrl_desc), ((state) as *mut core::ffi::c_void));
                if __kforge_is_err((((*(state)).ctrl) as *const core::ffi::c_void)) {
                    return ((__kforge_ptr_err((((*(state)).ctrl) as *const core::ffi::c_void))) as i32);
                }
                ret = gpiochip_add_data_with_key((((&raw mut (*(state)).chip)) as *mut gpio_chip), ((state) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(state)).dev) as *const device), ((b"can't add gpio chip\n\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err_chip;
                }
                ret = gpiochip_add_pin_range((((&raw mut (*(state)).chip)) as *mut gpio_chip), dev_name(((dev) as *const device)), (0 as u32), (0 as u32), ((npins) as u32));
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"failed to add pin range\n\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err_range;
                }
                lpi_dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                lpi_dev_up = ((1 as i32)) != 0;
                initial_boot = ((1 as i32)) != 0;
                ret = snd_event_client_register(dev, (((&raw const (lpi_pinctrl_ssr_ops))) as *const snd_event_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (!((ret) != 0)) {
                    snd_event_notify(dev, (((1 as i32)) as u32));
                } else {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: snd_event registration failed, ret [%d]\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_probe\0".as_ptr()) as *const u8), ret);
 };
                    break '__lbl_err_range;
                }
                ret = audio_notifier_register(((b"lpi_tlmm\0".as_ptr()) as *mut u8), (0 as i32), (((&raw mut (service_nb))) as *mut notifier_block));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: Audio notifier register failed ret = %d\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_err_range;
                }
                lpass_core_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_core_hw_vote\0".as_ptr()) as *const u8));
                if __kforge_is_err(((lpass_core_hw_vote) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((lpass_core_hw_vote) as *const core::ffi::c_void))) as i32);
                    {  };
                    lpass_core_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                    ret = (0 as i32);
                }
                (*(state)).lpass_core_hw_vote = lpass_core_hw_vote;
                lpass_audio_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
                if __kforge_is_err(((lpass_audio_hw_vote) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((lpass_audio_hw_vote) as *const core::ffi::c_void))) as i32);
                    {  };
                    lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                    ret = (0 as i32);
                }
                (*(state)).lpass_audio_hw_vote = lpass_audio_hw_vote;
                (*(state)).core_hw_vote_status = ((0 as i32)) != 0;
                pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (100 as i32));
                pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
                pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
                pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
                return (0 as i32);
            } // label: err_range
            gpiochip_remove((((&raw mut (*(state)).chip)) as *mut gpio_chip));
        } // label: err_chip
        mutex_destroy((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(state)).slew_access_lock)) as *mut mutex));
    } // label: err_io
    return ret;
    0 as i32
}

// source line 925
unsafe extern "C" fn lpi_pinctrl_remove(mut pdev: *mut platform_device) {
    let mut state: *mut lpi_gpio_state = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut lpi_gpio_state);
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    snd_event_client_deregister((((&raw mut (*(pdev)).dev)) as *mut device));
    audio_notifier_deregister(((b"lpi_tlmm\0".as_ptr()) as *mut u8));
    gpiochip_remove((((&raw mut (*(state)).chip)) as *mut gpio_chip));
    mutex_destroy((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(state)).slew_access_lock)) as *mut mutex));
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpi_pinctrl_runtime_resume(mut dev: *mut device) -> i32 {
    let mut state: *mut lpi_gpio_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpi_gpio_state);
    let mut ret: i32 = 0 as i32;
    let mut hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        state = ((dev_get_drvdata(((dev) as *const device))) as *mut lpi_gpio_state);
        ret = (0 as i32);
        hw_vote = (*(state)).lpass_core_hw_vote;
        if (((*(state)).lpass_core_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            {  };
            if (((*(state)).lpass_audio_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                {  };
                return (0 as i32);
            }
            hw_vote = (*(state)).lpass_audio_hw_vote;
        }
        mutex_lock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
        ret = digital_cdc_rsc_mgr_hw_vote_enable(hw_vote, dev);
        if ((ret) < ((0 as i32))) {
            pm_runtime_set_autosuspend_delay(dev, (1 as i32));
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpi_pinctrl_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass core hw island enable failed\n\0".as_ptr()) as *const u8), ((b"lpi_pinctrl_runtime_resume\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__lbl_exit;
        } else {
            (*(state)).core_hw_vote_status = ((1 as i32)) != 0;
        }
        pm_runtime_set_autosuspend_delay(dev, (100 as i32));
    } // label: exit
    mutex_unlock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpi_pinctrl_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut state: *mut lpi_gpio_state = ((dev_get_drvdata(((dev) as *const device))) as *mut lpi_gpio_state);
    let mut hw_vote: *mut clk = (*(state)).lpass_core_hw_vote;
    if (((*(state)).lpass_core_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        {  };
        if (((*(state)).lpass_audio_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            {  };
            return (0 as i32);
        }
        hw_vote = (*(state)).lpass_audio_hw_vote;
    }
    mutex_lock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
    if (*(state)).core_hw_vote_status {
        digital_cdc_rsc_mgr_hw_vote_disable(hw_vote, dev);
        (*(state)).core_hw_vote_status = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(state)).core_hw_vote_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 57
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpi_pinctrl_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpi_pinctrl_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"pinctrl_lpi_dlkm\0".as_ptr()) as *const u8));
}

// source line 65
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpi_pinctrl_driver_exit() {
    platform_driver_unregister((((&raw mut (lpi_pinctrl_driver))) as *mut platform_driver));
}

