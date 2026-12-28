// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_device
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_device.c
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
    pub static mut input_devs: [*mut input_dev; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev); 2];
    pub static mut stylus_input_devs: [*mut input_dev; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev); 2];
    pub static mut ts_report_mutex: [mutex; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut touch_qos_req: [pm_qos_request; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut touch_qos_added: [bool; 2] = [false; 2];
    pub static mut touch_qos_active: [bool; 2] = [false; 2];
    pub static mut touch_qos_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut touch_evdev_bypass: [bool; 2] = [false; 2];
    pub static mut touch_freq_qos_req: freq_qos_request = unsafe { core::mem::zeroed() };
    pub static mut touch_freq_qos_added: bool = false;
    pub static mut touch_freq_qos_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut touch_last_boost_ns: u64 = 0 as u64;
    pub static mut touch_boost_rem_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((touch_boost_rem_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((touch_boost_rem_work).work).entry)) as *mut list_head);
__init.work.func = Some(xiaomi_touch_boost_rem_work_fn);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut touch_boost_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (touch_boost_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (touch_boost_work).entry)) as *mut list_head);
__init.func = Some(xiaomi_touch_boost_work_fn);
__init } };
    pub static mut report_point_mmap_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut report_point_phy_base: u64 = (0 as u64);
    pub static mut finger_report_point_bitmap: [u64; 2] = [0 as u64; 2];
}
use __globals::input_devs;
use __globals::stylus_input_devs;
use __globals::ts_report_mutex;
use __globals::touch_qos_req;
use __globals::touch_qos_added;
use __globals::touch_qos_active;
use __globals::touch_qos_mutex;
use __globals::touch_evdev_bypass;
use __globals::touch_freq_qos_req;
use __globals::touch_freq_qos_added;
use __globals::touch_freq_qos_mutex;
use __globals::touch_last_boost_ns;
use __globals::touch_boost_rem_work;
use __globals::touch_boost_work;
use __globals::report_point_mmap_base;
use __globals::report_point_phy_base;
use __globals::finger_report_point_bitmap;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_register_xiaomi_input_dev: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad register_xiaomi_input_dev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_unregister_xiaomi_input_dev: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad unregister_xiaomi_input_dev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_register_xiaomi_stylus_input_dev: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad register_xiaomi_stylus_input_dev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_unregister_xiaomi_stylus_input_dev: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad unregister_xiaomi_stylus_input_dev ; .previous");

// source line 84
unsafe extern "C" fn xiaomi_touch_boost_rem_work_fn(mut work: *mut work_struct) {
    mutex_lock((((&raw mut (touch_freq_qos_mutex))) as *mut mutex));
    if touch_freq_qos_added {
        freq_qos_update_request((((&raw mut (touch_freq_qos_req))) as *mut freq_qos_request), (0 as i32));
    }
    mutex_unlock((((&raw mut (touch_freq_qos_mutex))) as *mut mutex));
}

// source line 95
unsafe extern "C" fn xiaomi_touch_boost_work_fn(mut work: *mut work_struct) {
    let mut policy: *mut cpufreq_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpufreq_policy);
    mutex_lock((((&raw mut (touch_freq_qos_mutex))) as *mut mutex));
    if (!(touch_freq_qos_added)) {
        policy = cpufreq_cpu_get((0 as u32));
        if !(policy).is_null() {
            if ((freq_qos_add_request((((&raw mut (*(policy)).constraints)) as *mut freq_constraints), (((&raw mut (touch_freq_qos_req))) as *mut freq_qos_request), (((1 as i32)) as u32), (0 as i32))) >= ((0 as i32))) {
                touch_freq_qos_added = ((1 as i32)) != 0;
            }
            cpufreq_cpu_put(policy);
        }
    }
    if touch_freq_qos_added {
        freq_qos_update_request((((&raw mut (touch_freq_qos_req))) as *mut freq_qos_request), (1075200 as i32));
        mod_delayed_work(system_highpri_wq, (((&raw mut (touch_boost_rem_work))) as *mut delayed_work), msecs_to_jiffies((((40 as i32)) as u32)));
    }
    mutex_unlock((((&raw mut (touch_freq_qos_mutex))) as *mut mutex));
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_set_finger_qos(mut touch_id: i8, mut active: bool) {
    let mut schedule_boost: bool = ((0 as i32)) != 0;
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return;
    }
    mutex_lock((((&raw mut (touch_qos_mutex))) as *mut mutex));
    if active {
        let mut now_ns: u64 = ktime_get_ns();
        if (!((*((((&raw mut (touch_qos_added))) as *mut bool)).wrapping_offset((touch_id) as isize)))) {
            cpu_latency_qos_add_request((((((((&raw mut (touch_qos_req))) as *mut pm_qos_request)).wrapping_offset((touch_id) as isize))) as *mut pm_qos_request), (100 as i32));
            (*((((&raw mut (touch_qos_added))) as *mut bool)).wrapping_offset((touch_id) as isize)) = ((1 as i32)) != 0;
            (*((((&raw mut (touch_qos_active))) as *mut bool)).wrapping_offset((touch_id) as isize)) = ((1 as i32)) != 0;
        } else {
            if (!((*((((&raw mut (touch_qos_active))) as *mut bool)).wrapping_offset((touch_id) as isize)))) {
                cpu_latency_qos_update_request((((((((&raw mut (touch_qos_req))) as *mut pm_qos_request)).wrapping_offset((touch_id) as isize))) as *mut pm_qos_request), (100 as i32));
                (*((((&raw mut (touch_qos_active))) as *mut bool)).wrapping_offset((touch_id) as isize)) = ((1 as i32)) != 0;
            }
        }
        if ((((now_ns).wrapping_sub(touch_last_boost_ns))) >= ((150000000 as u64))) {
            touch_last_boost_ns = now_ns;
            schedule_boost = ((1 as i32)) != 0;
        }
    } else {
        if ((((((*((((&raw mut (touch_qos_added))) as *mut bool)).wrapping_offset((touch_id) as isize))) as i32)) != 0) && (((((*((((&raw mut (touch_qos_active))) as *mut bool)).wrapping_offset((touch_id) as isize))) as i32)) != 0)) {
            cpu_latency_qos_update_request((((((((&raw mut (touch_qos_req))) as *mut pm_qos_request)).wrapping_offset((touch_id) as isize))) as *mut pm_qos_request), ((1 as i32)).wrapping_neg());
            (*((((&raw mut (touch_qos_active))) as *mut bool)).wrapping_offset((touch_id) as isize)) = ((0 as i32)) != 0;
        }
    }
    mutex_unlock((((&raw mut (touch_qos_mutex))) as *mut mutex));
    if schedule_boost {
        queue_work(system_highpri_wq, (((&raw mut (touch_boost_work))) as *mut work_struct));
    }
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_get_evdev_bypass(mut touch_id: i8) -> bool {
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return ((0 as i32)) != 0;
    }
    return { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (touch_evdev_bypass))) as *mut bool)).wrapping_offset((touch_id) as isize))) as *mut bool)) as *const bool)) as *const bool) };
}

// source line 171
unsafe extern "C" fn report_point_mmap_addr_init() {
    if ((report_point_mmap_base) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return;
    }
    report_point_mmap_base = kzalloc_retry((4096 as u64), (3 as i32));
    if (!(!(report_point_mmap_base).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc report point mmap addr failed!\0".as_ptr()) as *const u8), ((b"report_point_mmap_addr_init\0".as_ptr()) as *const u8), (178 as i32)) };
            }
        }
        return;
    }
    report_point_phy_base = virt_to_phys(((report_point_mmap_base) as *const core::ffi::c_void));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: init report point mmap base %p\0".as_ptr()) as *const u8), ((b"report_point_mmap_addr_init\0".as_ptr()) as *const u8), (182 as i32), report_point_mmap_base) };
        }
    }
}

// source line 185
unsafe extern "C" fn report_point_mmap_addr_release() {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                return;
            }
            if (((*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                return;
            }
        }
    }
    kzalloc_free(report_point_mmap_base);
    report_point_phy_base = (0 as u64);
    report_point_mmap_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: release report point mmap\0".as_ptr()) as *const u8), ((b"report_point_mmap_addr_release\0".as_ptr()) as *const u8), (199 as i32)) };
        }
    }
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_report_point_info_phy_addr() -> u64 {
    return report_point_phy_base;
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_xiaomi_input_dev(mut touch_id: i8, mut max_x: i32, mut max_y: i32, mut code: u32) -> *mut input_dev {
    let mut ret: i32 = 0 as i32;
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    static mut name: [[u8; 64]; 2] = [[0 as u8; 64]; 2];
    static mut phys: [[u8; 64]; 2] = [[0 as u8; 64]; 2];
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is invalid\0".as_ptr()) as *const u8), ((b"register_xiaomi_input_dev\0".as_ptr()) as *const u8), (216 as i32), ((touch_id) as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    if (((*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d has been registered\0".as_ptr()) as *const u8), ((b"register_xiaomi_input_dev\0".as_ptr()) as *const u8), (221 as i32), ((touch_id) as i32)) };
            }
        }
        return (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    }
    input_dev = input_allocate_device();
    if (!(!(input_dev).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Failed to allocate input device %d!\0".as_ptr()) as *const u8), ((b"register_xiaomi_input_dev\0".as_ptr()) as *const u8), (228 as i32), ((touch_id) as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    snprintf((((((((&raw mut (name))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (((64 as i32)) as u64), ((b"Xiaomi_Touch_Input_%d\0".as_ptr()) as *const u8), ((touch_id) as i32));
    snprintf((((((((&raw mut (phys))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (((64 as i32)) as u64), ((b"Xiaomi_Touch_Device_%d\0".as_ptr()) as *const u8), ((touch_id) as i32));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: xiaomi allocat !!!,the device is %s, %s, %d, %d\0".as_ptr()) as *const u8), ((b"register_xiaomi_input_dev\0".as_ptr()) as *const u8), (237 as i32), (((((((&raw mut (name))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (((((((&raw mut (phys))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (1730 as i32), code) };
        }
    }
    (*(input_dev)).name = (((((((((&raw mut (name))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8)) as *const u8);
    (*(input_dev)).phys = (((((((((&raw mut (phys))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8)) as *const u8);
    ((*(input_dev)).id).vendor = (((1730 as i32)) as u16);
    ((*(input_dev)).id).product = ((code) as u16);
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((0 as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((0 as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((325 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((325 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((143 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((143 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((354 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((354 as i32)) as u64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64)); } });
    input_mt_init_slots(input_dev, (((10 as i32)) as u32), (((2 as i32)) as u32));
    input_set_abs_params(input_dev, (((53 as i32)) as u32), (0 as i32), max_x, (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((54 as i32)) as u32), (0 as i32), max_y, (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((48 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((49 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
    ret = input_register_device(input_dev);
    if (ret) != 0 {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Failed to register input device\0".as_ptr()) as *const u8), ((b"register_xiaomi_input_dev\0".as_ptr()) as *const u8), (260 as i32)) };
            }
        }
        input_free_device(input_dev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((((((&raw mut (ts_report_mutex))) as *mut mutex)).wrapping_offset((touch_id) as isize))) as *mut mutex), ((b"&ts_report_mutex[touch_id]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize)) = input_dev;
    report_point_mmap_addr_init();
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d success register input dev\0".as_ptr()) as *const u8), ((b"register_xiaomi_input_dev\0".as_ptr()) as *const u8), (267 as i32), ((touch_id) as i32)) };
        }
    }
    return (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn unregister_xiaomi_input_dev(mut touch_id: i8) {
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is invalid\0".as_ptr()) as *const u8), ((b"unregister_xiaomi_input_dev\0".as_ptr()) as *const u8), (278 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    input_dev = (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    if (!(!(input_dev).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: input device is NULL, return\0".as_ptr()) as *const u8), ((b"unregister_xiaomi_input_dev\0".as_ptr()) as *const u8), (285 as i32)) };
            }
        }
        return;
    }
    mutex_lock((((&raw mut (touch_qos_mutex))) as *mut mutex));
    if (*((((&raw mut (touch_qos_added))) as *mut bool)).wrapping_offset((touch_id) as isize)) {
        cpu_latency_qos_remove_request((((((((&raw mut (touch_qos_req))) as *mut pm_qos_request)).wrapping_offset((touch_id) as isize))) as *mut pm_qos_request));
        (*((((&raw mut (touch_qos_added))) as *mut bool)).wrapping_offset((touch_id) as isize)) = ((0 as i32)) != 0;
        (*((((&raw mut (touch_qos_active))) as *mut bool)).wrapping_offset((touch_id) as isize)) = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (touch_qos_mutex))) as *mut mutex));
    input_unregister_device(input_dev);
    (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    {
        let mut any_left: bool = ((0 as i32)) != 0;
        let mut i: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                if (((*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                    any_left = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(any_left)) {
            cancel_work_sync((((&raw mut (touch_boost_work))) as *mut work_struct));
            cancel_delayed_work_sync((((&raw mut (touch_boost_rem_work))) as *mut delayed_work));
            mutex_lock((((&raw mut (touch_freq_qos_mutex))) as *mut mutex));
            if touch_freq_qos_added {
                freq_qos_remove_request((((&raw mut (touch_freq_qos_req))) as *mut freq_qos_request));
                touch_freq_qos_added = ((0 as i32)) != 0;
            }
            mutex_unlock((((&raw mut (touch_freq_qos_mutex))) as *mut mutex));
        }
    }
    report_point_mmap_addr_release();
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d success unregister input dev\0".as_ptr()) as *const u8), ((b"unregister_xiaomi_input_dev\0".as_ptr()) as *const u8), (324 as i32), ((touch_id) as i32)) };
        }
    }
    return;
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_xiaomi_stylus_input_dev(mut touch_id: i8, mut max_x: i32, mut max_y: i32, mut code: u32) -> *mut input_dev {
    let mut ret: i32 = 0 as i32;
    let mut stylus_input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    static mut name: [[u8; 64]; 2] = [[0 as u8; 64]; 2];
    static mut phys: [[u8; 64]; 2] = [[0 as u8; 64]; 2];
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is invalid\0".as_ptr()) as *const u8), ((b"register_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (340 as i32), ((touch_id) as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    if (((*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
        return (*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    }
    stylus_input_dev = input_allocate_device();
    if (!(!(stylus_input_dev).is_null())) {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Failed to allocate input device %d!\0".as_ptr()) as *const u8), ((b"register_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (351 as i32), ((touch_id) as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    snprintf((((((((&raw mut (name))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (((64 as i32)) as u64), ((b"Xiaomi_Touch_Stylus_Input_%d\0".as_ptr()) as *const u8), ((touch_id) as i32));
    snprintf((((((((&raw mut (phys))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (((64 as i32)) as u64), ((b"Xiaomi_Touch_Stylus_Device_%d\0".as_ptr()) as *const u8), ((touch_id) as i32));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: xiaomi allocat !!! the device is %s, %s\0".as_ptr()) as *const u8), ((b"register_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (360 as i32), (((((((&raw mut (name))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8), (((((((&raw mut (phys))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8)) };
        }
    }
    (*(stylus_input_dev)).name = (((((((((&raw mut (name))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8)) as *const u8);
    (*(stylus_input_dev)).phys = (((((((((&raw mut (phys))) as *mut [u8; 64])).wrapping_offset((touch_id) as isize))) as *mut u8)) as *const u8);
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((0 as u64), (((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((0 as u64), (((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((320 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((320 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((143 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((143 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(stylus_input_dev)).propbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).propbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*(stylus_input_dev)).propbit)) as *mut u64)) as *mut u64)); } });
    input_set_abs_params(stylus_input_dev, (0 as u32), (0 as i32), max_x, (0 as i32), (0 as i32));
    input_set_abs_params(stylus_input_dev, (((1 as i32)) as u32), (0 as i32), max_y, (0 as i32), (0 as i32));
    input_set_abs_params(stylus_input_dev, (((24 as i32)) as u32), (0 as i32), (8191 as i32), (0 as i32), (0 as i32));
    input_set_abs_params(stylus_input_dev, (((25 as i32)) as u32), (0 as i32), (1 as i32), (0 as i32), (0 as i32));
    input_set_abs_params(stylus_input_dev, (((26 as i32)) as u32), ((60 as i32)).wrapping_neg(), (60 as i32), (0 as i32), (0 as i32));
    input_set_abs_params(stylus_input_dev, (((27 as i32)) as u32), ((60 as i32)).wrapping_neg(), (60 as i32), (0 as i32), (0 as i32));
    ret = input_register_device(stylus_input_dev);
    if (ret) != 0 {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Failed to register input device\0".as_ptr()) as *const u8), ((b"register_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (381 as i32)) };
            }
        }
        input_free_device(stylus_input_dev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
    (*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize)) = stylus_input_dev;
    report_point_mmap_addr_init();
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d success register input dev\0".as_ptr()) as *const u8), ((b"register_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (388 as i32), ((touch_id) as i32)) };
        }
    }
    return (*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn unregister_xiaomi_stylus_input_dev(mut touch_id: i8) {
    let mut input_dev: *mut input_dev = (*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    if (!(!(input_dev).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: input device is NULL, return\0".as_ptr()) as *const u8), ((b"unregister_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (399 as i32)) };
            }
        }
        return;
    }
    input_unregister_device(input_dev);
    (*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    report_point_mmap_addr_release();
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d success unregister stylus input dev\0".as_ptr()) as *const u8), ((b"unregister_xiaomi_stylus_input_dev\0".as_ptr()) as *const u8), (408 as i32), ((touch_id) as i32)) };
        }
    }
    return;
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_set_evdev_bypass(mut touch_id: i8, mut bypass: bool) {
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut slots: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut slot: i32 = 0 as i32;
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return;
    }
    input_dev = (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    if (!(!(input_dev).is_null())) {
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((((((&raw mut (touch_evdev_bypass))) as *mut bool)).wrapping_offset((touch_id) as isize))) as *mut bool)) as *mut bool)) as *mut bool, bypass);
            }
        }
        return;
    }
    mutex_lock((((((((&raw mut (ts_report_mutex))) as *mut mutex)).wrapping_offset((touch_id) as isize))) as *mut mutex));
    if (((!((*((((&raw mut (touch_evdev_bypass))) as *mut bool)).wrapping_offset((touch_id) as isize))))) && ((((bypass) as i32)) != 0)) {
        slots = (((((((&raw mut (finger_report_point_bitmap))) as *mut u64)).wrapping_offset((touch_id) as isize))) as *mut u64);
        if (((*(slots))) != ((0 as u64))) {
            {
                slot = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = slot; let __nv = (__old).wrapping_add(1); slot = __nv; __old }; }
                    if !({ { let __v: i32 = ((find_next_bit(((slots) as *const u64), (((10 as i32)) as u64), ((slot) as u64))) as i32); slot = __v; __v }; ((slot) < ((10 as i32))) }) { break '__kf_loop_1; }
                    input_mt_slot(input_dev, slot);
                    input_mt_report_slot_state(input_dev, (0 as u32), ((0 as i32)) != 0);
                }
            }
            input_report_key(input_dev, (((330 as i32)) as u32), (0 as i32));
            input_report_key(input_dev, (((325 as i32)) as u32), (0 as i32));
            input_sync(input_dev);
        }
    }
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((((((&raw mut (touch_evdev_bypass))) as *mut bool)).wrapping_offset((touch_id) as isize))) as *mut bool)) as *mut bool)) as *mut bool, bypass);
        }
    }
    mutex_unlock((((((((&raw mut (ts_report_mutex))) as *mut mutex)).wrapping_offset((touch_id) as isize))) as *mut mutex));
}

// source line 454
unsafe extern "C" fn report_finger_event(mut touch_id: i8, mut input_dev: *mut input_dev, mut report_point: *mut hal_report_piont, mut evdev_bypass: bool) -> bool {
    let mut slots: *mut u64 = (((((((&raw mut (finger_report_point_bitmap))) as *mut u64)).wrapping_offset((touch_id) as isize))) as *mut u64);
    let mut slot: i32 = (*((((&raw mut ((*(report_point)).finger).prop)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    if ((((slot) < ((0 as i32)))) || (((slot) >= ((10 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d slot %d out of range, drop point\0".as_ptr()) as *const u8), ((b"report_finger_event\0".as_ptr()) as *const u8), (464 as i32), ((touch_id) as i32), slot) };
            }
        }
        return ((0 as i32)) != 0;
    }
    if evdev_bypass {
        if ((((*(report_point)).finger).point_action) != ((((2 as i32)) as u32))) {
            generic___set_bit(((slot) as u64), ((slots) as *mut u64));
        } else {
            generic___clear_bit(((slot) as u64), ((slots) as *mut u64));
        }
        return ((0 as i32)) != 0;
    }
    if xiaomi_touch_filter_should_suppress(touch_id, slot, ((((*(report_point)).finger).point_action) == ((((2 as i32)) as u32))), ((*(report_point)).finger).x, ((*(report_point)).finger).y, input_abs_get_max(input_dev, (((53 as i32)) as u32)), input_abs_get_max(input_dev, (((54 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((((*(report_point)).finger).point_action) != ((((2 as i32)) as u32))) {
        input_report_key(input_dev, (((330 as i32)) as u32), (1 as i32));
        input_report_key(input_dev, (((325 as i32)) as u32), (1 as i32));
        input_mt_slot(input_dev, slot);
        input_mt_report_slot_state(input_dev, (0 as u32), ((1 as i32)) != 0);
        input_report_abs(input_dev, (((53 as i32)) as u32), ((*(report_point)).finger).x);
        input_report_abs(input_dev, (((54 as i32)) as u32), ((*(report_point)).finger).y);
        input_report_abs(input_dev, (((48 as i32)) as u32), (*((((&raw mut ((*(report_point)).finger).prop)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
        input_report_abs(input_dev, (((49 as i32)) as u32), (*((((&raw mut ((*(report_point)).finger).prop)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)));
        generic___set_bit(((slot) as u64), ((slots) as *mut u64));
    } else {
        input_mt_slot(input_dev, slot);
        input_mt_report_slot_state(input_dev, (0 as u32), ((0 as i32)) != 0);
        generic___clear_bit(((slot) as u64), ((slots) as *mut u64));
    }
    if (((*(slots))) == ((0 as u64))) {
        input_report_key(input_dev, (((330 as i32)) as u32), (0 as i32));
        input_report_key(input_dev, (((325 as i32)) as u32), (0 as i32));
    }
    return ((1 as i32)) != 0;
}

// source line 515
unsafe extern "C" fn report_stylus_event(mut touch_id: i8, mut stylus_input_dev: *mut input_dev, mut report_point: *mut hal_report_piont) -> bool {
    if ((core::ptr::read_unaligned(((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).point_action)) as *const u32)) != ((((2 as i32)) as u32))) {
        input_report_key(stylus_input_dev, (((330 as i32)) as u32), (1 as i32));
        input_report_key(stylus_input_dev, (((320 as i32)) as u32), (1 as i32));
        input_report_abs(stylus_input_dev, (0 as u32), core::ptr::read_unaligned(((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).x)) as *const i32));
        input_report_abs(stylus_input_dev, (((1 as i32)) as u32), core::ptr::read_unaligned(((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).y)) as *const i32));
        input_report_abs(stylus_input_dev, (((24 as i32)) as u32), (*((((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).prop)) as *mut i32)).wrapping_offset(((4 as i32)) as isize)));
        input_report_abs(stylus_input_dev, (((25 as i32)) as u32), (*((((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).prop)) as *mut i32)).wrapping_offset(((3 as i32)) as isize)));
        input_report_abs(stylus_input_dev, (((26 as i32)) as u32), (*((((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).prop)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
        input_report_abs(stylus_input_dev, (((27 as i32)) as u32), (*((((&raw mut (*((hal_report_piont::__fld_ptr_stylus(((report_point) as *mut hal_report_piont))) as *mut __anon_rec_0065574a4db3)).prop)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)));
    } else {
        input_report_abs(stylus_input_dev, (0 as u32), (0 as i32));
        input_report_abs(stylus_input_dev, (((1 as i32)) as u32), (0 as i32));
        input_report_abs(stylus_input_dev, (((24 as i32)) as u32), (0 as i32));
        input_report_abs(stylus_input_dev, (((25 as i32)) as u32), (0 as i32));
        input_report_abs(stylus_input_dev, (((26 as i32)) as u32), (0 as i32));
        input_report_abs(stylus_input_dev, (((27 as i32)) as u32), (0 as i32));
        input_report_key(stylus_input_dev, (((330 as i32)) as u32), (0 as i32));
        input_report_key(stylus_input_dev, (((320 as i32)) as u32), (0 as i32));
    }
    return ((1 as i32)) != 0;
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn report_touch_event(mut touch_id: i8, mut event_count: u8) -> i32 {
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut stylus_input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut event: *mut hal_report_piont = ((report_point_mmap_base) as *mut hal_report_piont);
    let mut finger_reported: bool = ((0 as i32)) != 0;
    let mut stylus_reported: bool = ((0 as i32)) != 0;
    let mut had_finger: bool = false;
    let mut has_finger: bool = false;
    let mut evdev_bypass: bool = false;
    let mut index: i32 = (0 as i32);
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is invalid\0".as_ptr()) as *const u8), ((b"report_touch_event\0".as_ptr()) as *const u8), (563 as i32), ((touch_id) as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if ((event) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_report_piont))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: event memory is NULL\0".as_ptr()) as *const u8), ((b"report_touch_event\0".as_ptr()) as *const u8), (567 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if ((((event_count) as u64)) > ((73 as u64))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: event count %u exceeds %zu point slots, clamp it\0".as_ptr()) as *const u8), ((b"report_touch_event\0".as_ptr()) as *const u8), (573 as i32), ((event_count) as i32), (73 as u64)) };
            }
        }
        event_count = (((73 as u64)) as u8);
    }
    input_dev = (*((((&raw mut (input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    stylus_input_dev = (*((((&raw mut (stylus_input_devs))) as *mut *mut input_dev)).wrapping_offset((touch_id) as isize));
    mutex_lock((((((((&raw mut (ts_report_mutex))) as *mut mutex)).wrapping_offset((touch_id) as isize))) as *mut mutex));
    had_finger = (((*((((&raw mut (finger_report_point_bitmap))) as *mut u64)).wrapping_offset((touch_id) as isize))) != ((0 as u64)));
    evdev_bypass = { {
    {
    }
}
core::ptr::read_volatile(((((((((((&raw mut (touch_evdev_bypass))) as *mut bool)).wrapping_offset((touch_id) as isize))) as *mut bool)) as *const bool)) as *const bool) };
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (((event_count) as i32)))) { break '__kf_loop_1; }
            if ((((*(event).wrapping_offset((index) as isize))).input_style) == ((0 as u32))) {
                if ((input_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                    {
                        if ((current_log_level) >= ((((3 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d input device is empty ,fail to report!\0".as_ptr()) as *const u8), ((b"report_touch_event\0".as_ptr()) as *const u8), (594 as i32), ((touch_id) as i32)) };
                        }
                    }
                    continue '__kf_loop_1;
                }
                { let __old = finger_reported; let __nv = (__old | ((((report_finger_event(touch_id, input_dev, ((((event).wrapping_offset((index) as isize))) as *mut hal_report_piont), evdev_bypass)) as i32)) != 0)); finger_reported = __nv; __nv };
            } else {
                if ((((*(event).wrapping_offset((index) as isize))).input_style) == ((((1 as i32)) as u32))) {
                    if ((stylus_input_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev))) {
                        {
                            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d stylus input device is empty ,fail to report!\0".as_ptr()) as *const u8), ((b"report_touch_event\0".as_ptr()) as *const u8), (603 as i32), ((touch_id) as i32)) };
                            }
                        }
                        continue '__kf_loop_1;
                    }
                    { let __old = stylus_reported; let __nv = (__old | ((((report_stylus_event(touch_id, stylus_input_dev, ((((event).wrapping_offset((index) as isize))) as *mut hal_report_piont))) as i32)) != 0)); stylus_reported = __nv; __nv };
                } else {
                    {
                        if ((current_log_level) >= ((((1 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: input style %d is invalid\0".as_ptr()) as *const u8), ((b"report_touch_event\0".as_ptr()) as *const u8), (610 as i32), ((*(event).wrapping_offset((index) as isize))).input_style) };
                        }
                    }
                }
            }
        }
    }
    if (((((finger_reported) as i32)) != 0) && ((!(evdev_bypass)))) {
        input_sync(input_dev);
    }
    if stylus_reported {
        input_sync(stylus_input_dev);
    }
    has_finger = (((*((((&raw mut (finger_report_point_bitmap))) as *mut u64)).wrapping_offset((touch_id) as isize))) != ((0 as u64)));
    if ((((has_finger) as i32)) != (((had_finger) as i32))) {
        xiaomi_touch_set_finger_qos(touch_id, has_finger);
    }
    mutex_unlock((((((((&raw mut (ts_report_mutex))) as *mut mutex)).wrapping_offset((touch_id) as isize))) as *mut mutex));
    return (0 as i32);
}

