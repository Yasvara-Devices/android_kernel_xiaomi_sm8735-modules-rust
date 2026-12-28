// ===========================================================================
// LAYER 1: Module Core Logic — ipclite
// Source: qcom/opensource/synx-kernel/msm/synx/ipclite.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    #[unsafe(no_mangle)]
    pub static mut api_list_t: ipclite_api_list = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static default_partition_hdr: ipcmem_partition_header = unsafe { { let mut __init: ipcmem_partition_header = core::mem::zeroed();
__init.r#type = (0 as u32);
__init.desc_offset = (((1024 as i32)) as u32);
__init.desc_size = (((3072 as i32)) as u32);
__init.fifo0_offset = (((4096 as i32)) as u32);
__init.fifo0_size = (((8192 as i32)) as u32);
__init.fifo1_offset = (((12288 as i32)) as u32);
__init.fifo1_size = (((8192 as i32)) as u32);
__init.status = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static loopback_partition_hdr: ipcmem_partition_header = unsafe { { let mut __init: ipcmem_partition_header = core::mem::zeroed();
__init.r#type = (((1 as i32)) as u32);
__init.desc_offset = (((1024 as i32)) as u32);
__init.desc_size = (((3072 as i32)) as u32);
__init.fifo0_offset = (((4096 as i32)) as u32);
__init.fifo0_size = (((8192 as i32)) as u32);
__init.fifo1_offset = (((4096 as i32)) as u32);
__init.fifo1_size = (((8192 as i32)) as u32);
__init.status = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static global_partition_hdr: global_partition_header = unsafe { { let mut __init: global_partition_header = core::mem::zeroed();
__init.partition_type = (((255 as i32)) as u32);
__init.region_offset = (((4096 as i32)) as u32);
__init.region_size = (((126976 as i32)) as u32);
__init } };
    pub static mut ipclite: *mut ipclite_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_info);
    pub static mut synx_client: ipclite_client = unsafe { core::mem::zeroed() };
    pub static mut test_client: ipclite_client = unsafe { core::mem::zeroed() };
    pub static mut ipclite_dbg_info: *mut ipclite_debug_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_debug_info);
    pub static mut ipclite_dbg_struct: *mut ipclite_debug_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_debug_struct);
    pub static mut ipclite_dbg_inmem: *mut ipclite_debug_inmem_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_debug_inmem_buf);
    pub static mut ssr_mutex: mutex = unsafe { core::mem::zeroed() };
    pub static mut sysfs_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut ipclite_debug_level: u32 = (((7 as i32)) as u32);
    pub static mut ipclite_debug_control: u32 = (((1 as i32)) as u32);
    pub static mut ipclite_debug_dump: u32 = 0 as u32;
    pub static mut enabled_hosts: u32 = 0 as u32;
    pub static mut partitions: u32 = 0 as u32;
    pub static mut major_ver: u32 = 0 as u32;
    pub static mut minor_ver: u32 = 0 as u32;
    pub static mut feature_mask: u64 = 0 as u64;
    pub static ipclite_dbg_label: [[u8; 5]; 9] = unsafe { { let mut __init: [[u8; 5]; 9] = core::mem::zeroed();
__init[1][0] = 101u8;
__init[1][1] = 114u8;
__init[1][2] = 114u8;
__init[2][0] = 119u8;
__init[2][1] = 97u8;
__init[2][2] = 114u8;
__init[2][3] = 110u8;
__init[4][0] = 105u8;
__init[4][1] = 110u8;
__init[4][2] = 102u8;
__init[4][3] = 111u8;
__init[8][0] = 100u8;
__init[8][1] = 98u8;
__init[8][2] = 103u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut sysfs_dbg_lvl: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"ipclite_debug_level\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(ipclite_dbg_lvl_write);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sysfs_dbg_ctrl: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"ipclite_debug_control\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(ipclite_dbg_ctrl_write);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sysfs_dbg_dump: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"ipclite_debug_dump\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(ipclite_dbg_dump_write);
__init } };
    #[unsafe(no_mangle)]
    pub static mut api_list_version: [ipclite_api_list; 1] = unsafe { { let mut __init: [ipclite_api_list; 1] = core::mem::zeroed();
__init[0].init = Some(ipclite_init_v0);
__init[0].register_client = Some(ipclite_register_client_v0);
__init[0].register_test_client = Some(ipclite_register_test_client_v0);
__init[0].msg_send = Some(ipclite_msg_send_v0);
__init[0].test_msg_send = Some(ipclite_test_msg_send_v0);
__init[0].partition_info = Some(get_global_partition_info_v0);
__init[0].recover = Some(ipclite_recover_v0);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static ipclite_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 105u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 99u8;
__init[0].compatible[8] = 108u8;
__init[0].compatible[9] = 105u8;
__init[0].compatible[10] = 116u8;
__init[0].compatible[11] = 101u8;
__init } };
    pub static mut ipclite_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(ipclite_probe);
__init.driver.name = ((b"ipclite\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (ipclite_of_match))) as *const of_device_id);
__init } };
}
pub use __globals::api_list_t;
pub use __globals::default_partition_hdr;
pub use __globals::loopback_partition_hdr;
pub use __globals::global_partition_hdr;
use __globals::ipclite;
use __globals::synx_client;
use __globals::test_client;
use __globals::ipclite_dbg_info;
use __globals::ipclite_dbg_struct;
use __globals::ipclite_dbg_inmem;
use __globals::ssr_mutex;
use __globals::sysfs_kobj;
use __globals::ipclite_debug_level;
use __globals::ipclite_debug_control;
use __globals::ipclite_debug_dump;
use __globals::enabled_hosts;
use __globals::partitions;
use __globals::major_ver;
use __globals::minor_ver;
use __globals::feature_mask;
use __globals::ipclite_dbg_label;
pub use __globals::sysfs_dbg_lvl;
pub use __globals::sysfs_dbg_ctrl;
pub use __globals::sysfs_dbg_dump;
pub use __globals::api_list_version;
use __globals::ipclite_of_match;
use __globals::ipclite_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_ipclite__of__ipclite_of_match\n.set __mod_device_table__kmod_ipclite__of__ipclite_of_match, ipclite_of_match\n.type __mod_device_table__kmod_ipclite__of__ipclite_of_match, %object\n.size __mod_device_table__kmod_ipclite__of__ipclite_of_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, ipclite_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, ipclite_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_hw_mutex_acquire: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_hw_mutex_acquire ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_hw_mutex_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_hw_mutex_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_atomic_init_u32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_atomic_init_u32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_atomic_init_i32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_atomic_init_i32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_atomic_store_u32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_atomic_store_u32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_atomic_store_i32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_atomic_store_i32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_atomic_load_u32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_atomic_load_u32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_atomic_load_i32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_atomic_load_i32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_test_and_set_bit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_test_and_set_bit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_test_and_clear_bit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_test_and_clear_bit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_atomic_inc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_atomic_inc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_global_atomic_dec: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_global_atomic_dec ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_register_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_register_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_register_test_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_register_test_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_msg_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_msg_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_test_msg_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_test_msg_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipclite_recover: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipclite_recover ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_global_partition_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_global_partition_info ; .previous");

// source line 40
#[inline(always)]
unsafe extern "C" fn is_host_enabled(mut host: u32) -> bool {
    return ((((1 as u32)) & (((enabled_hosts) >> ((host) as u32))))) != 0;
}

// source line 45
#[inline(always)]
unsafe extern "C" fn is_loopback_except_apps(mut h0: u32, mut h1: u32) -> bool {
    return ((((h0) == (h1))) && (((h0) != ((0 as u32)))));
}

// source line 50
unsafe extern "C" fn ipclite_inmem_log(mut psztStr: *const u8, mut __kforge_va: ...) {
    let mut local_index: u32 = (0 as u32);
    let mut pArgs: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (pArgs))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    local_index = ((ipclite_global_atomic_inc((((((&raw mut (*(ipclite_dbg_info)).debug_log_index)) as *mut u32)) as *mut atomic_t))) as u32);
    { let __old = local_index; let __nv = { let __b: u32 = (((512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; local_index = __nv; __nv };
    vsnprintf((((((((&raw mut (*(ipclite_dbg_inmem)).IPCLITELog)) as *mut [u8; 100])).wrapping_offset((local_index) as isize))) as *mut u8), (((100 as i32)) as u64), psztStr, pArgs);
    ();
}

// source line 68
unsafe extern "C" fn ipclite_dump_debug_struct() {
    let mut i: i32 = (0 as i32);
    let mut host: i32 = (0 as i32);
    let mut temp_dbg_struct: *mut ipclite_debug_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_debug_struct);
    if (((!(!(ipclite_dbg_info).is_null()))) || ((!(!(ipclite_dbg_struct).is_null())))) {
        { {
}
_printk(((b"\x013%s:%s: Debug Structures not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!((((ipclite_debug_control) & ((((2 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s:%s: Debug Structures not enabled\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8)) };
        return;
    }
    { {
}
_printk(((b"\x016%s:%s: ------------------- Dumping IPCLite Debug Structure -------------------\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8)) };
    {
        host = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __old }; }
            if !(((host) < ((9 as i32)))) { break '__kf_loop_1; }
            if (!(is_host_enabled(((host) as u32)))) {
                continue '__kf_loop_1;
            }
            temp_dbg_struct = (((((ipclite_dbg_struct) as *mut u8)).wrapping_offset(((((564u64)).wrapping_mul(((host) as u64)))) as isize)) as *mut ipclite_debug_struct);
            { {
}
_printk(((b"\x016%s:%s: ---------- Host ID: %d dbg_mem:%p ----------\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), host, temp_dbg_struct) };
            { {
}
_printk(((b"\x016%s:%s: Total Signals Sent : %d Total Signals Received : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*(temp_dbg_struct)).dbg_info_overall).total_numsig_sent, ((*(temp_dbg_struct)).dbg_info_overall).total_numsig_recv) };
            { {
}
_printk(((b"\x016%s:%s: Last Signal Sent to Host ID : %d Last Signal Received from Host ID : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*(temp_dbg_struct)).dbg_info_overall).last_sent_host_id, ((*(temp_dbg_struct)).dbg_info_overall).last_recv_host_id) };
            { {
}
_printk(((b"\x016%s:%s: Last Signal ID Sent : %d Last Signal ID Received : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*(temp_dbg_struct)).dbg_info_overall).last_sigid_sent, ((*(temp_dbg_struct)).dbg_info_overall).last_sigid_recv) };
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
                    if (!(is_host_enabled(((i) as u32)))) {
                        continue '__kf_loop_2;
                    }
                    { {
}
_printk(((b"\x016%s:%s: ----------> Host ID : %d Host ID : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), host, i) };
                    { {
}
_printk(((b"\x016%s:%s: No. of Messages Sent : %d No. of Messages Received : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).numsig_sent, ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).numsig_recv) };
                    { {
}
_printk(((b"\x016%s:%s: No. of Interrupts Received : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).num_intr) };
                    { {
}
_printk(((b"\x016%s:%s: TX Write Index : %d TX Read Index : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).tx_wr_index, ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).tx_rd_index) };
                    { {
}
_printk(((b"\x016%s:%s: TX Write Index[0] : %d TX Read Index[0] : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_tx_wr_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_tx_rd_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                    { {
}
_printk(((b"\x016%s:%s: TX Write Index[1] : %d TX Read Index[1] : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_tx_wr_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_tx_rd_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                    { {
}
_printk(((b"\x016%s:%s: RX Write Index : %d RX Read Index : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).rx_wr_index, ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).rx_rd_index) };
                    { {
}
_printk(((b"\x016%s:%s: RX Write Index[0] : %d RX Read Index[0] : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_rx_wr_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_rx_rd_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
                    { {
}
_printk(((b"\x016%s:%s: RX Write Index[1] : %d RX Read Index[1] : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_debug_struct\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_rx_wr_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*((((&raw mut (*(temp_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((i) as isize))).prev_rx_rd_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                }
            }
        }
    }
    return;
}

// source line 139
unsafe extern "C" fn ipclite_dump_inmem_logs() {
    let mut i: i32 = (0 as i32);
    let mut local_index: u32 = (0 as u32);
    if (((!(!(ipclite_dbg_info).is_null()))) || ((!(!(ipclite_dbg_inmem).is_null())))) {
        { {
}
_printk(((b"\x013%s:%s: Debug structures not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_inmem_logs\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!((((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s:%s: In-Memory Logs not enabled\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_inmem_logs\0".as_ptr()) as *const u8)) };
        return;
    }
    { {
}
_printk(((b"\x016%s:%s: ------------------- Dumping In-Memory Logs -------------------\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_inmem_logs\0".as_ptr()) as *const u8)) };
    local_index = ipclite_global_atomic_load_u32((((((&raw mut (*(ipclite_dbg_info)).debug_log_index)) as *mut u32)) as *mut atomic_t));
    {
        i = (({ let __a: u32 = local_index; let __b: u32 = (((512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((512 as i32)))) { break '__kf_loop_1; }
            if ((*((((((((&raw mut (*(ipclite_dbg_inmem)).IPCLITELog)) as *mut [u8; 100])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: %s\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_inmem_logs\0".as_ptr()) as *const u8), (((((((&raw mut (*(ipclite_dbg_inmem)).IPCLITELog)) as *mut [u8; 100])).wrapping_offset((i) as isize))) as *mut u8)) };
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ({ let __a: u32 = local_index; let __b: u32 = (((512 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) { break '__kf_loop_2; }
            if ((*((((((((&raw mut (*(ipclite_dbg_inmem)).IPCLITELog)) as *mut [u8; 100])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: %s\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dump_inmem_logs\0".as_ptr()) as *const u8), (((((((&raw mut (*(ipclite_dbg_inmem)).IPCLITELog)) as *mut [u8; 100])).wrapping_offset((i) as isize))) as *mut u8)) };
            }
        }
    }
    return;
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_hw_mutex_acquire() -> i32 {
    let mut ret: i32 = 0 as i32;
    if core::hint::unlikely((!(!(ipclite).is_null()))) {
        { {
}
_printk(((b"\x013%s:%s: IPCLite not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_hw_mutex_acquire\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    ret = hwspin_lock_timeout_irqsave((*(ipclite)).hwlock, (((1000 as i32)) as u32), (((&raw mut (*(ipclite)).hw_mutex_flags)) as *mut u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s:%s: Hw mutex lock acquire failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_hw_mutex_acquire\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*((((*(ipclite)).ipcmem).toc_data).host_info)).hwlock_owner = (0 as u32);
    return ret;
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_hw_mutex_release() -> i32 {
    if core::hint::unlikely((!(!(ipclite).is_null()))) {
        { {
}
_printk(((b"\x013%s:%s: IPCLite not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_hw_mutex_release\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((*((((*(ipclite)).ipcmem).toc_data).host_info)).hwlock_owner) != ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((*(ipclite)).ipcmem).toc_data).host_info)).hwlock_owner = (((255 as i32)) as u32);
    hwspin_unlock_irqrestore((*(ipclite)).hwlock, (((&raw mut (*(ipclite)).hw_mutex_flags)) as *mut u64));
    return (0 as i32);
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_atomic_init_u32(mut addr: *mut atomic_t, mut data: u32) {
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_1();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    atomic_set(addr, ((data) as i32));
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_atomic_init_i32(mut addr: *mut atomic_t, mut data: i32) {
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_2();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    atomic_set(addr, data);
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_atomic_store_u32(mut addr: *mut atomic_t, mut data: u32) {
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_3();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    atomic_set(addr, ((data) as i32));
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_atomic_store_i32(mut addr: *mut atomic_t, mut data: i32) {
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_4();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    atomic_set(addr, data);
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_atomic_load_u32(mut addr: *mut atomic_t) -> u32 {
    let mut ret: u32 = (0 as u32);
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_5();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    ret = ((atomic_read(((addr) as *const atomic_t))) as u32);
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
    return ret;
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_atomic_load_i32(mut addr: *mut atomic_t) -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_6();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    ret = atomic_read(((addr) as *const atomic_t));
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
    return ret;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_test_and_set_bit(mut nr: u32, mut addr: *mut atomic_t) -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut mask: u32 = (((((1 as i32)) << ((nr) as u32))) as u32);
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_7();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    ret = ((atomic_fetch_or(((mask) as i32), addr)) as u32);
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
    return ret;
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_test_and_clear_bit(mut nr: u32, mut addr: *mut atomic_t) -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut mask: u32 = (((((1 as i32)) << ((nr) as u32))) as u32);
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_8();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    ret = ((atomic_fetch_and((((!(mask))) as i32), addr)) as u32);
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
    return ret;
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_atomic_inc(mut addr: *mut atomic_t) -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_9();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    ret = atomic_fetch_add((1 as i32), addr);
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
    return ret;
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_global_atomic_dec(mut addr: *mut atomic_t) -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        if core::hint::unlikely(((addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t)))) {
            __kabi_asm_ipclite_ipclite_10();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_acquire()) as u64) } };
    ret = atomic_fetch_sub((1 as i32), addr);
    { let __kf_elvis = ((feature_mask) & ((((1 as i32)) as u64))); if (__kf_elvis) != 0 { __kf_elvis } else { ((ipclite_hw_mutex_release()) as u64) } };
    return ret;
}

// source line 350
unsafe extern "C" fn ipcmem_rx_avail(mut rx_fifo: *mut ipclite_fifo) -> u64 {
    let mut len: u64 = (0 as u64);
    let mut head: u32 = (0 as u32);
    let mut tail: u32 = (0 as u32);
    head = (*((*(rx_fifo)).head));
    tail = (*((*(rx_fifo)).tail));
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:head=%d, tail=%d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_rx_avail\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), head, tail) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:head=%d, tail=%d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), head, tail);
            }
        }
    }
    if ((head) < (tail)) {
        len = (((((((*(rx_fifo)).length).wrapping_sub(tail))).wrapping_add(head))) as u64);
    } else {
        len = ((((head).wrapping_sub(tail))) as u64);
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((len) > ((((*(rx_fifo)).length) as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipclite_ipclite_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        len = (0 as u64);
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:len=%zu\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_rx_avail\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), len) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:len=%zu\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), len);
            }
        }
    }
    return len;
}

// source line 373
unsafe extern "C" fn ipcmem_rx_peak(mut rx_fifo: *mut ipclite_fifo, mut data: *mut core::ffi::c_void, mut count: u64) {
    let mut len: u64 = (0 as u64);
    let mut tail: u32 = (0 as u32);
    tail = (*((*(rx_fifo)).tail));
    if ({ let mut __ret_warn_on: i32 = (((!((!(((tail) > ((*(rx_fifo)).length))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipclite_ipclite_12();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((tail) >= ((*(rx_fifo)).length)) {
        { let __old = tail; let __nv = __old.wrapping_sub((*(rx_fifo)).length); tail = __nv; __nv };
    }
    len = { let mut __UNIQUE_ID_x__517: u64 = count;
let mut __UNIQUE_ID_y__518: u64 = (((((*(rx_fifo)).length).wrapping_sub(tail))) as u64);
(if ((__UNIQUE_ID_x__517) < (__UNIQUE_ID_y__518)) { __UNIQUE_ID_x__517 } else { __UNIQUE_ID_y__518 }) };
    if (len) != 0 {
        memcpy_fromio(data, ((((((*(rx_fifo)).fifo) as *mut u8).wrapping_offset((tail) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), len);
    }
    if ((len) != (count)) {
        memcpy_fromio((((data) as *mut u8).wrapping_offset((len) as isize) as *mut core::ffi::c_void), (((*(rx_fifo)).fifo) as *const core::ffi::c_void), ((count).wrapping_sub(len)));
    }
}

// source line 395
unsafe extern "C" fn ipcmem_rx_advance(mut rx_fifo: *mut ipclite_fifo, mut count: u64, mut core_id: u32) {
    let mut tail: u32 = (0 as u32);
    tail = (*((*(rx_fifo)).tail));
    { let __old = tail; let __nv = __old.wrapping_add(((count) as u32)); tail = __nv; __nv };
    if ((tail) >= ((*(rx_fifo)).length)) {
        { let __old = tail; let __nv = { let __b: u32 = (*(rx_fifo)).length; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; tail = __nv; __nv };
    }
    (*((*(rx_fifo)).tail)) = tail;
    if (((ipclite_debug_control) & ((((2 as i32)) as u32)))) != 0 {
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_rx_wr_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_rx_wr_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_rx_wr_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).rx_wr_index;
        ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).rx_wr_index = (*((*(rx_fifo)).head));
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_rx_rd_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_rx_rd_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_rx_rd_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).rx_rd_index;
        ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).rx_rd_index = (*((*(rx_fifo)).tail));
        { let __lp = ((&raw mut ((*(ipclite_dbg_struct)).dbg_info_overall).total_numsig_recv)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).numsig_recv)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 427
unsafe extern "C" fn ipcmem_tx_avail(mut tx_fifo: *mut ipclite_fifo) -> u64 {
    let mut head: u32 = (0 as u32);
    let mut tail: u32 = (0 as u32);
    let mut avail: u32 = (0 as u32);
    head = (*((*(tx_fifo)).head));
    tail = (*((*(tx_fifo)).tail));
    if ((tail) <= (head)) {
        avail = (((((*(tx_fifo)).length).wrapping_sub(head))).wrapping_add(tail));
    } else {
        avail = ((tail).wrapping_sub(head));
    }
    if ((avail) < ((((8 as i32)) as u32))) {
        avail = (0 as u32);
    } else {
        { let __old = avail; let __nv = __old.wrapping_sub((((8 as i32)) as u32)); avail = __nv; __nv };
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((avail) > ((*(tx_fifo)).length))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipclite_ipclite_13();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        avail = (0 as u32);
    }
    return ((avail) as u64);
}

// source line 450
unsafe extern "C" fn ipcmem_tx_write_one(mut tx_fifo: *mut ipclite_fifo, mut head: u32, mut data: *const core::ffi::c_void, mut count: u64) -> u32 {
    let mut len: u64 = (0 as u64);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((head) > ((*(tx_fifo)).length))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipclite_ipclite_14();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return head;
    }
    len = { let mut __UNIQUE_ID_x__519: u64 = count;
let mut __UNIQUE_ID_y__520: u64 = (((((*(tx_fifo)).length).wrapping_sub(head))) as u64);
(if ((__UNIQUE_ID_x__519) < (__UNIQUE_ID_y__520)) { __UNIQUE_ID_x__519 } else { __UNIQUE_ID_y__520 }) };
    if (len) != 0 {
        memcpy(((((*(tx_fifo)).fifo) as *mut u8).wrapping_offset((head) as isize) as *mut core::ffi::c_void), data, len);
    }
    if ((len) != (count)) {
        memcpy((*(tx_fifo)).fifo, (((data) as *mut u8).wrapping_offset((len) as isize) as *const core::ffi::c_void), ((count).wrapping_sub(len)));
    }
    { let __old = head; let __nv = __old.wrapping_add(((count) as u32)); head = __nv; __nv };
    if ((head) >= ((*(tx_fifo)).length)) {
        { let __old = head; let __nv = __old.wrapping_sub((*(tx_fifo)).length); head = __nv; __nv };
    }
    return head;
}

// source line 473
unsafe extern "C" fn ipcmem_tx_write(mut tx_fifo: *mut ipclite_fifo, mut data: *const core::ffi::c_void, mut dlen: u64, mut core_id: u32, mut signal_id: u32) {
    let mut head: u32 = (0 as u32);
    head = (*((*(tx_fifo)).head));
    head = ipcmem_tx_write_one(tx_fifo, head, data, dlen);
    head = ((((head).wrapping_add((7 as u32)))) & ((!((7 as u32)))));
    if ((head) >= ((*(tx_fifo)).length)) {
        { let __old = head; let __nv = __old.wrapping_sub((*(tx_fifo)).length); head = __nv; __nv };
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (*((*(tx_fifo)).head)) = head;
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:head : %d core_id : %d signal_id : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_tx_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*((*(tx_fifo)).head)), core_id, signal_id) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:head : %d core_id : %d signal_id : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*((*(tx_fifo)).head)), core_id, signal_id);
            }
        }
    }
    if (((ipclite_debug_control) & ((((2 as i32)) as u32)))) != 0 {
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_tx_wr_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_tx_wr_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_tx_wr_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).tx_wr_index;
        ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).tx_wr_index = (*((*(tx_fifo)).head));
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_tx_rd_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_tx_rd_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).prev_tx_rd_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).tx_rd_index;
        ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).tx_rd_index = (*((*(tx_fifo)).tail));
        { let __lp = ((&raw mut ((*(ipclite_dbg_struct)).dbg_info_overall).total_numsig_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset((core_id) as isize))).numsig_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(ipclite_dbg_struct)).dbg_info_overall).last_sent_host_id = core_id;
        ((*(ipclite_dbg_struct)).dbg_info_overall).last_sigid_sent = signal_id;
    }
}

// source line 514
unsafe extern "C" fn ipclite_rx_avail(mut channel: *mut ipclite_channel) -> u64 {
    return (((*((*(channel)).rx_fifo)).avail).unwrap_unchecked())((*(channel)).rx_fifo);
}

// source line 519
unsafe extern "C" fn ipclite_rx_peak(mut channel: *mut ipclite_channel, mut data: *mut core::ffi::c_void, mut count: u64) {
    (((*((*(channel)).rx_fifo)).peak).unwrap_unchecked())((*(channel)).rx_fifo, data, count);
}

// source line 525
unsafe extern "C" fn ipclite_rx_advance(mut channel: *mut ipclite_channel, mut count: u64) {
    (((*((*(channel)).rx_fifo)).advance).unwrap_unchecked())((*(channel)).rx_fifo, count, (*(channel)).remote_pid);
}

// source line 531
unsafe extern "C" fn ipclite_tx_avail(mut channel: *mut ipclite_channel) -> u64 {
    return (((*((*(channel)).tx_fifo)).avail).unwrap_unchecked())((*(channel)).tx_fifo);
}

// source line 536
unsafe extern "C" fn ipclite_tx_write(mut channel: *mut ipclite_channel, mut data: *const core::ffi::c_void, mut dlen: u64) {
    (((*((*(channel)).tx_fifo)).write).unwrap_unchecked())((*(channel)).tx_fifo, data, dlen, (*(channel)).remote_pid, (((*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info))).signal_id) as u32));
}

// source line 543
unsafe extern "C" fn ipclite_rx_data(mut channel: *mut ipclite_channel, mut avail: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: u64 = (0 as u64);
    if ((avail) < ((8u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Not enough data in fifo, Core : %d Signal : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_rx_data\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info))).signal_id) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Not enough data in fifo, Core : %d Signal : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info))).signal_id);
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    ipclite_rx_peak(channel, (((((&raw mut (data))) as *mut u64)) as *mut core::ffi::c_void), (8u64));
    if (((synx_client).reg_complete) == ((1 as i32))) {
        if ((synx_client).callback).is_some() {
            (((synx_client).callback).unwrap_unchecked())((*(channel)).remote_pid, ((data) as i64), (synx_client).priv_data);
        }
    }
    ipclite_rx_advance(channel, (8 as u64));
    return ret;
}

// source line 565
unsafe extern "C" fn ipclite_rx_test_data(mut channel: *mut ipclite_channel, mut avail: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut data: u64 = (0 as u64);
    if ((avail) < ((8u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Not enough data in fifo, Core : %d Signal : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_rx_test_data\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info))).signal_id) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Not enough data in fifo, Core : %d Signal : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info))).signal_id);
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    ipclite_rx_peak(channel, (((((&raw mut (data))) as *mut u64)) as *mut core::ffi::c_void), (8u64));
    if (((test_client).reg_complete) == ((1 as i32))) {
        if ((test_client).callback).is_some() {
            (((test_client).callback).unwrap_unchecked())((*(channel)).remote_pid, ((data) as i64), (test_client).priv_data);
        }
    }
    ipclite_rx_advance(channel, (8 as u64));
    return ret;
}

// source line 587
unsafe extern "C" fn ipclite_intr(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = (0 as i32);
    let mut avail: u32 = (0 as u32);
    let mut msg: u64 = (0 as u64);
    let mut channel: *mut ipclite_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_channel);
    let mut irq_info: *mut ipclite_irq_info = ((data) as *mut ipclite_irq_info);
    channel = { {
}
(((((((irq_info) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((32 as u64)).wrapping_add((((((*(irq_info)).signal_id) as u64)).wrapping_mul((104 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipclite_channel) };
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Interrupt received from Core : %d Signal : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_intr\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*(irq_info)).signal_id) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Interrupt received from Core : %d Signal : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*(irq_info)).signal_id);
            }
        }
    }
    if (((ipclite_debug_control) & ((((2 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut ((*((((&raw mut (*(ipclite_dbg_struct)).dbg_info_host)) as *mut ipclite_debug_info_host)).wrapping_offset(((*(channel)).remote_pid) as isize))).num_intr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(ipclite_dbg_struct)).dbg_info_overall).last_recv_host_id = (*(channel)).remote_pid;
        ((*(ipclite_dbg_struct)).dbg_info_overall).last_sigid_recv = (((*(irq_info)).signal_id) as u32);
    }
    if (((*(irq_info)).signal_id) == ((0 as i32))) {
        {
            '__kf_loop_1: loop {
                avail = ((ipclite_rx_avail(channel)) as u32);
                if ((((avail) as u64)) < ((8u64))) {
                    break '__kf_loop_1;
                }
                ret = ipclite_rx_data(channel, ((avail) as u64));
            }
        }
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:checking messages in rx_fifo done\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_intr\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:checking messages in rx_fifo done\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
                }
            }
        }
    } else {
        if (((*(irq_info)).signal_id) == ((2 as i32))) {
            {
                if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Versioning is not enabled using IPCC signals\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_intr\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Versioning is not enabled using IPCC signals\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
                    }
                }
            }
        } else {
            if (((*(irq_info)).signal_id) == ((3 as i32))) {
                {
                    '__kf_loop_2: loop {
                        avail = ((ipclite_rx_avail(channel)) as u32);
                        if ((((avail) as u64)) < ((8u64))) {
                            break '__kf_loop_2;
                        }
                        ret = ipclite_rx_test_data(channel, ((avail) as u64));
                    }
                }
                {
                    if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                        if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016%s:%s: APSS:%s:checking messages in rx_fifo done\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_intr\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
                        }
                        if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                            ipclite_inmem_log(((b"APSS:%s:checking messages in rx_fifo done\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
                        }
                    }
                }
            } else {
                {
                    if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                        if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016%s:%s: APSS:%s:Wrong Interrupt Signal from core : %d signal : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_intr\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*(irq_info)).signal_id) };
                        }
                        if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                            ipclite_inmem_log(((b"APSS:%s:Wrong Interrupt Signal from core : %d signal : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), (*(channel)).remote_pid, (*(irq_info)).signal_id);
                        }
                    }
                }
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 636
unsafe extern "C" fn ipclite_tx(mut channel: *mut ipclite_channel, mut data: u64, mut dlen: u64, mut ipclite_signal: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    if (((*(channel)).status) != ((((2 as i32)) as u32))) {
        if (((((*(channel)).status) == ((((1 as i32)) as u32)))) && ((((*((*(channel)).gstatus_ptr))) == ((((2 as i32)) as u32))))) {
            (*(channel)).status = (((2 as i32)) as u32);
        } else {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Cannot Send, Channel not active\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_tx\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Cannot Send, Channel not active\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            return ((95 as i32)).wrapping_neg();
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(channel)).tx_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((ipclite_tx_avail(channel)) < (dlen)) {
        spin_unlock_irqrestore((((&raw mut (*(channel)).tx_lock)) as *mut spinlock), flags);
        ret = ((11 as i32)).wrapping_neg();
        return ret;
    }
    (*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info))).signal_id = ((ipclite_signal) as i32);
    ipclite_tx_write(channel, (((((&raw mut (data))) as *mut u64)) as *const core::ffi::c_void), dlen);
    mbox_send_message(((*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info)).wrapping_offset((ipclite_signal) as isize))).mbox_chan, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    mbox_client_txdone(((*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info)).wrapping_offset((ipclite_signal) as isize))).mbox_chan, (0 as i32));
    spin_unlock_irqrestore((((&raw mut (*(channel)).tx_lock)) as *mut spinlock), flags);
    return ret;
}

// source line 668
unsafe extern "C" fn ipclite_notify_core(mut proc_id: i32, mut signal_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut channel: *mut ipclite_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_channel);
    if ((((proc_id) < ((0 as i32)))) || (((proc_id) >= ((9 as i32))))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Invalid proc_id : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_notify_core\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Invalid proc_id : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    channel = (((((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((proc_id) as isize))) as *mut ipclite_channel);
    if (((*(channel)).status) != ((((2 as i32)) as u32))) {
        if (((((*(channel)).status) == ((((1 as i32)) as u32)))) && ((((*((*(channel)).gstatus_ptr))) == ((((2 as i32)) as u32))))) {
            (*(channel)).status = (((2 as i32)) as u32);
        } else {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Cannot Send, Core %d is Inactive\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_notify_core\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Cannot Send, Core %d is Inactive\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id);
                    }
                }
            }
            return ((95 as i32)).wrapping_neg();
        }
    }
    ret = mbox_send_message(((*((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info)).wrapping_offset((signal_id) as isize))).mbox_chan, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Signal sending failed to Core : %d Signal : %d ret : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_notify_core\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id, signal_id, ret) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Signal sending failed to Core : %d Signal : %d ret : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id, signal_id, ret);
                }
            }
        }
        return ret;
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Signal send completed to core : %d signal : %d ret : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_notify_core\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), proc_id, signal_id, ret) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Signal send completed to core : %d signal : %d ret : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), proc_id, signal_id, ret);
            }
        }
    }
    return (0 as i32);
}

// source line 702
unsafe extern "C" fn map_ipcmem(mut __loc_ipclite: *mut ipclite_info, mut name: *const u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut r: resource = core::mem::zeroed::<resource>();
    dev = (*(__loc_ipclite)).dev;
    np = of_parse_phandle((((*(dev)).of_node) as *const device_node), name, (0 as i32));
    if (!(!(np).is_null())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:No %s specified\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"map_ipcmem\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), name) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:No %s specified\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), name);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_address_to_resource(np, (0 as i32), (((&raw mut (r))) as *mut resource));
    of_node_put(np);
    if (ret) != 0 {
        return ret;
    }
    (((*(__loc_ipclite)).ipcmem).mem).aux_base = (r).start;
    (((*(__loc_ipclite)).ipcmem).mem).size = ((resource_size((((((&raw mut (r))) as *mut resource)) as *const resource))) as u32);
    (((*(__loc_ipclite)).ipcmem).mem).virt_base = devm_ioremap_wc(dev, (r).start, resource_size((((((&raw mut (r))) as *mut resource)) as *const resource)));
    if (!(!((((*(__loc_ipclite)).ipcmem).mem).virt_base).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:aux_base = %llu, size=%d,virt_base=%p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"map_ipcmem\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (((*(__loc_ipclite)).ipcmem).mem).aux_base, (((*(__loc_ipclite)).ipcmem).mem).size, (((*(__loc_ipclite)).ipcmem).mem).virt_base) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:aux_base = %llu, size=%d,virt_base=%p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (((*(__loc_ipclite)).ipcmem).mem).aux_base, (((*(__loc_ipclite)).ipcmem).mem).size, (((*(__loc_ipclite)).ipcmem).mem).virt_base);
            }
        }
    }
    return ret;
}

// source line 742
unsafe extern "C" fn insert_magic_number() {
    let mut block: *mut u32 = (((((*(ipclite)).ipcmem).mem).virt_base) as *mut u32);
    let mut size: u64 = (12 as u64);
    {
        let mut i: i32 = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (size))) { break '__kf_loop_1; }
            { let __lp = (((block).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old ^ ((*(block).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
        }
    }
    (*(block).wrapping_offset(((0 as i32)) as isize)) = (!((*(block).wrapping_offset(((0 as i32)) as isize))));
}

// source line 753
unsafe extern "C" fn setup_toc(mut ipcmem: *mut ipclite_mem) -> i32 {
    let mut offset: u64 = (0 as u64);
    let mut virt_base: *mut core::ffi::c_void = ((*(ipcmem)).mem).virt_base;
    let mut offsets: *mut ipcmem_offsets = (((&raw mut (*((*(ipcmem)).toc)).offsets)) as *mut ipcmem_offsets);
    let mut toc_data: *mut ipcmem_toc_data = (((&raw mut (*(ipcmem)).toc_data)) as *mut ipcmem_toc_data);
    (*(offsets)).host_info = (({ let __old = offset; let __nv = __old.wrapping_add((((256 as i32)) as u64)); offset = __nv; __nv }) as u32);
    (*(offsets)).global_entry = (({ let __old = offset; let __nv = __old.wrapping_add((8u64)); offset = __nv; __nv }) as u32);
    (*(offsets)).partition_info = (({ let __old = offset; let __nv = __old.wrapping_add((24u64)); offset = __nv; __nv }) as u32);
    (*(offsets)).partition_entry = (({ let __old = offset; let __nv = __old.wrapping_add((8u64)); offset = __nv; __nv }) as u32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:toc_data offsets:\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_toc\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:toc_data offsets:\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:host_info = 0x%X\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_toc\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).host_info) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:host_info = 0x%X\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).host_info);
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:global_entry = 0x%X\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_toc\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).global_entry) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:global_entry = 0x%X\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).global_entry);
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:partition_info = 0x%X\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_toc\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).partition_info) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:partition_info = 0x%X\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).partition_info);
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:partition_entry = 0x%X\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_toc\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).partition_entry) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:partition_entry = 0x%X\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(offsets)).partition_entry);
            }
        }
    }
    (*(toc_data)).host_info = ((((((((virt_base) as u64)).wrapping_add((((*(offsets)).host_info) as u64)))) as *mut core::ffi::c_void)) as *mut ipcmem_host_info);
    (*(toc_data)).global_entry = ((((((((virt_base) as u64)).wrapping_add((((*(offsets)).global_entry) as u64)))) as *mut core::ffi::c_void)) as *mut ipcmem_partition_entry);
    (*(toc_data)).partition_info = ((((((((virt_base) as u64)).wrapping_add((((*(offsets)).partition_info) as u64)))) as *mut core::ffi::c_void)) as *mut ipcmem_partition_info);
    (*(toc_data)).partition_entry = ((((((((virt_base) as u64)).wrapping_add((((*(offsets)).partition_entry) as u64)))) as *mut core::ffi::c_void)) as *mut ipcmem_partition_entry);
    return (0 as i32);
}

// source line 784
unsafe extern "C" fn setup_global_partition(mut ipcmem: *mut ipclite_mem, mut base_offset: u32) {
    (*(((*(ipcmem)).toc_data).global_entry)).base_offset = base_offset;
    (*(((*(ipcmem)).toc_data).global_entry)).size = (((131072 as i32)) as u32);
    (*(((*(ipcmem)).toc_data).global_entry)).flags = (((3 as i32)) as u32);
    (*(((*(ipcmem)).toc_data).global_entry)).host0 = (((254 as i32)) as u32);
    (*(((*(ipcmem)).toc_data).global_entry)).host1 = (((254 as i32)) as u32);
    (*(ipcmem)).global_partition = ((((((((((*(ipcmem)).mem).virt_base) as u64)).wrapping_add(((base_offset) as u64)))) as *mut core::ffi::c_void)) as *mut ipcmem_global_partition);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:base_offset =%x,ipcmem->global_partition = %p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_global_partition\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), base_offset, (*(ipcmem)).global_partition) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:base_offset =%x,ipcmem->global_partition = %p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), base_offset, (*(ipcmem)).global_partition);
            }
        }
    }
    (*((*(ipcmem)).global_partition)).hdr = global_partition_hdr;
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:hdr.type = %x,hdr.offset = %x,hdr.size = %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_global_partition\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ((*((*(ipcmem)).global_partition)).hdr).partition_type, ((*((*(ipcmem)).global_partition)).hdr).region_offset, ((*((*(ipcmem)).global_partition)).hdr).region_size) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:hdr.type = %x,hdr.offset = %x,hdr.size = %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ((*((*(ipcmem)).global_partition)).hdr).partition_type, ((*((*(ipcmem)).global_partition)).hdr).region_offset, ((*((*(ipcmem)).global_partition)).hdr).region_size);
            }
        }
    }
}

// source line 807
unsafe extern "C" fn update_partition(mut ipcmem: *mut ipclite_mem, mut p: u32) {
    let mut host0: i32 = ((((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((p) as isize))).host0) as i32);
    let mut host1: i32 = ((((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((p) as isize))).host1) as i32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:host0 = %d, host1=%d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"update_partition\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host0, host1) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:host0 = %d, host1=%d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host0, host1);
            }
        }
    }
    (*((*(ipcmem)).partition).wrapping_offset((p) as isize)) = ((((((((((*(ipcmem)).mem).virt_base) as u64)).wrapping_add(((((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((p) as isize))).base_offset) as u64)))) as *mut core::ffi::c_void)) as *mut ipcmem_partition);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:partition[%d] = %p,partition_base_offset[%d]= %u \0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"update_partition\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), p, (*((*(ipcmem)).partition).wrapping_offset((p) as isize)), p, ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((p) as isize))).base_offset) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:partition[%d] = %p,partition_base_offset[%d]= %u \0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), p, (*((*(ipcmem)).partition).wrapping_offset((p) as isize)), p, ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((p) as isize))).base_offset);
            }
        }
    }
    if ((host0) == (host1)) {
        (*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr = loopback_partition_hdr;
    } else {
        (*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr = default_partition_hdr;
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:hdr.type = %x,hdr.offset = %x,hdr.size = %d\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"update_partition\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ((*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr).r#type, ((*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr).desc_offset, ((*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr).desc_size) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:hdr.type = %x,hdr.offset = %x,hdr.size = %d\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ((*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr).r#type, ((*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr).desc_offset, ((*((*((*(ipcmem)).partition).wrapping_offset((p) as isize)))).hdr).desc_size);
            }
        }
    }
}

// source line 832
unsafe extern "C" fn setup_partitions(mut ipcmem: *mut ipclite_mem, mut base_offset: u32) -> i32 {
    let mut p: u32 = 0 as u32;
    let mut host0: u32 = 0 as u32;
    let mut host1: u32 = 0 as u32;
    let mut num_entry: u32 = (0 as u32);
    {
        host0 = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = host0; let __nv = (__old).wrapping_add(1); host0 = __nv; __old }; }
            if !(((host0) < ((((9 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(is_host_enabled(host0))) {
                continue '__kf_loop_1;
            }
            {
                host1 = host0;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = host1; let __nv = (__old).wrapping_add(1); host1 = __nv; __old }; }
                    if !(((host1) < ((((9 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (((!(is_host_enabled(host1)))) || ((((is_loopback_except_apps(host0, host1)) as i32)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((num_entry) as isize))).base_offset = base_offset;
                    ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((num_entry) as isize))).size = (((32768 as i32)) as u32);
                    ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((num_entry) as isize))).flags = (((3 as i32)) as u32);
                    ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((num_entry) as isize))).host0 = host0;
                    ((*(((*(ipcmem)).toc_data).partition_entry).wrapping_offset((num_entry) as isize))).host1 = host1;
                    { let __old = base_offset; let __nv = __old.wrapping_add((((32768 as i32)) as u32)); base_offset = __nv; __nv };
                    { let __old = num_entry; let __nv = (__old).wrapping_add(1); num_entry = __nv; __old };
                }
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:total partitions = %u\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_partitions\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), num_entry) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:total partitions = %u\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), num_entry);
            }
        }
    }
    (*(ipcmem)).partition = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_entry) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_entry) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut ipcmem_partition);
    if (!(!((*(ipcmem)).partition).is_null())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Partition Allocation failed\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"setup_partitions\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Partition Allocation failed\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        p = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = p; let __nv = (__old).wrapping_add(1); p = __nv; __old }; }
            if !(((p) < (num_entry))) { break '__kf_loop_3; }
            update_partition(ipcmem, p);
        }
    }
    (*(((*(ipcmem)).toc_data).partition_info)).num_entries = { let __v: u32 = num_entry; partitions = __v; __v };
    (*(((*(ipcmem)).toc_data).partition_info)).entry_size = (((24u64)) as u32);
    return (0 as i32);
}

// source line 873
unsafe extern "C" fn ipcmem_init(mut ipcmem: *mut ipclite_mem, mut pn: *mut device_node) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut remote_pid: u32 = (0 as u32);
    let mut host_count: u32 = (0 as u32);
    let mut gmem_offset: u32 = (0 as u32);
    let mut cn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        cn = of_get_next_available_child(((pn) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((pn) as *const device_node), cn); cn = __v; __v }; }
            if !(((cn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            of_property_read_u32(((cn) as *const device_node), ((b"qcom,remote-pid\0".as_ptr()) as *const u8), (((&raw mut (remote_pid))) as *mut u32));
            if ((remote_pid) < ((((9 as i32)) as u32))) {
                { let __old = enabled_hosts; let __nv = (__old | ((((((1 as u64)) << (({ let __a: u32 = remote_pid; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u32))); enabled_hosts = __nv; __nv };
                { let __old = host_count; let __nv = (__old).wrapping_add(1); host_count = __nv; __old };
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:enabled_hosts = 0x%X\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), enabled_hosts) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:enabled_hosts = 0x%X\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), enabled_hosts);
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:host_count = %u\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host_count) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:host_count = %u\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host_count);
            }
        }
    }
    (*(ipcmem)).toc = ((((*(ipcmem)).mem).virt_base) as *mut ipcmem_toc);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:toc_base = %p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(ipcmem)).toc) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:toc_base = %p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(ipcmem)).toc);
            }
        }
    }
    ret = setup_toc(ipcmem);
    if (ret) != 0 {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to set up toc\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Failed to set up toc\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    (*(((*(ipcmem)).toc_data).host_info)).hwlock_owner = (((255 as i32)) as u32);
    (*(((*(ipcmem)).toc_data).host_info)).configured_host = enabled_hosts;
    { let __old = gmem_offset; let __nv = __old.wrapping_add((((4096 as i32)) as u32)); gmem_offset = __nv; __nv };
    setup_global_partition(ipcmem, gmem_offset);
    { let __old = gmem_offset; let __nv = __old.wrapping_add((((131072 as i32)) as u32)); gmem_offset = __nv; __nv };
    ret = setup_partitions(ipcmem, gmem_offset);
    if (ret) != 0 {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to set up partitions\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Failed to set up partitions\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    ((*((*(ipcmem)).toc)).hdr).init_done = (((1 as i32)) as u32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Ipcmem init completed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipcmem_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Ipcmem init completed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
            }
        }
    }
    return (0 as i32);
}

// source line 921
unsafe extern "C" fn ipclite_device_release(mut dev: *mut device) {
    {
        if (((ipclite_debug_level) & ((((4 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Releasing ipclite device\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_device_release\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Releasing ipclite device\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8));
            }
        }
    }
    kfree(((dev) as *const core::ffi::c_void));
}

// source line 927
unsafe extern "C" fn ipclite_channel_irq_init(mut parent: *mut device, mut node: *mut device_node, mut channel: *mut ipclite_channel) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut index: u32 = 0 as u32;
    let mut irq_info: *mut ipclite_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_irq_info);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut strs: [[u8; 10]; 6] = core::mem::zeroed::<[[u8; 10]; 6]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_dev: {
        ret = (0 as i32);
        index = (0 as u32);
        strs = { let mut __init: [[u8; 10]; 6] = core::mem::zeroed();
__init[0][0] = 109u8;
__init[0][1] = 115u8;
__init[0][2] = 103u8;
__init[1][0] = 109u8;
__init[1][1] = 101u8;
__init[1][2] = 109u8;
__init[1][3] = 45u8;
__init[1][4] = 105u8;
__init[1][5] = 110u8;
__init[1][6] = 105u8;
__init[1][7] = 116u8;
__init[2][0] = 118u8;
__init[2][1] = 101u8;
__init[2][2] = 114u8;
__init[2][3] = 115u8;
__init[2][4] = 105u8;
__init[2][5] = 111u8;
__init[2][6] = 110u8;
__init[3][0] = 116u8;
__init[3][1] = 101u8;
__init[3][2] = 115u8;
__init[3][3] = 116u8;
__init[4][0] = 115u8;
__init[4][1] = 115u8;
__init[4][2] = 114u8;
__init[5][0] = 100u8;
__init[5][1] = 101u8;
__init[5][2] = 98u8;
__init[5][3] = 117u8;
__init[5][4] = 103u8;
__init };
        dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((824u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((824u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut device);
        if (!(!(dev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(dev)).parent = parent;
        (*(dev)).of_node = node;
        (*(dev)).release = Some(ipclite_device_release);
        dev_set_name(dev, ((b"%s:%pOFn\0".as_ptr()) as *const u8), dev_name((((*(parent)).parent) as *const device)), node);
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Registering %s device\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), dev_name((((*(parent)).parent) as *const device))) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Registering %s device\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), dev_name((((*(parent)).parent) as *const device)));
                }
            }
        }
        ret = device_register(dev);
        if (ret) != 0 {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to register ipclite child node\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:failed to register ipclite child node\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            put_device(dev);
            return ret;
        }
        ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
        if (ret) != 0 {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to parse index\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:failed to parse index\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            break '__lbl_err_dev;
        }
        irq_info = (((((((&raw mut (*(channel)).irq_info)) as *mut ipclite_irq_info)).wrapping_offset((index) as isize))) as *mut ipclite_irq_info);
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:irq_info[%d]=%p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), index, irq_info) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:irq_info[%d]=%p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), index, irq_info);
                }
            }
        }
        ((*(irq_info)).mbox_client).dev = dev;
        ((*(irq_info)).mbox_client).knows_txdone = ((1 as i32)) != 0;
        (*(irq_info)).mbox_chan = mbox_request_channel((((&raw mut (*(irq_info)).mbox_client)) as *mut mbox_client), (0 as i32));
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:irq_info[%d].mbox_chan=%p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), index, (*(irq_info)).mbox_chan) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:irq_info[%d].mbox_chan=%p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), index, (*(irq_info)).mbox_chan);
                }
            }
        }
        if __kforge_is_err((((*(irq_info)).mbox_chan) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(irq_info)).mbox_chan) as *const core::ffi::c_void))) as i32);
            if ((ret) != (((517 as i32)).wrapping_neg())) {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to acquire IPC channel\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:failed to acquire IPC channel\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            } else {
                if (((ipclite_debug_level) & ((((2 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCC Probe Deferred\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((2 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:IPCC Probe Deferred\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((2 as i32)) as isize))) as *const u8));
                    }
                }
            }
            break '__lbl_err_dev;
        }
        snprintf((((&raw mut (*(irq_info)).irqname)) as *mut u8), (((32 as i32)) as u64), ((b"ipclite-signal-%s\0".as_ptr()) as *const u8), (((((((&raw mut (strs))) as *mut [u8; 10])).wrapping_offset((index) as isize))) as *mut u8));
        (*(irq_info)).irq = of_irq_get((*(dev)).of_node, (0 as i32));
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:irq[%d] = %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), index, (*(irq_info)).irq) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:irq[%d] = %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), index, (*(irq_info)).irq);
                }
            }
        }
        (*(irq_info)).signal_id = ((index) as i32);
        ret = devm_request_irq(dev, (((*(irq_info)).irq) as u32), Some(ipclite_intr), (((16512 as i32)) as u64), (((((&raw mut (*(irq_info)).irqname)) as *mut u8)) as *const u8), ((irq_info) as *mut core::ffi::c_void));
        if (ret) != 0 {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to request IRQ\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:failed to request IRQ\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            break '__lbl_err_dev;
        }
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Interrupt init completed, ret = %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_irq_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ret) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Interrupt init completed, ret = %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ret);
                }
            }
        }
        return ret;
    } // label: err_dev
    device_unregister(dev);
    return ret;
    0 as i32
}

// source line 996
unsafe extern "C" fn get_ipcmem_partition_hdr(mut ipcmem: ipclite_mem, mut local_pid: i32, mut remote_pid: i32) -> *mut ipcmem_partition_header {
    let mut p: u32 = (0 as u32);
    let mut found: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    {
        p = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = p; let __nv = (__old).wrapping_add(1); p = __nv; __old }; }
            if !(((p) < (partitions))) { break '__kf_loop_1; }
            if ((((((*(((ipcmem).toc_data).partition_entry).wrapping_offset((p) as isize))).host0) == (((local_pid) as u32)))) && (((((*(((ipcmem).toc_data).partition_entry).wrapping_offset((p) as isize))).host1) == (((remote_pid) as u32))))) {
                found = p;
                break '__kf_loop_1;
            }
        }
    }
    if ((found) < (partitions)) {
        return (((((((ipcmem).mem).virt_base) as *mut u8)).wrapping_offset((((*(((ipcmem).toc_data).partition_entry).wrapping_offset((found) as isize))).base_offset) as isize)) as *mut ipcmem_partition_header);
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipcmem_partition_header);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipcmem_partition_header)
}

// source line 1020
unsafe extern "C" fn ipclite_channel_init(mut parent: *mut device, mut node: *mut device_node) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut local_pid: u32 = 0 as u32;
    let mut remote_pid: u32 = 0 as u32;
    let mut descs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rx_fifo: *mut ipclite_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_fifo);
    let mut tx_fifo: *mut ipclite_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_fifo);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut partition_hdr: *mut ipcmem_partition_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipcmem_partition_header);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_put_dev: {
        ret = (0 as i32);
        local_pid = (0 as u32);
        remote_pid = (0 as u32);
        descs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((824u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((824u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut device);
        if (!(!(dev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(dev)).parent = parent;
        (*(dev)).of_node = node;
        (*(dev)).release = Some(ipclite_device_release);
        dev_set_name(dev, ((b"%s:%pOFn\0".as_ptr()) as *const u8), dev_name((((*(parent)).parent) as *const device)), node);
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Registering %s device\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), dev_name((((*(parent)).parent) as *const device))) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Registering %s device\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), dev_name((((*(parent)).parent) as *const device)));
                }
            }
        }
        ret = device_register(dev);
        if (ret) != 0 {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to register ipclite device\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:failed to register ipclite device\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            put_device(dev);
            kfree(((dev) as *const core::ffi::c_void));
            return ret;
        }
        local_pid = (0 as u32);
        ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,remote-pid\0".as_ptr()) as *const u8), (((&raw mut (remote_pid))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"failed to parse qcom,remote-pid\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err_put_dev;
        }
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:remote_pid = %d, local_pid=%d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), remote_pid, local_pid) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:remote_pid = %d, local_pid=%d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), remote_pid, local_pid);
                }
            }
        }
        rx_fifo = ((devm_kzalloc(dev, (72u64), (3264 as u32))) as *mut ipclite_fifo);
        tx_fifo = ((devm_kzalloc(dev, (72u64), (3264 as u32))) as *mut ipclite_fifo);
        if (((!(!(rx_fifo).is_null()))) || ((!(!(tx_fifo).is_null())))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err_put_dev;
        }
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:rx_fifo = %p, tx_fifo=%p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), rx_fifo, tx_fifo) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:rx_fifo = %p, tx_fifo=%p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), rx_fifo, tx_fifo);
                }
            }
        }
        partition_hdr = get_ipcmem_partition_hdr((*(ipclite)).ipcmem, ((local_pid) as i32), ((remote_pid) as i32));
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:partition_hdr = %p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), partition_hdr) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:partition_hdr = %p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), partition_hdr);
                }
            }
        }
        if (!(!(partition_hdr).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err_put_dev;
        }
        descs = (((((partition_hdr) as *mut u8)).wrapping_offset(((*(partition_hdr)).desc_offset) as isize)) as *mut u32);
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:descs = %p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), descs) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:descs = %p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), descs);
                }
            }
        }
        if ((local_pid) < (remote_pid)) {
            (*(tx_fifo)).fifo = (((((partition_hdr) as *mut u8)).wrapping_offset(((*(partition_hdr)).fifo0_offset) as isize)) as *mut core::ffi::c_void);
            (*(tx_fifo)).length = (*(partition_hdr)).fifo0_size;
            (*(rx_fifo)).fifo = (((((partition_hdr) as *mut u8)).wrapping_offset(((*(partition_hdr)).fifo1_offset) as isize)) as *mut core::ffi::c_void);
            (*(rx_fifo)).length = (*(partition_hdr)).fifo1_size;
            (*(tx_fifo)).tail = ((((descs).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            (*(tx_fifo)).head = ((((descs).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
            (*(rx_fifo)).tail = ((((descs).wrapping_offset(((2 as i32)) as isize))) as *mut u32);
            (*(rx_fifo)).head = ((((descs).wrapping_offset(((3 as i32)) as isize))) as *mut u32);
        } else {
            (*(tx_fifo)).fifo = (((((partition_hdr) as *mut u8)).wrapping_offset(((*(partition_hdr)).fifo1_offset) as isize)) as *mut core::ffi::c_void);
            (*(tx_fifo)).length = (*(partition_hdr)).fifo1_size;
            (*(rx_fifo)).fifo = (((((partition_hdr) as *mut u8)).wrapping_offset(((*(partition_hdr)).fifo0_offset) as isize)) as *mut core::ffi::c_void);
            (*(rx_fifo)).length = (*(partition_hdr)).fifo0_size;
            (*(rx_fifo)).tail = ((((descs).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            (*(rx_fifo)).head = ((((descs).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
            (*(tx_fifo)).tail = ((((descs).wrapping_offset(((2 as i32)) as isize))) as *mut u32);
            (*(tx_fifo)).head = ((((descs).wrapping_offset(((3 as i32)) as isize))) as *mut u32);
        }
        if (((*(partition_hdr)).r#type) == ((((1 as i32)) as u32))) {
            (*(rx_fifo)).tail = (*(tx_fifo)).tail;
            (*(rx_fifo)).head = (*(tx_fifo)).head;
        }
        (*(rx_fifo)).avail = Some(ipcmem_rx_avail);
        (*(rx_fifo)).peak = Some(ipcmem_rx_peak);
        (*(rx_fifo)).advance = Some(ipcmem_rx_advance);
        (*(tx_fifo)).avail = Some(ipcmem_tx_avail);
        (*(tx_fifo)).write = Some(ipcmem_tx_write);
        (*((*(rx_fifo)).tail)) = (0 as u32);
        (*((*(tx_fifo)).head)) = (0 as u32);
        ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).remote_pid = remote_pid;
        ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).tx_fifo = tx_fifo;
        ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).rx_fifo = rx_fifo;
        ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).gstatus_ptr = (((&raw mut (*(partition_hdr)).status)) as *mut u32);
        {
            spinlock_check((((&raw mut ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).tx_lock)) as *mut spinlock));
            (*((((&raw mut ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).tx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        {
            child = of_get_next_available_child((((*(dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*(dev)).of_node) as *const device_node), child); child = __v; __v }; }
                if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                ret = ipclite_channel_irq_init(dev, child, (((((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))) as *mut ipclite_channel));
                if (ret) != 0 {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:irq setup for ipclite channel failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:irq setup for ipclite channel failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    break '__lbl_err_put_dev;
                }
            }
        }
        if ((remote_pid) == ((0 as u32))) {
            (*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).gstatus_ptr)) = (((2 as i32)) as u32);
            ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).status = (((2 as i32)) as u32);
        } else {
            (*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).gstatus_ptr)) = (((1 as i32)) as u32);
            ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).status = (((1 as i32)) as u32);
        }
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Channel init completed, ret = %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_channel_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ret) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Channel init completed, ret = %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ret);
                }
            }
        }
        return ret;
    } // label: err_put_dev
    ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((remote_pid) as isize))).status = (0 as u32);
    device_unregister(dev);
    return ret;
    0 as i32
}

// source line 1152
unsafe extern "C" fn ipclite_dbg_lvl_write(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut host: i32 = (0 as i32);
    ret = kstrtoint(buf, (0 as u32), (((((&raw mut (ipclite_debug_level))) as *mut u32)) as *mut i32));
    if ((ret) < ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Error parsing the sysfs value\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_lvl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Error parsing the sysfs value\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((ret) as i64);
    }
    if (!(!(ipclite_dbg_info).is_null())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Debug structures not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_lvl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Debug structures not initialized\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    (*(ipclite_dbg_info)).debug_level = ipclite_debug_level;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        host = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __old }; }
            if !(((host) < ((9 as i32)))) { break '__kf_loop_1; }
            if (!(is_host_enabled(((host) as u32)))) {
                continue '__kf_loop_1;
            }
            ret = ipclite_notify_core(host, (5 as i32));
            if ((ret) < ((0 as i32))) {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to send the debug info %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_lvl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), host) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Failed to send the debug info %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), host);
                    }
                }
            } else {
                if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Debug info sent to host %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_lvl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Debug info sent to host %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host);
                    }
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 1190
unsafe extern "C" fn ipclite_dbg_ctrl_write(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut host: i32 = (0 as i32);
    ret = kstrtoint(buf, (0 as u32), (((((&raw mut (ipclite_debug_control))) as *mut u32)) as *mut i32));
    if ((ret) < ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Error parsing the sysfs value\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_ctrl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Error parsing the sysfs value\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((ret) as i64);
    }
    if (((((!(!(ipclite_dbg_info).is_null()))) || ((!(!(ipclite_dbg_struct).is_null()))))) || ((!(!(ipclite_dbg_inmem).is_null())))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Debug structures not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_ctrl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Debug structures not initialized\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    (*(ipclite_dbg_info)).debug_control = ipclite_debug_control;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        host = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __old }; }
            if !(((host) < ((9 as i32)))) { break '__kf_loop_1; }
            if (!(is_host_enabled(((host) as u32)))) {
                continue '__kf_loop_1;
            }
            ret = ipclite_notify_core(host, (5 as i32));
            if ((ret) < ((0 as i32))) {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to send the debug info %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_ctrl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), host) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Failed to send the debug info %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), host);
                    }
                }
            } else {
                if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Debug info sent to host %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_ctrl_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Debug info sent to host %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host);
                    }
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 1228
unsafe extern "C" fn ipclite_dbg_dump_write(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    ret = kstrtoint(buf, (0 as u32), (((((&raw mut (ipclite_debug_dump))) as *mut u32)) as *mut i32));
    if ((ret) < ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Error parsing the sysfs value\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_dump_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Error parsing the sysfs value\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((ret) as i64);
    }
    if (((((!(!(ipclite_dbg_info).is_null()))) || ((!(!(ipclite_dbg_struct).is_null()))))) || ((!(!(ipclite_dbg_inmem).is_null())))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Debug structures not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_dbg_dump_write\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Debug structures not initialized\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (((ipclite_debug_dump) & ((((1 as i32)) as u32)))) != 0 {
        ipclite_dump_debug_struct();
    }
    if (((ipclite_debug_dump) & ((((2 as i32)) as u32)))) != 0 {
        ipclite_dump_inmem_logs();
    }
    return ((count) as i64);
}

// source line 1263
unsafe extern "C" fn ipclite_debug_sysfs_setup() -> i32 {
    let mut ret: i32 = (0 as i32);
    sysfs_kobj = kobject_create_and_add(((b"ipclite\0".as_ptr()) as *const u8), kernel_kobj);
    if (!(!(sysfs_kobj).is_null())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Cannot create and add sysfs directory\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_sysfs_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Cannot create and add sysfs directory\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    ret = sysfs_create_file(sysfs_kobj, (((((&raw mut (sysfs_dbg_lvl).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Cannot create sysfs debug level file\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_sysfs_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Cannot create sysfs debug level file\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    ret = sysfs_create_file(sysfs_kobj, (((((&raw mut (sysfs_dbg_ctrl).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Cannot create sysfs debug control file\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_sysfs_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Cannot create sysfs debug control file\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    ret = sysfs_create_file(sysfs_kobj, (((((&raw mut (sysfs_dbg_dump).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Cannot create sysfs debug dump file\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_sysfs_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Cannot create sysfs debug dump file\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    return ret;
}

// source line 1296
unsafe extern "C" fn ipclite_debug_mem_setup() -> i32 {
    ipclite_dbg_info = (((((((((*(ipclite)).ipcmem).mem).virt_base) as *mut u8)).wrapping_offset(((((*(ipclite)).ipcmem).mem).size) as isize)).wrapping_offset((((65536 as i32)) as isize).wrapping_neg())) as *mut ipclite_debug_info);
    if (!(!(ipclite_dbg_info).is_null())) {
        return ((99 as i32)).wrapping_neg();
    }
    ipclite_dbg_struct = ((((((ipclite_dbg_info) as *mut u8)).wrapping_offset(((256 as i32)) as isize)).wrapping_offset(((0 as u64)) as isize)) as *mut ipclite_debug_struct);
    if (!(!(ipclite_dbg_struct).is_null())) {
        return ((99 as i32)).wrapping_neg();
    }
    ipclite_dbg_inmem = ((((((ipclite_dbg_info) as *mut u8)).wrapping_offset(((256 as i32)) as isize)).wrapping_offset(((5076 as u64)) as isize)) as *mut ipclite_debug_inmem_buf);
    if (!(!(ipclite_dbg_inmem).is_null())) {
        return ((99 as i32)).wrapping_neg();
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:virtual_base_ptr = %p total_size : %d debug_size : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_mem_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (((*(ipclite)).ipcmem).mem).virt_base, (((*(ipclite)).ipcmem).mem).size, (65536 as i32)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:virtual_base_ptr = %p total_size : %d debug_size : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (((*(ipclite)).ipcmem).mem).virt_base, (((*(ipclite)).ipcmem).mem).size, (65536 as i32));
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:dbg_info : %p dbg_struct : %p dbg_inmem : %p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_mem_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ipclite_dbg_info, ipclite_dbg_struct, ipclite_dbg_inmem) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:dbg_info : %p dbg_struct : %p dbg_inmem : %p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), ipclite_dbg_info, ipclite_dbg_struct, ipclite_dbg_inmem);
            }
        }
    }
    return (0 as i32);
}

// source line 1325
unsafe extern "C" fn ipclite_debug_setup() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = ipclite_debug_sysfs_setup();
    if ((ret) != ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to Set up IPCLite Debug Sysfs\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Failed to Set up IPCLite Debug Sysfs\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    ret = ipclite_debug_mem_setup();
    if ((ret) != ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to Set up IPCLite Debug Structures\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_debug_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Failed to Set up IPCLite Debug Structures\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    (*(ipclite_dbg_info)).debug_level = ipclite_debug_level;
    (*(ipclite_dbg_info)).debug_control = ipclite_debug_control;
    return ret;
}

// source line 1352
unsafe extern "C" fn ipclite_feature_setup(mut pn: *mut device_node) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut feature_mask_l: u32 = (0 as u32);
    let mut feature_mask_h: u32 = (0 as u32);
    ret = of_property_read_u32(((pn) as *const device_node), ((b"feature_mask_low\0".as_ptr()) as *const u8), (((&raw mut (feature_mask_l))) as *mut u32));
    if ((ret) != ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to parse feature_mask_low\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_feature_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:failed to parse feature_mask_low\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    ret = of_property_read_u32(((pn) as *const device_node), ((b"feature_mask_high\0".as_ptr()) as *const u8), (((&raw mut (feature_mask_h))) as *mut u32));
    if ((ret) != ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to parse feature_mask_high\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_feature_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:failed to parse feature_mask_high\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    feature_mask = ((((((feature_mask_h) as u64)) << (((32 as i32)) as u32))) | (((feature_mask_l) as u64)));
    ((*(((*(ipclite)).ipcmem).toc)).hdr).feature_mask = feature_mask;
    if (!((((feature_mask) & ((((1 as i32)) as u64)))) != 0)) {
        if (((ipclite_debug_level) & ((((4 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Global Atomic Support Disabled\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_feature_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:IPCLite Global Atomic Support Disabled\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8));
            }
        }
    }
    if (!((((feature_mask) & ((((2 as i32)) as u64)))) != 0)) {
        if (((ipclite_debug_level) & ((((4 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Test Suite Disabled\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_feature_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:IPCLite Test Suite Disabled\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8));
            }
        }
    }
    return ret;
}

// source line 1389
unsafe extern "C" fn ipclite_init_v0(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hwlock_id: i32 = 0 as i32;
    let mut mem: *mut ipcmem_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipcmem_region);
    let mut cn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pn: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut broadcast: ipclite_channel = core::mem::zeroed::<ipclite_channel>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_ipclite: {
        '__lbl_release: {
            '__lbl_mem_release: {
                ret = (0 as i32);
                hwlock_id = (0 as i32);
                pn = ((*(pdev)).dev).of_node;
                ipclite = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((6440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((6440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipclite_info);
                if (!(!(ipclite).is_null())) {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Memory Allocation Failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:IPCLite Memory Allocation Failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                (*(ipclite)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                hwlock_id = of_hwspin_lock_get_id(pn, (0 as i32));
                if ((hwlock_id) < ((0 as i32))) {
                    if ((hwlock_id) != (((517 as i32)).wrapping_neg())) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to retrieve hwlock\n\0".as_ptr()) as *const u8));
 };
                    }
                    ret = hwlock_id;
                    break '__lbl_free_ipclite;
                }
                {
                    if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                        if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016%s:%s: APSS:%s:Hwlock id retrieved, hwlock_id=%d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), hwlock_id) };
                        }
                        if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                            ipclite_inmem_log(((b"APSS:%s:Hwlock id retrieved, hwlock_id=%d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), hwlock_id);
                        }
                    }
                }
                (*(ipclite)).hwlock = hwspin_lock_request_specific(((hwlock_id) as u32));
                if (!(!((*(ipclite)).hwlock).is_null())) {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to assign hwlock_id\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:Failed to assign hwlock_id\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    ret = ((6 as i32)).wrapping_neg();
                    break '__lbl_free_ipclite;
                }
                {
                    if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                        if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016%s:%s: APSS:%s:Hwlock id assigned successfully, hwlock=%p\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(ipclite)).hwlock) };
                        }
                        if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                            ipclite_inmem_log(((b"APSS:%s:Hwlock id assigned successfully, hwlock=%p\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(ipclite)).hwlock);
                        }
                    }
                }
                {
                    __mutex_init((((&raw mut (ssr_mutex))) as *mut mutex), ((b"&ssr_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                ret = map_ipcmem(ipclite, ((b"memory-region\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to map ipcmem\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:failed to map ipcmem\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    break '__lbl_release;
                }
                mem = (((&raw mut ((*(ipclite)).ipcmem).mem)) as *mut ipcmem_region);
                memset((*(mem)).virt_base, (0 as i32), (((*(mem)).size) as u64));
                ret = ipcmem_init((((&raw mut (*(ipclite)).ipcmem)) as *mut ipclite_mem), pn);
                if (ret) != 0 {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to set up IPCMEM\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:Failed to set up IPCMEM\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    break '__lbl_release;
                }
                {
                    cn = of_get_next_available_child(((pn) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((pn) as *const device_node), cn); cn = __v; __v }; }
                        if !(((cn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                        ret = ipclite_channel_init((((&raw mut (*(pdev)).dev)) as *mut device), cn);
                        if ((ret) == (((517 as i32)).wrapping_neg())) {
                            break '__lbl_release;
                        }
                    }
                }
                if ((((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset(((0 as i32)) as isize))).status) == ((((2 as i32)) as u32))) {
                    broadcast = (*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset(((0 as i32)) as isize));
                    ret = mbox_send_message(((*((((&raw mut (broadcast).irq_info)) as *mut ipclite_irq_info)).wrapping_offset(((1 as i32)) as isize))).mbox_chan, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_mem_release;
                    }
                    mbox_client_txdone(((*((((&raw mut (broadcast).irq_info)) as *mut ipclite_irq_info)).wrapping_offset(((1 as i32)) as isize))).mbox_chan, (0 as i32));
                }
                ret = ipclite_debug_setup();
                if ((ret) != ((0 as i32))) {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Debug Setup Failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:IPCLite Debug Setup Failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    break '__lbl_release;
                }
                ret = ipclite_feature_setup(pn);
                if ((ret) != ((0 as i32))) {
                    {
                        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Features Setup Failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                            }
                            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                                ipclite_inmem_log(((b"APSS:%s:IPCLite Features Setup Failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                            }
                        }
                    }
                    break '__lbl_release;
                }
                ((*(((*(ipclite)).ipcmem).toc)).hdr).major_version = major_ver;
                ((*(((*(ipclite)).ipcmem).toc)).hdr).minor_version = minor_ver;
                insert_magic_number();
                {
                    if (((ipclite_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                        if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Version : %d.%d Feature Mask : 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8), major_ver, minor_ver, feature_mask) };
                        }
                        if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                            ipclite_inmem_log(((b"APSS:%s:IPCLite Version : %d.%d Feature Mask : 0x%llx\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8), major_ver, minor_ver, feature_mask);
                        }
                    }
                }
                {
                    if (((ipclite_debug_level) & ((((4 as i32)) as u32)))) != 0 {
                        if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Probe Completed Successfully\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8)) };
                        }
                        if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                            ipclite_inmem_log(((b"APSS:%s:IPCLite Probe Completed Successfully\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((4 as i32)) as isize))) as *const u8));
                        }
                    }
                }
                return ret;
            } // label: mem_release
        } // label: release
        hwspin_lock_free((*(ipclite)).hwlock);
    } // label: free_ipclite
    kfree(((ipclite) as *const core::ffi::c_void));
    ipclite = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_info);
    return ret;
    0 as i32
}

// source line 1504
unsafe extern "C" fn ipclite_register_client_v0(mut cb_func_ptr: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    if (!((cb_func_ptr).is_some())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Invalid callback pointer\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_register_client_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Invalid callback pointer\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (synx_client).callback = cb_func_ptr;
    (synx_client).priv_data = r#priv;
    (synx_client).reg_complete = (1 as i32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Client Registration completed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_register_client_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Client Registration completed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
            }
        }
    }
    return (0 as i32);
}

// source line 1520
unsafe extern "C" fn ipclite_register_test_client_v0(mut cb_func_ptr: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    if (!((cb_func_ptr).is_some())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Invalid callback pointer\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_register_test_client_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Invalid callback pointer\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (test_client).callback = cb_func_ptr;
    (test_client).priv_data = r#priv;
    (test_client).reg_complete = (1 as i32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Test Client Registration Completed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_register_test_client_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Test Client Registration Completed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
            }
        }
    }
    return (0 as i32);
}

// source line 1536
unsafe extern "C" fn ipclite_msg_send_v0(mut proc_id: i32, mut data: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((proc_id) < ((0 as i32)))) || (((proc_id) >= ((9 as i32))))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Invalid proc_id : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_msg_send_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Invalid proc_id : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ipclite_tx((((((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((proc_id) as isize))) as *mut ipclite_channel), data, (8u64), (0 as u32));
    if ((ret) < ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Message send failed to core : %d signal:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_msg_send_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id, (0 as i32), ret) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Message send failed to core : %d signal:%d ret:%d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id, (0 as i32), ret);
                }
            }
        }
        return ret;
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Message send complete to core : %d signal : %d ret : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_msg_send_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), proc_id, (0 as i32), ret) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Message send complete to core : %d signal : %d ret : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), proc_id, (0 as i32), ret);
            }
        }
    }
    return ret;
}

// source line 1559
unsafe extern "C" fn ipclite_test_msg_send_v0(mut proc_id: i32, mut data: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((proc_id) < ((0 as i32)))) || (((proc_id) >= ((9 as i32))))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Invalid proc_id : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_test_msg_send_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Invalid proc_id : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ipclite_tx((((((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((proc_id) as isize))) as *mut ipclite_channel), data, (8u64), (((3 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Message send failed to core : %d signal:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_test_msg_send_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id, (3 as i32), ret) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Message send failed to core : %d signal:%d ret:%d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), proc_id, (3 as i32), ret);
                }
            }
        }
        return ret;
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:Test Msg send complete to core : %d signal : %d ret : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_test_msg_send_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), proc_id, (3 as i32), ret) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:Test Msg send complete to core : %d signal : %d ret : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), proc_id, (3 as i32), ret);
            }
        }
    }
    return ret;
}

// source line 1582
unsafe extern "C" fn get_global_partition_info_v0(mut global_ipcmem: *mut global_region_info) -> i32 {
    let mut global_partition: *mut ipcmem_global_partition = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipcmem_global_partition);
    if (!(!(ipclite).is_null())) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite not initialized\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"get_global_partition_info_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:IPCLite not initialized\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (!(!(global_ipcmem).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    global_partition = ((*(ipclite)).ipcmem).global_partition;
    (*(global_ipcmem)).virt_base = (((((global_partition) as *mut u8)).wrapping_offset((((*(global_partition)).hdr).region_offset) as isize)) as *mut core::ffi::c_void);
    (*(global_ipcmem)).size = ((((((*(global_partition)).hdr).region_size) as u64)) as u32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:base = %p, size= %u \0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"get_global_partition_info_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(global_ipcmem)).virt_base, (*(global_ipcmem)).size) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:base = %p, size= %u \0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*(global_ipcmem)).virt_base, (*(global_ipcmem)).size);
            }
        }
    }
    return (0 as i32);
}

// source line 1604
unsafe extern "C" fn ipclite_recover_v0(mut core_id: u32) {
    let mut ret: i32 = (0 as i32);
    let mut host: i32 = (0 as i32);
    let mut host0: i32 = (0 as i32);
    let mut host1: i32 = (0 as i32);
    let mut p: u32 = (0 as u32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Recover - Crashed Core : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), core_id) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:IPCLite Recover - Crashed Core : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), core_id);
            }
        }
    }
    if ((core_id) == ((*((((*(ipclite)).ipcmem).toc_data).host_info)).hwlock_owner)) {
        (*((((*(ipclite)).ipcmem).toc_data).host_info)).hwlock_owner = (((255 as i32)) as u32);
        hwspin_unlock_raw((*(ipclite)).hwlock);
        {
            if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:HW Lock Reset\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:HW Lock Reset\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8));
                }
            }
        }
    }
    mutex_lock((((&raw mut (ssr_mutex))) as *mut mutex));
    {
        p = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = p; let __nv = (__old).wrapping_add(1); p = __nv; __old }; }
            if !(((p) < (partitions))) { break '__kf_loop_1; }
            host0 = ((((*((((*(ipclite)).ipcmem).toc_data).partition_entry).wrapping_offset((p) as isize))).host0) as i32);
            host1 = ((((*((((*(ipclite)).ipcmem).toc_data).partition_entry).wrapping_offset((p) as isize))).host1) as i32);
            if ((((((host0) as u32)) != (core_id))) && (((((host1) as u32)) != (core_id)))) {
                continue '__kf_loop_1;
            }
            ipclite_global_atomic_store_i32((((((&raw mut ((*((*(((*(ipclite)).ipcmem).partition).wrapping_offset((p) as isize)))).hdr).status)) as *mut u32)) as *mut atomic_t), (0 as i32));
            {
                if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Global Channel Status : [%d][%d] : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host0, host1, ((*((*(((*(ipclite)).ipcmem).partition).wrapping_offset((p) as isize)))).hdr).status) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Global Channel Status : [%d][%d] : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host0, host1, ((*((*(((*(ipclite)).ipcmem).partition).wrapping_offset((p) as isize)))).hdr).status);
                    }
                }
            }
        }
    }
    (*((*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).tx_fifo)).head)) = (0 as u32);
    (*((*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).rx_fifo)).tail)) = (0 as u32);
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:TX Fifo Reset : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*((*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).tx_fifo)).head))) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:TX Fifo Reset : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*((*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).tx_fifo)).head)));
            }
        }
    }
    {
        if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:RX Fifo Reset : %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*((*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).rx_fifo)).tail))) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:RX Fifo Reset : %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), (*((*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).rx_fifo)).tail)));
            }
        }
    }
    ipclite_global_atomic_inc(((((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).gstatus_ptr) as *mut atomic_t));
    ((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).status = (*(((*((((&raw mut (*(ipclite)).channel)) as *mut ipclite_channel)).wrapping_offset((core_id) as isize))).gstatus_ptr));
    {
        host = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = host; let __nv = (__old).wrapping_add(1); host = __nv; __old }; }
            if !(((host) < ((9 as i32)))) { break '__kf_loop_2; }
            if (((!(is_host_enabled(((host) as u32))))) || (((((host) as u32)) == (core_id)))) {
                continue '__kf_loop_2;
            }
            ret = ipclite_notify_core(host, (4 as i32));
            if ((ret) < ((0 as i32))) {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:Failed to send SSR update to core %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), host) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:Failed to send SSR update to core %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), host);
                    }
                }
            } else {
                if (((ipclite_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:SSR update sent to core %d\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover_v0\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:SSR update sent to core %d\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((8 as i32)) as isize))) as *const u8), host);
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (ssr_mutex))) as *mut mutex));
    if (((ipclite_debug_dump) & ((((4 as i32)) as u32)))) != 0 {
        ipclite_dump_debug_struct();
        ipclite_dump_inmem_logs();
    }
}

// source line 1671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_init(mut pdev: *mut platform_device) -> i32 {
    if ((((match ((api_list_t).init) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_init\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_init\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_init\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((api_list_t).init).unwrap_unchecked())(pdev);
}

// source line 1681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_register_client(mut cb_func_ptr: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    if ((((match ((api_list_t).register_client) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_register_client\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_register_client\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_register_client\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((api_list_t).register_client).unwrap_unchecked())(cb_func_ptr, r#priv);
}

// source line 1692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_register_test_client(mut cb_func_ptr: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    if ((((match ((api_list_t).register_test_client) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_register_test_client\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_register_test_client\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_register_test_client\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((api_list_t).register_test_client).unwrap_unchecked())(cb_func_ptr, r#priv);
}

// source line 1703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_msg_send(mut proc_id: i32, mut data: u64) -> i32 {
    if ((((match ((api_list_t).msg_send) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_msg_send\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_msg_send\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_msg_send\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((api_list_t).msg_send).unwrap_unchecked())(proc_id, data);
}

// source line 1714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_test_msg_send(mut proc_id: i32, mut data: u64) -> i32 {
    if ((((match ((api_list_t).test_msg_send) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_test_msg_send\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_test_msg_send\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_test_msg_send\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((api_list_t).test_msg_send).unwrap_unchecked())(proc_id, data);
}

// source line 1725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipclite_recover(mut core_id: u32) {
    if ((((match ((api_list_t).recover) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_recover\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_recover\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"ipclite_recover\0".as_ptr()) as *const u8));
                }
            }
        }
        return;
    }
    (((api_list_t).recover).unwrap_unchecked())(core_id);
}

// source line 1736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_global_partition_info(mut global_ipcmem: *mut global_region_info) -> i32 {
    if ((((match ((api_list_t).partition_info) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"get_global_partition_info\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"get_global_partition_info\0".as_ptr()) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:Unassigned function : %s\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8), ((b"get_global_partition_info\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((api_list_t).partition_info).unwrap_unchecked())(global_ipcmem);
}

// source line 1763
unsafe extern "C" fn ipclite_update_version_api(mut res_str: *mut ipclite_api_list, mut ver_str: *mut ipclite_api_list) -> i32 {
    if ((((res_str) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_api_list)))) || (((ver_str) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipclite_api_list))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(res_str)).init = (if ((((match ((*(ver_str)).init) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).init } else { (*(res_str)).init });
    (*(res_str)).register_client = (if ((((match ((*(ver_str)).register_client) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).register_client } else { (*(res_str)).register_client });
    (*(res_str)).register_test_client = (if ((((match ((*(ver_str)).register_test_client) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).register_test_client } else { (*(res_str)).register_test_client });
    (*(res_str)).msg_send = (if ((((match ((*(ver_str)).msg_send) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).msg_send } else { (*(res_str)).msg_send });
    (*(res_str)).test_msg_send = (if ((((match ((*(ver_str)).test_msg_send) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).test_msg_send } else { (*(res_str)).test_msg_send });
    (*(res_str)).partition_info = (if ((((match ((*(ver_str)).partition_info) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).partition_info } else { (*(res_str)).partition_info });
    (*(res_str)).recover = (if ((((match ((*(ver_str)).recover) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) { (*(ver_str)).recover } else { (*(res_str)).recover });
    return (0 as i32);
}

// source line 1791
unsafe extern "C" fn ipclite_register_api() -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ver_itr: i32 = (0 as i32);
    {
        ver_itr = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ver_itr; let __nv = (__old).wrapping_add(1); ver_itr = __nv; __old }; }
            if !(((((ver_itr) as u32)) <= (minor_ver))) { break '__kf_loop_1; }
            ret = ipclite_update_version_api((((&raw mut (api_list_t))) as *mut ipclite_api_list), (((((((&raw mut (api_list_version))) as *mut ipclite_api_list)).wrapping_offset((ver_itr) as isize))) as *mut ipclite_api_list));
            if ((ret) != ((0 as i32))) {
                return ret;
            }
        }
    }
    return ret;
}

// source line 1805
unsafe extern "C" fn ipclite_version_setup(mut pn: *mut device_node) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_u32(((pn) as *const device_node), ((b"major_version\0".as_ptr()) as *const u8), (((&raw mut (major_ver))) as *mut u32));
    if ((ret) != ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to parse major_vesion\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_version_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:failed to parse major_vesion\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    ret = of_property_read_u32(((pn) as *const device_node), ((b"minor_version\0".as_ptr()) as *const u8), (((&raw mut (minor_ver))) as *mut u32));
    if ((ret) != ((0 as i32))) {
        {
            if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016%s:%s: APSS:%s:failed to parse minor_vesion\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_version_setup\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                }
                if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                    ipclite_inmem_log(((b"APSS:%s:failed to parse minor_vesion\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                }
            }
        }
        return ret;
    }
    {
        if core::hint::unlikely(((((major_ver) != ((((1 as i32)) as u32)))) || (((minor_ver) > ((0 as u32)))))) {
            __kabi_asm_ipclite_ipclite_15();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    return ret;
}

// source line 1830
unsafe extern "C" fn ipclite_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = (0 as i32);
        ret = ipclite_version_setup(((*(pdev)).dev).of_node);
        if ((ret) != ((0 as i32))) {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Version Setup Failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_probe\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:IPCLite Version Setup Failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            break '__lbl_error;
        }
        ret = ipclite_register_api();
        if ((ret) != ((0 as i32))) {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite API Registration Failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_probe\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:IPCLite API Registration Failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            break '__lbl_error;
        }
        ret = ipclite_init(pdev);
        if ((ret) != ((0 as i32))) {
            {
                if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite Init Failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_probe\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
                    }
                    if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                        ipclite_inmem_log(((b"APSS:%s:IPCLite Init Failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
                    }
                }
            }
            break '__lbl_error;
        }
        return ret;
    } // label: error
    {
        if (((ipclite_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((ipclite_debug_control) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016%s:%s: APSS:%s:IPCLite probe failed\n\0".as_ptr()) as *const u8), ((b"ipclite\0".as_ptr()) as *mut u8), ((b"ipclite_probe\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8)) };
            }
            if (((ipclite_debug_control) & ((((4 as i32)) as u32)))) != 0 {
                ipclite_inmem_log(((b"APSS:%s:IPCLite probe failed\n\0".as_ptr()) as *const u8), (((((((&raw const (ipclite_dbg_label))) as *mut [u8; 5])).wrapping_offset(((1 as i32)) as isize))) as *const u8));
            }
        }
    }
    return ret;
    0 as i32
}

// source line 19
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn ipclite_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (ipclite_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"ipclite\0".as_ptr()) as *const u8));
}

// source line 27
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn ipclite_driver_exit() {
    platform_driver_unregister((((&raw mut (ipclite_driver))) as *mut platform_driver));
}

