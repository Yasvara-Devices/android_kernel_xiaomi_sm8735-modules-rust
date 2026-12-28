// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_debug
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.c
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
    pub static mut msm_cvp_debug: i32 = (4099 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_debug_out: i32 = (0 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_fw_low_power_mode: i32 = (1 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_auto_pil: bool = ((1 as i32)) != 0;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_fw_debug: i32 = (65560 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_fw_debug_mode: i32 = (1 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_fw_coverage: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_cacheop_enabled: bool = ((1 as i32)) != 0;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_thermal_mitigation_disabled: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_cacheop_disabled: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_probe_allowed: bool = ((1 as i32)) != 0;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_clock_voting: i32 = ((false) as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_syscache_disable: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_dsp_disable: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_mmrm_enabled: bool = ((1 as i32)) != 0;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_dcvs_disable: bool = false;
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_minidump_enable: i32 = ((false) as i32);
    #[unsafe(no_mangle)]
    pub static mut cvp_kernel_fence_enabled: i32 = (2 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_hw_wd_recovery: i32 = (1 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_smmu_fault_recovery: i32 = (1 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_cvp_session_error_recovery: i32 = (1 as i32);
    pub static core_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(core_info_open);
__init.read = Some(core_info_read);
__init } };
    pub static ssr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(trigger_ssr_open);
__init.write = Some(trigger_ssr_write);
__init } };
    pub static cvp_pwr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cvp_pwr_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static clk_rate_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(clk_rate_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static dsp_debug_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(dsp_debug_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static max_ssr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(max_ssr_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static ssr_stall_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ssr_stall_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static inst_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(inst_info_open);
__init.read = Some(inst_info_read);
__init.release = Some(inst_info_release);
__init } };
}
pub use __globals::msm_cvp_debug;
pub use __globals::msm_cvp_debug_out;
pub use __globals::msm_cvp_fw_low_power_mode;
pub use __globals::msm_cvp_auto_pil;
pub use __globals::msm_cvp_fw_debug;
pub use __globals::msm_cvp_fw_debug_mode;
pub use __globals::msm_cvp_fw_coverage;
pub use __globals::msm_cvp_cacheop_enabled;
pub use __globals::msm_cvp_thermal_mitigation_disabled;
pub use __globals::msm_cvp_cacheop_disabled;
pub use __globals::msm_cvp_probe_allowed;
pub use __globals::msm_cvp_clock_voting;
pub use __globals::msm_cvp_syscache_disable;
pub use __globals::msm_cvp_dsp_disable;
pub use __globals::msm_cvp_mmrm_enabled;
pub use __globals::msm_cvp_dcvs_disable;
pub use __globals::msm_cvp_minidump_enable;
pub use __globals::cvp_kernel_fence_enabled;
pub use __globals::msm_cvp_hw_wd_recovery;
pub use __globals::msm_cvp_smmu_fault_recovery;
pub use __globals::msm_cvp_session_error_recovery;
use __globals::core_info_fops;
use __globals::ssr_fops;
use __globals::cvp_pwr_fops;
use __globals::clk_rate_fops;
use __globals::dsp_debug_fops;
use __globals::max_ssr_fops;
use __globals::ssr_stall_fops;
use __globals::inst_info_fops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_debug: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_debug ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_debug_out: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_debug_out ; .previous");

// source line 65
unsafe extern "C" fn core_info_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Enter\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), ((b"core_info_open\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 72
unsafe extern "C" fn write_str(mut buffer: *mut u8, mut size: u64, mut fmt: *const u8, mut __kforge_va: ...) -> u32 {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut len: u32 = 0 as u32;
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    len = ((vscnprintf(buffer, size, fmt, args)) as u32);
    ();
    return len;
}

// source line 84
unsafe extern "C" fn core_info_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut fw_info: cvp_hal_fw_info = core::mem::zeroed::<cvp_hal_fw_info>();
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut len: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_fw_info: {
        core = (((*(file)).private_data) as *mut msm_cvp_core);
        fw_info = { let mut __init: cvp_hal_fw_info = core::mem::zeroed();
__init.version[0] = (0 as u8);
__init };
        i = (0 as i32);
        rc = (0 as i32);
        len = (0 as i64);
        if (((!(!(core).is_null()))) || ((!(!((*(core)).dev_ops).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params, core: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), core) };
                        }
                    }
                }
            }
            return (0 as i64);
        }
        dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(dbuf).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Allocation failed!\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"core_info_read\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        cur = dbuf;
        end = (cur).wrapping_offset(((4096 as i32)) as isize);
        ops_tbl = (*(core)).dev_ops;
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"===============================\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"CORE %d: %pK\n\0".as_ptr()) as *const u8), (0 as i32), core)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"===============================\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"Core state: %d\n\0".as_ptr()) as *const u8), (*(core)).state)) as isize); cur = __nv; __nv };
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).get_fw_info).is_some())) { (((*(ops_tbl)).get_fw_info).unwrap_unchecked())((*(ops_tbl)).hfi_device_data, (((&raw mut (fw_info))) as *mut cvp_hal_fw_info)) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to read FW info\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_err_fw_info;
        }
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"FW version : %s\n\0".as_ptr()) as *const u8), (((&raw mut (fw_info).version)) as *mut [u8; 128]))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"base addr: 0x%x\n\0".as_ptr()) as *const u8), (fw_info).base_addr)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"register_base: 0x%x\n\0".as_ptr()) as *const u8), (fw_info).register_base)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"register_size: %u\n\0".as_ptr()) as *const u8), (fw_info).register_size)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"irq: %u\n\0".as_ptr()) as *const u8), (fw_info).irq)) as isize); cur = __nv; __nv };
    } // label: err_fw_info
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"completions[%d]: %s\n\0".as_ptr()) as *const u8), i, (if (((completion_done((((((((&raw mut (*(core)).completions)) as *mut completion)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as *mut completion))) as i32)) != 0 { ((b"pending\0".as_ptr()) as *mut u8) } else { ((b"done\0".as_ptr()) as *mut u8) }))) as isize); cur = __nv; __nv };
        }
    }
    len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    kfree(((dbuf) as *const core::ffi::c_void));
    return len;
    0 as i64
}

// source line 146
unsafe extern "C" fn trigger_ssr_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Enter\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), ((b"trigger_ssr_open\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 153
unsafe extern "C" fn trigger_ssr_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ssr_trigger_val: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut size: u64 = 0 as u64;
    let mut kbuf: [u8; 11] = core::mem::zeroed::<[u8; 11]>();
    '__lbl_exit: {
        ssr_trigger_val = (0 as u64);
        rc = (0 as i32);
        core = (((*(filp)).private_data) as *mut msm_cvp_core);
        size = (((10 as i32)) as u64);
        kbuf = { let mut __init: [u8; 11] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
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
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s User memory fault\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"trigger_ssr_write\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = kstrtoul((((((&raw mut (kbuf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (ssr_trigger_val))) as *mut u64));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: returning error err %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        } else {
            msm_cvp_trigger_ssr(core, ((ssr_trigger_val) as u32));
            rc = ((count) as i32);
        }
    } // label: exit
    return ((rc) as i64);
    0 as i64
}

// source line 194
unsafe extern "C" fn cvp_power_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut hfi_device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return (0 as i32);
    }
    ops_tbl = (*(core)).dev_ops;
    if (!(!(ops_tbl).is_null())) {
        return (0 as i32);
    }
    hfi_device = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
    if (!(!(hfi_device).is_null())) {
        return (0 as i32);
    }
    (*(val)) = (((*(hfi_device)).power_enabled) as u64);
    return (0 as i32);
}

// source line 218
unsafe extern "C" fn cvp_power_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut hfi_device: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut rc: i32 = (0 as i32);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*(core)).dev_ops;
    if (!(!(ops_tbl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    hfi_device = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
    if (!(!(hfi_device).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((val) >= ((((1000000 as i32)) as u64))) {
        (*((*(hfi_device)).res)).sw_power_collapsible = ((0 as i32)) != 0;
    } else {
        if ((val) > ((((1000 as i32)) as u64))) {
            (*((*(hfi_device)).res)).sw_power_collapsible = ((1 as i32)) != 0;
            (*((*(hfi_device)).res)).msm_cvp_pwr_collapse_delay = ((val) as u32);
        }
    }
    if (((*(core)).state) == ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((val) > ((0 as u64))) {
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).resume).is_some())) { (((*(ops_tbl)).resume).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
        if (rc) != 0 {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs fail to power on cvp\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 73
unsafe extern "C" fn cvp_pwr_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cvp_power_get), Some(cvp_power_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_debugfs_init_drv() -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_failed_create_dir: {
        dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        dir = debugfs_create_dir(((b"msm_cvp\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
            dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
            break '__lbl_failed_create_dir;
        }
        debugfs_create_x32(((b"debug_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_debug))) as *mut i32)) as *mut u32));
        debugfs_create_x32(((b"fw_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_fw_debug))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"fw_debug_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_fw_debug_mode))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"fw_low_power_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_fw_low_power_mode))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"debug_output\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_debug_out))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"minidump_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_minidump_enable))) as *mut i32)) as *mut u32));
        debugfs_create_bool(((b"fw_coverage\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_cvp_fw_coverage))) as *mut bool));
        debugfs_create_bool(((b"auto_pil\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_cvp_auto_pil))) as *mut bool));
        debugfs_create_u32(((b"kernel_fence\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (cvp_kernel_fence_enabled))) as *mut i32)) as *mut u32));
        debugfs_create_bool(((b"disable_thermal_mitigation\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_cvp_thermal_mitigation_disabled))) as *mut bool));
        debugfs_create_bool(((b"enable_cacheop\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_cvp_cacheop_enabled))) as *mut bool));
        debugfs_create_bool(((b"disable_cvp_syscache\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_cvp_syscache_disable))) as *mut bool));
        debugfs_create_bool(((b"disable_dcvs\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_cvp_dcvs_disable))) as *mut bool));
        debugfs_create_file_full(((b"cvp_power\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cvp_pwr_fops))) as *const file_operations));
        return dir;
    } // label: failed_create_dir
    if !(dir).is_null() {
        debugfs_remove((*(cvp_driver)).debugfs_root);
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create debugfs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 300
unsafe extern "C" fn _clk_rate_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut tbl: *mut allowed_clock_rates_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut allowed_clock_rates_table);
    let mut tbl_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    core = (*(cvp_driver)).cvp_core;
    ops_tbl = (*(core)).dev_ops;
    tbl = ((*(core)).resources).allowed_clks_tbl;
    tbl_size = ((*(core)).resources).allowed_clks_tbl_size;
    if ((val) == ((0 as u64))) {
        let mut hdev: *mut iris_hfi_device = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
        msm_cvp_clock_voting = (0 as i32);
        (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).scale_clocks).is_some())) { (((*(ops_tbl)).scale_clocks).unwrap_unchecked())(((hdev) as *mut core::ffi::c_void), (*(hdev)).clk_freq) } else { (0 as i32) });
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (tbl_size))) { break '__kf_loop_1; }
            if ((val) <= (((((*(tbl).wrapping_offset((i) as isize))).clock_rate) as u64))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (tbl_size)) {
        msm_cvp_clock_voting = ((((*(tbl).wrapping_offset((((tbl_size).wrapping_sub((((1 as i32)) as u32)))) as isize))).clock_rate) as i32);
    } else {
        msm_cvp_clock_voting = ((((*(tbl).wrapping_offset((i) as isize))).clock_rate) as i32);
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Override cvp_clk_rate with %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), msm_cvp_clock_voting) };
                }
            }
        }
    }
    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).scale_clocks).is_some())) { (((*(ops_tbl)).scale_clocks).unwrap_unchecked())((*(ops_tbl)).hfi_device_data, ((msm_cvp_clock_voting) as u32)) } else { (0 as i32) });
    return (0 as i32);
}

// source line 338
unsafe extern "C" fn _clk_rate_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut hdev: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    core = (*(cvp_driver)).cvp_core;
    hdev = (((*((*(core)).dev_ops)).hfi_device_data) as *mut iris_hfi_device);
    if (msm_cvp_clock_voting) != 0 {
        (*(val)) = ((msm_cvp_clock_voting) as u64);
    } else {
        (*(val)) = (((*(hdev)).clk_freq) as u64);
    }
    return (0 as i32);
}

// source line 75
unsafe extern "C" fn clk_rate_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_clk_rate_get), Some(_clk_rate_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 355
unsafe extern "C" fn _dsp_dbg_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    (gfa_cv).debug_mask = ((val) as u32);
    cvp_dsp_send_debug_mask();
    return (0 as i32);
}

// source line 364
unsafe extern "C" fn _dsp_dbg_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    (*(val)) = (((gfa_cv).debug_mask) as u64);
    return (0 as i32);
}

// source line 77
unsafe extern "C" fn dsp_debug_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_dsp_dbg_get), Some(_dsp_dbg_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 373
unsafe extern "C" fn _max_ssr_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut core: *mut msm_cvp_core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        if ((val) < ((((1 as i32)) as u64))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid max_ssr_allowed value %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), val) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
        ((*(core)).resources).max_ssr_allowed = ((val) as u32);
    }
    return (0 as i32);
}

// source line 389
unsafe extern "C" fn _max_ssr_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut core: *mut msm_cvp_core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        (*(val)) = ((((*(core)).resources).max_ssr_allowed) as u64);
    }
    return (0 as i32);
}

// source line 79
unsafe extern "C" fn max_ssr_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_max_ssr_get), Some(_max_ssr_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 401
unsafe extern "C" fn _ssr_stall_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut core: *mut msm_cvp_core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        ((*(core)).resources).fatal_ssr = ((if ((val) >= ((((1 as i32)) as u64))) { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return (0 as i32);
}

// source line 411
unsafe extern "C" fn _ssr_stall_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut core: *mut msm_cvp_core = (*(cvp_driver)).cvp_core;
    if !(core).is_null() {
        (*(val)) = (((if (((((*(core)).resources).fatal_ssr) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64);
    }
    return (0 as i32);
}

// source line 81
unsafe extern "C" fn ssr_stall_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_ssr_stall_get), Some(_ssr_stall_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_debugfs_init_core(mut core: *mut msm_cvp_core, mut parent: *mut dentry) -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_name: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    '__lbl_failed_create_dir: {
        dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(!(core).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params, core: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), core) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        snprintf((((&raw mut (debugfs_name))) as *mut u8), (((50 as i32)) as u64), ((b"core%d\0".as_ptr()) as *const u8), (0 as i32));
        dir = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), parent);
        if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
            dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create debugfs for msm_cvp\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"info\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (core_info_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"trigger_ssr\0".as_ptr()) as *const u8), (((128 as i32)) as u16), dir, ((core) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ssr_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create_file: fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"clock_rate\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (clk_rate_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create_file: clock_rate fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"dsp_debug_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dsp_debug_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create: dsp_debug_level fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"max_ssr_allowed\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (max_ssr_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create: max_ssr_allowed fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"ssr_stall\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ssr_stall_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create: ssr_stall fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        debugfs_create_u32(((b"hw_wd_recovery\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_hw_wd_recovery))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"smmu_fault_recovery\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_smmu_fault_recovery))) as *mut i32)) as *mut u32));
        debugfs_create_u32(((b"session_error_recovery\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_cvp_session_error_recovery))) as *mut i32)) as *mut u32));
    } // label: failed_create_dir
    return dir;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 483
unsafe extern "C" fn inst_info_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Open inode ptr: %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), (*(inode)).i_private) };
                }
            }
        }
    }
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 490
unsafe extern "C" fn publish_unreleased_reference(mut inst: *mut msm_cvp_inst, mut dbuf: *mut *mut u8, mut end: *mut u8) -> i32 {
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s deprecated function\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"publish_unreleased_reference\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 497
unsafe extern "C" fn put_inst_helper(mut kref: *mut kref) {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (!(!(kref).is_null())) {
        return;
    }
    inst = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((18336 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
    msm_cvp_destroy(inst);
}

// source line 508
unsafe extern "C" fn inst_info_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut idata: *mut cvp_core_inst_pair = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_core_inst_pair);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut temp: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut len: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_failed_alloc: {
        idata = (((*(file)).private_data) as *mut cvp_core_inst_pair);
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
        len = (0 as i64);
        if (((((!(!(idata).is_null()))) || ((!(!((*(idata)).core).is_null()))))) || ((!(!((*(idata)).inst).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"inst_info_read\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return (0 as i64);
        }
        core = (*(idata)).core;
        inst = (*(idata)).inst;
        mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
        {
            temp = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; temp = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((temp) == (inst)) {
                    break '__kf_loop_1;
                }
            }
        }
        inst = (if ((((temp) == (inst))) && ((kref_get_unless_zero((((&raw mut (*(inst)).kref)) as *mut kref))) != 0)) { inst } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst) });
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Instance has become obsolete\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"inst_info_read\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return (0 as i64);
        }
        dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(dbuf).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Allocation failed!\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"inst_info_read\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            len = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_failed_alloc;
        }
        cur = dbuf;
        end = (cur).wrapping_offset(((4096 as i32)) as isize);
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"==============================\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"INSTANCE: %pK (%s)\n\0".as_ptr()) as *const u8), inst, (if (((*(inst)).session_type) == ((((1 as i32)) as u32))) { ((b"User\0".as_ptr()) as *mut u8) } else { ((b"Kernel\0".as_ptr()) as *mut u8) }))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"==============================\n\0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"core: %pK\n\0".as_ptr()) as *const u8), (*(inst)).core)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"state: %d\n\0".as_ptr()) as *const u8), (*(inst)).state)) as isize); cur = __nv; __nv };
        { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"secure: %d\n\0".as_ptr()) as *const u8), (((!((!(((((*(inst)).flags) & ((((1 as i32)) as u32)))) != 0))))) as i32))) as isize); cur = __nv; __nv };
        {
            i = (10 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((29 as i32)))) { break '__kf_loop_2; }
                { let __old = cur; let __nv = __old.wrapping_offset((write_str(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"completions[%d]: %s\n\0".as_ptr()) as *const u8), i, (if (((completion_done((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((((i).wrapping_sub((10 as i32)))) as isize))) as *mut completion))) as i32)) != 0 { ((b"pending\0".as_ptr()) as *mut u8) } else { ((b"done\0".as_ptr()) as *mut u8) }))) as isize); cur = __nv; __nv };
            }
        }
        publish_unreleased_reference(inst, (((&raw mut (cur))) as *mut *mut u8), end);
        len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
        kfree(((dbuf) as *const core::ffi::c_void));
    } // label: failed_alloc
    kref_put((((&raw mut (*(inst)).kref)) as *mut kref), Some(put_inst_helper));
    return len;
    0 as i64
}

// source line 573
unsafe extern "C" fn inst_info_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Release inode ptr: %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), (*(inode)).i_private) };
                }
            }
        }
    }
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_debugfs_init_inst(mut inst: *mut msm_cvp_inst, mut parent: *mut dentry) -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut info: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_name: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut idata: *mut cvp_core_inst_pair = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_core_inst_pair);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_failed_create_dir: {
            '__lbl_failed_create_file: {
                dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                idata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_core_inst_pair);
                if (!(!(inst).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params, inst: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                                }
                            }
                        }
                    }
                    break '__lbl_exit;
                }
                snprintf((((&raw mut (debugfs_name))) as *mut u8), (((50 as i32)) as u64), ((b"inst_%pK\0".as_ptr()) as *const u8), inst);
                idata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_core_inst_pair);
                if (!(!(idata).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Allocation failed!\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_debugfs_init_inst\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__lbl_exit;
                }
                (*(idata)).core = (*(inst)).core;
                (*(idata)).inst = inst;
                dir = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), parent);
                if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                    dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create debugfs for msm_cvp\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    break '__lbl_failed_create_dir;
                }
                info = debugfs_create_file_full(((b"info\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((idata) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (inst_info_fops))) as *const file_operations));
                if (!(!(info).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: debugfs_create_file: info fail\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    break '__lbl_failed_create_file;
                }
                (*((*(dir)).d_inode)).i_private = (*((*(info)).d_inode)).i_private;
                ((*((((&raw mut ((*(inst)).debug).pdata)) as *mut cvp_profile_data)).wrapping_offset(((3 as i32)) as isize))).sampling = (1 as i32);
                return dir;
            } // label: failed_create_file
            debugfs_remove(dir);
            dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        } // label: failed_create_dir
        kfree(((idata) as *const core::ffi::c_void));
    } // label: exit
    return dir;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_debugfs_deinit_inst(mut inst: *mut msm_cvp_inst) {
    let mut dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).debugfs_root).is_null())))) {
        return;
    }
    dentry = (*(inst)).debugfs_root;
    if !((*(dentry)).d_inode).is_null() {
        {
            if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: Destroy %pK\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), (*((*(dentry)).d_inode)).i_private) };
                    }
                }
            }
        }
        kfree((((*((*(dentry)).d_inode)).i_private) as *const core::ffi::c_void));
        (*((*(dentry)).d_inode)).i_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    debugfs_remove(dentry);
    (*(inst)).debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

