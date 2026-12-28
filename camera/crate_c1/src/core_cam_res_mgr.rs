// ===========================================================================
// LAYER 1: Module Core Logic — cam_res_mgr
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_res_mgr/cam_res_mgr.c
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
    pub static mut cam_res: *mut cam_res_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_res_mgr);
    pub static cam_res_mgr_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_res_mgr_component_bind);
__init.unbind = Some(cam_res_mgr_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_res_mgr_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 101u8;
__init[0].compatible[11] = 115u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 109u8;
__init[0].compatible[14] = 103u8;
__init[0].compatible[15] = 114u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_res_mgr_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_res_mgr_probe);
__init.remove = Some(cam_res_mgr_remove);
__init.driver.name = ((b"cam_res_mgr\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_res_mgr_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cam_res;
use __globals::cam_res_mgr_component_ops;
use __globals::cam_res_mgr_dt_match;
pub use __globals::cam_res_mgr_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_res_mgr_dt_match\n.set __mod_device_table__kmod_camera__of__cam_res_mgr_dt_match, cam_res_mgr_dt_match\n.type __mod_device_table__kmod_camera__of__cam_res_mgr_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_res_mgr_dt_match, 400");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_led_trigger_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_led_trigger_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_led_trigger_unregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_led_trigger_unregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_led_trigger_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_led_trigger_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_util_get_idx_from_shared_pctrl_gpio: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_util_get_idx_from_shared_pctrl_gpio ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_util_get_idx_from_shared_gpio: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_util_get_idx_from_shared_gpio ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_util_shared_gpio_check_hold: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_util_shared_gpio_check_hold ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_gpio_request: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_gpio_request ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_util_check_if_gpio_is_shared: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_util_check_if_gpio_is_shared ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_gpio_free_arry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_gpio_free_arry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_gpio_get_value: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_gpio_get_value ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_res_mgr_gpio_set_value: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_res_mgr_gpio_set_value ; .previous");

// source line 22
unsafe extern "C" fn cam_res_mgr_free_res() {
    let mut dev_res: *mut cam_dev_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dev_res);
    let mut dev_temp: *mut cam_dev_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dev_res);
    let mut gpio_res: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    let mut gpio_temp: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    let mut flash_res: *mut cam_flash_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_res);
    let mut flash_temp: *mut cam_flash_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_res);
    if (!(!(cam_res).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    {
        { { let __v: *mut cam_gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_gpio_res = gpio_temp; gpio_res = __v; __v }; { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                { { let __v: *mut cam_dev_res = { {
}
((((((((*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) }; dev_res = __v; __v }; { let __v: *mut cam_dev_res = { {
}
(((((((((*(dev_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) }; dev_temp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_dev_res = dev_temp; dev_res = __v; __v }; { let __v: *mut cam_dev_res = { {
}
(((((((((*(dev_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) }; dev_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(dev_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del_init((((&raw mut (*(dev_res)).list)) as *mut list_head));
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((dev_res) as *const core::ffi::c_void)); } } else { { kvfree(((dev_res) as *const core::ffi::c_void)); } });
                }
            }
            list_del_init((((&raw mut (*(gpio_res)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((gpio_res) as *const core::ffi::c_void)); } } else { { kvfree(((gpio_res) as *const core::ffi::c_void)); } });
        }
    }
    mutex_unlock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    {
        { { let __v: *mut cam_flash_res = { {
}
((((((((*((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) }; flash_res = __v; __v }; { let __v: *mut cam_flash_res = { {
}
(((((((((*(flash_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) }; flash_temp = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_flash_res = flash_temp; flash_res = __v; __v }; { let __v: *mut cam_flash_res = { {
}
(((((((((*(flash_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) }; flash_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(flash_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            list_del_init((((&raw mut (*(flash_res)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((flash_res) as *const core::ffi::c_void)); } } else { { kvfree(((flash_res) as *const core::ffi::c_void)); } });
        }
    }
    mutex_unlock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_led_trigger_register(mut name: *const u8, mut tp: *mut *mut led_trigger) {
    let mut found: bool = ((0 as i32)) != 0;
    let mut flash_res: *mut cam_flash_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_res);
    if (!(!(cam_res).is_null())) {
        led_trigger_register_simple(name, tp);
        return;
    }
    mutex_lock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    {
        flash_res = { {
}
((((((((*((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_flash_res = { {
}
(((((((((*(flash_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) }; flash_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(flash_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((*(flash_res)).name, name)) != 0)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    if found {
        (*(tp)) = (*(flash_res)).trigger;
    } else {
        flash_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_res_mgr_led_trigger_register\0".as_ptr()) as *const u8), (79 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_flash_res);
        if (!(!(flash_res).is_null())) {
            { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_led_trigger_register\0".as_ptr()) as *const u8), (83 as i32), ((b"Failed to malloc memory for flash_res:%s\0".as_ptr()) as *const u8), name);
 };
            (*(tp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut led_trigger);
            return;
        }
        led_trigger_register_simple(name, tp);
        INIT_LIST_HEAD((((&raw mut (*(flash_res)).list)) as *mut list_head));
        (*(flash_res)).trigger = (*(tp));
        (*(flash_res)).name = name;
        mutex_lock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
        list_add_tail((((&raw mut (*(flash_res)).list)) as *mut list_head), (((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head));
        mutex_unlock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    }
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_led_trigger_unregister(mut tp: *mut led_trigger) {
    let mut found: bool = ((0 as i32)) != 0;
    let mut flash_res: *mut cam_flash_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_res);
    if (!(!(cam_res).is_null())) {
        led_trigger_unregister_simple(tp);
        return;
    }
    mutex_lock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    {
        flash_res = { {
}
((((((((*((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_flash_res = { {
}
(((((((((*(flash_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) }; flash_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(flash_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(flash_res)).trigger) == (tp)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if found {
        led_trigger_unregister_simple(tp);
        list_del_init((((&raw mut (*(flash_res)).list)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((flash_res) as *const core::ffi::c_void)); } } else { { kvfree(((flash_res) as *const core::ffi::c_void)); } });
    }
    mutex_unlock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_led_trigger_event(mut trig: *mut led_trigger, mut brightness: u32) {
    let mut found: bool = ((0 as i32)) != 0;
    let mut flash_res: *mut cam_flash_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_res);
    if (!(!(cam_res).is_null())) {
        led_trigger_event(trig, brightness);
        return;
    }
    mutex_lock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    {
        flash_res = { {
}
((((((((*((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_flash_res = { {
}
(((((((((*(flash_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_flash_res) }; flash_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(flash_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(flash_res)).trigger) == (trig)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex));
    if found {
        led_trigger_event(trig, brightness);
    }
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_util_get_idx_from_shared_pctrl_gpio(mut gpio: u32) -> i32 {
    let mut index: i32 = (0 as i32);
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(dt)).num_shared_pctrl_gpio))) { break '__kf_loop_1; }
            if ((gpio) == ((*((((&raw mut (*(dt)).shared_pctrl_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((index) == ((*(dt)).num_shared_pctrl_gpio)) {
        return ((22 as i32)).wrapping_neg();
    }
    return index;
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_util_get_idx_from_shared_gpio(mut gpio: u32) -> i32 {
    let mut index: i32 = (0 as i32);
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(dt)).num_shared_gpio))) { break '__kf_loop_1; }
            if ((gpio) == ((*((((&raw mut (*(dt)).shared_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((index) == ((*(dt)).num_shared_gpio)) {
        return ((22 as i32)).wrapping_neg();
    }
    return index;
}

// source line 196
unsafe extern "C" fn cam_res_mgr_gpio_is_in_shared_pctrl_gpio(mut gpio: u32) -> bool {
    let mut index: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(dt)).num_shared_pctrl_gpio))) { break '__kf_loop_1; }
            if ((gpio) == ((*((((&raw mut (*(dt)).shared_pctrl_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return found;
}

// source line 213
unsafe extern "C" fn cam_res_mgr_gpio_is_in_shared_gpio(mut gpio: u32) -> bool {
    let mut index: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(dt)).num_shared_gpio))) { break '__kf_loop_1; }
            if ((gpio) == ((*((((&raw mut (*(dt)).shared_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return found;
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_util_shared_gpio_check_hold(mut gpio: u32) -> i32 {
    let mut index: i32 = (0 as i32);
    let mut dev_num: i32 = (0 as i32);
    let mut list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut gpio_res: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    let mut dt: *mut cam_res_mgr_dt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_res_mgr_dt);
    let mut is_shared_gpio: bool = ((0 as i32)) != 0;
    let mut is_shared_pctrl_gpio: bool = ((0 as i32)) != 0;
    if (!(!(cam_res).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (241 as i32), ((b"res mgr is not initilized\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    if (!((*(cam_res)).shared_gpio_enabled)) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (246 as i32), ((b"Res_mgr is not sharing any gpios\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    is_shared_gpio = cam_res_mgr_gpio_is_in_shared_gpio(gpio);
    is_shared_pctrl_gpio = cam_res_mgr_gpio_is_in_shared_pctrl_gpio(gpio);
    if (((((is_shared_gpio) as i32)) != 0) && ((((is_shared_pctrl_gpio) as i32)) != 0)) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (259 as i32), ((b"gpio %u cannot be shared between pinctrl and gpio\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if is_shared_gpio {
        index = cam_res_mgr_util_get_idx_from_shared_gpio(gpio);
        if ((index) < ((0 as i32))) {
            { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (267 as i32), ((b"Gpio%u not found in shared gpio list\0".as_ptr()) as *const u8), gpio);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(gpio_res)).gpio) == ((*((((&raw mut (*(dt)).shared_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                    {
                        list = (*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next;
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
                            if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            { let __old = dev_num; let __nv = (__old).wrapping_add(1); dev_num = __nv; __old };
                        }
                    }
                    if ((dev_num) >= ((2 as i32))) {
                        return (1 as i32);
                    }
                }
            }
        }
    }
    if is_shared_pctrl_gpio {
        index = cam_res_mgr_util_get_idx_from_shared_pctrl_gpio(gpio);
        if ((index) < ((0 as i32))) {
            { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (291 as i32), ((b"gpio%u not found in shared pctrl gpio list\0".as_ptr()) as *const u8), gpio);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                if (((*(gpio_res)).gpio) == ((*((((&raw mut (*(dt)).shared_pctrl_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                    {
                        list = (*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next;
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
                            if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                            { let __old = dev_num; let __nv = (__old).wrapping_add(1); dev_num = __nv; __old };
                        }
                    }
                    if ((dev_num) >= ((2 as i32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (304 as i32), ((b"gpio: %u needs to hold\0".as_ptr()) as *const u8), gpio);
 };
}
 };
                        return (1 as i32);
                    }
                }
            }
        }
    }
    {
        index = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(dt)).num_shared_gpio))) { break '__kf_loop_5; }
            {
                gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
                    if (((*(gpio_res)).gpio) == ((*((((&raw mut (*(dt)).shared_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                        {
                            list = (*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next;
                            let mut __kf_first_7: bool = true;
                            '__kf_loop_7: loop {
                                if __kf_first_7 { __kf_first_7 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
                                if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_7; }
                                { let __old = dev_num; let __nv = (__old).wrapping_add(1); dev_num = __nv; __old };
                            }
                        }
                        if ((dev_num) >= ((2 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (322 as i32), ((b"gpio: %u needs to hold\0".as_ptr()) as *const u8), gpio);
 };
}
 };
                            return (1 as i32);
                        }
                    }
                }
            }
        }
    }
    {
        index = (0 as i32);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((*(dt)).num_shared_pctrl_gpio))) { break '__kf_loop_8; }
            {
                gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
                let mut __kf_first_9: bool = true;
                '__kf_loop_9: loop {
                    if __kf_first_9 { __kf_first_9 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_9; }
                    if (((*(gpio_res)).gpio) == ((*((((&raw mut (*(dt)).shared_pctrl_gpio)) as *mut u32)).wrapping_offset((index) as isize)))) {
                        {
                            list = (*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next;
                            let mut __kf_first_10: bool = true;
                            '__kf_loop_10: loop {
                                if __kf_first_10 { __kf_first_10 = false; } else { { let __v: *mut list_head = (*(list)).next; list = __v; __v }; }
                                if !((!((list_is_head(((list) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_10; }
                                { let __old = dev_num; let __nv = (__old).wrapping_add(1); dev_num = __nv; __old };
                            }
                        }
                        if ((dev_num) >= ((2 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (340 as i32), ((b"gpio: %u needs to hold\0".as_ptr()) as *const u8), gpio);
 };
}
 };
                            return (1 as i32);
                        }
                    }
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_shared_gpio_check_hold\0".as_ptr()) as *const u8), (347 as i32), ((b"gpio: %u can free the resource\0".as_ptr()) as *const u8), gpio);
 };
}
 };
    return (2 as i32);
}

// source line 352
unsafe extern "C" fn cam_res_mgr_shared_pinctrl_select_state(mut idx: i32, mut active: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(cam_res).is_null()))) || ((!((*(cam_res)).shared_gpio_enabled)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_shared_pinctrl_select_state\0".as_ptr()) as *const u8), (358 as i32), ((b"Not support shared gpio.\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    if ((((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).pstatus) == ((((3 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_shared_pinctrl_select_state\0".as_ptr()) as *const u8), (363 as i32), ((b"The shared pinctrl alerady been put.!\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    if (((((active) as i32)) != 0) && (((((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).pstatus) != ((((1 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_shared_pinctrl_select_state\0".as_ptr()) as *const u8), (371 as i32), ((b"pinctrl select state to active for the shared_pctrl_gpio idx: %d\0".as_ptr()) as *const u8), idx);
 };
}
 };
        rc = pinctrl_select_state((*(cam_res)).pinctrl, ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).active);
        ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).pstatus = (((1 as i32)) as u32);
    } else {
        if (((!(active))) && (((((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).pstatus) == ((((1 as i32)) as u32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_shared_pinctrl_select_state\0".as_ptr()) as *const u8), (379 as i32), ((b"pinctrl select state to suspend for the shared_pctrl_gpio idx: %d\0".as_ptr()) as *const u8), idx);
 };
}
 };
            rc = pinctrl_select_state((*(cam_res)).pinctrl, ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).suspend);
            ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((idx) as isize))).pstatus = (((2 as i32)) as u32);
        }
    }
    return rc;
}

// source line 388
unsafe extern "C" fn cam_res_mgr_add_device(mut dev: *mut device, mut gpio_res: *mut cam_gpio_res) -> i32 {
    let mut dev_res: *mut cam_dev_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dev_res);
    dev_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_res_mgr_add_device\0".as_ptr()) as *const u8), (393 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_dev_res);
    if (!(!(dev_res).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(dev_res)).dev = dev;
    INIT_LIST_HEAD((((&raw mut (*(dev_res)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(dev_res)).list)) as *mut list_head), (((&raw mut (*(gpio_res)).dev_list)) as *mut list_head));
    return (0 as i32);
}

// source line 404
unsafe extern "C" fn cam_res_mgr_find_if_gpio_in_list(mut gpio: u32) -> *mut cam_gpio_res {
    let mut gpio_res: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    {
        gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((gpio) == ((*(gpio_res)).gpio)) {
                return gpio_res;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
}

// source line 416
unsafe extern "C" fn __cam_res_mgr_find_if_gpio_is_shared(mut gpio: u32) -> bool {
    let mut found_in_shared_gpio: bool = ((0 as i32)) != 0;
    let mut found_in_shared_pctrl_gpio: bool = ((0 as i32)) != 0;
    found_in_shared_gpio = cam_res_mgr_gpio_is_in_shared_gpio(gpio);
    found_in_shared_pctrl_gpio = cam_res_mgr_gpio_is_in_shared_pctrl_gpio(gpio);
    if (((((found_in_shared_pctrl_gpio) as i32)) != 0) && ((((found_in_shared_gpio) as i32)) != 0)) {
        { cam_print_log((3 as i32), (21 as i32), (2 as i32), ((b"__cam_res_mgr_find_if_gpio_is_shared\0".as_ptr()) as *const u8), (428 as i32), ((b"gpio: %u cannot be shared in both list\0".as_ptr()) as *const u8), gpio);
 };
        return ((0 as i32)) != 0;
    }
    if (((((found_in_shared_pctrl_gpio) as i32)) != 0) || ((((found_in_shared_gpio) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_gpio_request(mut dev: *mut device, mut gpio: u32, mut flags: u64, mut label: *const u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev_found: bool = false;
    let mut gpio_found: bool = false;
    let mut pctrl_idx: i32 = 0 as i32;
    let mut gpio_res: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut dev_res: *mut cam_dev_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dev_res);
    '__lbl_end: {
        rc = (0 as i32);
        dev_found = ((0 as i32)) != 0;
        gpio_found = ((0 as i32)) != 0;
        pctrl_idx = ((1 as i32)).wrapping_neg();
        gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
        mutex_lock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
        if ((!(cam_res).is_null()) && (((((*(cam_res)).shared_gpio_enabled) as i32)) != 0)) {
            gpio_res = cam_res_mgr_find_if_gpio_in_list(gpio);
            if ((gpio_res) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res))) {
                gpio_found = ((0 as i32)) != 0;
            } else {
                gpio_found = ((1 as i32)) != 0;
            }
        }
        if (!(gpio_found)) {
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (465 as i32), ((b"gpio: %u not found in gpio_res list\0".as_ptr()) as *const u8), gpio);
 };
}
 };
            rc = gpio_request_one(gpio, flags, label);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (469 as i32), ((b"gpio %d:%s request fails rc = %d\0".as_ptr()) as *const u8), gpio, label, rc);
 };
                break '__lbl_end;
            }
            gpio_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((40u64), (3264 as u32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (473 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_gpio_res);
            if (!(!(gpio_res).is_null())) {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (475 as i32), ((b"Not Enough Mem\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(gpio_res)).gpio = gpio;
            (*(gpio_res)).power_on_count = (0 as i32);
            INIT_LIST_HEAD((((&raw mut (*(gpio_res)).list)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head));
            list_add_tail((((&raw mut (*(gpio_res)).list)) as *mut list_head), (((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head));
        }
        if (((((((!(gpio_found))) && (!(cam_res).is_null()))) && (((((*(cam_res)).shared_gpio_enabled) as i32)) != 0))) && ((((((cam_res_mgr_gpio_is_in_shared_gpio(gpio)) as i32)) != 0) || ((((cam_res_mgr_gpio_is_in_shared_pctrl_gpio(gpio)) as i32)) != 0)))) {
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (497 as i32), ((b"gpio: %u is shared\0".as_ptr()) as *const u8), gpio);
 };
}
 };
            gpio_res = cam_res_mgr_find_if_gpio_in_list(gpio);
            if (!(!(gpio_res).is_null())) {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (501 as i32), ((b"gpio: %u not found\0".as_ptr()) as *const u8), gpio);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            rc = cam_res_mgr_add_device(dev, gpio_res);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (509 as i32), ((b"add device to gpio res list failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_end;
            }
        }
        if (((((((!(gpio_found))) && (!(cam_res).is_null()))) && (((((*(cam_res)).shared_gpio_enabled) as i32)) != 0))) && ((((cam_res_mgr_gpio_is_in_shared_pctrl_gpio(gpio)) as i32)) != 0)) {
            pctrl_idx = cam_res_mgr_util_get_idx_from_shared_pctrl_gpio(gpio);
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (521 as i32), ((b"shared_pctrl_gpio is at idx: %d\0".as_ptr()) as *const u8), pctrl_idx);
 };
}
 };
            if ((pctrl_idx) < ((0 as i32))) {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (524 as i32), ((b"pctrl_gpio: %u not found\0".as_ptr()) as *const u8), gpio);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cam_res_mgr_shared_pinctrl_select_state(pctrl_idx, ((1 as i32)) != 0);
        }
        if (((((((gpio_found) as i32)) != 0) && (!(cam_res).is_null()))) && (((((*(cam_res)).shared_gpio_enabled) as i32)) != 0)) {
            dev_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dev_res);
            {
                dev_res = { {
}
((((((((*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dev_res = { {
}
(((((((((*(dev_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) }; dev_res = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(dev_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(dev_res)).dev) == (dev)) {
                        dev_found = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            if (!(dev_found)) {
                rc = cam_res_mgr_add_device(dev, gpio_res);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_request\0".as_ptr()) as *const u8), (549 as i32), ((b"add device to gpio res list failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_util_check_if_gpio_is_shared(mut gpio_tbl: *mut gpio, mut size: u8) -> bool {
    let mut i: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(cam_res).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_check_if_gpio_is_shared\0".as_ptr()) as *const u8), (568 as i32), ((b"cam_res data is not avaialbe\0".as_ptr()) as *const u8));
 };
}
 };
        return ((0 as i32)) != 0;
    }
    if (!((*(cam_res)).shared_gpio_enabled)) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_util_check_if_gpio_is_shared\0".as_ptr()) as *const u8), (573 as i32), ((b"shared gpio support is not enabled\0".as_ptr()) as *const u8));
 };
}
 };
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((size) as i32)))) { break '__kf_loop_1; }
            found = __cam_res_mgr_find_if_gpio_is_shared(((*(gpio_tbl).wrapping_offset((i) as isize))).gpio);
            if found {
                return found;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 587
unsafe extern "C" fn cam_res_mgr_gpio_free(mut dev: *mut device, mut gpio: u32) {
    let mut gpio_found: bool = ((0 as i32)) != 0;
    let mut gpio_res: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    let mut is_shared_pctrl_gpio: bool = ((0 as i32)) != 0;
    let mut pctrl_idx: i32 = ((1 as i32)).wrapping_neg();
    is_shared_pctrl_gpio = cam_res_mgr_gpio_is_in_shared_pctrl_gpio(gpio);
    if (!(!(cam_res).is_null())) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_free\0".as_ptr()) as *const u8), (598 as i32), ((b"cam_res data is not avaialbe\0".as_ptr()) as *const u8));
 };
        return;
    }
    mutex_lock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    {
        gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((gpio) == ((*(gpio_res)).gpio)) {
                gpio_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (((((((gpio_found) as i32)) != 0) && (!(cam_res).is_null()))) && (((((*(cam_res)).shared_gpio_enabled) as i32)) != 0)) {
        let mut dev_res: *mut cam_dev_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dev_res);
        {
            dev_res = { {
}
((((((((*((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cam_dev_res = { {
}
(((((((((*(dev_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dev_res) }; dev_res = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(dev_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (((*(dev_res)).dev) == (dev)) {
                    list_del_init((((&raw mut (*(dev_res)).list)) as *mut list_head));
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((dev_res) as *const core::ffi::c_void)); } } else { { kvfree(((dev_res) as *const core::ffi::c_void)); } });
                    break '__kf_loop_2;
                }
            }
        }
    }
    if (((((gpio_found) as i32)) != 0) && ((list_empty((((((&raw mut (*(gpio_res)).dev_list)) as *mut list_head)) as *const list_head))) != 0)) {
        if is_shared_pctrl_gpio {
            pctrl_idx = cam_res_mgr_util_get_idx_from_shared_pctrl_gpio(gpio);
            if ((pctrl_idx) >= ((0 as i32))) {
                cam_res_mgr_shared_pinctrl_select_state(pctrl_idx, ((0 as i32)) != 0);
            } else {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_free\0".as_ptr()) as *const u8), (633 as i32), ((b"invalid pinctrl idx: %d\0".as_ptr()) as *const u8), pctrl_idx);
 };
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_free\0".as_ptr()) as *const u8), (637 as i32), ((b"freeing gpio: %u\0".as_ptr()) as *const u8), gpio);
 };
}
 };
        list_del_init((((&raw mut (*(gpio_res)).list)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((gpio_res) as *const core::ffi::c_void)); } } else { { kvfree(((gpio_res) as *const core::ffi::c_void)); } });
        gpio_free(gpio);
    }
    mutex_unlock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_gpio_free_arry(mut dev: *mut device, mut array: *const gpio, mut num: u64) {
    '__kf_loop_1: while ({ let __old = num; let __nv = (__old).wrapping_sub(1); num = __nv; __old }) != 0 {
        cam_res_mgr_gpio_free(dev, ((*(array).wrapping_offset((num) as isize))).gpio);
    }
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_gpio_get_value(mut gpio: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    rc = gpio_get_value_cansleep(gpio);
    mutex_unlock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    return rc;
}

// source line 664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_gpio_set_value(mut gpio: u32, mut value: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut gpio_res: *mut cam_gpio_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_gpio_res);
    if (!(!(cam_res).is_null())) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_set_value\0".as_ptr()) as *const u8), (671 as i32), ((b"cam_res data is not avaialbe\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    {
        gpio_res = { {
}
((((((((*((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_gpio_res = { {
}
(((((((((*(gpio_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_gpio_res) }; gpio_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(gpio_res)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((gpio) == ((*(gpio_res)).gpio)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_gpio_set_value\0".as_ptr()) as *const u8), (688 as i32), ((b"gpio: %u not found\0".as_ptr()) as *const u8), gpio);
 };
        mutex_unlock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!((*(cam_res)).shared_gpio_enabled)) {
            gpio_set_value_cansleep(gpio, value);
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_set_value\0".as_ptr()) as *const u8), (693 as i32), ((b"Set GPIO(%d) : %d\0".as_ptr()) as *const u8), gpio, value);
 };
}
 };
        } else {
            if (value) != 0 {
                { let __lp = ((&raw mut (*(gpio_res)).power_on_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*(gpio_res)).power_on_count) < ((2 as i32))) {
                    gpio_set_value_cansleep(gpio, value);
                    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_set_value\0".as_ptr()) as *const u8), (700 as i32), ((b"Shared GPIO(%d) : HIGH\0".as_ptr()) as *const u8), gpio);
 };
}
 };
                }
            } else {
                { let __lp = ((&raw mut (*(gpio_res)).power_on_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                if (((*(gpio_res)).power_on_count) < ((1 as i32))) {
                    gpio_set_value_cansleep(gpio, value);
                    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_gpio_set_value\0".as_ptr()) as *const u8), (707 as i32), ((b"Shared GPIO(%d) : LOW\0".as_ptr()) as *const u8), gpio);
 };
}
 };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex));
    return rc;
}

// source line 717
unsafe extern "C" fn cam_res_mgr_shared_pinctrl_init(mut dev: *mut device) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut pctrl_active: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut pctrl_suspend: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    (*(cam_res)).pinctrl = devm_pinctrl_get(dev);
    if IS_ERR_OR_NULL((((*(cam_res)).pinctrl) as *const core::ffi::c_void)) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_shared_pinctrl_init\0".as_ptr()) as *const u8), (727 as i32), ((b"Pinctrl not available\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(dt)).num_shared_pctrl_gpio))) { break '__kf_loop_1; }
            snprintf((((&raw mut (pctrl_active))) as *mut u8), (50u64), ((b"%s%s\0".as_ptr()) as *const u8), (*((((&raw mut ((*(cam_res)).dt).pctrl_name)) as *mut *const u8)).wrapping_offset((i) as isize)), ((b"_active\0".as_ptr()) as *mut u8));
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_shared_pinctrl_init\0".as_ptr()) as *const u8), (737 as i32), ((b"pctrl_active at index: %d name: %s\0".as_ptr()) as *const u8), i, (((&raw mut (pctrl_active))) as *mut u8));
 };
}
 };
            snprintf((((&raw mut (pctrl_suspend))) as *mut u8), (50u64), ((b"%s%s\0".as_ptr()) as *const u8), (*((((&raw mut ((*(cam_res)).dt).pctrl_name)) as *mut *const u8)).wrapping_offset((i) as isize)), ((b"_suspend\0".as_ptr()) as *mut u8));
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_shared_pinctrl_init\0".as_ptr()) as *const u8), (743 as i32), ((b"pctrl_suspend at index: %d name: %s\0".as_ptr()) as *const u8), i, (((&raw mut (pctrl_suspend))) as *mut u8));
 };
}
 };
            ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((i) as isize))).active = pinctrl_lookup_state((*(cam_res)).pinctrl, (((((&raw mut (pctrl_active))) as *mut u8)) as *const u8));
            if IS_ERR_OR_NULL(((((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((i) as isize))).active) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_shared_pinctrl_init\0".as_ptr()) as *const u8), (749 as i32), ((b"Failed to get the active state pinctrl handle\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((i) as isize))).suspend = pinctrl_lookup_state((*(cam_res)).pinctrl, (((((&raw mut (pctrl_suspend))) as *mut u8)) as *const u8));
            if IS_ERR_OR_NULL(((((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((i) as isize))).active) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_shared_pinctrl_init\0".as_ptr()) as *const u8), (757 as i32), ((b"Failed to get the active state pinctrl handle\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(cam_res)).pctrl_res)) as *mut cam_pinctrl_res)).wrapping_offset((i) as isize))).pstatus = (0 as u32);
        }
    }
    (*(cam_res)).pstatus = (0 as u32);
    return (0 as i32);
}

// source line 768
unsafe extern "C" fn cam_res_mgr_parse_dt_shared_gpio(mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    of_node = (*(dev)).of_node;
    (*(dt)).num_shared_gpio = of_property_count_u32_elems(((of_node) as *const device_node), ((b"gpios-shared\0".as_ptr()) as *const u8));
    if (((*(dt)).num_shared_gpio) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_parse_dt_shared_gpio\0".as_ptr()) as *const u8), (781 as i32), ((b"Not found any shared gpio\0".as_ptr()) as *const u8));
 };
}
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(dt)).num_shared_gpio) >= ((16 as i32))) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt_shared_gpio\0".as_ptr()) as *const u8), (789 as i32), ((b"shared_gpio: %d max supported: %d\0".as_ptr()) as *const u8), (16 as i32), (*(dt)).num_shared_gpio);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"gpios-shared\0".as_ptr()) as *const u8), (((&raw mut (*(dt)).shared_gpio)) as *mut u32), (((*(dt)).num_shared_gpio) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt_shared_gpio\0".as_ptr()) as *const u8), (796 as i32), ((b"Get shared gpio array failed.\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 803
unsafe extern "C" fn cam_res_mgr_parse_dt_shared_pinctrl_gpio(mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut pinctrl_name_nodes: i32 = (0 as i32);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dt: *mut cam_res_mgr_dt = (((&raw mut (*(cam_res)).dt)) as *mut cam_res_mgr_dt);
    of_node = (*(dev)).of_node;
    (*(dt)).num_shared_pctrl_gpio = of_property_count_u32_elems(((of_node) as *const device_node), ((b"gpios-shared-pinctrl\0".as_ptr()) as *const u8));
    if (((*(dt)).num_shared_pctrl_gpio) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (817 as i32), ((b"Not found any shared pinctrl res\0".as_ptr()) as *const u8));
 };
}
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(dt)).num_shared_pctrl_gpio) >= ((10 as i32))) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (824 as i32), ((b"Invalid Pinctrl GPIO number %d. No shared gpio.\0".as_ptr()) as *const u8), (*(dt)).num_shared_pctrl_gpio);
 };
        return ((22 as i32)).wrapping_neg();
    }
    pinctrl_name_nodes = of_property_count_strings(((of_node) as *const device_node), ((b"shared-pctrl-gpio-names\0".as_ptr()) as *const u8));
    if ((pinctrl_name_nodes) != ((*(dt)).num_shared_pctrl_gpio)) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (835 as i32), ((b"Mismatch between entries:: pctrl_gpio: %d and pctrl_name: %d\0".as_ptr()) as *const u8), (*(dt)).num_shared_pctrl_gpio, pinctrl_name_nodes);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { cam_print_log((3 as i32), (21 as i32), (3 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (840 as i32), ((b"number of pctrl_gpio: %d\0".as_ptr()) as *const u8), (*(dt)).num_shared_pctrl_gpio);
 };
    rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"gpios-shared-pinctrl\0".as_ptr()) as *const u8), (((&raw mut (*(dt)).shared_pctrl_gpio)) as *mut u32), (((*(dt)).num_shared_pctrl_gpio) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (845 as i32), ((b"Get shared pinctrl gpio array failed.\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pinctrl_name_nodes))) { break '__kf_loop_1; }
            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"shared-pctrl-gpio-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(dt)).pctrl_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
            { cam_print_log((3 as i32), (21 as i32), (3 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (854 as i32), ((b"shared-pctrl-gpio-names[%d] = %s\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(dt)).pctrl_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
            if (rc) != 0 {
                { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt_shared_pinctrl_gpio\0".as_ptr()) as *const u8), (858 as i32), ((b"i= %d pinctrl_name_nodes= %d reading clock-names failed\0".as_ptr()) as *const u8), i, pinctrl_name_nodes);
 };
                return rc;
            }
        }
    }
    return rc;
}

// source line 866
unsafe extern "C" fn cam_res_mgr_parse_dt(mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = cam_res_mgr_parse_dt_shared_gpio(dev);
    if (rc) != 0 {
        if ((rc) == (((19 as i32)).wrapping_neg())) {
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_parse_dt\0".as_ptr()) as *const u8), (874 as i32), ((b"Shared GPIO resources not available\0".as_ptr()) as *const u8));
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt\0".as_ptr()) as *const u8), (877 as i32), ((b"Shared gpio parsing failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    rc = cam_res_mgr_parse_dt_shared_pinctrl_gpio(dev);
    if (rc) != 0 {
        if ((rc) == (((19 as i32)).wrapping_neg())) {
            { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_parse_dt\0".as_ptr()) as *const u8), (886 as i32), ((b"Pinctrl shared resources not available\0".as_ptr()) as *const u8));
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt\0".as_ptr()) as *const u8), (889 as i32), ((b"Pinctrl parsing failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    } else {
        rc = cam_res_mgr_shared_pinctrl_init(dev);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_parse_dt\0".as_ptr()) as *const u8), (896 as i32), ((b"Pinctrl init failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    return (0 as i32);
}

// source line 904
unsafe extern "C" fn cam_res_mgr_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
    cam_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((536u64), (3264 as u32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (913 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((536u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((536u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_res_mgr);
    if (!(!(cam_res).is_null())) {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (915 as i32), ((b"Not Enough Mem\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(cam_res)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (920 as i32), ((b"ENTER\0".as_ptr()) as *const u8));
 };
}
 };
    rc = cam_res_mgr_parse_dt((((&raw mut (*(pdev)).dev)) as *mut device));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (924 as i32), ((b"Error in parsing device tree, rc: %d\0".as_ptr()) as *const u8), rc);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cam_res) as *const core::ffi::c_void)); } } else { { kvfree(((cam_res) as *const core::ffi::c_void)); } });
        return rc;
    }
    if (((((*(cam_res)).dt).num_shared_gpio) != 0) || ((((*(cam_res)).dt).num_shared_pctrl_gpio) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (930 as i32), ((b"Enable shared gpio support.\0".as_ptr()) as *const u8));
 };
}
 };
        (*(cam_res)).shared_gpio_enabled = ((1 as i32)) != 0;
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (933 as i32), ((b"Disable shared gpio support.\0".as_ptr()) as *const u8));
 };
}
 };
        (*(cam_res)).shared_gpio_enabled = ((0 as i32)) != 0;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(cam_res)).flash_res_lock)) as *mut mutex), ((b"&cam_res->flash_res_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(cam_res)).gpio_res_lock)) as *mut mutex), ((b"&cam_res->gpio_res_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(cam_res)).gpio_res_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(cam_res)).flash_res_list)) as *mut list_head));
    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_component_bind\0".as_ptr()) as *const u8), (943 as i32), ((b"Component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
    ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
    return (0 as i32);
}

// source line 950
unsafe extern "C" fn cam_res_mgr_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    if !(cam_res).is_null() {
        cam_res_mgr_free_res();
        if !((*(cam_res)).pinctrl).is_null() {
            devm_pinctrl_put((*(cam_res)).pinctrl);
        }
        (*(cam_res)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        (*(cam_res)).pstatus = (((3 as i32)) as u32);
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cam_res) as *const core::ffi::c_void)); } } else { { kvfree(((cam_res) as *const core::ffi::c_void)); } });
        cam_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_res_mgr);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_component_unbind\0".as_ptr()) as *const u8), (963 as i32), ((b"Component unbound successfully\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 971
unsafe extern "C" fn cam_res_mgr_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((2097152 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (21 as i32), (4 as i32), ((b"cam_res_mgr_probe\0".as_ptr()) as *const u8), (975 as i32), ((b"Adding Res mgr component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_res_mgr_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (21 as i32), (1 as i32), ((b"cam_res_mgr_probe\0".as_ptr()) as *const u8), (978 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 983
unsafe extern "C" fn cam_res_mgr_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_res_mgr_component_ops))) as *const component_ops));
}

// source line 1005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_init() -> i32 {
    return __platform_driver_register((((&raw mut (cam_res_mgr_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_res_mgr_exit() {
    platform_driver_unregister((((&raw mut (cam_res_mgr_driver))) as *mut platform_driver));
}

