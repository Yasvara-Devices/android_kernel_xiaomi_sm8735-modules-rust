// ===========================================================================
// LAYER 1: Module Core Logic — wcd_irq
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd-irq.c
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
    pub static mut wcd_irq_chip: irq_chip = unsafe { { let mut __init: irq_chip = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init.irq_disable = Some(wcd_irq_chip_disable);
__init.irq_enable = Some(wcd_irq_chip_enable);
__init } };
    pub static mut wcd_irq_lock_class: lock_class_key = unsafe { core::mem::zeroed() };
    pub static mut wcd_irq_lock_requested_class: lock_class_key = unsafe { core::mem::zeroed() };
    pub static wcd_domain_ops: irq_domain_ops = unsafe { { let mut __init: irq_domain_ops = core::mem::zeroed();
__init.map = Some(wcd_irq_chip_map);
__init } };
}
use __globals::wcd_irq_chip;
use __globals::wcd_irq_lock_class;
use __globals::wcd_irq_lock_requested_class;
use __globals::wcd_domain_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_request_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_request_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_free_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_free_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_enable_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_enable_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_disable_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_disable_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_irq_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_irq_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd_irq_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd_irq_exit ; .previous");

// source line 15
unsafe extern "C" fn wcd_map_irq(mut irq_info: *mut wcd_irq_info, mut irq: i32) -> i32 {
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null IRQ handle\n\0".as_ptr()) as *const u8), ((b"wcd_map_irq\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return regmap_irq_get_virq((*(irq_info)).irq_chip, irq);
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_request_irq(mut irq_info: *mut wcd_irq_info, mut irq: i32, mut name: *const u8, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut data: *mut core::ffi::c_void) -> i32 {
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null IRQ handle\n\0".as_ptr()) as *const u8), ((b"wcd_request_irq\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    irq = wcd_map_irq(irq_info, irq);
    if ((irq) < ((0 as i32))) {
        return irq;
    }
    return devm_request_threaded_irq((*(irq_info)).dev, ((irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), handler, (((8193 as i32)) as u64), name, data);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_free_irq(mut irq_info: *mut wcd_irq_info, mut irq: i32, mut data: *mut core::ffi::c_void) {
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null IRQ handle\n\0".as_ptr()) as *const u8), ((b"wcd_free_irq\0".as_ptr()) as *const u8)) };
        return;
    }
    irq = wcd_map_irq(irq_info, irq);
    if ((irq) < ((0 as i32))) {
        return;
    }
    devm_free_irq((*(irq_info)).dev, ((irq) as u32), data);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_enable_irq(mut irq_info: *mut wcd_irq_info, mut irq: i32) {
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null IRQ handle\n\0".as_ptr()) as *const u8), ((b"wcd_enable_irq\0".as_ptr()) as *const u8)) };
    } else {
        enable_irq(((wcd_map_irq(irq_info, irq)) as u32));
    }
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_disable_irq(mut irq_info: *mut wcd_irq_info, mut irq: i32) {
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null IRQ handle\n\0".as_ptr()) as *const u8), ((b"wcd_disable_irq\0".as_ptr()) as *const u8)) };
    } else {
        disable_irq_nosync(((wcd_map_irq(irq_info, irq)) as u32));
    }
}

// source line 100
unsafe extern "C" fn wcd_irq_chip_disable(mut data: *mut irq_data) {
}

// source line 104
unsafe extern "C" fn wcd_irq_chip_enable(mut data: *mut irq_data) {
}

// source line 117
unsafe extern "C" fn wcd_irq_chip_map(mut irqd: *mut irq_domain, mut virq: u32, mut hw: u64) -> i32 {
    irq_set_chip_and_handler(virq, (((((&raw mut (wcd_irq_chip))) as *mut irq_chip)) as *const irq_chip), Some(handle_simple_irq));
    irq_set_lockdep_class(virq, (((&raw mut (wcd_irq_lock_class))) as *mut lock_class_key), (((&raw mut (wcd_irq_lock_requested_class))) as *mut lock_class_key));
    irq_set_nested_thread(virq, ((1 as i32)) != 0);
    irq_set_noprobe(virq);
    return (0 as i32);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_irq_init(mut irq_info: *mut wcd_irq_info, mut virq: *mut *mut irq_domain) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null IRQ handle\n\0".as_ptr()) as *const u8), ((b"wcd_irq_init\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (wcd_irq_chip).name = (((*(irq_info)).codec_name) as *const u8);
    (*(virq)) = irq_domain_create_linear((core::ptr::null_mut::<core::ffi::c_void>() as *mut fwnode_handle), (((1 as i32)) as u32), (((&raw const (wcd_domain_ops))) as *const irq_domain_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (!(!((*(virq))).is_null())) {
        { {
}
_printk(((b"\x013%s: Failed to add IRQ domain\n\0".as_ptr()) as *const u8), ((b"wcd_irq_init\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = devm_regmap_add_irq_chip((*(irq_info)).dev, (*(irq_info)).regmap, ((irq_create_mapping((*(virq)), (0 as u64))) as i32), (8192 as i32), (0 as i32), (((*(irq_info)).wcd_regmap_irq_chip) as *const regmap_irq_chip), (((&raw mut (*(irq_info)).irq_chip)) as *mut *mut regmap_irq_chip_data));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to add IRQs: %d\n\0".as_ptr()) as *const u8), ((b"wcd_irq_init\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd_irq_exit(mut irq_info: *mut wcd_irq_info, mut virq: *mut irq_domain) -> i32 {
    if (!(!(irq_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Null pointer handle\n\0".as_ptr()) as *const u8), ((b"wcd_irq_exit\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    devm_regmap_del_irq_chip((*(irq_info)).dev, ((irq_find_mapping(virq, (0 as u64))) as i32), (*(irq_info)).irq_chip);
    return (0 as i32);
}

