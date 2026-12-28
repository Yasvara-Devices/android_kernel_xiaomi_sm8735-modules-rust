// ===========================================================================
// LAYER 1: Module Core Logic — wcdcal_hwdep
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcdcal-hwdep.c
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
    #[unsafe(no_mangle)]
    pub static cal_size_info: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (16384 as i32);
__init[2] = (4096 as i32);
__init[1] = (4096 as i32);
__init[3] = (72 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cal_name_info: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"anc\0".as_ptr()) as *const u8);
__init[2] = ((b"mbhc\0".as_ptr()) as *const u8);
__init[1] = ((b"mad\0".as_ptr()) as *const u8);
__init[3] = ((b"vbat\0".as_ptr()) as *const u8);
__init } };
}
pub use __globals::cal_size_info;
pub use __globals::cal_name_info;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcdcal_get_fw_cal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcdcal_get_fw_cal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_cal_create_hwdep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_cal_create_hwdep ; .previous");

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcdcal_get_fw_cal(mut fw_data: *mut fw_info, mut r#type: u32) -> *mut firmware_cal {
    if (!(!(fw_data).is_null())) {
        { {
}
_printk(((b"\x013%s: fw_data is NULL\n\0".as_ptr()) as *const u8), ((b"wcdcal_get_fw_cal\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    }
    if ((((r#type) >= ((((4 as i32)) as u32)))) || (((r#type) < ((0 as u32))))) {
        { {
}
_printk(((b"\x013%s: wrong cal type sent %d\n\0".as_ptr()) as *const u8), ((b"wcdcal_get_fw_cal\0".as_ptr()) as *const u8), r#type) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    }
    mutex_lock((((&raw mut (*(fw_data)).lock)) as *mut mutex));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(fw_data)).wcdcal_state)) as *mut u64)).wrapping_offset((r#type) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((((((&raw mut (*(fw_data)).wcdcal_state)) as *mut u64)).wrapping_offset((r#type) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((((((&raw mut (*(fw_data)).wcdcal_state)) as *mut u64)).wrapping_offset((r#type) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        { {
}
_printk(((b"\x013%s: cal not sent by userspace %d\n\0".as_ptr()) as *const u8), ((b"wcdcal_get_fw_cal\0".as_ptr()) as *const u8), r#type) };
        mutex_unlock((((&raw mut (*(fw_data)).lock)) as *mut mutex));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    }
    mutex_unlock((((&raw mut (*(fw_data)).lock)) as *mut mutex));
    return (*((((&raw mut (*(fw_data)).fw)) as *mut *mut firmware_cal)).wrapping_offset((r#type) as isize));
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_cal_create_hwdep(mut data: *mut core::ffi::c_void, mut node: i32, mut component: *mut snd_soc_component) -> i32 {
    return (0 as i32);
}

