// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_debug
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_debug.c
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
    pub static mut msm_vidc_debug: u32 = (((268435457 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut msm_fw_debug: u32 = (((268435480 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_synx_fence_enable: bool = ((0 as i32)) != 0;
    pub static msm_vidc_debug_fops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(debug_level_set_drv);
__init.get = Some(debug_level_get_drv);
__init } };
    pub static msm_fw_debug_fops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(debug_level_set_fw);
__init.get = Some(debug_level_get_fw);
__init } };
    pub static msm_vidc_fw_dump_fops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(fw_dump_set);
__init.get = Some(fw_dump_get);
__init } };
    pub static msm_vidc_synx_fence_debug_fops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(synx_fence_set);
__init.get = Some(synx_fence_get);
__init } };
    pub static __param_str_msm_vidc_debug: [u8; 15] = [109u8, 115u8, 109u8, 95u8, 118u8, 105u8, 100u8, 99u8, 95u8, 100u8, 101u8, 98u8, 117u8, 103u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_msm_vidc_debug: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_msm_vidc_debug))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (msm_vidc_debug_fops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (g_core))) as *mut *mut msm_vidc_core)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_msm_fw_debug: [u8; 13] = [109u8, 115u8, 109u8, 95u8, 102u8, 119u8, 95u8, 100u8, 101u8, 98u8, 117u8, 103u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_msm_fw_debug: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_msm_fw_debug))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (msm_fw_debug_fops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (g_core))) as *mut *mut msm_vidc_core)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_msm_vidc_fw_dump: [u8; 17] = [109u8, 115u8, 109u8, 95u8, 118u8, 105u8, 100u8, 99u8, 95u8, 102u8, 119u8, 95u8, 100u8, 117u8, 109u8, 112u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_msm_vidc_fw_dump: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_msm_vidc_fw_dump))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (msm_vidc_fw_dump_fops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (g_core))) as *mut *mut msm_vidc_core)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_msm_vidc_synx_fence_enable: [u8; 27] = [109u8, 115u8, 109u8, 95u8, 118u8, 105u8, 100u8, 99u8, 95u8, 115u8, 121u8, 110u8, 120u8, 95u8, 102u8, 101u8, 110u8, 99u8, 101u8, 95u8, 101u8, 110u8, 97u8, 98u8, 108u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_msm_vidc_synx_fence_enable: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_msm_vidc_synx_fence_enable))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (msm_vidc_synx_fence_debug_fops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (g_core))) as *mut *mut msm_vidc_core)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_lossless_encode: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_syscache_disable: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_clock_voting: i32 = ((false) as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_ddr_bw: i32 = ((false) as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_llc_bw: i32 = ((false) as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_fw_dump: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_vidc_enable_bugon: u32 = ((false) as u32);
    pub static core_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(core_info_read);
__init } };
    pub static stats_delay_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(stats_delay_write_ms);
__init.read = Some(stats_delay_read_ms);
__init } };
    pub static ssr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(trigger_ssr_write);
__init } };
    pub static crc_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(enable_crc_write);
__init } };
    pub static stability_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(trigger_stability_write);
__init } };
    pub static inst_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(inst_info_open);
__init.read = Some(inst_info_read);
__init.release = Some(inst_info_release);
__init } };
}
pub use __globals::msm_vidc_debug;
pub use __globals::msm_fw_debug;
pub use __globals::msm_vidc_synx_fence_enable;
use __globals::msm_vidc_debug_fops;
use __globals::msm_fw_debug_fops;
use __globals::msm_vidc_fw_dump_fops;
use __globals::msm_vidc_synx_fence_debug_fops;
use __globals::__param_str_msm_vidc_debug;
use __globals::__param_msm_vidc_debug;
use __globals::__param_str_msm_fw_debug;
use __globals::__param_msm_fw_debug;
use __globals::__param_str_msm_vidc_fw_dump;
use __globals::__param_msm_vidc_fw_dump;
use __globals::__param_str_msm_vidc_synx_fence_enable;
use __globals::__param_msm_vidc_synx_fence_enable;
pub use __globals::msm_vidc_lossless_encode;
pub use __globals::msm_vidc_syscache_disable;
pub use __globals::msm_vidc_clock_voting;
pub use __globals::msm_vidc_ddr_bw;
pub use __globals::msm_vidc_llc_bw;
pub use __globals::msm_vidc_fw_dump;
pub use __globals::msm_vidc_enable_bugon;
use __globals::core_info_fops;
use __globals::stats_delay_fops;
use __globals::ssr_fops;
use __globals::crc_fops;
use __globals::stability_fops;
use __globals::inst_info_fops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_vidc_lossless_encode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_vidc_lossless_encode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_vidc_syscache_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_vidc_syscache_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_vidc_fw_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_vidc_fw_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_vidc_enable_bugon: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_vidc_enable_bugon ; .previous");

// source line 31
unsafe extern "C" fn debug_level_set_drv(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut dvalue: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(kp).is_null()))) || ((!(!((*(kp)).arg).is_null()))))) || ((!(!(val).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"debug_level_set_drv\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = kstrtouint(val, (0 as u32), (((&raw mut (dvalue))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    msm_vidc_debug = dvalue;
    core = (*((((*(kp)).arg) as *mut *mut msm_vidc_core)));
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid core/capabilities\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"debug_level_set_drv\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (((((dvalue) & ((((268435455 as i32)) as u32)))) & ((((!((268435457 as i32)))) as u32)))) != 0 {
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value = (((4000 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value = (((6000 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value = (((12000 as i32)) as i64);
    } else {
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value = (((1000 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value = (((1500 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value = (((3000 as i32)) as i64);
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: timeout updated for driver: hw_response %llu, sw_pc %llu, fw_unload %llu, debug_level %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value, msm_vidc_debug) };
        }
    }
    return (0 as i32);
}

// source line 78
unsafe extern "C" fn debug_level_set_fw(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut dvalue: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(kp).is_null()))) || ((!(!((*(kp)).arg).is_null()))))) || ((!(!(val).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"debug_level_set_fw\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = kstrtouint(val, (0 as u32), (((&raw mut (dvalue))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    msm_fw_debug = dvalue;
    core = (*((((*(kp)).arg) as *mut *mut msm_vidc_core)));
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid core/capabilities\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"debug_level_set_fw\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (((((dvalue) & ((((268435455 as i32)) as u32)))) & ((((!((268435480 as i32)))) as u32)))) != 0 {
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value = (((4000 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value = (((6000 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value = (((12000 as i32)) as i64);
    } else {
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value = (((1000 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value = (((1500 as i32)) as i64);
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value = (((3000 as i32)) as i64);
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: timeout updated for firmware: hw_response %llu, sw_pc %llu, fw_unload %llu, debug_level %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((23 as i32)) as isize))).value, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value, msm_fw_debug) };
        }
    }
    return (0 as i32);
}

// source line 125
unsafe extern "C" fn debug_level_get_drv(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    return scnprintf(buffer, (4096 as u64), ((b"%#x\0".as_ptr()) as *const u8), msm_vidc_debug);
}

// source line 130
unsafe extern "C" fn debug_level_get_fw(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    return scnprintf(buffer, (4096 as u64), ((b"%#x\0".as_ptr()) as *const u8), msm_fw_debug);
}

// source line 145
unsafe extern "C" fn fw_dump_set(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    let mut dvalue: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(kp).is_null()))) || ((!(!((*(kp)).arg).is_null()))))) || ((!(!(val).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"fw_dump_set\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = kstrtouint(val, (0 as u32), (((&raw mut (dvalue))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    msm_vidc_fw_dump = (dvalue) != 0;
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: fw dump %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (if (((msm_vidc_fw_dump) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) })) };
        }
    }
    return (0 as i32);
}

// source line 167
unsafe extern "C" fn fw_dump_get(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    return scnprintf(buffer, (4096 as u64), ((b"%#x\0".as_ptr()) as *const u8), ((msm_vidc_fw_dump) as i32));
}

// source line 177
unsafe extern "C" fn synx_fence_set(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    let mut dvalue: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(kp).is_null()))) || ((!(!((*(kp)).arg).is_null()))))) || ((!(!(val).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"synx_fence_set\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = kstrtouint(val, (0 as u32), (((&raw mut (dvalue))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    msm_vidc_synx_fence_enable = (dvalue) != 0;
    return (0 as i32);
}

// source line 197
unsafe extern "C" fn synx_fence_get(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    return scnprintf(buffer, (4096 as u64), ((b"%#x\0".as_ptr()) as *const u8), ((msm_vidc_synx_fence_enable) as i32));
}

// source line 237
#[inline(always)]
unsafe extern "C" fn tic(mut inst: *mut msm_vidc_inst, mut p: u32, mut b: *mut u8) {
    if (!(((*((((&raw mut ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        memcpy((((((&raw mut ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).name)) as *mut u8)) as *mut core::ffi::c_void), ((b) as *const core::ffi::c_void), (((64 as i32)) as u64));
    }
    if (((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).sampling) != 0 {
        ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).start = { let __a: u64 = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).sampling = (0 as u32);
    }
}

// source line 248
#[inline(always)]
unsafe extern "C" fn toc(mut inst: *mut msm_vidc_inst, mut p: u32) {
    if (!((((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).sampling) != 0)) {
        ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).stop = { let __a: u64 = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        { let __lp = ((&raw mut ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).cumulative)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).stop).wrapping_sub(((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).start))); *__lp = __nv; __nv };
        ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((p) as isize))).sampling = (((1 as i32)) as u32);
    }
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_show_stats(mut inst: *mut msm_vidc_inst) {
    let mut x: i32 = 0 as i32;
    {
        x = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
            if !(((x) < ((1 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((x) as isize))).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                if (((*(inst)).debug).samples) != 0 {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s averaged %llu ms/sample\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (((&raw mut ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((x) as isize))).name)) as *mut u8), { let __a: u64 = ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((x) as isize))).cumulative; let __b: u64 = ((((*(inst)).debug).samples) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
                        }
                    }
                }
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s Samples: %d\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (((&raw mut ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset((x) as isize))).name)) as *mut u8), ((*(inst)).debug).samples) };
                    }
                }
            }
        }
    }
}

// source line 277
unsafe extern "C" fn write_str(mut buffer: *mut u8, mut size: u64, mut fmt: *const u8, mut __kforge_va: ...) -> u32 {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut len: u32 = 0 as u32;
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    len = ((vscnprintf(buffer, size, fmt, args)) as u32);
    ();
    return len;
}

// source line 289
unsafe extern "C" fn core_info_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut core: *mut msm_vidc_core = (((*(file)).private_data) as *mut msm_vidc_core);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i64 = (0 as i64);
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"core_info_read\0".as_ptr()) as *const u8), core) };
            }
        }
        return (0 as i64);
    }
    dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((4096 as i32)) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((4096 as i32)) as u64));
}
_res } }) as *mut u8);
    if (!(!(dbuf).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"core_info_read\0".as_ptr()) as *const u8)) };
            }
        }
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    cur = dbuf;
    end = (cur).wrapping_offset(((4096 as i32)) as isize);
    { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"Core state: %d\n\0".as_ptr()) as *const u8), (*(core)).state)) as isize); cur = __nv; __nv };
    { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"FW version : %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(core)).fw_version)) as *mut u8))) as isize); cur = __nv; __nv };
    { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"register_base: 0x%x\n\0".as_ptr()) as *const u8), (*(core)).register_base_addr)) as isize); cur = __nv; __nv };
    { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"irq: %u\n\0".as_ptr()) as *const u8), (*(core)).irq)) as isize); cur = __nv; __nv };
    len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    vfree(((dbuf) as *const core::ffi::c_void));
    return len;
}

// source line 330
unsafe extern "C" fn stats_delay_write_ms(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut kbuf: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut delay_ms: u32 = 0 as u32;
    let mut __UNIQUE_ID_v__775: u32 = 0 as u32;
    let mut __UNIQUE_ID_l__776: u32 = 0 as u32;
    let mut __UNIQUE_ID_h__777: u32 = 0 as u32;
    '__lbl_exit: {
        rc = (0 as i32);
        core = (((*(filp)).private_data) as *mut msm_vidc_core);
        kbuf = { let mut __init: [u8; 15] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        delay_ms = (0 as u32);
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"stats_delay_write_ms\0".as_ptr()) as *const u8), core) };
                }
            }
            return (0 as i64);
        }
        if (((((((*(ppos))) != ((0 as i64)))) || (((count) >= ((15u64)))))) || (((count) == ((0 as u64))))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: returning error - pos %lld, count %lu\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(ppos)), count) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        }
        rc = ((simple_write_to_buffer((((((&raw mut (kbuf))) as *mut u8)) as *mut core::ffi::c_void), (14 as u64), ppos, ((buf) as *const core::ffi::c_void), count)) as i32);
        if ((rc) < ((0 as i32))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: User memory fault\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"stats_delay_write_ms\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = kstrtoint((((((&raw mut (kbuf))) as *mut u8)) as *const u8), (0 as u32), (((((&raw mut (delay_ms))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: returning error err %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        delay_ms = { let mut __UNIQUE_ID_v__775: u32 = delay_ms;
let mut __UNIQUE_ID_l__776: u32 = (((200 as i32)) as u32);
let mut __UNIQUE_ID_h__777: u32 = (((10000 as i32)) as u32);
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__775) >= (__UNIQUE_ID_h__777)) { __UNIQUE_ID_h__777 } else { (if ((__UNIQUE_ID_v__775) <= (__UNIQUE_ID_l__776)) { __UNIQUE_ID_l__776 } else { __UNIQUE_ID_v__775 }) }) };
        ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((36 as i32)) as isize))).value = ((delay_ms) as i64);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Stats delay is updated to - %d ms\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), delay_ms) };
            }
        }
    } // label: exit
    return ((rc) as i64);
    0 as i64
}

// source line 370
unsafe extern "C" fn stats_delay_read_ms(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut len: u64 = 0 as u64;
    let mut kbuf: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut core: *mut msm_vidc_core = (((*(file)).private_data) as *mut msm_vidc_core);
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"stats_delay_read_ms\0".as_ptr()) as *const u8), core) };
            }
        }
        return (0 as i64);
    }
    len = ((scnprintf((((&raw mut (kbuf))) as *mut u8), (15u64), ((b"%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((36 as i32)) as isize))).value)) as u64);
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (kbuf))) as *mut u8)) as *const core::ffi::c_void), len);
}

// source line 392
unsafe extern "C" fn trigger_ssr_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ssr_trigger_val: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u64 = 0 as u64;
    let mut kbuf: [u8; 65] = core::mem::zeroed::<[u8; 65]>();
    '__lbl_exit: {
        ssr_trigger_val = (0 as u64);
        rc = (0 as i32);
        core = (((*(filp)).private_data) as *mut msm_vidc_core);
        size = (((64 as i32)) as u64);
        kbuf = { let mut __init: [u8; 65] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"trigger_ssr_write\0".as_ptr()) as *const u8), core) };
                }
            }
            return (0 as i64);
        }
        if (!(!(buf).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!((count) != 0)) {
            break '__lbl_exit;
        }
        if ((count) < (size)) {
            size = count;
        }
        if (copy_from_user((((((&raw mut (kbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), size)) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: User memory fault\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"trigger_ssr_write\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = kstrtoul((((((&raw mut (kbuf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (ssr_trigger_val))) as *mut u64));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: returning error err %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        } else {
            msm_vidc_trigger_ssr(core, ssr_trigger_val);
            rc = ((count) as i32);
        }
    } // label: exit
    return ((rc) as i64);
    0 as i64
}

// source line 433
unsafe extern "C" fn enable_crc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut crc_val: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u64 = 0 as u64;
    let mut kbuf: [u8; 65] = core::mem::zeroed::<[u8; 65]>();
    '__lbl_exit: {
        crc_val = (0 as u64);
        rc = (0 as i32);
        core = (((*(filp)).private_data) as *mut msm_vidc_core);
        size = (((64 as i32)) as u64);
        kbuf = { let mut __init: [u8; 65] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"enable_crc_write\0".as_ptr()) as *const u8), core) };
                }
            }
            return (0 as i64);
        }
        if (!(!(buf).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!((count) != 0)) {
            break '__lbl_exit;
        }
        if ((count) < (size)) {
            size = count;
        }
        if (copy_from_user((((((&raw mut (kbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), size)) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: User memory fault\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"enable_crc_write\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = kstrtoul((((((&raw mut (kbuf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (crc_val))) as *mut u64));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: returning error err %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        }
        (*(core)).debug_enable_crc = (!((!((crc_val) != 0))));
        rc = ((count) as i32);
    } // label: exit
    return ((rc) as i64);
    0 as i64
}

// source line 485
unsafe extern "C" fn trigger_stability_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stability_trigger_val: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u64 = 0 as u64;
    let mut kbuf: [u8; 65] = core::mem::zeroed::<[u8; 65]>();
    '__lbl_exit: {
        stability_trigger_val = (0 as u64);
        rc = (0 as i32);
        core = (((*(filp)).private_data) as *mut msm_vidc_core);
        size = (((64 as i32)) as u64);
        kbuf = { let mut __init: [u8; 65] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if (!(!(core).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"trigger_stability_write\0".as_ptr()) as *const u8), core) };
                }
            }
            return (0 as i64);
        }
        if (!(!(buf).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!((count) != 0)) {
            break '__lbl_exit;
        }
        if ((count) < (size)) {
            size = count;
        }
        if (copy_from_user((((((&raw mut (kbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), size)) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: User memory fault\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"trigger_stability_write\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = kstrtoul((((((&raw mut (kbuf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (stability_trigger_val))) as *mut u64));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: returning error err %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"trigger_stability_write\0".as_ptr()) as *const u8), rc) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        } else {
            msm_vidc_trigger_stability(core, stability_trigger_val);
            rc = ((count) as i32);
        }
    } // label: exit
    return ((rc) as i64);
    0 as i64
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_debugfs_init_drv() -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_failed_create_dir: {
        dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        dir = debugfs_create_dir(((b"msm_vidc\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
            dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
            break '__lbl_failed_create_dir;
        }
        debugfs_create_u32(((b"core_clock_voting\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_vidc_clock_voting))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"ddr_bw_kbps\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_vidc_ddr_bw))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"llc_bw_kbps\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_vidc_llc_bw))) as *mut i32)) as *mut u32));
        debugfs_create_bool(((b"disable_video_syscache\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_vidc_syscache_disable))) as *mut bool));
        debugfs_create_bool(((b"lossless_encoding\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_vidc_lossless_encode))) as *mut bool));
        debugfs_create_u32(((b"enable_bugon\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_vidc_enable_bugon))) as *mut u32));
        return dir;
    } // label: failed_create_dir
    if !(dir).is_null() {
        debugfs_remove(dir);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_debugfs_init_core(mut core: *mut msm_vidc_core) -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_name: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut parent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_failed_create_dir: {
        dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(!((*(core)).debugfs_parent).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_debugfs_init_core\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
        parent = (*(core)).debugfs_parent;
        snprintf((((&raw mut (debugfs_name))) as *mut u8), (((50 as i32)) as u64), ((b"core\0".as_ptr()) as *const u8));
        dir = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), parent);
        if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
            dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to create debugfs for msm_vidc\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"info\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (core_info_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"trigger_ssr\0".as_ptr()) as *const u8), (((128 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ssr_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"trigger_stability\0".as_ptr()) as *const u8), (((128 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (stability_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: trigger_stability debugfs_create_file: fail\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"stats_delay_ms\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (stats_delay_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"enable_crc\0".as_ptr()) as *const u8), (((128 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (crc_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                }
            }
            break '__lbl_failed_create_dir;
        }
    } // label: failed_create_dir
    return dir;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 607
unsafe extern "C" fn inst_info_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Open inode ptr: %pK\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(inode)).i_private) };
        }
    }
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 614
unsafe extern "C" fn publish_unreleased_reference(mut inst: *mut msm_vidc_inst, mut dbuf: *mut *mut u8, mut end: *mut u8) -> i32 {
    return (0 as i32);
}

// source line 620
unsafe extern "C" fn inst_info_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut idata: *mut core_inst_pair = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core_inst_pair);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut len: i64 = 0 as i64;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_failed_alloc: {
        idata = (((*(file)).private_data) as *mut core_inst_pair);
        dbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as i64);
        if (((((!(!(idata).is_null()))) || ((!(!((*(idata)).core).is_null()))))) || ((!(!((*(idata)).inst).is_null())))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"inst_info_read\0".as_ptr()) as *const u8), idata) };
                }
            }
            return (0 as i64);
        }
        core = (*(idata)).core;
        inst = (*(idata)).inst;
        inst = get_inst_ref(core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: instance has become obsolete\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"inst_info_read\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i64);
        }
        dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((4096 as i32)) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((4096 as i32)) as u64));
}
_res } }) as *mut u8);
        if (!(!(dbuf).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"inst_info_read\0".as_ptr()) as *const u8)) };
                }
            }
            len = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_failed_alloc;
        }
        cur = dbuf;
        end = (cur).wrapping_offset(((4096 as i32)) as isize);
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"==============================\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"INSTANCE: %pK (%s)\n\0".as_ptr()) as *const u8), inst, (if (((is_encode_session(inst)) as i32)) != 0 { ((b"Encoder\0".as_ptr()) as *mut u8) } else { ((b"Decoder\0".as_ptr()) as *mut u8) }))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"==============================\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"core: %pK\n\0".as_ptr()) as *const u8), (*(inst)).core)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"height: %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"width: %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"fps: %lld\n\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32)))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"state: %d\n\0".as_ptr()) as *const u8), (*(inst)).state)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"secure: %d\n\0".as_ptr()) as *const u8), ((is_secure_session(inst)) as i32))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-----------Formats-------------\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                if ((((i) != ((0 as i32)))) && (((i) != ((1 as i32))))) {
                    continue '__kf_loop_1;
                }
                f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((i) as isize))) as *mut v4l2_format);
                { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"capability: %s\n\0".as_ptr()) as *const u8), (if ((i) == ((0 as i32))) { ((b"Output\0".as_ptr()) as *mut u8) } else { ((b"Capture\0".as_ptr()) as *mut u8) }))) as isize); cur = __nv; __nv };
                { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"planes : %d\n\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *const u8)) as i32))) as isize); cur = __nv; __nv };
                { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"type: %s\n\0".as_ptr()) as *const u8), (if ((i) == ((0 as i32))) { ((b"Output\0".as_ptr()) as *mut u8) } else { ((b"Capture\0".as_ptr()) as *mut u8) }))) as isize); cur = __nv; __nv };
                { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"count: %u\n\0".as_ptr()) as *const u8), vb2_get_num_buffers(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((i) as isize))).vb2q))) as isize); cur = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *const u8)) as i32)))) { break '__kf_loop_2; }
                        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"size for plane %d: %u\n\0".as_ptr()) as *const u8), j, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset((j) as isize))).sizeimage)) as *const u32))) as isize); cur = __nv; __nv };
                    }
                }
                { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
            }
        }
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"-------------------------------\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"ETB Count: %d\n\0".as_ptr()) as *const u8), ((*(inst)).debug_count).etb)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"EBD Count: %d\n\0".as_ptr()) as *const u8), ((*(inst)).debug_count).ebd)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"FTB Count: %d\n\0".as_ptr()) as *const u8), ((*(inst)).debug_count).ftb)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"FBD Count: %d\n\0".as_ptr()) as *const u8), ((*(inst)).debug_count).fbd)) as isize); cur = __nv; __nv };
        publish_unreleased_reference(inst, (((&raw mut (cur))) as *mut *mut u8), end);
        len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
        vfree(((dbuf) as *const core::ffi::c_void));
    } // label: failed_alloc
    put_inst(inst);
    return len;
    0 as i64
}

// source line 710
unsafe extern "C" fn inst_info_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Release inode ptr: %pK\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(inode)).i_private) };
        }
    }
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_debugfs_init_inst(mut inst: *mut msm_vidc_inst, mut parent: *mut dentry) -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut info: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_name: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut idata: *mut core_inst_pair = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core_inst_pair);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_failed_create_dir: {
            '__lbl_failed_create_file: {
                dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                idata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core_inst_pair);
                snprintf((((&raw mut (debugfs_name))) as *mut u8), (((50 as i32)) as u64), ((b"inst_%d\0".as_ptr()) as *const u8), (*(inst)).session_id);
                idata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((16u64));
    {
    }
} else {
    _res = vzalloc_noprof((16u64));
}
_res } }) as *mut core_inst_pair);
                if (!(!(idata).is_null())) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_debugfs_init_inst\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_exit;
                }
                (*(idata)).core = (((*(inst)).core) as *mut msm_vidc_core);
                (*(idata)).inst = inst;
                dir = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), parent);
                if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                    dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Failed to create debugfs for msm_vidc\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_debugfs_init_inst\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_failed_create_dir;
                }
                info = debugfs_create_file_full(((b"info\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((idata) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (inst_info_fops))) as *const file_operations));
                if IS_ERR_OR_NULL(((info) as *const core::ffi::c_void)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_debugfs_init_inst\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_failed_create_file;
                }
                (*((*(dir)).d_inode)).i_private = (*((*(info)).d_inode)).i_private;
                ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut profile_data)).wrapping_offset(((0 as i32)) as isize))).sampling = (((1 as i32)) as u32);
                return dir;
            } // label: failed_create_file
            debugfs_remove(dir);
            dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        } // label: failed_create_dir
        vfree(((idata) as *const core::ffi::c_void));
    } // label: exit
    return dir;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_debugfs_deinit_inst(mut inst: *mut msm_vidc_inst) {
    let mut dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (!(!((*(inst)).debugfs_root).is_null())) {
        return;
    }
    dentry = (*(inst)).debugfs_root;
    if !((*(dentry)).d_inode).is_null() {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Destroy %pK\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_debugfs_deinit_inst\0".as_ptr()) as *const u8), (*((*(dentry)).d_inode)).i_private) };
            }
        }
        vfree((((*((*(dentry)).d_inode)).i_private) as *const core::ffi::c_void));
        (*((*(dentry)).d_inode)).i_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    debugfs_remove(dentry);
    (*(inst)).debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_debugfs_update(mut inst: *mut msm_vidc_inst, mut e: u32) {
    let mut d: *mut msm_vidc_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_debug);
    let mut a: [u8; 64] = [70u8, 114u8, 97u8, 109u8, 101u8, 32u8, 112u8, 114u8, 111u8, 99u8, 101u8, 115u8, 115u8, 105u8, 110u8, 103u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    d = (((&raw mut (*(inst)).debug)) as *mut msm_vidc_debug);
    match ((e) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*(inst)).debug_count).etb)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*(inst)).debug_count).ebd) != 0) && (((((*(inst)).debug_count).ftb) > (((*(inst)).debug_count).fbd)))) {
                (*((((&raw mut ((*((((&raw mut (*(d)).pdata)) as *mut profile_data)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                tic(inst, (0 as u32), (((&raw mut (a))) as *mut u8));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*(inst)).debug_count).ebd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((*(inst)).debug_count).etb) < (((((*(inst)).debug_count).ebd).wrapping_add((((2 as i32)) as u64))))) {
                toc(inst, (0 as u32));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: EBD: FW needs input buffers. Processed etb %llu ebd %llu ftb %llu fbd %llu\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).debug_count).etb, ((*(inst)).debug_count).ebd, ((*(inst)).debug_count).ftb, ((*(inst)).debug_count).fbd) };
                    }
                }
            }
            if (((((*(inst)).debug_count).fbd) != 0) && (((((*(inst)).debug_count).ftb) < (((((*(inst)).debug_count).fbd).wrapping_add((((2 as i32)) as u64))))))) {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: EBD: FW needs output buffers. Processed etb %llu ebd %llu ftb %llu fbd %llu\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).debug_count).etb, ((*(inst)).debug_count).ebd, ((*(inst)).debug_count).ftb, ((*(inst)).debug_count).fbd) };
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*(inst)).debug_count).ftb)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*(inst)).debug_count).ebd) != 0) && (((((*(inst)).debug_count).etb) > (((*(inst)).debug_count).ebd)))) {
                (*((((&raw mut ((*((((&raw mut (*(d)).pdata)) as *mut profile_data)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                tic(inst, (0 as u32), (((&raw mut (a))) as *mut u8));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*(inst)).debug_count).fbd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(inst)).debug).samples)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((*(inst)).debug_count).ftb) < (((((*(inst)).debug_count).fbd).wrapping_add((((2 as i32)) as u64))))) {
                toc(inst, (0 as u32));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: FBD: FW needs output buffers. Processed etb %llu ebd %llu ftb %llu fbd %llu\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).debug_count).etb, ((*(inst)).debug_count).ebd, ((*(inst)).debug_count).ftb, ((*(inst)).debug_count).fbd) };
                    }
                }
            }
            if (((((*(inst)).debug_count).ebd) != 0) && (((((*(inst)).debug_count).etb) < (((((*(inst)).debug_count).ebd).wrapping_add((((2 as i32)) as u64))))))) {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: FBD: FW needs input buffers. Processed etb %llu ebd %llu ftb %llu fbd %llu\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).debug_count).etb, ((*(inst)).debug_count).ebd, ((*(inst)).debug_count).ftb, ((*(inst)).debug_count).fbd) };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: invalid event in debugfs: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), e) };
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_check_ratelimit() -> i32 {
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (6 as i32);
__init.flags = (0 as u32);
__init } };
    return ___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_vidc_check_ratelimit\0".as_ptr()) as *const u8));
}

