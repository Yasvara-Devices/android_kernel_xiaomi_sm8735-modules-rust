// ===========================================================================
// LAYER 1: Module Core Logic — audio_notifier
// Source: qcom/opensource/audio-kernel/dsp/audio_notifier.c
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
    pub static mut service_early_down: bool = false;
    pub static mut adsp_private: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    pub static mut notifier_ssr_adsp_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(audio_notifier_ssr_adsp_cb);
__init.priority = (0 as i32);
__init } };
    pub static mut notifier_ssr_modem_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(audio_notifier_ssr_modem_cb);
__init.priority = (0 as i32);
__init } };
    pub static mut service_data: [[service_info; 2]; 2] = unsafe { { let mut __init: [[service_info; 2]; 2] = core::mem::zeroed();
__init[0][0].name[0] = 83u8;
__init[0][0].name[1] = 83u8;
__init[0][0].name[2] = 82u8;
__init[0][0].name[3] = 95u8;
__init[0][0].name[4] = 65u8;
__init[0][0].name[5] = 68u8;
__init[0][0].name[6] = 83u8;
__init[0][0].name[7] = 80u8;
__init[0][0].domain_id = (0 as i32);
__init[0][0].state = (0 as i32);
__init[0][0].hook.nb = (((&raw mut (notifier_ssr_adsp_nb))) as *mut notifier_block);
__init[0][1].name[0] = 83u8;
__init[0][1].name[1] = 83u8;
__init[0][1].name[2] = 82u8;
__init[0][1].name[3] = 95u8;
__init[0][1].name[4] = 77u8;
__init[0][1].name[5] = 79u8;
__init[0][1].name[6] = 68u8;
__init[0][1].name[7] = 69u8;
__init[0][1].name[8] = 77u8;
__init[0][1].domain_id = (1 as i32);
__init[0][1].state = (0 as i32);
__init[0][1].hook.nb = (((&raw mut (notifier_ssr_modem_nb))) as *mut notifier_block);
__init[1][0].name[0] = 80u8;
__init[1][0].name[1] = 68u8;
__init[1][0].name[2] = 82u8;
__init[1][0].name[3] = 95u8;
__init[1][0].name[4] = 65u8;
__init[1][0].name[5] = 68u8;
__init[1][0].name[6] = 83u8;
__init[1][0].name[7] = 80u8;
__init[1][0].domain_id = (0 as i32);
__init[1][0].state = ((1 as i32)).wrapping_neg();
__init[1][0].hook.cb = Some(audio_notifier_pdr_adsp_cb);
__init[1][1].name[0] = 73u8;
__init[1][1].name[1] = 78u8;
__init[1][1].name[2] = 86u8;
__init[1][1].name[3] = 65u8;
__init[1][1].name[4] = 76u8;
__init[1][1].name[5] = 73u8;
__init[1][1].name[6] = 68u8;
__init[1][1].state = ((2 as i32)).wrapping_neg();
__init[1][1].hook.nb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init } };
    #[unsafe(no_mangle)]
    pub static mut client_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (client_list))) as *mut list_head);
__init.prev = (((&raw mut (client_list))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut notifier_mutex: mutex = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static adsp_notify_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 112u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 110u8;
__init[0].compatible[11] = 111u8;
__init[0].compatible[12] = 116u8;
__init[0].compatible[13] = 105u8;
__init[0].compatible[14] = 102u8;
__init[0].compatible[15] = 121u8;
__init } };
    pub static mut adsp_notify_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"adsp-notify\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (adsp_notify_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(audio_notify_probe);
__init.remove = Some(audio_notify_remove);
__init } };
}
use __globals::service_early_down;
use __globals::adsp_private;
use __globals::notifier_ssr_adsp_nb;
use __globals::notifier_ssr_modem_nb;
use __globals::service_data;
pub use __globals::client_list;
pub use __globals::notifier_mutex;
use __globals::adsp_notify_dt_match;
use __globals::adsp_notify_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_q6_notifier_dlkm__of__adsp_notify_dt_match\n.set __mod_device_table__kmod_q6_notifier_dlkm__of__adsp_notify_dt_match, adsp_notify_dt_match\n.type __mod_device_table__kmod_q6_notifier_dlkm__of__adsp_notify_dt_match, %object\n.size __mod_device_table__kmod_q6_notifier_dlkm__of__adsp_notify_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, audio_notifier_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, audio_notifier_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_notifier_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_notifier_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_notifier_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_notifier_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_notifier_probe_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_notifier_probe_status ; .previous");

// source line 119
unsafe extern "C" fn audio_notifier_get_default_service(mut domain: i32) -> i32 {
    let mut service: i32 = ((2 as i32)).wrapping_neg();
    match ((domain) as i128) {
        0 => '__kf_sw_1: {
            service = (1 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            service = (0 as i32);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return service;
}

// source line 137
unsafe extern "C" fn audio_notifier_init_service(mut service: i32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((i) as isize))).state) == (((1 as i32)).wrapping_neg())) {
                ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((i) as isize))).state = (0 as i32);
            }
        }
    }
}

// source line 157
unsafe extern "C" fn audio_notifier_is_service_enabled(mut service: i32) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((i) as isize))).state) != (((2 as i32)).wrapping_neg())) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 167
unsafe extern "C" fn audio_notifier_reg_service(mut service: i32, mut domain: i32) -> i32 {
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    let mut curr_state: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut r#priv: *mut adsp_notify_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_notify_private);
    let mut rproc: *mut rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        ret = (0 as i32);
        curr_state = (0 as i32);
        pdev = adsp_private;
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_notify_private);
        r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_notify_private);
        if (!(!(r#priv).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b" %s: Private data get failed\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8));
 };
                }
            }
            return ret;
        }
        rproc = (*(r#priv)).rproc_h;
        match ((service) as i128) {
            0 => '__kf_sw_1: {
                handle = audio_ssr_register((*(rproc)).name, (((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).hook).nb);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                handle = audio_pdr_service_register(((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).domain_id, (((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).hook).cb);
                curr_state = (0 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid service %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8), service) };
}
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            },
        }
        if IS_ERR_OR_NULL(((handle) as *const core::ffi::c_void)) {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: handle is incorrect for service %s\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8)) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).state = curr_state;
        ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).handle = handle;
        { {
}
_printk(((b"\x016%s: service %s is in use\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_service\0".as_ptr()) as *const u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8)) };
        (0 as i32);
    } // label: done
    return ret;
    0 as i32
}

// source line 221
unsafe extern "C" fn audio_notifier_dereg_service(mut service: i32, mut domain: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        match ((service) as i128) {
            0 => '__kf_sw_1: {
                ret = audio_ssr_deregister(((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).handle, (((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).hook).nb);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = audio_pdr_service_deregister(((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).domain_id);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_dereg_service\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid service %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_dereg_service\0".as_ptr()) as *const u8), service) };
}
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            },
        }
        if ((ret) < ((0 as i32))) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_dereg_service\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: deregister failed for service %s, ret %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_dereg_service\0".as_ptr()) as *const u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8), ret) };
}
 };
            break '__lbl_done;
        }
        (0 as i32);
        mutex_lock((((&raw mut (notifier_mutex))) as *mut mutex));
        ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).state = (0 as i32);
        ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        mutex_unlock((((&raw mut (notifier_mutex))) as *mut mutex));
    } // label: done
    return ret;
    0 as i32
}

// source line 259
unsafe extern "C" fn audio_notifier_reg_client_service(mut client_data: *mut client_data, mut service: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut domain: i32 = 0 as i32;
    let mut data: audio_notifier_cb_data = core::mem::zeroed::<audio_notifier_cb_data>();
    '__lbl_done: {
        ret = (0 as i32);
        domain = (*(client_data)).domain;
        match ((service) as i128) {
            0 | 1 => '__kf_sw_1: {
                if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).num_of_clients) == ((0 as i32))) {
                    ret = audio_notifier_reg_service(service, domain);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_reg_client_service\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid service for client %s, service %d, domain %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_client_service\0".as_ptr()) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8), service, domain) };
}
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            },
        }
        if ((ret) < ((0 as i32))) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_reg_client_service\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: service registration failed on service %s for client %s\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_client_service\0".as_ptr()) as *const u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8)) };
}
 };
            break '__lbl_done;
        }
        (*(client_data)).service = service;
        srcu_notifier_chain_register((((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).client_nb_list)) as *mut srcu_notifier_head), (*(client_data)).nb);
        { let __lp = ((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).num_of_clients)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (0 as i32);
        if (((*(client_data)).service) == ((1 as i32))) {
            (data).service = service;
            (data).domain = domain;
            (((*((*(client_data)).nb)).notifier_call).unwrap_unchecked())((*(client_data)).nb, ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).state) as u64), (((((&raw mut (data))) as *mut audio_notifier_cb_data)) as *mut core::ffi::c_void));
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 311
unsafe extern "C" fn audio_notifier_reg_client(mut client_data: *mut client_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut service: i32 = 0 as i32;
    let mut domain: i32 = 0 as i32;
    '__lbl_done: {
        ret = (0 as i32);
        domain = (*(client_data)).domain;
        service = audio_notifier_get_default_service(domain);
        if ((service) < ((0 as i32))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_reg_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: service %d is incorrect\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_client\0".as_ptr()) as *const u8), service) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = service; let __nv = (__old).wrapping_sub(1); service = __nv; __old }; }
                if !(((service) >= ((0 as i32)))) { break '__kf_loop_1; }
                if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).state) == (((1 as i32)).wrapping_neg())) {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_reg_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: failed in client registration to PDR\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_client\0".as_ptr()) as *const u8)) };
}
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).state) < ((0 as i32))) {
                    continue '__kf_loop_1;
                }
                if (((*(client_data)).service) != (((2 as i32)).wrapping_neg())) {
                    continue '__kf_loop_1;
                }
                (0 as i32);
                ret = audio_notifier_reg_client_service(client_data, service);
                if ((ret) < ((0 as i32))) {
                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"audio_notifier_reg_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: client %s failed to register on service %s\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_client\0".as_ptr()) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8)) };
}
 };
                }
            }
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 362
unsafe extern "C" fn audio_notifier_dereg_client(mut client_data: *mut client_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut service: i32 = 0 as i32;
    let mut domain: i32 = 0 as i32;
    '__lbl_done: {
        ret = (0 as i32);
        service = (*(client_data)).service;
        domain = (*(client_data)).domain;
        match (((*(client_data)).service) as i128) {
            0 | 1 => '__kf_sw_1: {
                if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).num_of_clients) == ((1 as i32))) {
                    ret = audio_notifier_dereg_service(service, domain);
                }
                break '__kf_sw_1;
            },
            -2 => '__kf_sw_1: {
                break '__lbl_done;
            },
            _ => '__kf_sw_1: {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_dereg_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid service for client %s, service %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_dereg_client\0".as_ptr()) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8), (*(client_data)).service) };
}
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            },
        }
        if ((ret) < ((0 as i32))) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_dereg_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: deregister failed for client %s on service %s, ret %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_dereg_client\0".as_ptr()) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8), ret) };
}
 };
            break '__lbl_done;
        }
        ret = srcu_notifier_chain_unregister((((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).client_nb_list)) as *mut srcu_notifier_head), (*(client_data)).nb);
        if ((ret) < ((0 as i32))) {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"audio_notifier_dereg_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: srcu_notifier_chain_unregister failed, ret %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_dereg_client\0".as_ptr()) as *const u8), ret) };
}
 };
            break '__lbl_done;
        }
        (0 as i32);
        (*(client_data)).service = ((2 as i32)).wrapping_neg();
        if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).num_of_clients) > ((0 as i32))) {
            { let __lp = ((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).num_of_clients)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 410
unsafe extern "C" fn audio_notifier_reg_all_clients() {
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut client_data: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut ret: i32 = 0 as i32;
    {
        { { let __v: *mut list_head = (*((((&raw mut (client_list))) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
            if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut (client_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            client_data = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut client_data) };
            ret = audio_notifier_reg_client(client_data);
            if ((ret) < ((0 as i32))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_reg_all_clients\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: audio_notifier_reg_client failed for client %s, \t\t\t\tret %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_reg_all_clients\0".as_ptr()) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8), ret) };
}
 };
            }
        }
    }
}

// source line 427
unsafe extern "C" fn audio_notifier_convert_opcode(mut opcode: u64, mut notifier_opcode: *mut u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((opcode) as i128) {
        2 | 805306367 => '__kf_sw_1: {
            (*(notifier_opcode)) = (0 as u64);
            if ((opcode) == ((((805306367 as i32)) as u64))) {
                service_early_down = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 | 536870911 => '__kf_sw_1: {
            (*(notifier_opcode)) = (((1 as i32)) as u64);
            break '__kf_sw_1;
        },
        268435455 => '__kf_sw_1: {
            if (!(service_early_down)) {
                (*(notifier_opcode)) = (0 as u64);
            } else {
                service_early_down = ((0 as i32)) != 0;
                ret = ((22 as i32)).wrapping_neg();
                { {
}
_printk(((b"\x016%s: Early down aleady handled %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_convert_opcode\0".as_ptr()) as *const u8), ((service_early_down) as i32)) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 462
unsafe extern "C" fn audio_notifier_service_cb(mut opcode: u64, mut service: i32, mut domain: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut notifier_opcode: u64 = 0 as u64;
    let mut data: audio_notifier_cb_data = core::mem::zeroed::<audio_notifier_cb_data>();
    if ((audio_notifier_convert_opcode(opcode, (((&raw mut (notifier_opcode))) as *mut u64))) < ((0 as i32))) {
        return (1 as i32);
    }
    (data).service = service;
    (data).domain = domain;
    { {
}
_printk(((b"\x016%s: service %s, opcode 0x%lx\n\0".as_ptr()) as *const u8), ((b"audio_notifier_service_cb\0".as_ptr()) as *const u8), (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8), notifier_opcode) };
    mutex_lock((((&raw mut (notifier_mutex))) as *mut mutex));
    ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).state = ((notifier_opcode) as i32);
    ret = srcu_notifier_call_chain((((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).client_nb_list)) as *mut srcu_notifier_head), notifier_opcode, (((((&raw mut (data))) as *mut audio_notifier_cb_data)) as *mut core::ffi::c_void));
    mutex_unlock((((&raw mut (notifier_mutex))) as *mut mutex));
    if ((ret) < ((0 as i32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_service_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: srcu_notifier_call_chain returned %d, service %s, \t\t\topcode 0x%lx\n\0".as_ptr()) as *const u8), ((b"audio_notifier_service_cb\0".as_ptr()) as *const u8), ret, (((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((service) as isize))) as *mut service_info)).wrapping_offset((domain) as isize))).name)) as *const u8), notifier_opcode) };
}
 };
    }
    return (1 as i32);
}

// source line 493
unsafe extern "C" fn audio_notifier_pdr_adsp_cb(mut status: i32, mut service_name: *mut u8, mut r#priv: *mut core::ffi::c_void) {
    audio_notifier_service_cb(((status) as u64), (1 as i32), (0 as i32));
}

// source line 498
unsafe extern "C" fn audio_notifier_ssr_adsp_cb(mut this: *mut notifier_block, mut opcode: u64, mut data: *mut core::ffi::c_void) -> i32 {
    return audio_notifier_service_cb(opcode, (0 as i32), (0 as i32));
}

// source line 506
unsafe extern "C" fn audio_notifier_ssr_modem_cb(mut this: *mut notifier_block, mut opcode: u64, mut data: *mut core::ffi::c_void) -> i32 {
    return audio_notifier_service_cb(opcode, (0 as i32), (1 as i32));
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_notifier_deregister(mut client_name: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ret2: i32 = 0 as i32;
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut client_data: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    '__lbl_done: {
        ret = (0 as i32);
        client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
        if ((client_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_deregister\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: client_name is NULL\n\0".as_ptr()) as *const u8), ((b"audio_notifier_deregister\0".as_ptr()) as *const u8)) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        {
            { { let __v: *mut list_head = (*((((&raw mut (client_list))) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                if !((!((list_is_head(((ptr) as *const list_head), (((((&raw mut (client_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                client_data = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut client_data) };
                if (!((strcmp(((client_name) as *const u8), (((((&raw mut (*(client_data)).client_name)) as *mut u8)) as *const u8))) != 0)) {
                    ret2 = audio_notifier_dereg_client(client_data);
                    if ((ret2) < ((0 as i32))) {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_deregister\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: audio_notifier_dereg_client failed, \t\t\t\t\tret %d\n, service %d, domain %d\0".as_ptr()) as *const u8), ((b"audio_notifier_deregister\0".as_ptr()) as *const u8), ret2, (*(client_data)).service, (*(client_data)).domain) };
}
 };
                        ret = ret2;
                        continue '__kf_loop_1;
                    }
                    list_del((((&raw mut (*(client_data)).list)) as *mut list_head));
                    kfree(((client_data) as *const core::ffi::c_void));
                }
            }
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_notifier_register(mut client_name: *mut u8, mut domain: i32, mut nb: *mut notifier_block) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut client_data: *mut client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        if ((client_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notifier_register\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: client_name is NULL\n\0".as_ptr()) as *const u8), ((b"audio_notifier_register\0".as_ptr()) as *const u8)) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        } else {
            if ((nb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block))) {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"audio_notifier_register\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Notifier block is NULL\n\0".as_ptr()) as *const u8), ((b"audio_notifier_register\0".as_ptr()) as *const u8)) };
}
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            }
        }
        client_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut client_data);
        if ((client_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_data))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        INIT_LIST_HEAD((((&raw mut (*(client_data)).list)) as *mut list_head));
        (*(client_data)).nb = nb;
        sized_strscpy((((&raw mut (*(client_data)).client_name)) as *mut u8), ((client_name) as *const u8), (20 as u64));
        (*(client_data)).service = ((2 as i32)).wrapping_neg();
        (*(client_data)).domain = domain;
        mutex_lock((((&raw mut (notifier_mutex))) as *mut mutex));
        ret = audio_notifier_reg_client(client_data);
        if ((ret) < ((0 as i32))) {
            mutex_unlock((((&raw mut (notifier_mutex))) as *mut mutex));
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"audio_notifier_register\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: audio_notifier_reg_client for client %s failed ret = %d\n\0".as_ptr()) as *const u8), ((b"audio_notifier_register\0".as_ptr()) as *const u8), (((&raw mut (*(client_data)).client_name)) as *mut u8), ret) };
}
 };
            kfree(((client_data) as *const core::ffi::c_void));
            break '__lbl_done;
        }
        list_add_tail((((&raw mut (*(client_data)).list)) as *mut list_head), (((&raw mut (client_list))) as *mut list_head));
        mutex_unlock((((&raw mut (notifier_mutex))) as *mut mutex));
    } // label: done
    return ret;
    0 as i32
}

// source line 592
unsafe extern "C" fn audio_notifier_subsys_init() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (notifier_mutex))) as *mut mutex), ((b"&notifier_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                    if ((((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((i) as isize))) as *mut service_info)).wrapping_offset((j) as isize))).state) <= (((2 as i32)).wrapping_neg())) {
                        continue '__kf_loop_2;
                    }
                    srcu_init_notifier_head((((&raw mut ((*((((((((&raw mut (service_data))) as *mut [service_info; 2])).wrapping_offset((i) as isize))) as *mut service_info)).wrapping_offset((j) as isize))).client_nb_list)) as *mut srcu_notifier_head));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 610
unsafe extern "C" fn audio_notifier_late_init() -> i32 {
    mutex_lock((((&raw mut (notifier_mutex))) as *mut mutex));
    if (!(audio_notifier_is_service_enabled((1 as i32)))) {
        audio_notifier_reg_all_clients();
    }
    mutex_unlock((((&raw mut (notifier_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_notifier_probe_status() -> bool {
    let mut r#priv: *mut adsp_notify_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_notify_private);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    '__lbl_exit: {
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_notify_private);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
        if (!(!(adsp_private).is_null())) {
            break '__lbl_exit;
        }
        pdev = adsp_private;
        r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_notify_private);
        if (!(!(r#priv).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b" %s: Private data get failed\n\0".as_ptr()) as *const u8), ((b"audio_notifier_probe_status\0".as_ptr()) as *const u8));
 };
            break '__lbl_exit;
        }
        if (*(r#priv)).notifier_probe_complete {
            {  };
            return ((1 as i32)) != 0;
        }
    } // label: exit
    return ((0 as i32)) != 0;
    false
}

// source line 648
unsafe extern "C" fn audio_notify_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut r#priv: *mut adsp_notify_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_notify_private);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut size: i32 = 0 as i32;
    let mut rproc_phandle: u32 = 0 as u32;
    adsp_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    r#priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (16u64), (3264 as u32))) as *mut adsp_notify_private);
    if (!(!(r#priv).is_null())) {
        ret = ((12 as i32)).wrapping_neg();
        return ret;
    }
    (*(r#priv)).notifier_probe_complete = ((0 as i32)) != 0;
    platform_set_drvdata(pdev, ((r#priv) as *mut core::ffi::c_void));
    prop = of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rproc-handle\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32));
    if (!(!(prop).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Missing remotproc handle\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    rproc_phandle = __be32_to_cpup((((*(prop)).value) as *const u32));
    (*(r#priv)).rproc_h = rproc_get_by_phandle(rproc_phandle);
    if (!(!((*(r#priv)).rproc_h).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"audio_notify_probe\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"remotproc handle NULL\n\0".as_ptr()) as *const u8));
 };
            }
        }
        ret = ((517 as i32)).wrapping_neg();
        return ret;
    }
    adsp_private = pdev;
    audio_notifier_subsys_init();
    audio_notifier_init_service((1 as i32));
    audio_notifier_late_init();
    (*(r#priv)).notifier_probe_complete = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 691
unsafe extern "C" fn audio_notify_remove(mut pdev: *mut platform_device) {
}

// source line 712
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn audio_notifier_init() -> i32 {
    return __platform_driver_register((((&raw mut (adsp_notify_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"q6_notifier_dlkm\0".as_ptr()) as *const u8));
}

// source line 718
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn audio_notifier_exit() {
    platform_driver_unregister((((&raw mut (adsp_notify_driver))) as *mut platform_driver));
}

