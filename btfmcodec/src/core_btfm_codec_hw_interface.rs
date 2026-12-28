// ===========================================================================
// LAYER 1: Module Core Logic — btfm_codec_hw_interface
// Source: qcom/opensource/bt-kernel/btfmcodec/btfm_codec_hw_interface.c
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
    pub static log_lvl: u8 = (((3 as i32)) as u8);
}
use __globals::log_lvl;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_btfmcodec_register_hw_ep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad btfmcodec_register_hw_ep ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_btfmcodec_unregister_hw_ep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad btfmcodec_unregister_hw_ep ; .previous");

// source line 9
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_register_hw_ep(mut ep_info: *mut hwep_data) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        ret = (0 as i32);
        __loc_btfmcodec = btfm_get_btfmcodec();
        mutex_lock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
        if (!(!(__loc_btfmcodec).is_null())) {
            { {
}
_printk(((b"\x013%s: btfm codec driver it not initialized\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(ep_info)).num_dai) == ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: no active information provided by hw ep interface\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        hwep_info = (*(__loc_btfmcodec)).hwep_info;
        if !(hwep_info).is_null() {
            { {
}
_printk(((b"\x013%s: driver already holds hardware endpoint info\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        hwep_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hwep_data);
        if (!(!(hwep_info).is_null())) {
            { {
}
_printk(((b"\x013%s: %s: failed to allocate memory\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(__loc_btfmcodec)).hwep_info = hwep_info;
        memcpy(((hwep_info) as *mut core::ffi::c_void), ((ep_info) as *const core::ffi::c_void), (112u64));
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: Below driver registered with btfm codec\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016%s: Below driver registered with btfm codec\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8)) };
            }
        }
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: Driver name: %s\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), (((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) };
            } else {
                { {
}
_printk(((b"\x016%s: Driver name: %s\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), (((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) };
            }
        }
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: Num of dai: %d supported\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), (*(hwep_info)).num_dai) };
            } else {
                { {
}
_printk(((b"\x016%s: Num of dai: %d supported\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), (*(hwep_info)).num_dai) };
            }
        }
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: Master config enabled: %u\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) };
            } else {
                { {
}
_printk(((b"\x016%s: Master config enabled: %u\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_register_hw_ep\0".as_ptr()) as *const u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(hwep_info)).flags)) as *mut u64)) as *const u64))) as i32) })) };
            }
        }
        ret = btfm_register_codec(hwep_info);
    } // label: end
    mutex_unlock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_unregister_hw_ep(mut driver_name: *mut u8) -> i32 {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmcodec_data);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        __loc_btfmcodec = btfm_get_btfmcodec();
        mutex_lock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
        if (!(!(__loc_btfmcodec).is_null())) {
            { {
}
_printk(((b"\x013%s: btfm codec driver it not initialized\n\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        hwep_info = (*(__loc_btfmcodec)).hwep_info;
        if (!(!(hwep_info).is_null())) {
            { {
}
_printk(((b"\x013%s: %s: no active hardware endpoint registered\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!((strncmp((((((&raw mut (*(hwep_info)).driver_name)) as *mut u8)) as *const u8), ((driver_name) as *const u8), (((64 as i32)) as u64))) != 0)) {
            btfm_unregister_codec();
            kfree(((hwep_info) as *const core::ffi::c_void));
            {
                if ((((log_lvl) as i32)) >= ((8 as i32))) {
                    { {
}
_printk(((b"\x013%s: %s: deleted %s hardware endpoint\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), driver_name) };
                } else {
                    { {
}
_printk(((b"\x016%s: %s: deleted %s hardware endpoint\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), driver_name) };
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        } else {
            { {
}
_printk(((b"\x013%s: %s: No hardware endpoint registered with %s\n\n\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), ((b"btfmcodec_unregister_hw_ep\0".as_ptr()) as *const u8), driver_name) };
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(__loc_btfmcodec)).hwep_drv_lock)) as *mut mutex));
    return ret;
    0 as i32
}

