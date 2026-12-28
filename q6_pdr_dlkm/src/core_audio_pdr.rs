// ===========================================================================
// LAYER 1: Module Core Logic — audio_pdr
// Source: qcom/opensource/audio-kernel/dsp/audio_pdr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut audio_pdr_services: [audio_pdr_service; 1] = unsafe { { let mut __init: [audio_pdr_service; 1] = core::mem::zeroed();
__init[0].service_name[0] = 97u8;
__init[0].service_name[1] = 118u8;
__init[0].service_name[2] = 115u8;
__init[0].service_name[3] = 47u8;
__init[0].service_name[4] = 97u8;
__init[0].service_name[5] = 117u8;
__init[0].service_name[6] = 100u8;
__init[0].service_name[7] = 105u8;
__init[0].service_name[8] = 111u8;
__init[0].service_path[0] = 109u8;
__init[0].service_path[1] = 115u8;
__init[0].service_path[2] = 109u8;
__init[0].service_path[3] = 47u8;
__init[0].service_path[4] = 97u8;
__init[0].service_path[5] = 100u8;
__init[0].service_path[6] = 115u8;
__init[0].service_path[7] = 112u8;
__init[0].service_path[8] = 47u8;
__init[0].service_path[9] = 97u8;
__init[0].service_path[10] = 117u8;
__init[0].service_path[11] = 100u8;
__init[0].service_path[12] = 105u8;
__init[0].service_path[13] = 111u8;
__init[0].service_path[14] = 95u8;
__init[0].service_path[15] = 112u8;
__init[0].service_path[16] = 100u8;
__init } };
}
use __globals::audio_pdr_services;

core::arch::global_asm!(".globl init_module\n.set init_module, audio_pdr_late_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, audio_pdr_late_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_pdr_service_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_pdr_service_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_audio_pdr_service_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad audio_pdr_service_deregister ; .previous");

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_pdr_service_register(mut domain_id: i32, mut cb: Option<unsafe extern "C" fn(i32, *mut u8, *mut core::ffi::c_void)>) -> *mut core::ffi::c_void {
    if ((((domain_id) < ((0 as i32)))) || (((domain_id) >= ((1 as i32))))) {
        { {
}
_printk(((b"\x013%s: Invalid service ID %d\n\0".as_ptr()) as *const u8), ((b"audio_pdr_service_register\0".as_ptr()) as *const u8), domain_id) };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    ((*((((&raw mut (audio_pdr_services))) as *mut audio_pdr_service)).wrapping_offset((domain_id) as isize))).pdr_handle = ((pdr_handle_alloc(cb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) as *mut core::ffi::c_void);
    return ((pdr_add_lookup(((((*((((&raw mut (audio_pdr_services))) as *mut audio_pdr_service)).wrapping_offset((domain_id) as isize))).pdr_handle) as *mut pdr_handle), (((((&raw mut ((*((((&raw mut (audio_pdr_services))) as *mut audio_pdr_service)).wrapping_offset((domain_id) as isize))).service_name)) as *mut u8)) as *const u8), (((((&raw mut ((*((((&raw mut (audio_pdr_services))) as *mut audio_pdr_service)).wrapping_offset((domain_id) as isize))).service_path)) as *mut u8)) as *const u8))) as *mut core::ffi::c_void);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn audio_pdr_service_deregister(mut domain_id: i32) -> i32 {
    if ((((domain_id) < ((0 as i32)))) || (((domain_id) >= ((1 as i32))))) {
        { {
}
_printk(((b"\x013%s: Invalid service ID %d\n\0".as_ptr()) as *const u8), ((b"audio_pdr_service_deregister\0".as_ptr()) as *const u8), domain_id) };
        return ((22 as i32)).wrapping_neg();
    }
    pdr_handle_release(((((*((((&raw mut (audio_pdr_services))) as *mut audio_pdr_service)).wrapping_offset((domain_id) as isize))).pdr_handle) as *mut pdr_handle));
    return (0 as i32);
}

// source line 52
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn audio_pdr_late_init() -> i32 {
    return (0 as i32);
}

// source line 58
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn audio_pdr_late_exit() {
}

