// ===========================================================================
// LAYER 1: Module Core Logic — wcd9xxx_core_init
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd9xxx-core-init.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".globl init_module\n.set init_module, wcd9xxx_core_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wcd9xxx_core_exit");

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_lock_sleep(mut wcd9xxx_res: *mut wcd9xxx_core_resource) -> bool {
    return ((0 as i32)) != 0;
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_unlock_sleep(mut wcd9xxx_res: *mut wcd9xxx_core_resource) {
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_nested_irq_lock(mut wcd9xxx_res: *mut wcd9xxx_core_resource) {
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_nested_irq_unlock(mut wcd9xxx_res: *mut wcd9xxx_core_resource) {
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_request_irq(mut wcd9xxx_res: *mut wcd9xxx_core_resource, mut irq: i32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut name: *const u8, mut data: *mut core::ffi::c_void) -> i32 {
    return (0 as i32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_free_irq(mut wcd9xxx_res: *mut wcd9xxx_core_resource, mut irq: i32, mut data: *mut core::ffi::c_void) {
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_enable_irq(mut wcd9xxx_res: *mut wcd9xxx_core_resource, mut irq: i32) {
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_disable_irq(mut wcd9xxx_res: *mut wcd9xxx_core_resource, mut irq: i32) {
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_disable_irq_sync(mut wcd9xxx_res: *mut wcd9xxx_core_resource, mut irq: i32) {
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_irq_init(mut wcd9xxx_res: *mut wcd9xxx_core_resource) -> i32 {
    return (0 as i32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_irq_exit(mut wcd9xxx_res: *mut wcd9xxx_core_resource) {
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_irq_drv_init() -> i32 {
    return (0 as i32);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9xxx_irq_drv_exit() {
}

// source line 12
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wcd9xxx_core_init() -> i32 {
    let mut ret: [i32; 3] = { let mut __init: [i32; 3] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut i: i32 = (0 as i32);
    (*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = msm_cdc_pinctrl_drv_init();
    if ((*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        { {
}
_printk(((b"\x013%s: Failed init pinctrl drv: %d\n\0".as_ptr()) as *const u8), ((b"wcd9xxx_core_init\0".as_ptr()) as *const u8), (*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) };
    }
    (*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = wcd9xxx_irq_drv_init();
    if ((*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
        { {
}
_printk(((b"\x013%s: Failed init irq drv: %d\n\0".as_ptr()) as *const u8), ((b"wcd9xxx_core_init\0".as_ptr()) as *const u8), (*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) };
    }
    (*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = wcd9xxx_init();
    if ((*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) != 0 {
        { {
}
_printk(((b"\x013%s: Failed wcd core drv: %d\n\0".as_ptr()) as *const u8), ((b"wcd9xxx_core_init\0".as_ptr()) as *const u8), (*((((&raw mut (ret))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (ret))) as *mut i32)).wrapping_offset((i) as isize))) != 0 {
                return (*((((&raw mut (ret))) as *mut i32)).wrapping_offset((i) as isize));
            }
        }
    }
    return (0 as i32);
}

// source line 38
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wcd9xxx_core_exit() {
    wcd9xxx_exit();
    wcd9xxx_irq_drv_exit();
    msm_cdc_pinctrl_drv_exit();
}

