// ===========================================================================
// LAYER 1: Module Core Logic — tz_log
// Source: qcom/opensource/securemsm-kernel/tz_log/tz_log.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut tzdbg: tzdbg = unsafe { { let mut __init: tzdbg = core::mem::zeroed();
__init.stat[0].name = ((b"boot\0".as_ptr()) as *mut u8);
__init.stat[1].name = ((b"reset\0".as_ptr()) as *mut u8);
__init.stat[2].name = ((b"interrupt\0".as_ptr()) as *mut u8);
__init.stat[3].name = ((b"vmid\0".as_ptr()) as *mut u8);
__init.stat[4].name = ((b"general\0".as_ptr()) as *mut u8);
__init.stat[5].name = ((b"log\0".as_ptr()) as *mut u8);
__init.stat[6].name = ((b"qsee_log\0".as_ptr()) as *mut u8);
__init.stat[7].name = ((b"hyp_general\0".as_ptr()) as *mut u8);
__init.stat[8].name = ((b"hyp_log\0".as_ptr()) as *mut u8);
__init.stat[9].name = ((b"rm_log\0".as_ptr()) as *mut u8);
__init.stat[10].name = ((b"tme_log\0".as_ptr()) as *mut u8);
__init } };
    pub static mut g_qsee_log: *mut tzdbg_log_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_log_t);
    pub static mut g_qsee_log_v2: *mut tzdbg_log_v2_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_log_v2_t);
    pub static mut coh_pmem: u64 = 0 as u64;
    pub static mut debug_rw_buf_size: u32 = 0 as u32;
    pub static mut display_buf_size: u32 = 0 as u32;
    pub static mut qseelog_buf_size: u32 = 0 as u32;
    pub static mut disp_buf_paddr: u64 = 0 as u64;
    pub static mut tmecrashdump_address_offset: u32 = 0 as u32;
    pub static mut qseelog_shmbridge_handle: u64 = 0 as u64;
    pub static mut enc_qseelog_info: encrypted_log_info = unsafe { core::mem::zeroed() };
    pub static mut enc_tzlog_info: encrypted_log_info = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut tzdbg_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_flags = (0 as u32);
__init.proc_read = Some(tzdbg_fs_read);
__init.proc_open = Some(tzdbg_procfs_open);
__init.proc_release = Some(tzdbg_procfs_release);
__init.proc_lseek = Some(tzdbg_procfs_lseek);
__init } };
    pub static tzlog_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 116u8;
__init[0].compatible[6] = 122u8;
__init[0].compatible[7] = 45u8;
__init[0].compatible[8] = 108u8;
__init[0].compatible[9] = 111u8;
__init[0].compatible[10] = 103u8;
__init } };
    pub static mut tz_log_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(tz_log_probe);
__init.remove = Some(tz_log_remove);
__init.driver.name = ((b"tz_log\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (tzlog_match))) as *const of_device_id);
__init.driver.probe_type = (((1 as i32)) as u32);
__init } };
}
use __globals::tzdbg;
use __globals::g_qsee_log;
use __globals::g_qsee_log_v2;
use __globals::coh_pmem;
use __globals::debug_rw_buf_size;
use __globals::display_buf_size;
use __globals::qseelog_buf_size;
use __globals::disp_buf_paddr;
use __globals::tmecrashdump_address_offset;
use __globals::qseelog_shmbridge_handle;
use __globals::enc_qseelog_info;
use __globals::enc_tzlog_info;
pub use __globals::tzdbg_fops;
use __globals::tzlog_match;
use __globals::tz_log_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, tz_log_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, tz_log_driver_exit");

// source line 505
unsafe extern "C" fn _disp_tz_general_stats() -> i32 {
    let mut len: i32 = (0 as i32);
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))) as u64), ((b"   Version        : 0x%x\n   Magic Number   : 0x%x\n   Number of CPU  : %d\n\0".as_ptr()) as *const u8), (*((tzdbg).diag_buf)).version, (*((tzdbg).diag_buf)).magic_num, (*((tzdbg).diag_buf)).cpu_count)); len = __nv; __nv };
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((4 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 520
unsafe extern "C" fn _disp_tz_vmid_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut num_vmid: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut ptr: *mut tzdbg_vmid_t = ((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).vmid_info_off) as isize)) as *mut tzdbg_vmid_t);
    num_vmid = (({ let __a: u64 = (((((*((tzdbg).diag_buf)).boot_info_off).wrapping_sub((*((tzdbg).diag_buf)).vmid_info_off))) as u64); let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vmid))) { break '__kf_loop_1; }
            if (((((*(ptr)).vmid) as i32)) < ((255 as i32))) {
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"   0x%x        %s\n\0".as_ptr()) as *const u8), (((*(ptr)).vmid) as u32), (((&raw mut (*(ptr)).desc)) as *mut u8))); len = __nv; __nv };
            }
            if ((((len) as u32)) > (((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into the buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_vmid_stats\0".as_ptr()) as *const u8), (541 as i32), ((b"_disp_tz_vmid_stats\0".as_ptr()) as *const u8)) };
                break '__kf_loop_1;
            }
            { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old };
        }
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((3 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 551
unsafe extern "C" fn _disp_tz_boot_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut ptr: *mut tzdbg_boot_info_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_boot_info_t);
    let mut ptr_64: *mut tzdbg_boot_info64_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_boot_info64_t);
    { {
}
_printk(((b"\x016%s:[%s][%d]: qsee_version = 0x%x\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_boot_stats\0".as_ptr()) as *const u8), (558 as i32), (tzdbg).tz_version) };
    if (((tzdbg).tz_version) >= ((((8388608 as i32)) as u32))) {
        ptr_64 = ((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).boot_info_off) as isize)) as *mut tzdbg_boot_info64_t);
    } else {
        ptr = ((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).boot_info_off) as isize)) as *mut tzdbg_boot_info_t);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((tzdbg).diag_buf)).cpu_count))) { break '__kf_loop_1; }
            if (((tzdbg).tz_version) >= ((((8388608 as i32)) as u32))) {
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"  CPU #: %d\n     Warmboot jump address : 0x%llx\n     Warmboot entry CPU counter : 0x%x\n     Warmboot exit CPU counter : 0x%x\n     Power Collapse entry CPU counter : 0x%x\n     Power Collapse exit CPU counter : 0x%x\n     Psci entry CPU counter : 0x%x\n     Psci exit CPU counter : 0x%x\n     Warmboot Jump Address Instruction : 0x%x\n\0".as_ptr()) as *const u8), i, (*(ptr_64)).warm_jmp_addr, (*(ptr_64)).wb_entry_cnt, (*(ptr_64)).wb_exit_cnt, (*(ptr_64)).pc_entry_cnt, (*(ptr_64)).pc_exit_cnt, (*(ptr_64)).psci_entry_cnt, (*(ptr_64)).psci_exit_cnt, (*(ptr_64)).warm_jmp_instr)); len = __nv; __nv };
                if ((((len) as u32)) > (((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into the buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_boot_stats\0".as_ptr()) as *const u8), (591 as i32), ((b"_disp_tz_boot_stats\0".as_ptr()) as *const u8)) };
                    break '__kf_loop_1;
                }
                { let __old = ptr_64; let __nv = (__old).wrapping_offset(1); ptr_64 = __nv; __old };
            } else {
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"  CPU #: %d\n     Warmboot jump address     : 0x%x\n     Warmboot entry CPU counter: 0x%x\n     Warmboot exit CPU counter : 0x%x\n     Power Collapse entry CPU counter: 0x%x\n     Power Collapse exit CPU counter : 0x%x\n\0".as_ptr()) as *const u8), i, (*(ptr)).warm_jmp_addr, (*(ptr)).wb_entry_cnt, (*(ptr)).wb_exit_cnt, (*(ptr)).pc_entry_cnt, (*(ptr)).pc_exit_cnt)); len = __nv; __nv };
                if ((((len) as u32)) > (((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into the buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_boot_stats\0".as_ptr()) as *const u8), (612 as i32), ((b"_disp_tz_boot_stats\0".as_ptr()) as *const u8)) };
                    break '__kf_loop_1;
                }
                { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old };
            }
        }
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((0 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 622
unsafe extern "C" fn _disp_tz_reset_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut ptr: *mut tzdbg_reset_info_t = ((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).reset_info_off) as isize)) as *mut tzdbg_reset_info_t);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((tzdbg).diag_buf)).cpu_count))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"  CPU #: %d\n     Reset Type (reason)       : 0x%x\n     Reset counter             : 0x%x\n\0".as_ptr()) as *const u8), i, (*(ptr)).reset_type, (*(ptr)).reset_cnt)); len = __nv; __nv };
            if ((((len) as u32)) > (((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into the buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_reset_stats\0".as_ptr()) as *const u8), (641 as i32), ((b"_disp_tz_reset_stats\0".as_ptr()) as *const u8)) };
                break '__kf_loop_1;
            }
            { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old };
        }
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((1 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 651
unsafe extern "C" fn _disp_tz_interrupt_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut num_int: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tzdbg_ptr: *mut tzdbg_int_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_int_t);
    let mut tzdbg_ptr_tz40: *mut tzdbg_int_t_tz40 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_int_t_tz40);
    num_int = ((((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((((((*((tzdbg).diag_buf)).int_info_off) as u64)).wrapping_sub((4u64)))) as isize)) as *mut u32)) as *mut i32);
    ptr = ((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).int_info_off) as isize)) as *mut core::ffi::c_void);
    { {
}
_printk(((b"\x016%s:[%s][%d]: qsee_version = 0x%x\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_interrupt_stats\0".as_ptr()) as *const u8), (665 as i32), (tzdbg).tz_version) };
    if (((tzdbg).tz_version) < ((((16777216 as i32)) as u32))) {
        tzdbg_ptr = ((ptr) as *mut tzdbg_int_t);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(num_int))))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"     Interrupt Number          : 0x%x\n     Type of Interrupt         : 0x%x\n     Description of interrupt  : %s\n\0".as_ptr()) as *const u8), (*(tzdbg_ptr)).int_num, (((*(tzdbg_ptr)).int_info) as u32), (((&raw mut (*(tzdbg_ptr)).int_desc)) as *mut u8))); len = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*((tzdbg).diag_buf)).cpu_count))) { break '__kf_loop_2; }
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"     int_count on CPU # %d      : %u\n\0".as_ptr()) as *const u8), ((j) as u32), (((*((((&raw mut (*(tzdbg_ptr)).int_count)) as *mut u64)).wrapping_offset((j) as isize))) as u32))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))) as u64), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                if ((((len) as u32)) > (((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into buf\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_interrupt_stats\0".as_ptr()) as *const u8), (690 as i32), ((b"_disp_tz_interrupt_stats\0".as_ptr()) as *const u8)) };
                    break '__kf_loop_1;
                }
                { let __old = tzdbg_ptr; let __nv = (__old).wrapping_offset(1); tzdbg_ptr = __nv; __old };
            }
        }
    } else {
        tzdbg_ptr_tz40 = ((ptr) as *mut tzdbg_int_t_tz40);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(num_int))))) { break '__kf_loop_3; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"     Interrupt Number          : 0x%x\n     Type of Interrupt         : 0x%x\n     Description of interrupt  : %s\n\0".as_ptr()) as *const u8), (*(tzdbg_ptr_tz40)).int_num, (((*(tzdbg_ptr_tz40)).int_info) as u32), (((&raw mut (*(tzdbg_ptr_tz40)).int_desc)) as *mut u8))); len = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*((tzdbg).diag_buf)).cpu_count))) { break '__kf_loop_4; }
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"     int_count on CPU # %d      : %u\n\0".as_ptr()) as *const u8), ((j) as u32), (*((((&raw mut (*(tzdbg_ptr_tz40)).int_count)) as *mut u32)).wrapping_offset((j) as isize)))); len = __nv; __nv };
                    }
                }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))) as u64), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                if ((((len) as u32)) > (((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                    { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into buf\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_tz_interrupt_stats\0".as_ptr()) as *const u8), (718 as i32), ((b"_disp_tz_interrupt_stats\0".as_ptr()) as *const u8)) };
                    break '__kf_loop_3;
                }
                { let __old = tzdbg_ptr_tz40; let __nv = (__old).wrapping_offset(1); tzdbg_ptr_tz40 = __nv; __old };
            }
        }
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((2 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 729
unsafe extern "C" fn _disp_tz_log_stats_legacy() -> i32 {
    let mut len: i32 = (0 as i32);
    let mut ptr: *mut u8 = ((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).ring_off) as isize);
    { let __old = len; let __nv = __old.wrapping_add(scnprintf((tzdbg).disp_buf, ((((((debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"%s\n\0".as_ptr()) as *const u8), ptr)); len = __nv; __nv };
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((5 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 743
unsafe extern "C" fn _disp_log_stats(mut log: *mut tzdbg_log_t, mut log_start: *mut tzdbg_log_pos_t, mut log_len: u32, mut count: u64, mut buf_idx: u32) -> i32 {
    let mut wrap_start: u32 = 0 as u32;
    let mut wrap_end: u32 = 0 as u32;
    let mut wrap_cnt: u32 = 0 as u32;
    let mut max_len: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    wrap_start = (((*(log_start)).wrap) as u32);
    wrap_end = ((((*(log)).log_pos).wrap) as u32);
    if ((wrap_end) >= (wrap_start)) {
        wrap_cnt = ((wrap_end).wrapping_sub(wrap_start));
    } else {
        wrap_cnt = (((2 as i32)) as u32);
    }
    if ((wrap_cnt) > ((((1 as i32)) as u32))) {
        (*(log_start)).wrap = ((((((((*(log)).log_pos).wrap) as i32)).wrapping_sub((1 as i32)))) as u16);
        (*(log_start)).offset = (({ let __a: u32 = ((((((((*(log)).log_pos).offset) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
    } else {
        if ((((wrap_cnt) == ((((1 as i32)) as u32)))) && (((((((*(log)).log_pos).offset) as i32)) > ((((*(log_start)).offset) as i32))))) {
            (*(log_start)).offset = (({ let __a: u32 = ((((((((*(log)).log_pos).offset) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
        }
    }
    (0 as i32);
    '__kf_loop_1: while (((((*(log_start)).offset) as i32)) == (((((*(log)).log_pos).offset) as i32))) {
        let mut t: u64 = msleep_interruptible((((50 as i32)) as u32));
        if ((t) != ((0 as u64))) {
            return (0 as i32);
        }
        if ((buf_idx) == ((((5 as i32)) as u32))) {
            memcpy_fromio((((tzdbg).diag_buf) as *mut core::ffi::c_void), (((tzdbg).virt_iobase) as *const core::ffi::c_void), ((debug_rw_buf_size) as u64));
        }
    }
    max_len = (((if ((count) > (((debug_rw_buf_size) as u64))) { ((debug_rw_buf_size) as u64) } else { count })) as i32);
    (0 as i32);
    '__kf_loop_2: while (((((((*(log_start)).offset) as i32)) != (((((*(log)).log_pos).offset) as i32)))) && (((len) < (max_len)))) {
        (*((tzdbg).disp_buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (*((((&raw mut (*(log)).log_buf)) as *mut u8)).wrapping_offset(((*(log_start)).offset) as isize));
        (*(log_start)).offset = (({ let __a: u32 = (((((((*(log_start)).offset) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
        if (((((*(log_start)).offset) as i32)) == ((0 as i32))) {
            { let __lp = ((&raw mut (*(log_start)).wrap)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
        { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __nv };
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((buf_idx) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 818
unsafe extern "C" fn _disp_log_stats_v2(mut log: *mut tzdbg_log_v2_t, mut log_start: *mut tzdbg_log_pos_v2_t, mut log_len: u32, mut count: u64, mut buf_idx: u32) -> i32 {
    let mut wrap_start: u32 = 0 as u32;
    let mut wrap_end: u32 = 0 as u32;
    let mut wrap_cnt: u32 = 0 as u32;
    let mut max_len: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    wrap_start = (*(log_start)).wrap;
    wrap_end = ((*(log)).log_pos).wrap;
    if ((wrap_end) >= (wrap_start)) {
        wrap_cnt = ((wrap_end).wrapping_sub(wrap_start));
    } else {
        wrap_cnt = (((2 as i32)) as u32);
    }
    if ((wrap_cnt) > ((((1 as i32)) as u32))) {
        (*(log_start)).wrap = ((((*(log)).log_pos).wrap).wrapping_sub((((1 as i32)) as u32)));
        (*(log_start)).offset = { let __a: u32 = ((((*(log)).log_pos).offset).wrapping_add((((1 as i32)) as u32))); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    } else {
        if ((((wrap_cnt) == ((((1 as i32)) as u32)))) && (((((*(log)).log_pos).offset) > ((*(log_start)).offset)))) {
            (*(log_start)).offset = { let __a: u32 = ((((*(log)).log_pos).offset).wrapping_add((((1 as i32)) as u32))); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    (0 as i32);
    '__kf_loop_1: while (((*(log_start)).offset) == (((*(log)).log_pos).offset)) {
        let mut t: u64 = msleep_interruptible((((50 as i32)) as u32));
        if ((t) != ((0 as u64))) {
            return (0 as i32);
        }
        if ((buf_idx) == ((((5 as i32)) as u32))) {
            memcpy_fromio((((tzdbg).diag_buf) as *mut core::ffi::c_void), (((tzdbg).virt_iobase) as *const core::ffi::c_void), ((debug_rw_buf_size) as u64));
        }
    }
    max_len = (((if ((count) > (((debug_rw_buf_size) as u64))) { ((debug_rw_buf_size) as u64) } else { count })) as i32);
    (0 as i32);
    '__kf_loop_2: while (((((*(log_start)).offset) != (((*(log)).log_pos).offset))) && (((len) < (max_len)))) {
        (*((tzdbg).disp_buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (*((((&raw mut (*(log)).log_buf)) as *mut u8)).wrapping_offset(((*(log_start)).offset) as isize));
        (*(log_start)).offset = { let __a: u32 = (((*(log_start)).offset).wrapping_add((((1 as i32)) as u32))); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if (((*(log_start)).offset) == ((0 as u32))) {
            { let __lp = ((&raw mut (*(log_start)).wrap)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
        { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __nv };
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((buf_idx) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 894
unsafe extern "C" fn __disp_hyp_log_stats(mut log: *mut u8, mut log_start: *mut hypdbg_log_pos_t, mut log_len: u32, mut count: u64, mut buf_idx: u32) -> i32 {
    let mut hyp: *mut hypdbg_t = (tzdbg).hyp_diag_buf;
    let mut t: u64 = (0 as u64);
    let mut wrap_start: u32 = 0 as u32;
    let mut wrap_end: u32 = 0 as u32;
    let mut wrap_cnt: u32 = 0 as u32;
    let mut max_len: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    wrap_start = (((*(log_start)).wrap) as u32);
    wrap_end = ((((*(hyp)).log_pos).wrap) as u32);
    if ((wrap_end) >= (wrap_start)) {
        wrap_cnt = ((wrap_end).wrapping_sub(wrap_start));
    } else {
        wrap_cnt = (((2 as i32)) as u32);
    }
    if ((wrap_cnt) > ((((1 as i32)) as u32))) {
        (*(log_start)).wrap = ((((((((*(hyp)).log_pos).wrap) as i32)).wrapping_sub((1 as i32)))) as u16);
        (*(log_start)).offset = (({ let __a: u32 = ((((((((*(hyp)).log_pos).offset) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
    } else {
        if ((((wrap_cnt) == ((((1 as i32)) as u32)))) && (((((((*(hyp)).log_pos).offset) as i32)) > ((((*(log_start)).offset) as i32))))) {
            (*(log_start)).offset = (({ let __a: u32 = ((((((((*(hyp)).log_pos).offset) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
        }
    }
    '__kf_loop_1: while (((((*(log_start)).offset) as i32)) == (((((*(hyp)).log_pos).offset) as i32))) {
        t = msleep_interruptible((((50 as i32)) as u32));
        if ((t) != ((0 as u64))) {
            return (0 as i32);
        }
        memcpy_fromio((((tzdbg).hyp_diag_buf) as *mut core::ffi::c_void), (((tzdbg).hyp_virt_iobase) as *const core::ffi::c_void), (((tzdbg).hyp_debug_rw_buf_size) as u64));
    }
    max_len = (((if ((count) > ((((tzdbg).hyp_debug_rw_buf_size) as u64))) { (((tzdbg).hyp_debug_rw_buf_size) as u64) } else { count })) as i32);
    '__kf_loop_2: while (((((((*(log_start)).offset) as i32)) != (((((*(hyp)).log_pos).offset) as i32)))) && (((len) < (max_len)))) {
        (*((tzdbg).disp_buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (*(log).wrapping_offset(((*(log_start)).offset) as isize));
        (*(log_start)).offset = (({ let __a: u32 = (((((((*(log_start)).offset) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = log_len; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
        if (((((*(log_start)).offset) as i32)) == ((0 as i32))) {
            { let __lp = ((&raw mut (*(log_start)).wrap)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
        { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __nv };
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((buf_idx) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 965
unsafe extern "C" fn __disp_rm_log_stats(mut log_ptr: *mut u8, mut max_len: u32) -> i32 {
    let mut i: u32 = (0 as u32);
    '__kf_loop_1: while ((((i) < (max_len))) && (((i) < (display_buf_size)))) {
        (*((tzdbg).disp_buf).wrapping_offset((i) as isize)) = (*(log_ptr).wrapping_offset((i) as isize));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if ((i) != (max_len)) {
        { {
}
_printk(((b"\x013%s:[%s][%d]: Dropping RM log message, max_len:%d display_buf_size:%d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"__disp_rm_log_stats\0".as_ptr()) as *const u8), (977 as i32), i, display_buf_size) };
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((9 as i32)) as isize))).data = (tzdbg).disp_buf;
    return ((i) as i32);
}

// source line 982
unsafe extern "C" fn print_text(mut intro_message: *mut u8, mut text_addr: *mut u8, mut size: u32, mut buf: *mut u8, mut buf_len: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut len: i32 = (0 as i32);
    (0 as i32);
    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((buf_len).wrapping_sub(((len) as u32)))) as u64), ((b"%s\n\0".as_ptr()) as *const u8), intro_message)); len = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((buf_len) <= (((((len).wrapping_add((6 as i32)))) as u32))) {
                { {
}
_printk(((b"\x013%s:[%s][%d]: buffer not enough, buf_len %d, len %d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"print_text\0".as_ptr()) as *const u8), (995 as i32), buf_len, len) };
                return ((buf_len) as i32);
            }
            { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((buf_len).wrapping_sub(((len) as u32)))) as u64), ((b"%02hhx \0".as_ptr()) as *const u8), (((*(text_addr).wrapping_offset((i) as isize))) as i32))); len = __nv; __nv };
            if ((((i) & ((((31 as i32)) as u32)))) == ((((31 as i32)) as u32))) {
                { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((buf_len).wrapping_sub(((len) as u32)))) as u64), ((b"%c\0".as_ptr()) as *const u8), (10 as i32))); len = __nv; __nv };
            }
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((buf_len).wrapping_sub(((len) as u32)))) as u64), ((b"%c\0".as_ptr()) as *const u8), (10 as i32))); len = __nv; __nv };
    return len;
}

// source line 1007
unsafe extern "C" fn _disp_encrpted_log_stats(mut enc_log_info: *mut encrypted_log_info, mut r#type: u32, mut log_id: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut encr_log_head: *mut tzbsp_encr_log_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzbsp_encr_log_t);
    let mut size: u32 = (0 as u32);
    if (((!((tzdbg).is_full_encrypted_tz_logs_supported))) && (((((tzdbg).is_full_encrypted_tz_logs_enabled) as i32)) != 0)) {
        { {
}
_printk(((b"\x016%s:[%s][%d]: TZ not supporting full encrypted log functionality\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_encrpted_log_stats\0".as_ptr()) as *const u8), (1016 as i32)) };
    }
    ret = qcom_scm_request_encrypted_log((*(enc_log_info)).paddr, (*(enc_log_info)).size, log_id, (tzdbg).is_full_encrypted_tz_logs_supported, (tzdbg).is_full_encrypted_tz_logs_enabled);
    if (ret) != 0 {
        return (0 as i32);
    }
    encr_log_head = (((*(enc_log_info)).vaddr) as *mut tzbsp_encr_log_t);
    (0 as i32);
    size = (*(encr_log_head)).encr_log_buff_size;
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((display_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"\n-------- New Encrypted %s --------\n\0".as_ptr()) as *const u8), (if ((log_id) == ((((1 as i32)) as u32))) { ((b"QSEE Log\0".as_ptr()) as *mut u8) } else { ((b"TZ Dialog\0".as_ptr()) as *mut u8) }))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), ((((((display_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"\nMagic_Num :\n0x%x\n\nVerion :\n%d\n\nEncr_Log_Buff_Size :\n%d\n\nWrap_Count :\n%d\n\0".as_ptr()) as *const u8), (*(encr_log_head)).magic_num, (*(encr_log_head)).version, (*(encr_log_head)).encr_log_buff_size, (((*(encr_log_head)).wrap_count) as i32))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(print_text(((b"\nKey : \0".as_ptr()) as *mut u8), (((&raw mut (*(encr_log_head)).key)) as *mut u8), (((256 as i32)) as u32), ((tzdbg).disp_buf).wrapping_offset((len) as isize), display_buf_size)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(print_text(((b"\nNonce : \0".as_ptr()) as *mut u8), (((&raw mut (*(encr_log_head)).nonce)) as *mut u8), (((12 as i32)) as u32), ((tzdbg).disp_buf).wrapping_offset((len) as isize), ((display_buf_size).wrapping_sub(((len) as u32))))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(print_text(((b"\nTag : \0".as_ptr()) as *mut u8), (((&raw mut (*(encr_log_head)).tag)) as *mut u8), (((16 as i32)) as u32), ((tzdbg).disp_buf).wrapping_offset((len) as isize), ((display_buf_size).wrapping_sub(((len) as u32))))); len = __nv; __nv };
    if ((((len) as u32)) > (((display_buf_size).wrapping_sub(size)))) {
        { {
}
_printk(((b"\x014%s:[%s][%d]: Cannot fit all info into the buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_encrpted_log_stats\0".as_ptr()) as *const u8), (1055 as i32)) };
    }
    (0 as i32);
    { let __old = len; let __nv = __old.wrapping_add(print_text(((b"\nLog : \0".as_ptr()) as *mut u8), (((&raw mut (*(encr_log_head)).log_buf)) as *mut u8), size, ((tzdbg).disp_buf).wrapping_offset((len) as isize), ((display_buf_size).wrapping_sub(((len) as u32))))); len = __nv; __nv };
    memset((*(enc_log_info)).vaddr, (0 as i32), (*(enc_log_info)).size);
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((r#type) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 1067
unsafe extern "C" fn _disp_tz_log_stats(mut count: u64) -> i32 {
    static mut log_start_v2: tzdbg_log_pos_v2_t = unsafe { { let mut __init: tzdbg_log_pos_v2_t = core::mem::zeroed();
__init.wrap = (0 as u32);
__init } };
    static mut log_start: tzdbg_log_pos_t = unsafe { { let mut __init: tzdbg_log_pos_t = core::mem::zeroed();
__init.wrap = (0 as u16);
__init } };
    let mut log_v2_ptr: *mut tzdbg_log_v2_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tzdbg_log_v2_t);
    let mut log_ptr: *mut tzdbg_log_t = (((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).ring_off) as isize)).wrapping_offset((((4 as u64)) as isize).wrapping_neg())) as *mut tzdbg_log_t);
    log_v2_ptr = (((((((tzdbg).diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).diag_buf)).ring_off) as isize)).wrapping_offset((((8 as u64)) as isize).wrapping_neg())) as *mut tzdbg_log_v2_t);
    if (!((tzdbg).is_enlarged_buf)) {
        return _disp_log_stats(log_ptr, (((&raw mut (log_start))) as *mut tzdbg_log_pos_t), (*((tzdbg).diag_buf)).ring_len, count, (((5 as i32)) as u32));
    }
    return _disp_log_stats_v2(log_v2_ptr, (((&raw mut (log_start_v2))) as *mut tzdbg_log_pos_v2_t), (*((tzdbg).diag_buf)).ring_len, count, (((5 as i32)) as u32));
}

// source line 1090
unsafe extern "C" fn _disp_hyp_log_stats(mut count: u64) -> i32 {
    static mut log_start: hypdbg_log_pos_t = unsafe { { let mut __init: hypdbg_log_pos_t = core::mem::zeroed();
__init.wrap = (0 as u16);
__init } };
    let mut log_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut log_len: u32 = 0 as u32;
    log_ptr = ((((tzdbg).hyp_diag_buf) as *mut u8)).wrapping_offset(((*((tzdbg).hyp_diag_buf)).ring_off) as isize);
    log_len = (((tzdbg).hyp_debug_rw_buf_size).wrapping_sub((*((tzdbg).hyp_diag_buf)).ring_off));
    return __disp_hyp_log_stats(log_ptr, (((&raw mut (log_start))) as *mut hypdbg_log_pos_t), log_len, count, (((8 as i32)) as u32));
}

// source line 1104
unsafe extern "C" fn _disp_rm_log_stats(mut count: u64) -> i32 {
    static mut log_start: rmdbg_log_pos_t = unsafe { { let mut __init: rmdbg_log_pos_t = core::mem::zeroed();
__init.read_idx = (0 as u32);
__init } };
    let mut p_log_hdr: *mut rmdbg_log_hdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmdbg_log_hdr_t);
    let mut log_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut log_len: u32 = (0 as u32);
    static mut wrap_around: bool = unsafe { ((0 as i32)) != 0 };
    if (((((log_start).size) == ((0 as u32)))) && ((((wrap_around) as i32)) != 0)) {
        wrap_around = ((0 as i32)) != 0;
        return (0 as i32);
    }
    if (((tzdbg).rmlog_rw_buf_size) != ((0 as u32))) {
        if (!(wrap_around)) {
            memcpy_fromio((((tzdbg).rm_diag_buf) as *mut core::ffi::c_void), (((tzdbg).rmlog_virt_iobase) as *const core::ffi::c_void), (((tzdbg).rmlog_rw_buf_size) as u64));
            p_log_hdr = (((tzdbg).rm_diag_buf) as *mut rmdbg_log_hdr_t);
            (log_start).read_idx = (0 as u32);
            (log_start).size = (*(p_log_hdr)).size;
        }
        log_ptr = ((tzdbg).rm_diag_buf).wrapping_offset(((8u64)) as isize);
    } else {
        { {
}
_printk(((b"\x013%s:[%s][%d]: There is no RM log to read, size is %d!\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_rm_log_stats\0".as_ptr()) as *const u8), (1137 as i32), (tzdbg).rmlog_rw_buf_size) };
        return (0 as i32);
    }
    log_len = (log_start).size;
    { let __old = log_ptr; let __nv = __old.wrapping_offset(((log_start).read_idx) as isize); log_ptr = __nv; __nv };
    log_len = (((if ((count) > (((log_len) as u64))) { ((log_len) as u64) } else { count })) as u32);
    { let __lp = ((&raw mut (log_start).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(log_len); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (log_start).read_idx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(log_len); *__lp = __nv; __nv };
    if ((log_start).size) != 0 {
        wrap_around = ((1 as i32)) != 0;
    }
    return __disp_rm_log_stats(log_ptr, log_len);
}

// source line 1153
unsafe extern "C" fn _disp_qsee_log_stats(mut count: u64) -> i32 {
    static mut log_start: tzdbg_log_pos_t = unsafe { { let mut __init: tzdbg_log_pos_t = core::mem::zeroed();
__init.wrap = (0 as u16);
__init } };
    static mut log_start_v2: tzdbg_log_pos_v2_t = unsafe { { let mut __init: tzdbg_log_pos_v2_t = core::mem::zeroed();
__init.wrap = (0 as u32);
__init } };
    if (!((tzdbg).is_enlarged_buf)) {
        return _disp_log_stats(g_qsee_log, (((&raw mut (log_start))) as *mut tzdbg_log_pos_t), (((32764 as u64)) as u32), count, (((6 as i32)) as u32));
    }
    return _disp_log_stats_v2(g_qsee_log_v2, (((&raw mut (log_start_v2))) as *mut tzdbg_log_pos_v2_t), (((131064 as u64)) as u32), count, (((6 as i32)) as u32));
}

// source line 1168
unsafe extern "C" fn _disp_hyp_general_stats(mut count: u64) -> i32 {
    let mut len: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut ptr: *mut hypdbg_boot_info_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hypdbg_boot_info_t);
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), (((((tzdbg).hyp_debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))) as u64), ((b"   Magic Number    : 0x%x\n   CPU Count       : 0x%x\n   S2 Fault Counter: 0x%x\n\0".as_ptr()) as *const u8), (*((tzdbg).hyp_diag_buf)).magic_num, (*((tzdbg).hyp_diag_buf)).cpu_count, (*((tzdbg).hyp_diag_buf)).s2_fault_counter)); len = __nv; __nv };
    ptr = (((&raw mut (*((tzdbg).hyp_diag_buf)).boot_info)) as *mut hypdbg_boot_info_t);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((tzdbg).hyp_diag_buf)).cpu_count))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(scnprintf(((tzdbg).disp_buf).wrapping_offset((len) as isize), (((((((tzdbg).hyp_debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((len) as u32)))) as u64), ((b"  CPU #: %d\n     Warmboot entry CPU counter: 0x%x\n     Warmboot exit CPU counter : 0x%x\n\0".as_ptr()) as *const u8), i, (*(ptr)).warm_entry_cnt, (*(ptr)).warm_exit_cnt)); len = __nv; __nv };
            if ((((len) as u32)) > ((((tzdbg).hyp_debug_rw_buf_size).wrapping_sub((((1 as i32)) as u32))))) {
                { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Cannot fit all info into the buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"_disp_hyp_general_stats\0".as_ptr()) as *const u8), (1194 as i32), ((b"_disp_hyp_general_stats\0".as_ptr()) as *const u8)) };
                break '__kf_loop_1;
            }
            { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old };
        }
    }
    ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((7 as i32)) as isize))).data = (tzdbg).disp_buf;
    return len;
}

// source line 1253
unsafe extern "C" fn _disp_tme_log_stats(mut count: u64) -> i32 {
    return (0 as i32);
}

// source line 1259
unsafe extern "C" fn tzdbg_fs_read_unencrypted(mut tz_id: i32, mut buf: *mut u8, mut count: u64, mut offp: *mut i64) -> i64 {
    let mut len: i32 = (0 as i32);
    if ((((((((((((tz_id) == ((0 as i32)))) || (((tz_id) == ((1 as i32)))))) || (((tz_id) == ((2 as i32)))))) || (((tz_id) == ((4 as i32)))))) || (((tz_id) == ((3 as i32)))))) || (((tz_id) == ((5 as i32))))) {
        memcpy_fromio((((tzdbg).diag_buf) as *mut core::ffi::c_void), (((tzdbg).virt_iobase) as *const core::ffi::c_void), ((debug_rw_buf_size) as u64));
    }
    if ((((tz_id) == ((7 as i32)))) || (((tz_id) == ((8 as i32))))) {
        memcpy_fromio((((tzdbg).hyp_diag_buf) as *mut core::ffi::c_void), (((tzdbg).hyp_virt_iobase) as *const core::ffi::c_void), (((tzdbg).hyp_debug_rw_buf_size) as u64));
    }
    match ((tz_id) as i128) {
        0 => '__kf_sw_1: {
            len = _disp_tz_boot_stats();
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            len = _disp_tz_reset_stats();
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            len = _disp_tz_interrupt_stats();
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            len = _disp_tz_general_stats();
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            len = _disp_tz_vmid_stats();
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((((2 as i32)) as u32)) < ((((*((tzdbg).diag_buf)).version) >> (((16 as i32)) as u32)))) {
                len = _disp_tz_log_stats(count);
                (*(offp)) = (0 as i64);
            } else {
                len = _disp_tz_log_stats_legacy();
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            len = _disp_qsee_log_stats(count);
            (*(offp)) = (0 as i64);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            len = _disp_hyp_general_stats(count);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            len = _disp_hyp_log_stats(count);
            (*(offp)) = (0 as i64);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            len = _disp_rm_log_stats(count);
            (*(offp)) = (0 as i64);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            len = _disp_tme_log_stats(count);
            (*(offp)) = (0 as i64);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((((len) as u64)) > (count)) {
        len = ((count) as i32);
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), ((len) as u64), offp, ((((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((tz_id) as isize))).data) as *const core::ffi::c_void), ((len) as u64));
}

// source line 1330
unsafe extern "C" fn tzdbg_fs_read_encrypted(mut tz_id: i32, mut buf: *mut u8, mut count: u64, mut offp: *mut i64) -> i64 {
    let mut len: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut stat: *mut tzdbg_stat = (((((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((tz_id) as isize))) as *mut tzdbg_stat);
    (0 as i32);
    if ((tz_id) >= ((11 as i32))) {
        { {
}
_printk(((b"\x013%s:[%s][%d]: invalid encrypted log id %d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_fs_read_encrypted\0".as_ptr()) as *const u8), (1339 as i32), tz_id) };
        return ((ret) as i64);
    }
    if (!(((*(stat)).display_len) != 0)) {
        if ((tz_id) == ((6 as i32))) {
            (*(stat)).display_len = ((_disp_encrpted_log_stats((((&raw mut (enc_qseelog_info))) as *mut encrypted_log_info), ((tz_id) as u32), (((1 as i32)) as u32))) as u64);
        } else {
            (*(stat)).display_len = ((_disp_encrpted_log_stats((((&raw mut (enc_tzlog_info))) as *mut encrypted_log_info), ((tz_id) as u32), (0 as u32))) as u64);
        }
        (*(stat)).display_offset = (0 as u64);
    }
    len = (((*(stat)).display_len) as i32);
    if ((((len) as u64)) > (count)) {
        len = ((count) as i32);
    }
    (*(offp)) = (0 as i64);
    ret = ((simple_read_from_buffer(((buf) as *mut core::ffi::c_void), ((len) as u64), offp, (((((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((tz_id) as isize))).data).wrapping_offset(((*(stat)).display_offset) as isize)) as *const core::ffi::c_void), count)) as i32);
    { let __lp = ((&raw mut (*(stat)).display_offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((ret) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stat)).display_len)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((ret) as u64)); *__lp = __nv; __nv };
    (0 as i32);
    (0 as i32);
    return ((ret) as i64);
}

// source line 1370
unsafe extern "C" fn tzdbg_fs_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut offp: *mut i64) -> i64 {
    let mut tz_id: i32 = (11 as i32);
    tz_id = (*((((*((((*(file)).private_data) as *mut seq_file))).private) as *mut i32)));
    if ((((tz_id) < ((0 as i32)))) || (((tz_id) >= ((11 as i32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((((!((tzdbg).is_encrypted_log_enabled))) || (((((tz_id) == ((7 as i32)))) || (((tz_id) == ((8 as i32)))))))) || (((tz_id) == ((9 as i32)))))) || (((tz_id) == ((10 as i32))))) {
        return tzdbg_fs_read_unencrypted(tz_id, buf, count, offp);
    } else {
        return tzdbg_fs_read_encrypted(tz_id, buf, count, offp);
    }
    0 as i64
}

// source line 1388
unsafe extern "C" fn tzdbg_procfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    data = pde_data(((inode) as *const inode));
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return single_open(file, (Option::<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>::None), data);
}

// source line 1404
unsafe extern "C" fn tzdbg_procfs_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_release(inode, file);
}

// source line 1409
unsafe extern "C" fn tzdbg_procfs_lseek(mut file: *mut file, mut offset: i64, mut whence: i32) -> i64 {
    { {
}
_printk(((b"\x014%s:[%s][%d]: %s: Operation not supported\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_procfs_lseek\0".as_ptr()) as *const u8), (1411 as i32), ((b"tzdbg_procfs_lseek\0".as_ptr()) as *const u8)) };
    return ((((95 as i32)).wrapping_neg()) as i64);
}

// source line 1424
unsafe extern "C" fn tzdbg_init_tme_log(mut pdev: *mut platform_device, mut virt_iobase: *mut core::ffi::c_void) -> i32 {
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"tmecrashdump-address-offset\0".as_ptr()) as *const u8), (((&raw mut (tmecrashdump_address_offset))) as *mut u32))) != 0 {
        { {
}
_printk(((b"\x013%s:[%s][%d]: Tme Crashdump address offset need to be defined!\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_init_tme_log\0".as_ptr()) as *const u8), (1434 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (tzdbg).tmelog_virt_iobase = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((tmecrashdump_address_offset) as u64), (((20480 as i32)) as u64));
    if (!(!((tzdbg).tmelog_virt_iobase).is_null())) {
        { {
}
_printk(((b"\x013%s:[%s][%d]: ERROR: Could not ioremap: start=%#x, len=%u\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_init_tme_log\0".as_ptr()) as *const u8), (1442 as i32), tmecrashdump_address_offset, (20480 as i32)) };
        return ((6 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1452
unsafe extern "C" fn tzdbg_register_qsee_log_buf(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ns_vmids: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut ns_vm_perms: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut ns_vm_nums: u32 = 0 as u32;
    '__lbl_exit_free_mem: {
        '__lbl_exit_dereg_bridge: {
            ret = (0 as i32);
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ns_vmids = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u32);
__init };
            ns_vm_perms = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u32);
__init };
            ns_vm_nums = (((1 as i32)) as u32);
            if (tzdbg).is_enlarged_buf {
                if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qseelog-buf-size-v2\0".as_ptr()) as *const u8), (((&raw mut (qseelog_buf_size))) as *mut u32))) != 0 {
                    (0 as i32);
                    qseelog_buf_size = (((131072 as i32)) as u32);
                }
            } else {
                qseelog_buf_size = (((32768 as i32)) as u32);
            }
            (0 as i32);
            buf = dma_alloc_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((qseelog_buf_size) as u64), (((&raw mut (coh_pmem))) as *mut u64), (3264 as u32));
            if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                return ((12 as i32)).wrapping_neg();
            }
            if (!((tzdbg).is_encrypted_log_enabled)) {
                ret = qtee_shmbridge_register(coh_pmem, ((qseelog_buf_size) as u64), (((&raw mut (ns_vmids))) as *mut u32), (((&raw mut (ns_vm_perms))) as *mut u32), ns_vm_nums, (((6 as i32)) as u32), (((&raw mut (qseelog_shmbridge_handle))) as *mut u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s:[%s][%d]: failed to create bridge for qsee_log buf\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_register_qsee_log_buf\0".as_ptr()) as *const u8), (1482 as i32)) };
                    break '__lbl_exit_free_mem;
                }
            }
            g_qsee_log = ((buf) as *mut tzdbg_log_t);
            ((*(g_qsee_log)).log_pos).wrap = { let __lp = ((&raw mut ((*(g_qsee_log)).log_pos).offset)) as *mut u16; let __v: u16 = (0 as u16); *__lp = __v; __v };
            g_qsee_log_v2 = ((buf) as *mut tzdbg_log_v2_t);
            ((*(g_qsee_log_v2)).log_pos).wrap = { let __lp = ((&raw mut ((*(g_qsee_log_v2)).log_pos).offset)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
            ret = qcom_scm_register_qsee_log_buf(coh_pmem, ((qseelog_buf_size) as u64));
            if ((((ret) as u32)) != ((0 as u32))) {
                { {
}
_printk(((b"\x013%s:[%s][%d]: %s: scm_call to register log buf failed, resp result =%d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_register_qsee_log_buf\0".as_ptr()) as *const u8), (1497 as i32), ((b"tzdbg_register_qsee_log_buf\0".as_ptr()) as *const u8), ret) };
                break '__lbl_exit_dereg_bridge;
            }
            return ret;
        } // label: exit_dereg_bridge
        if (!((tzdbg).is_encrypted_log_enabled)) {
            qtee_shmbridge_deregister(qseelog_shmbridge_handle);
        }
    } // label: exit_free_mem
    dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((qseelog_buf_size) as u64), ((g_qsee_log) as *mut core::ffi::c_void), coh_pmem);
    return ret;
    0 as i32
}

// source line 1512
unsafe extern "C" fn tzdbg_free_qsee_log_buf(mut pdev: *mut platform_device) {
    if (!((tzdbg).is_encrypted_log_enabled)) {
        qtee_shmbridge_deregister(qseelog_shmbridge_handle);
    }
    dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((qseelog_buf_size) as u64), ((g_qsee_log) as *mut core::ffi::c_void), coh_pmem);
}

// source line 1520
unsafe extern "C" fn tzdbg_allocate_encrypted_log_buf(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ns_vmids: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut ns_vm_perms: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut ns_vm_nums: u32 = 0 as u32;
    '__lbl_exit_free_qseelog: {
        '__lbl_exit_unreg_qseelog: {
            '__lbl_exit_free_tzlog: {
                ret = (0 as i32);
                ns_vmids = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u32);
__init };
                ns_vm_perms = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u32);
__init };
                ns_vm_nums = (((1 as i32)) as u32);
                if (!((tzdbg).is_encrypted_log_enabled)) {
                    return (0 as i32);
                }
                (enc_qseelog_info).size = ((((qseelog_buf_size) as u64)).wrapping_add((4096 as u64)));
                (enc_qseelog_info).vaddr = dma_alloc_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (enc_qseelog_info).size, (((&raw mut (enc_qseelog_info).paddr)) as *mut u64), (3264 as u32));
                if (((enc_qseelog_info).vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    return ((12 as i32)).wrapping_neg();
                }
                ret = qtee_shmbridge_register((enc_qseelog_info).paddr, (enc_qseelog_info).size, (((&raw mut (ns_vmids))) as *mut u32), (((&raw mut (ns_vm_perms))) as *mut u32), ns_vm_nums, (((6 as i32)) as u32), (((&raw mut (enc_qseelog_info).shmb_handle)) as *mut u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s:[%s][%d]: failed to create encr_qsee_log bridge, ret %d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_allocate_encrypted_log_buf\0".as_ptr()) as *const u8), (1544 as i32), ret) };
                    break '__lbl_exit_free_qseelog;
                }
                (0 as i32);
                (enc_tzlog_info).size = ((debug_rw_buf_size) as u64);
                (enc_tzlog_info).vaddr = dma_alloc_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (enc_tzlog_info).size, (((&raw mut (enc_tzlog_info).paddr)) as *mut u64), (3264 as u32));
                if (((enc_tzlog_info).vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    break '__lbl_exit_unreg_qseelog;
                }
                ret = qtee_shmbridge_register((enc_tzlog_info).paddr, (enc_tzlog_info).size, (((&raw mut (ns_vmids))) as *mut u32), (((&raw mut (ns_vm_perms))) as *mut u32), ns_vm_nums, (((6 as i32)) as u32), (((&raw mut (enc_tzlog_info).shmb_handle)) as *mut u64));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s:[%s][%d]: failed to create encr_tz_log bridge, ret = %d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_allocate_encrypted_log_buf\0".as_ptr()) as *const u8), (1561 as i32), ret) };
                    break '__lbl_exit_free_tzlog;
                }
                (0 as i32);
                return (0 as i32);
            } // label: exit_free_tzlog
            dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (enc_tzlog_info).size, (enc_tzlog_info).vaddr, (enc_tzlog_info).paddr);
        } // label: exit_unreg_qseelog
        qtee_shmbridge_deregister((enc_qseelog_info).shmb_handle);
    } // label: exit_free_qseelog
    dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (enc_qseelog_info).size, (enc_qseelog_info).vaddr, (enc_qseelog_info).paddr);
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 1580
unsafe extern "C" fn tzdbg_free_encrypted_log_buf(mut pdev: *mut platform_device) {
    qtee_shmbridge_deregister((enc_tzlog_info).shmb_handle);
    dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (enc_tzlog_info).size, (enc_tzlog_info).vaddr, (enc_tzlog_info).paddr);
    qtee_shmbridge_deregister((enc_qseelog_info).shmb_handle);
    dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), (enc_qseelog_info).size, (enc_qseelog_info).vaddr, (enc_qseelog_info).paddr);
}

// source line 1590
unsafe extern "C" fn tzdbg_fs_init(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dent_dir: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    let mut dent: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    '__lbl_err: {
        rc = (0 as i32);
        dent_dir = proc_mkdir(((b"tzdbg\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        if ((dent_dir) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"tzdbg proc_mkdir failed\n\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((11 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (tzdbg).debug_tz)) as *mut i32)).wrapping_offset((i) as isize)) = i;
                if (!(((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((i) as isize))).avail)) {
                    continue '__kf_loop_1;
                }
                dent = proc_create_data(((((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((i) as isize))).name) as *const u8), (((292 as i32)) as u16), dent_dir, (((((&raw mut (tzdbg_fops))) as *mut proc_ops)) as *const proc_ops), (((((((((&raw mut (tzdbg).debug_tz)) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32)) as *mut core::ffi::c_void));
                if ((dent) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"TZ proc_create_data failed\n\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
            }
        }
        platform_set_drvdata(pdev, ((dent_dir) as *mut core::ffi::c_void));
        return (0 as i32);
    } // label: err
    remove_proc_subtree(((b"tzdbg\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    return rc;
    0 as i32
}

// source line 1625
unsafe extern "C" fn tzdbg_fs_exit(mut pdev: *mut platform_device) {
    let mut dent_dir: *mut proc_dir_entry = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut proc_dir_entry);
    if !(dent_dir).is_null() {
        remove_proc_subtree(((b"tzdbg\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    }
}

// source line 1634
unsafe extern "C" fn __update_hypdbg_base(mut pdev: *mut platform_device, mut virt_iobase: *mut core::ffi::c_void) -> i32 {
    let mut hypdiag_phy_iobase: u64 = 0 as u64;
    let mut hyp_address_offset: u32 = 0 as u32;
    let mut hyp_size_offset: u32 = 0 as u32;
    let mut hyp: *mut hypdbg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hypdbg_t);
    let mut ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"hyplog-address-offset\0".as_ptr()) as *const u8), (((&raw mut (hyp_address_offset))) as *mut u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"hyplog address offset is not defined\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"hyplog-size-offset\0".as_ptr()) as *const u8), (((&raw mut (hyp_size_offset))) as *mut u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"hyplog size offset is not defined\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hypdiag_phy_iobase = ((readl_relaxed((((((virt_iobase) as *mut u8).wrapping_offset((hyp_address_offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    (tzdbg).hyp_debug_rw_buf_size = readl_relaxed((((((virt_iobase) as *mut u8).wrapping_offset((hyp_size_offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    (tzdbg).hyp_virt_iobase = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), hypdiag_phy_iobase, (((tzdbg).hyp_debug_rw_buf_size) as u64));
    if (!(!((tzdbg).hyp_virt_iobase).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"ERROR could not ioremap: start=%pr, len=%u\n\0".as_ptr()) as *const u8), (((&raw mut (hypdiag_phy_iobase))) as *mut u64), (tzdbg).hyp_debug_rw_buf_size);
 };
        return ((6 as i32)).wrapping_neg();
    }
    ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((tzdbg).hyp_debug_rw_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((tzdbg).hyp_debug_rw_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if (!(!(ptr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (tzdbg).hyp_diag_buf = ((ptr) as *mut hypdbg_t);
    hyp = (tzdbg).hyp_diag_buf;
    ((*(hyp)).log_pos).wrap = { let __lp = ((&raw mut ((*(hyp)).log_pos).offset)) as *mut u16; let __v: u16 = (0 as u16); *__lp = __v; __v };
    return (0 as i32);
}

// source line 1677
unsafe extern "C" fn __update_rmlog_base(mut pdev: *mut platform_device, mut virt_iobase: *mut core::ffi::c_void) -> i32 {
    let mut rmlog_address: u32 = 0 as u32;
    let mut rmlog_size: u32 = 0 as u32;
    let mut ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"rmlog-address\0".as_ptr()) as *const u8), (((&raw mut (rmlog_address))) as *mut u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"RM log address is not defined\n\0".as_ptr()) as *const u8));
 };
        (tzdbg).rmlog_rw_buf_size = (0 as u32);
        return (0 as i32);
    }
    if (of_property_read_u32((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"rmlog-size\0".as_ptr()) as *const u8), (((&raw mut (rmlog_size))) as *mut u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"RM log size is not defined\n\0".as_ptr()) as *const u8));
 };
        (tzdbg).rmlog_rw_buf_size = (0 as u32);
        return (0 as i32);
    }
    (tzdbg).rmlog_rw_buf_size = rmlog_size;
    if (!(((tzdbg).rmlog_rw_buf_size) != 0)) {
        (tzdbg).rmlog_virt_iobase = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (tzdbg).rm_diag_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"RM log size is %d\n\0".as_ptr()) as *const u8), (tzdbg).rmlog_rw_buf_size);
 };
        return (0 as i32);
    }
    (tzdbg).rmlog_virt_iobase = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((rmlog_address) as u64), ((rmlog_size) as u64));
    if (!(!((tzdbg).rmlog_virt_iobase).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"ERROR could not ioremap: start=%u, len=%u\n\0".as_ptr()) as *const u8), rmlog_address, (tzdbg).rmlog_rw_buf_size);
 };
        return ((6 as i32)).wrapping_neg();
    }
    ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((tzdbg).rmlog_rw_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((tzdbg).rmlog_rw_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if (!(!(ptr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (tzdbg).rm_diag_buf = ((ptr) as *mut u8);
    return (0 as i32);
}

// source line 1726
unsafe extern "C" fn tzdbg_get_tz_version() -> i32 {
    let mut version: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    ret = qcom_scm_get_tz_log_feat_id((((&raw mut (version))) as *mut u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s:[%s][%d]: %s: scm_call to get tz version failed\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_get_tz_version\0".as_ptr()) as *const u8), (1735 as i32), ((b"tzdbg_get_tz_version\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (tzdbg).tz_version = ((version) as u32);
    ret = qcom_scm_get_tz_feat_id_version((((6 as i32)) as u64), (((&raw mut (version))) as *mut u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s:[%s][%d]: %s: scm_call to get tz diag version failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_get_tz_version\0".as_ptr()) as *const u8), (1743 as i32), ((b"tzdbg_get_tz_version\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    { {
}
_printk(((b"\x014%s:[%s][%d]: tz diag version is %llu\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_get_tz_version\0".as_ptr()) as *const u8), (1746 as i32), version) };
    (tzdbg).tz_diag_major_version = ((((((version) >> (((22 as i32)) as u32))) & ((((1023 as i32)) as u64)))) as i32);
    (tzdbg).tz_diag_minor_version = ((((((version) >> (((12 as i32)) as u32))) & ((((1023 as i32)) as u64)))) as i32);
    if (((tzdbg).tz_diag_major_version) == ((9 as i32))) {
        match (((tzdbg).tz_diag_minor_version) as i128) {
            2 | 3 | 4 => '__kf_sw_1: {
                (tzdbg).is_enlarged_buf = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (tzdbg).is_enlarged_buf = ((0 as i32)) != 0;
            },
        }
    } else {
        (tzdbg).is_enlarged_buf = ((0 as i32)) != 0;
    }
    return ret;
}

// source line 1767
unsafe extern "C" fn tzdbg_query_encrypted_log() {
    let mut ret: i32 = (0 as i32);
    let mut enabled: u64 = 0 as u64;
    ret = qcom_scm_query_encrypted_log_feature((((&raw mut (enabled))) as *mut u64));
    if (ret) != 0 {
        if ((ret) == (((5 as i32)).wrapping_neg())) {
            { {
}
_printk(((b"\x016%s:[%s][%d]: SCM_CALL : SYS CALL NOT SUPPORTED IN TZ\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_query_encrypted_log\0".as_ptr()) as *const u8), (1775 as i32)) };
        } else {
            { {
}
_printk(((b"\x013%s:[%s][%d]: scm_call QUERY_ENCR_LOG_FEATURE failed ret %d\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_query_encrypted_log\0".as_ptr()) as *const u8), (1777 as i32), ret) };
        }
        (tzdbg).is_encrypted_log_enabled = ((0 as i32)) != 0;
    } else {
        { {
}
_printk(((b"\x014%s:[%s][%d]: encrypted qseelog enabled is %llu\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tzdbg_query_encrypted_log\0".as_ptr()) as *const u8), (1780 as i32), enabled) };
        (tzdbg).is_encrypted_log_enabled = (enabled) != 0;
    }
}

// source line 1788
unsafe extern "C" fn tz_log_probe(mut pdev: *mut platform_device) -> i32 {
    let mut resource: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut virt_iobase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tzdiag_phy_iobase: u64 = 0 as u64;
    let mut ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_free_diag_buf: {
        '__lbl_exit_free_qsee_log_buf: {
            '__lbl_exit_free_encr_log_buf: {
                '__lbl_exit_free_disp_buf: {
                    ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                    ret = (0 as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((11 as i32)))) { break '__kf_loop_1; }
                            ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset((i) as isize))).avail = ((1 as i32)) != 0;
                        }
                    }
                    ret = tzdbg_get_tz_version();
                    if (ret) != 0 {
                        return ret;
                    }
                    resource = platform_get_resource(pdev, (((512 as i32)) as u32), (0 as u32));
                    if (!(!(resource).is_null())) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ERROR Missing MEM resource\n\0".as_ptr()) as *const u8), ((b"tz_log_probe\0".as_ptr()) as *const u8));
 };
                        return ((6 as i32)).wrapping_neg();
                    }
                    debug_rw_buf_size = ((resource_size(((resource) as *const resource))) as u32);
                    virt_iobase = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (*(resource)).start, ((debug_rw_buf_size) as u64));
                    if (!(!(virt_iobase).is_null())) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ERROR could not ioremap: start=%pr, len=%u\n\0".as_ptr()) as *const u8), ((b"tz_log_probe\0".as_ptr()) as *const u8), (((&raw mut (*(resource)).start)) as *mut u64), debug_rw_buf_size);
 };
                        return ((6 as i32)).wrapping_neg();
                    }
                    if !(((*(pdev)).dev).of_node).is_null() {
                        (tzdbg).is_hyplog_enabled = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,hyplog-enabled\0".as_ptr()) as *const u8));
                        if (tzdbg).is_hyplog_enabled {
                            ret = __update_hypdbg_base(pdev, virt_iobase);
                            if (ret) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: fail to get hypdbg_base ret %d\n\0".as_ptr()) as *const u8), ((b"tz_log_probe\0".as_ptr()) as *const u8), ret);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                            ret = __update_rmlog_base(pdev, virt_iobase);
                            if (ret) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: fail to get rmlog_base ret %d\n\0".as_ptr()) as *const u8), ((b"tz_log_probe\0".as_ptr()) as *const u8), ret);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                        } else {
                            ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((8 as i32)) as isize))).avail = ((0 as i32)) != 0;
                            ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((7 as i32)) as isize))).avail = ((0 as i32)) != 0;
                            ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((9 as i32)) as isize))).avail = ((0 as i32)) != 0;
                            { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Hyp log service not support\n\0".as_ptr()) as *const u8));
 };
                        }
                    } else {
                        {  };
                    }
                    tzdiag_phy_iobase = ((readl_relaxed(((virt_iobase) as *const core::ffi::c_void))) as u64);
                    tzdbg_query_encrypted_log();
                    if (!((tzdbg).is_encrypted_log_enabled)) {
                        (tzdbg).virt_iobase = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), tzdiag_phy_iobase, ((debug_rw_buf_size) as u64));
                        if (!(!((tzdbg).virt_iobase).is_null())) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not ioremap: start=%pr, len=%u\n\0".as_ptr()) as *const u8), ((b"tz_log_probe\0".as_ptr()) as *const u8), (((&raw mut (tzdiag_phy_iobase))) as *mut u64), debug_rw_buf_size);
 };
                            return ((6 as i32)).wrapping_neg();
                        }
                        ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((debug_rw_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((debug_rw_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                        if ((ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        (tzdbg).diag_buf = ((ptr) as *mut tzdbg_t);
                    } else {
                        if (((((tzdbg).tz_diag_major_version) == ((9 as i32)))) && ((((tzdbg).tz_diag_minor_version) >= ((4 as i32))))) {
                            (tzdbg).is_full_encrypted_tz_logs_supported = ((1 as i32)) != 0;
                        }
                        if !(((*(pdev)).dev).of_node).is_null() {
                            (tzdbg).is_full_encrypted_tz_logs_enabled = of_property_read_bool((((*((((&raw mut (*(pdev)).dev)) as *mut device))).of_node) as *const device_node), ((b"qcom,full-encrypted-tz-logs-enabled\0".as_ptr()) as *const u8));
                        }
                    }
                    ret = tzdbg_init_tme_log(pdev, virt_iobase);
                    if ((ret) < ((0 as i32))) {
                        ((*((((&raw mut (tzdbg).stat)) as *mut tzdbg_stat)).wrapping_offset(((10 as i32)) as isize))).avail = ((0 as i32)) != 0;
                        { {
}
_printk(((b"\x014%s:[%s][%d]: Tme log initialization failed!\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tz_log_probe\0".as_ptr()) as *const u8), (1902 as i32)) };
                    }
                    ret = tzdbg_register_qsee_log_buf(pdev);
                    if (ret) != 0 {
                        break '__lbl_exit_free_diag_buf;
                    }
                    ret = tzdbg_allocate_encrypted_log_buf(pdev);
                    if (ret) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b" %s: Failed to allocate encrypted log buffer\n\0".as_ptr()) as *const u8), ((b"tz_log_probe\0".as_ptr()) as *const u8));
 };
                        break '__lbl_exit_free_qsee_log_buf;
                    }
                    if (((1073741823 as u32)) < (qseelog_buf_size)) {
                        { {
}
_printk(((b"\x013%s:[%s][%d]: display_buf_size integer overflow\n\0".as_ptr()) as *const u8), ((b"tz_log_dlkm\0".as_ptr()) as *mut u8), ((b"tz_log_probe\0".as_ptr()) as *const u8), (1921 as i32)) };
                        break '__lbl_exit_free_qsee_log_buf;
                    }
                    display_buf_size = ((qseelog_buf_size).wrapping_mul((((4 as i32)) as u32)));
                    (tzdbg).disp_buf = ((dma_alloc_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((display_buf_size) as u64), (((&raw mut (disp_buf_paddr))) as *mut u64), (3264 as u32))) as *mut u8);
                    if (((tzdbg).disp_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_exit_free_encr_log_buf;
                    }
                    if (tzdbg_fs_init(pdev)) != 0 {
                        break '__lbl_exit_free_disp_buf;
                    }
                    return (0 as i32);
                } // label: exit_free_disp_buf
                dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((display_buf_size) as u64), (((tzdbg).disp_buf) as *mut core::ffi::c_void), disp_buf_paddr);
            } // label: exit_free_encr_log_buf
            tzdbg_free_encrypted_log_buf(pdev);
        } // label: exit_free_qsee_log_buf
        tzdbg_free_qsee_log_buf(pdev);
    } // label: exit_free_diag_buf
    if (!((tzdbg).is_encrypted_log_enabled)) {
        kfree((((tzdbg).diag_buf) as *const core::ffi::c_void));
    }
    return ((6 as i32)).wrapping_neg();
    0 as i32
}

// source line 1952
unsafe extern "C" fn tz_log_remove(mut pdev: *mut platform_device) {
    tzdbg_fs_exit(pdev);
    dma_free_coherent((((&raw mut (*(pdev)).dev)) as *mut device), ((display_buf_size) as u64), (((tzdbg).disp_buf) as *mut core::ffi::c_void), disp_buf_paddr);
    tzdbg_free_encrypted_log_buf(pdev);
    tzdbg_free_qsee_log_buf(pdev);
    if (!((tzdbg).is_encrypted_log_enabled)) {
        kfree((((tzdbg).diag_buf) as *const core::ffi::c_void));
    }
}

// source line 130
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn tz_log_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (tz_log_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"tz_log_dlkm\0".as_ptr()) as *const u8));
}

// source line 138
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn tz_log_driver_exit() {
    platform_driver_unregister((((&raw mut (tz_log_driver))) as *mut platform_driver));
}

