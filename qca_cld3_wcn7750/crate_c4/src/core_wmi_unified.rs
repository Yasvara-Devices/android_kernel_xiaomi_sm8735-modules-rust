// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified.c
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
    pub static mut g_wmi_command_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_command_log_buffer: [wmi_command_debug; 1024] = [unsafe { core::mem::zeroed() }; 1024];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_command_tx_cmp_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_command_tx_cmp_log_buffer: [wmi_command_cmp_debug; 1024] = [unsafe { core::mem::zeroed() }; 1024];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_event_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_event_log_buffer: [wmi_event_debug; 1024] = [unsafe { core::mem::zeroed() }; 1024];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_rx_event_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_rx_event_log_buffer: [wmi_event_debug; 1024] = [unsafe { core::mem::zeroed() }; 1024];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_mgmt_command_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_mgmt_command_log_buffer: [wmi_command_debug; 256] = [unsafe { core::mem::zeroed() }; 256];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_mgmt_command_tx_cmp_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_mgmt_command_tx_cmp_log_buffer: [wmi_command_debug; 256] = [unsafe { core::mem::zeroed() }; 256];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_mgmt_rx_event_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_mgmt_rx_event_log_buffer: [wmi_event_debug; 256] = [unsafe { core::mem::zeroed() }; 256];
    #[unsafe(no_mangle)]
    pub static mut g_wmi_diag_rx_event_buf_idx: u32 = (0 as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_diag_rx_event_log_buffer: [wmi_event_debug; 256] = [unsafe { core::mem::zeroed() }; 256];
    #[unsafe(no_mangle)]
    pub static mut wmi_cmd_log_max_entry: u32 = (((1024 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_cmd_cmpl_log_max_entry: u32 = (((1024 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_event_log_max_entry: u32 = (((1024 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_mgmt_tx_log_max_entry: u32 = (((256 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_mgmt_tx_cmpl_log_max_entry: u32 = (((256 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_mgmt_rx_log_max_entry: u32 = (((256 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_diag_log_max_entry: u32 = (((256 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_record_max_length: u32 = (((16 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut wmi_display_size: u32 = (((100 as i32)) as u32);
    pub static mut debug_wmi_command_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_command_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_command_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_command_tx_cmp_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_command_tx_cmp_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_command_tx_cmp_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_event_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_event_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_event_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_rx_event_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_rx_event_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_rx_event_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_mgmt_command_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_mgmt_command_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_mgmt_command_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_mgmt_command_tx_cmp_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_mgmt_command_tx_cmp_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_mgmt_command_tx_cmp_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_mgmt_event_log_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_mgmt_event_log_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_mgmt_event_log_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_enable_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_enable_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_enable_write);
__init.release = Some(single_release);
__init } };
    pub static mut debug_wmi_log_size_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(debug_wmi_log_size_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.write = Some(debug_wmi_log_size_write);
__init.release = Some(single_release);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wmi_debugfs_infos: [wmi_debugfs_info; 9] = unsafe { { let mut __init: [wmi_debugfs_info; 9] = core::mem::zeroed();
__init[0].name = ((b"wmi_command_log\0".as_ptr()) as *const u8);
__init[0].ops = (((((&raw mut (debug_wmi_command_log_ops))) as *mut file_operations)) as *const file_operations);
__init[1].name = ((b"wmi_command_tx_cmp_log\0".as_ptr()) as *const u8);
__init[1].ops = (((((&raw mut (debug_wmi_command_tx_cmp_log_ops))) as *mut file_operations)) as *const file_operations);
__init[2].name = ((b"wmi_event_log\0".as_ptr()) as *const u8);
__init[2].ops = (((((&raw mut (debug_wmi_event_log_ops))) as *mut file_operations)) as *const file_operations);
__init[3].name = ((b"wmi_rx_event_log\0".as_ptr()) as *const u8);
__init[3].ops = (((((&raw mut (debug_wmi_rx_event_log_ops))) as *mut file_operations)) as *const file_operations);
__init[4].name = ((b"wmi_mgmt_command_log\0".as_ptr()) as *const u8);
__init[4].ops = (((((&raw mut (debug_wmi_mgmt_command_log_ops))) as *mut file_operations)) as *const file_operations);
__init[5].name = ((b"wmi_mgmt_command_tx_cmp_log\0".as_ptr()) as *const u8);
__init[5].ops = (((((&raw mut (debug_wmi_mgmt_command_tx_cmp_log_ops))) as *mut file_operations)) as *const file_operations);
__init[6].name = ((b"wmi_mgmt_event_log\0".as_ptr()) as *const u8);
__init[6].ops = (((((&raw mut (debug_wmi_mgmt_event_log_ops))) as *mut file_operations)) as *const file_operations);
__init[7].name = ((b"wmi_enable\0".as_ptr()) as *const u8);
__init[7].ops = (((((&raw mut (debug_wmi_enable_ops))) as *mut file_operations)) as *const file_operations);
__init[8].name = ((b"wmi_log_size\0".as_ptr()) as *const u8);
__init[8].ops = (((((&raw mut (debug_wmi_log_size_ops))) as *mut file_operations)) as *const file_operations);
__init } };
    pub static mut wmi_attach_register: [Option<unsafe extern "C" fn(*mut wmi_unified)>; 2] = [None; 2];
}
pub use __globals::g_wmi_command_buf_idx;
pub use __globals::wmi_command_log_buffer;
pub use __globals::g_wmi_command_tx_cmp_buf_idx;
pub use __globals::wmi_command_tx_cmp_log_buffer;
pub use __globals::g_wmi_event_buf_idx;
pub use __globals::wmi_event_log_buffer;
pub use __globals::g_wmi_rx_event_buf_idx;
pub use __globals::wmi_rx_event_log_buffer;
pub use __globals::g_wmi_mgmt_command_buf_idx;
pub use __globals::wmi_mgmt_command_log_buffer;
pub use __globals::g_wmi_mgmt_command_tx_cmp_buf_idx;
pub use __globals::wmi_mgmt_command_tx_cmp_log_buffer;
pub use __globals::g_wmi_mgmt_rx_event_buf_idx;
pub use __globals::wmi_mgmt_rx_event_log_buffer;
pub use __globals::g_wmi_diag_rx_event_buf_idx;
pub use __globals::wmi_diag_rx_event_log_buffer;
pub use __globals::wmi_cmd_log_max_entry;
pub use __globals::wmi_cmd_cmpl_log_max_entry;
pub use __globals::wmi_event_log_max_entry;
pub use __globals::wmi_mgmt_tx_log_max_entry;
pub use __globals::wmi_mgmt_tx_cmpl_log_max_entry;
pub use __globals::wmi_mgmt_rx_log_max_entry;
pub use __globals::wmi_diag_log_max_entry;
pub use __globals::wmi_record_max_length;
pub use __globals::wmi_display_size;
use __globals::debug_wmi_command_log_ops;
use __globals::debug_wmi_command_tx_cmp_log_ops;
use __globals::debug_wmi_event_log_ops;
use __globals::debug_wmi_rx_event_log_ops;
use __globals::debug_wmi_mgmt_command_log_ops;
use __globals::debug_wmi_mgmt_command_tx_cmp_log_ops;
use __globals::debug_wmi_mgmt_event_log_ops;
use __globals::debug_wmi_enable_ops;
use __globals::debug_wmi_log_size_ops;
pub use __globals::wmi_debugfs_infos;
use __globals::wmi_attach_register;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_mgmt_cmd_record: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_mgmt_cmd_record ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_buf_alloc_fl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_buf_alloc_fl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_buf_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_buf_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_get_max_msg_len: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_get_max_msg_len ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_cmd_send_fl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_cmd_send_fl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_register_event_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_register_event_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_register_raw_event_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_register_raw_event_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_unregister_event_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_unregister_event_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_process_fw_event_worker_thread_ctx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_process_fw_event_worker_thread_ctx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_get_pdev_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_get_pdev_handle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_register_module: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_register_module ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_is_target_suspended: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_is_target_suspended ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_is_target_suspend_acked: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_is_target_suspend_acked ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_flush_endpoint: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_flush_endpoint ; .previous");

// source line 126
unsafe extern "C" fn wmi_bp_seq_printf(mut m: *mut seq_file, mut f: *const u8, mut __kforge_va: ...) -> i32 {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    seq_vprintf(m, f, args);
    ();
    return (0 as i32);
}

// source line 163
unsafe extern "C" fn wmi_minidump_detach(mut wmi_handle: *mut wmi_unified) {
    let mut info: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut buf_size: u32 = (((((((*(info)).size) as u64)).wrapping_mul((48u64)))) as u32);
    qdf_ssr_driver_dump_unregister_region(((b"wmi_debug_log_info\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_rx_event_idx\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_rx_event\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_event_log_idx\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_event_log\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_command_log_idx\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_command_log\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_tx_cmp_idx\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"wmi_tx_cmp\0".as_ptr()) as *mut u8));
    qdf_minidump_remove((*(info)).buf, ((buf_size) as u64), ((b"wmi_tx_cmp\0".as_ptr()) as *const u8));
}

// source line 181
unsafe extern "C" fn wmi_minidump_attach(mut wmi_handle: *mut wmi_unified) {
    let mut info: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut buf_size: u32 = (((((((*(info)).size) as u64)).wrapping_mul((48u64)))) as u32);
    qdf_minidump_log((*(info)).buf, ((buf_size) as u64), ((b"wmi_tx_cmp\0".as_ptr()) as *const u8));
    qdf_ssr_driver_dump_register_region(((b"wmi_tx_cmp\0".as_ptr()) as *mut u8), (*(info)).buf, ((buf_size) as u64));
    qdf_ssr_driver_dump_register_region(((b"wmi_tx_cmp_idx\0".as_ptr()) as *mut u8), (((*(info)).p_buf_tail_idx) as *mut core::ffi::c_void), (4u64));
    info = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t);
    buf_size = (((((((*(info)).size) as u64)).wrapping_mul((32u64)))) as u32);
    qdf_ssr_driver_dump_register_region(((b"wmi_command_log\0".as_ptr()) as *mut u8), (*(info)).buf, ((buf_size) as u64));
    qdf_ssr_driver_dump_register_region(((b"wmi_command_log_idx\0".as_ptr()) as *mut u8), (((*(info)).p_buf_tail_idx) as *mut core::ffi::c_void), (4u64));
    info = (((&raw mut ((*(wmi_handle)).log_info).wmi_event_log_buf_info)) as *mut wmi_log_buf_t);
    buf_size = (((((((*(info)).size) as u64)).wrapping_mul((32u64)))) as u32);
    qdf_ssr_driver_dump_register_region(((b"wmi_event_log\0".as_ptr()) as *mut u8), (*(info)).buf, ((buf_size) as u64));
    qdf_ssr_driver_dump_register_region(((b"wmi_event_log_idx\0".as_ptr()) as *mut u8), (((*(info)).p_buf_tail_idx) as *mut core::ffi::c_void), (4u64));
    info = (((&raw mut ((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info)) as *mut wmi_log_buf_t);
    buf_size = (((((((*(info)).size) as u64)).wrapping_mul((32u64)))) as u32);
    qdf_ssr_driver_dump_register_region(((b"wmi_rx_event\0".as_ptr()) as *mut u8), (*(info)).buf, ((buf_size) as u64));
    qdf_ssr_driver_dump_register_region(((b"wmi_rx_event_idx\0".as_ptr()) as *mut u8), (((*(info)).p_buf_tail_idx) as *mut core::ffi::c_void), (4u64));
    qdf_ssr_driver_dump_register_region(((b"wmi_debug_log_info\0".as_ptr()) as *mut u8), (((((&raw mut (*(wmi_handle)).log_info)) as *mut wmi_debug_log_info)) as *mut core::ffi::c_void), (288u64));
}

// source line 442
unsafe extern "C" fn wmi_log_init(mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut cmd_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut cmd_tx_cmpl_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut event_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut rx_event_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut mgmt_cmd_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut mgmt_cmd_tx_cmp_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut mgmt_event_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut diag_event_log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info)) as *mut wmi_log_buf_t);
    (*(cmd_log_buf)).length = (0 as u32);
    (*(cmd_log_buf)).buf_tail_idx = (0 as u32);
    (*(cmd_log_buf)).buf = (((((&raw mut (wmi_command_log_buffer))) as *mut wmi_command_debug)) as *mut core::ffi::c_void);
    (*(cmd_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_command_buf_idx))) as *mut u32);
    (*(cmd_log_buf)).size = (((1024 as i32)) as u32);
    (*(cmd_tx_cmpl_log_buf)).length = (0 as u32);
    (*(cmd_tx_cmpl_log_buf)).buf_tail_idx = (0 as u32);
    (*(cmd_tx_cmpl_log_buf)).buf = (((((&raw mut (wmi_command_tx_cmp_log_buffer))) as *mut wmi_command_cmp_debug)) as *mut core::ffi::c_void);
    (*(cmd_tx_cmpl_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_command_tx_cmp_buf_idx))) as *mut u32);
    (*(cmd_tx_cmpl_log_buf)).size = (((1024 as i32)) as u32);
    (*(event_log_buf)).length = (0 as u32);
    (*(event_log_buf)).buf_tail_idx = (0 as u32);
    (*(event_log_buf)).buf = (((((&raw mut (wmi_event_log_buffer))) as *mut wmi_event_debug)) as *mut core::ffi::c_void);
    (*(event_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_event_buf_idx))) as *mut u32);
    (*(event_log_buf)).size = (((1024 as i32)) as u32);
    (*(rx_event_log_buf)).length = (0 as u32);
    (*(rx_event_log_buf)).buf_tail_idx = (0 as u32);
    (*(rx_event_log_buf)).buf = (((((&raw mut (wmi_rx_event_log_buffer))) as *mut wmi_event_debug)) as *mut core::ffi::c_void);
    (*(rx_event_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_rx_event_buf_idx))) as *mut u32);
    (*(rx_event_log_buf)).size = (((1024 as i32)) as u32);
    (*(mgmt_cmd_log_buf)).length = (0 as u32);
    (*(mgmt_cmd_log_buf)).buf_tail_idx = (0 as u32);
    (*(mgmt_cmd_log_buf)).buf = (((((&raw mut (wmi_mgmt_command_log_buffer))) as *mut wmi_command_debug)) as *mut core::ffi::c_void);
    (*(mgmt_cmd_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_mgmt_command_buf_idx))) as *mut u32);
    (*(mgmt_cmd_log_buf)).size = (((256 as i32)) as u32);
    (*(mgmt_cmd_tx_cmp_log_buf)).length = (0 as u32);
    (*(mgmt_cmd_tx_cmp_log_buf)).buf_tail_idx = (0 as u32);
    (*(mgmt_cmd_tx_cmp_log_buf)).buf = (((((&raw mut (wmi_mgmt_command_tx_cmp_log_buffer))) as *mut wmi_command_debug)) as *mut core::ffi::c_void);
    (*(mgmt_cmd_tx_cmp_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_mgmt_command_tx_cmp_buf_idx))) as *mut u32);
    (*(mgmt_cmd_tx_cmp_log_buf)).size = (((256 as i32)) as u32);
    (*(mgmt_event_log_buf)).length = (0 as u32);
    (*(mgmt_event_log_buf)).buf_tail_idx = (0 as u32);
    (*(mgmt_event_log_buf)).buf = (((((&raw mut (wmi_mgmt_rx_event_log_buffer))) as *mut wmi_event_debug)) as *mut core::ffi::c_void);
    (*(mgmt_event_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_mgmt_rx_event_buf_idx))) as *mut u32);
    (*(mgmt_event_log_buf)).size = (((256 as i32)) as u32);
    (*(diag_event_log_buf)).length = (0 as u32);
    (*(diag_event_log_buf)).buf_tail_idx = (0 as u32);
    (*(diag_event_log_buf)).buf = (((((&raw mut (wmi_diag_rx_event_log_buffer))) as *mut wmi_event_debug)) as *mut core::ffi::c_void);
    (*(diag_event_log_buf)).p_buf_tail_idx = (((&raw mut (g_wmi_diag_rx_event_buf_idx))) as *mut u32);
    (*(diag_event_log_buf)).size = (((256 as i32)) as u32);
    qdf_spinlock_create((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_log_init\0".as_ptr()) as *const u8), (520 as i32));
    ((*(wmi_handle)).log_info).wmi_logging_enable = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 701
#[inline(always)]
unsafe extern "C" fn wmi_log_buffer_free(mut wmi_handle: *mut wmi_unified) {
}

// source line 717
unsafe extern "C" fn wmi_print_cmd_log_buffer(mut log_buffer: *mut wmi_log_buf_t, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    static data_len: i32 = (((4 as u64)) as i32);
    let mut str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut idx: u32 = 0 as u32;
    if ((count) > ((*(log_buffer)).size)) {
        count = (*(log_buffer)).size;
    }
    if ((count) > ((*(log_buffer)).length)) {
        count = (*(log_buffer)).length;
    }
    idx = (((((*(log_buffer)).size).wrapping_add((*((*(log_buffer)).p_buf_tail_idx))))).wrapping_sub(count));
    { let __old = idx; let __nv = { let __b: u32 = (*(log_buffer)).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx = __nv; __nv };
    ((print).unwrap_unchecked())(print_priv, ((b"Time (seconds)      Cmd Id              Payload\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (count) != 0 {
        let mut cmd_log: *mut wmi_command_debug = (((((((*(log_buffer)).buf) as *mut wmi_command_debug)).wrapping_offset((idx) as isize))) as *mut wmi_command_debug);
        let mut secs: u64 = 0 as u64;
        let mut usecs: u64 = 0 as u64;
        let mut len: i32 = (0 as i32);
        let mut i: i32 = 0 as i32;
        qdf_log_timestamp_to_secs((*(cmd_log)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (str))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"% 8lld.%06lld    %6u (%s)    \0".as_ptr()) as *const u8), secs, usecs, (*(cmd_log)).command, wmi_id_to_name((*(cmd_log)).command))); len = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (data_len))) { break '__kf_loop_2; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (str))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"0x%08x \0".as_ptr()) as *const u8), (*((((&raw mut (*(cmd_log)).data)) as *mut u32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
            }
        }
        ((print).unwrap_unchecked())(print_priv, (((((&raw mut (str))) as *mut u8)) as *const u8));
        { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv };
        if ((idx) >= ((*(log_buffer)).size)) {
            idx = (0 as u32);
        }
    }
}

// source line 769
unsafe extern "C" fn wmi_dump_last_cmd_rec_info(mut wmi_handle: *mut wmi_unified) {
    let mut idx: u32 = 0 as u32;
    let mut idx_tx_cmp: u32 = 0 as u32;
    let mut cmd_tmp_log: u32 = 0 as u32;
    let mut cmd_tmp_tx_cmp: u32 = 0 as u32;
    let mut secs: u64 = 0 as u64;
    let mut secs_tx_cmp: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    let mut usecs_tx_cmp: u64 = 0 as u64;
    let mut cmd_log: *mut wmi_command_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_command_debug);
    let mut cmd_log_tx_cmp: *mut wmi_command_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_command_debug);
    let mut log_buf: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut log_buf_tx_cmp: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_dump_last_cmd_rec_info\0".as_ptr()) as *const u8));
    (if (((*((*(log_buf)).p_buf_tail_idx))) == ((0 as u32))) { { let __v: u32 = (*(log_buf)).size; idx = __v; __v } } else { { let __v: u32 = (((*((*(log_buf)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32))); idx = __v; __v } });
    { let __old = idx; let __nv = { let __b: u32 = (*(log_buf)).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx = __nv; __nv };
    (if (((*((*(log_buf_tx_cmp)).p_buf_tail_idx))) == ((0 as u32))) { { let __v: u32 = (*(log_buf_tx_cmp)).size; idx_tx_cmp = __v; __v } } else { { let __v: u32 = (((*((*(log_buf_tx_cmp)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32))); idx_tx_cmp = __v; __v } });
    { let __old = idx_tx_cmp; let __nv = { let __b: u32 = (*(log_buf_tx_cmp)).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx_tx_cmp = __nv; __nv };
    cmd_log = (((((((*(log_buf)).buf) as *mut wmi_command_debug)).wrapping_offset((idx) as isize))) as *mut wmi_command_debug);
    cmd_log_tx_cmp = (((((((*(log_buf_tx_cmp)).buf) as *mut wmi_command_debug)).wrapping_offset((idx_tx_cmp) as isize))) as *mut wmi_command_debug);
    cmd_tmp_log = (*(cmd_log)).command;
    cmd_tmp_tx_cmp = (*(cmd_log_tx_cmp)).command;
    qdf_log_timestamp_to_secs((*(cmd_log)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
    qdf_log_timestamp_to_secs((*(cmd_log_tx_cmp)).time, (((&raw mut (secs_tx_cmp))) as *mut u64), (((&raw mut (usecs_tx_cmp))) as *mut u64));
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"Last wmi command Time (s) = % 8lld.%06lld \0".as_ptr()) as *const u8), secs, usecs);
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"Last wmi Cmd_Id = (0x%06x) \0".as_ptr()) as *const u8), cmd_tmp_log);
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"Last wmi command tx completion Time (s) = % 8lld.%06lld\0".as_ptr()) as *const u8), secs_tx_cmp, usecs_tx_cmp);
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"Last wmi command tx completion Cmd_Id = (0x%06x) \0".as_ptr()) as *const u8), cmd_tmp_tx_cmp);
}

// source line 819
unsafe extern "C" fn wmi_print_cmd_cmp_log_buffer(mut log_buffer: *mut wmi_log_buf_t, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    static data_len: i32 = (((4 as u64)) as i32);
    let mut str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut idx: u32 = 0 as u32;
    if ((count) > ((*(log_buffer)).size)) {
        count = (*(log_buffer)).size;
    }
    if ((count) > ((*(log_buffer)).length)) {
        count = (*(log_buffer)).length;
    }
    idx = (((((*(log_buffer)).size).wrapping_add((*((*(log_buffer)).p_buf_tail_idx))))).wrapping_sub(count));
    { let __old = idx; let __nv = { let __b: u32 = (*(log_buffer)).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx = __nv; __nv };
    ((print).unwrap_unchecked())(print_priv, ((b"Time (seconds)      Cmd Id              Payload\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (count) != 0 {
        let mut cmd_log: *mut wmi_command_cmp_debug = (((((((*(log_buffer)).buf) as *mut wmi_command_cmp_debug)).wrapping_offset((idx) as isize))) as *mut wmi_command_cmp_debug);
        let mut secs: u64 = 0 as u64;
        let mut usecs: u64 = 0 as u64;
        let mut len: i32 = (0 as i32);
        let mut i: i32 = 0 as i32;
        qdf_log_timestamp_to_secs((*(cmd_log)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (str))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"% 8lld.%06lld    %6u (%s)    \0".as_ptr()) as *const u8), secs, usecs, (*(cmd_log)).command, wmi_id_to_name((*(cmd_log)).command))); len = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (data_len))) { break '__kf_loop_2; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (str))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"0x%08x \0".as_ptr()) as *const u8), (*((((&raw mut (*(cmd_log)).data)) as *mut u32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
            }
        }
        ((print).unwrap_unchecked())(print_priv, (((((&raw mut (str))) as *mut u8)) as *const u8));
        { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv };
        if ((idx) >= ((*(log_buffer)).size)) {
            idx = (0 as u32);
        }
    }
}

// source line 874
unsafe extern "C" fn wmi_print_event_log_buffer(mut log_buffer: *mut wmi_log_buf_t, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    static data_len: i32 = (((4 as u64)) as i32);
    let mut str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut idx: u32 = 0 as u32;
    if ((count) > ((*(log_buffer)).size)) {
        count = (*(log_buffer)).size;
    }
    if ((count) > ((*(log_buffer)).length)) {
        count = (*(log_buffer)).length;
    }
    idx = (((((*(log_buffer)).size).wrapping_add((*((*(log_buffer)).p_buf_tail_idx))))).wrapping_sub(count));
    { let __old = idx; let __nv = { let __b: u32 = (*(log_buffer)).size; if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx = __nv; __nv };
    ((print).unwrap_unchecked())(print_priv, ((b"Time (seconds)      Event Id             Payload\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (count) != 0 {
        let mut event_log: *mut wmi_event_debug = (((((((*(log_buffer)).buf) as *mut wmi_event_debug)).wrapping_offset((idx) as isize))) as *mut wmi_event_debug);
        let mut secs: u64 = 0 as u64;
        let mut usecs: u64 = 0 as u64;
        let mut len: i32 = (0 as i32);
        let mut i: i32 = 0 as i32;
        qdf_log_timestamp_to_secs((*(event_log)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (str))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"% 8lld.%06lld    %6u (0x%06x)    \0".as_ptr()) as *const u8), secs, usecs, (*(event_log)).event, (*(event_log)).event)); len = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (data_len))) { break '__kf_loop_2; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (str))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"0x%08x \0".as_ptr()) as *const u8), (*((((&raw mut (*(event_log)).data)) as *mut u32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
            }
        }
        ((print).unwrap_unchecked())(print_priv, (((((&raw mut (str))) as *mut u8)) as *const u8));
        { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv };
        if ((idx) >= ((*(log_buffer)).size)) {
            idx = (0 as u32);
        }
    }
}

// source line 919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_cmd_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_cmd_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_cmd_tx_cmp_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_cmd_cmp_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_mgmt_cmd_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_cmd_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_mgmt_command_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_mgmt_cmd_tx_cmp_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_cmd_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_event_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_event_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_event_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_rx_event_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_event_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_rx_event_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_print_mgmt_event_log(mut wmi: *mut wmi_unified, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    wmi_print_event_log_buffer((((&raw mut ((*(wmi)).log_info).wmi_mgmt_event_log_buf_info)) as *mut wmi_log_buf_t), count, print, print_priv);
}

// source line 79
unsafe extern "C" fn debug_wmi_command_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_command_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_command_debug = (((((((*(wmi_log)).buf) as *mut wmi_command_debug)).wrapping_offset((pos) as isize))) as *mut wmi_command_debug);
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).command)); outlen = __nv; __nv };
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 83
unsafe extern "C" fn debug_wmi_command_tx_cmp_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_command_tx_cmp_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_command_cmp_debug = (((((((*(wmi_log)).buf) as *mut wmi_command_cmp_debug)).wrapping_offset((pos) as isize))) as *mut wmi_command_cmp_debug);
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).command)); outlen = __nv; __nv };
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 87
unsafe extern "C" fn debug_wmi_event_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_event_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_event_debug = (((((((*(wmi_log)).buf) as *mut wmi_event_debug)).wrapping_offset((pos) as isize))) as *mut wmi_event_debug);
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"Event ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).event)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"Event TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 91
unsafe extern "C" fn debug_wmi_rx_event_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_rx_event_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_event_debug = (((((((*(wmi_log)).buf) as *mut wmi_event_debug)).wrapping_offset((pos) as isize))) as *mut wmi_event_debug);
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"Event ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).event)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"Event TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 95
unsafe extern "C" fn debug_wmi_mgmt_command_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_mgmt_command_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_command_debug = (((((((*(wmi_log)).buf) as *mut wmi_command_debug)).wrapping_offset((pos) as isize))) as *mut wmi_command_debug);
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).command)); outlen = __nv; __nv };
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 99
unsafe extern "C" fn debug_wmi_mgmt_command_tx_cmp_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_mgmt_command_tx_cmp_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_command_debug = (((((((*(wmi_log)).buf) as *mut wmi_command_debug)).wrapping_offset((pos) as isize))) as *mut wmi_command_debug);
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).command)); outlen = __nv; __nv };
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 103
unsafe extern "C" fn debug_wmi_mgmt_event_log_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut pos: i32 = 0 as i32;
    let mut nread: i32 = 0 as i32;
    let mut outlen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut secs: u64 = 0 as u64;
    let mut usecs: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_mgmt_event_log_show\0".as_ptr()) as *const u8));
    if (!(((*(wmi_log)).length) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        return wmi_bp_seq_printf(m, ((b"no elements to read from ring buffer!\n\0".as_ptr()) as *const u8));
    }
    if (((*(wmi_log)).length) <= (wmi_display_size)) {
        nread = (((*(wmi_log)).length) as i32);
    } else {
        nread = ((wmi_display_size) as i32);
    }
    if (((*((*(wmi_log)).p_buf_tail_idx))) == ((0 as u32))) {
        pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        pos = (((((*((*(wmi_log)).p_buf_tail_idx))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    outlen = wmi_bp_seq_printf(m, ((b"Length = %d\n\0".as_ptr()) as *const u8), (*(wmi_log)).length);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while ({ let __old = nread; let __nv = (__old).wrapping_sub(1); nread = __nv; __old }) != 0 {
        let mut wmi_record: *mut wmi_event_debug = (((((((*(wmi_log)).buf) as *mut wmi_event_debug)).wrapping_offset((pos) as isize))) as *mut wmi_event_debug);
        qdf_log_timestamp_to_secs((*(wmi_record)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"Event ID = %x\n\0".as_ptr()) as *const u8), (*(wmi_record)).event)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"Event TIME = [%llu.%06llu]\n\0".as_ptr()) as *const u8), secs, usecs)); outlen = __nv; __nv };
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"CMD = \0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ({ let __a: u64 = ((wmi_record_max_length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(wmi_record)).data)) as *mut u32)).wrapping_offset((i) as isize)))); outlen = __nv; __nv };
            }
        }
        { let __old = outlen; let __nv = __old.wrapping_add(wmi_bp_seq_printf(m, ((b"\n\0".as_ptr()) as *const u8))); outlen = __nv; __nv };
        if ((pos) == ((0 as i32))) {
            pos = ((((wmi_display_size).wrapping_sub((((1 as i32)) as u32)))) as i32);
        } else {
            { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old };
        }
    }
    return outlen;
}

// source line 1132
unsafe extern "C" fn debug_wmi_enable_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (((*(m)).private) as *mut wmi_unified);
    return wmi_bp_seq_printf(m, ((b"%d\n\0".as_ptr()) as *const u8), ((((*(wmi_handle)).log_info).wmi_logging_enable) as i32));
}

// source line 1149
unsafe extern "C" fn debug_wmi_log_size_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    wmi_bp_seq_printf(m, ((b"WMI command/cmpl log max size:%d/%d\n\0".as_ptr()) as *const u8), wmi_cmd_log_max_entry, wmi_cmd_cmpl_log_max_entry);
    wmi_bp_seq_printf(m, ((b"WMI management Tx/cmpl log max size:%d/%d\n\0".as_ptr()) as *const u8), wmi_mgmt_tx_log_max_entry, wmi_mgmt_tx_cmpl_log_max_entry);
    wmi_bp_seq_printf(m, ((b"WMI event log max size:%d\n\0".as_ptr()) as *const u8), wmi_event_log_max_entry);
    wmi_bp_seq_printf(m, ((b"WMI management Rx log max size:%d\n\0".as_ptr()) as *const u8), wmi_mgmt_rx_log_max_entry);
    return wmi_bp_seq_printf(m, ((b"WMI diag log max size:%d\n\0".as_ptr()) as *const u8), wmi_diag_log_max_entry);
}

// source line 107
unsafe extern "C" fn debug_wmi_command_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_command_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_command_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_cmd_log_max_entry) as u64)).wrapping_mul((32u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 111
unsafe extern "C" fn debug_wmi_command_tx_cmp_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_command_tx_cmp_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_command_tx_cmp_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_cmd_cmpl_log_max_entry) as u64)).wrapping_mul((48u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 115
unsafe extern "C" fn debug_wmi_event_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_event_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_event_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_event_log_max_entry) as u64)).wrapping_mul((32u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 119
unsafe extern "C" fn debug_wmi_rx_event_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_rx_event_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_rx_event_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_event_log_max_entry) as u64)).wrapping_mul((32u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 123
unsafe extern "C" fn debug_wmi_mgmt_command_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_mgmt_command_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_mgmt_command_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_mgmt_tx_log_max_entry) as u64)).wrapping_mul((32u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 127
unsafe extern "C" fn debug_wmi_mgmt_command_tx_cmp_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_mgmt_command_tx_cmp_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_mgmt_command_tx_cmp_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_mgmt_tx_cmpl_log_max_entry) as u64)).wrapping_mul((32u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 131
unsafe extern "C" fn debug_wmi_mgmt_event_log_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut wmi_log: *mut wmi_log_buf_t = (((&raw mut ((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info)) as *mut wmi_log_buf_t);
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((k) != ((0 as i32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong input, echo 0 to clear the wmi buffer\0".as_ptr()) as *const u8), ((b"debug_wmi_mgmt_event_log_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"debug_wmi_mgmt_event_log_write\0".as_ptr()) as *const u8));
    qdf_mem_zero((*(wmi_log)).buf, ((((((wmi_mgmt_rx_log_max_entry) as u64)).wrapping_mul((32u64)))) as u32));
    (*(wmi_log)).length = (0 as u32);
    (*((*(wmi_log)).p_buf_tail_idx)) = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    return ((count) as i64);
}

// source line 1237
unsafe extern "C" fn debug_wmi_enable_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut wmi_handle: *mut wmi_unified = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut wmi_unified);
    let mut k: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut locbuf: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((!(!(buf).is_null()))) || (((count) > ((((50 as i32)) as u64))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (locbuf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = sscanf((((((&raw mut (locbuf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (k))) as *mut i32));
    if ((((ret) != ((1 as i32)))) || (((((k) != ((0 as i32)))) && (((k) != ((1 as i32))))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ((*(wmi_handle)).log_info).wmi_logging_enable = (k) != 0;
    return ((count) as i64);
}

// source line 1269
unsafe extern "C" fn debug_wmi_log_size_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    return ((((22 as i32)).wrapping_neg()) as i64);
}

// source line 135
unsafe extern "C" fn debug_wmi_command_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_command_log_show), (*(inode)).i_private);
}

// source line 145
unsafe extern "C" fn debug_wmi_command_tx_cmp_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_command_tx_cmp_log_show), (*(inode)).i_private);
}

// source line 155
unsafe extern "C" fn debug_wmi_event_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_event_log_show), (*(inode)).i_private);
}

// source line 165
unsafe extern "C" fn debug_wmi_rx_event_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_rx_event_log_show), (*(inode)).i_private);
}

// source line 11
unsafe extern "C" fn debug_wmi_mgmt_command_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_mgmt_command_log_show), (*(inode)).i_private);
}

// source line 21
unsafe extern "C" fn debug_wmi_mgmt_command_tx_cmp_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_mgmt_command_tx_cmp_log_show), (*(inode)).i_private);
}

// source line 31
unsafe extern "C" fn debug_wmi_mgmt_event_log_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_mgmt_event_log_show), (*(inode)).i_private);
}

// source line 41
unsafe extern "C" fn debug_wmi_enable_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_enable_show), (*(inode)).i_private);
}

// source line 51
unsafe extern "C" fn debug_wmi_log_size_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(debug_wmi_log_size_show), (*(inode)).i_private);
}

// source line 1352
unsafe extern "C" fn wmi_debugfs_create(mut wmi_handle: *mut wmi_unified, mut par_entry: *mut dentry) {
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        if (!(!(par_entry).is_null())) {
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(wmi_handle)).debugfs_de)) as *mut *mut dentry)).wrapping_offset((i) as isize)) = qdf_debugfs_create_entry(((*((((&raw mut (wmi_debugfs_infos))) as *mut wmi_debugfs_info)).wrapping_offset((i) as isize))).name, (((420 as i32)) as u16), par_entry, ((wmi_handle) as *mut core::ffi::c_void), ((*((((&raw mut (wmi_debugfs_infos))) as *mut wmi_debugfs_info)).wrapping_offset((i) as isize))).ops);
                if (!(!((*((((&raw mut (*(wmi_handle)).debugfs_de)) as *mut *mut dentry)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: debug Entry creation failed!\0".as_ptr()) as *const u8), ((b"wmi_debugfs_create\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
            }
        }
        return;
    } // label: out
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: debug Entry creation failed!\0".as_ptr()) as *const u8), ((b"wmi_debugfs_create\0".as_ptr()) as *const u8));
    wmi_log_buffer_free(wmi_handle);
    return;
}

// source line 1388
unsafe extern "C" fn wmi_debugfs_remove(mut wmi_handle: *mut wmi_unified) {
    let mut i: i32 = 0 as i32;
    let mut dentry: *mut dentry = ((*(wmi_handle)).log_info).wmi_log_debugfs_dir;
    if !(dentry).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
                if !((*((((&raw mut (*(wmi_handle)).debugfs_de)) as *mut *mut dentry)).wrapping_offset((i) as isize))).is_null() {
                    (*((((&raw mut (*(wmi_handle)).debugfs_de)) as *mut *mut dentry)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                }
            }
        }
    }
    if !(dentry).is_null() {
        qdf_debugfs_remove_dir_recursive(dentry);
    }
}

// source line 1412
unsafe extern "C" fn wmi_debugfs_init(mut wmi_handle: *mut wmi_unified, mut pdev_idx: u32) -> u32 {
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    snprintf((((&raw mut (buf))) as *mut u8), (32u64), ((b"WMI_SOC%u_PDEV%u\0".as_ptr()) as *const u8), (*((*(wmi_handle)).soc)).soc_idx, pdev_idx);
    ((*(wmi_handle)).log_info).wmi_log_debugfs_dir = qdf_debugfs_create_dir((((((&raw mut (buf))) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!(((*(wmi_handle)).log_info).wmi_log_debugfs_dir).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error while creating debugfs dir for %s\0".as_ptr()) as *const u8), ((b"wmi_debugfs_init\0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        return (((16 as i32)) as u32);
    }
    wmi_debugfs_create(wmi_handle, ((*(wmi_handle)).log_info).wmi_log_debugfs_dir);
    return (0 as u32);
}

// source line 1432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_mgmt_cmd_record(mut wmi_handle: *mut wmi_unified, mut cmd: u32, mut header: *mut core::ffi::c_void, mut vdev_id: u32, mut chanfreq: u32) {
    let mut data: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = wmi_command_header::__bf_get_type(((((header) as *mut wmi_command_header)) as *const wmi_command_header));
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = wmi_command_header::__bf_get_sub_type(((((header) as *mut wmi_command_header)) as *const wmi_command_header));
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = vdev_id;
    (*((((&raw mut (data))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = chanfreq;
    qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_mgmt_cmd_record\0".as_ptr()) as *const u8));
    {
        if ((wmi_mgmt_tx_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).p_buf_tail_idx)))) {
            (*((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).p_buf_tail_idx)) = (0 as u32);
        }
        ((*((((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).p_buf_tail_idx))) as isize))).command = cmd;
        qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), (((((((&raw mut (data))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), wmi_record_max_length);
        ((*((((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
        { let __lp = ((((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_mgmt_command_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    wmi_specific_cmd_record(wmi_handle, cmd, (((((&raw mut (data))) as *mut u32)) as *mut u8));
    qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
}

// source line 1727
#[inline(always)]
unsafe extern "C" fn wmi_ext_dbg_msg_cmd_record(mut wmi_handle: *mut wmi_unified, mut buf: *mut u8, mut len: u32) -> u32 {
    return (0 as u32);
}

// source line 1734
#[inline(always)]
unsafe extern "C" fn wmi_ext_dbg_msg_event_record(mut wmi_handle: *mut wmi_unified, mut buf: *mut u8, mut len: u32) -> u32 {
    return (0 as u32);
}

// source line 1741
#[inline(always)]
unsafe extern "C" fn wmi_ext_dbgfs_init(mut wmi_handle: *mut wmi_unified, mut pdev_idx: u32) -> u32 {
    return (0 as u32);
}

// source line 1747
#[inline(always)]
unsafe extern "C" fn wmi_ext_dbgfs_deinit(mut wmi_handle: *mut wmi_unified) -> u32 {
    return (0 as u32);
}

// source line 1804
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_buf_alloc_fl(mut wmi_handle: *mut wmi_unified, mut len: u32, mut func: *const u8, mut line: u32) -> *mut sk_buff {
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (({ let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) }) > ((((*(wmi_handle)).max_msg_len) as u32))) {
        {
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    wmi_buf = wbuff_buff_get((*(wmi_handle)).wbuff_handle, (((16 as i32)) as u8), len, ((b"wmi_buf_alloc_fl\0".as_ptr()) as *const u8), (((1816 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        wmi_buf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (({ let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((((len).wrapping_add((((64 as i32)) as u32)))).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) }) as u64), (64 as i32), (4 as i32), (0 as i32), func, line);
    }
    if (!(!(wmi_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%d, failed to alloc len:%d\0".as_ptr()) as *const u8), func, line, len);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    qdf_mem_zero(((qdf_nbuf_data(wmi_buf)) as *mut core::ffi::c_void), len);
    qdf_nbuf_set_pktlen(wmi_buf, len);
    return wmi_buf;
}

// source line 1839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_buf_free(mut net_buf: *mut sk_buff) {
    net_buf = wbuff_buff_put(net_buf);
    if !(net_buf).is_null() {
        qdf_nbuf_free(net_buf);
    }
}

// source line 1848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_max_msg_len(mut wmi_handle: *mut wmi_unified) -> u16 {
    return (((((((*(wmi_handle)).max_msg_len) as i32)).wrapping_sub((64 as i32)))) as u16);
}

// source line 1861
#[inline(always)]
unsafe extern "C" fn wmi_log_cmd_id(mut cmd_id: u32, mut tag: u32) {
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Send cmd %s(0x%x) tag:%d\0".as_ptr()) as *const u8), wmi_id_to_name(cmd_id), cmd_id, tag);
}

// source line 1874
unsafe extern "C" fn wmi_is_pm_resume_cmd(mut cmd_id: u32) -> bool {
    match ((cmd_id) as i128) {
        77829 | 69634 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 1911
unsafe extern "C" fn wmi_is_legacy_d0wow_disable_cmd(mut buf: *mut sk_buff, mut cmd_id: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1996
#[inline(always)]
unsafe extern "C" fn wmi_interface_sequence_reset(mut wmi_handle: *mut wmi_unified) {
}

// source line 2000
#[inline(always)]
unsafe extern "C" fn wmi_interface_sequence_init(mut wmi_handle: *mut wmi_unified) {
}

// source line 2004
#[inline(always)]
unsafe extern "C" fn wmi_interface_sequence_deinit(mut wmi_handle: *mut wmi_unified) {
}

// source line 2008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_interface_sequence_stop(mut wmi_handle: *mut wmi_unified) {
}

// source line 2012
#[inline(always)]
unsafe extern "C" fn wmi_htc_send_pkt(mut wmi_handle: *mut wmi_unified, mut pkt: *mut _HTC_PACKET, mut func: *const u8, mut line: u32) -> u32 {
    let mut status: u32 = htc_send_pkt((*(wmi_handle)).htc_handle, pkt);
    if (((0 as u32)) != (status)) {
        qdf_atomic_dec((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%d, htc_send_pkt failed, status:%d\0".as_ptr()) as *const u8), func, line, status);
        __qdf_mem_free(((pkt) as *mut core::ffi::c_void));
        return status;
    }
    return status;
}

// source line 2030
#[inline(always)]
unsafe extern "C" fn wmi_interface_sequence_check(mut wmi_handle: *mut wmi_unified, mut buf: *mut sk_buff) {
}

// source line 2036
#[inline(always)]
unsafe extern "C" fn wmi_unified_debug_dump(mut wmi_handle: *mut wmi_unified) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"Endpoint ID = %d, Tx Queue Depth = %d, soc_id = %u, target type = %s\0".as_ptr()) as *const u8), (*(wmi_handle)).wmi_endpoint_id, htc_get_tx_queue_depth((*(wmi_handle)).htc_handle, (*(wmi_handle)).wmi_endpoint_id), (*((*(wmi_handle)).soc)).soc_idx, (if (((*(wmi_handle)).target_type) == ((0 as u32))) { ((b"WMI_TLV_TARGET\0".as_ptr()) as *mut u8) } else { ((b"WMI_NON_TLV_TARGET\0".as_ptr()) as *mut u8) }));
}

// source line 2057
unsafe extern "C" fn wmi_set_system_pm_pkt_tag(mut htc_tag: *mut u16, mut buf: *mut sk_buff, mut cmd_id: u32) {
    match ((cmd_id) as i128) {
        77828 | 69633 => '__kf_sw_1: {
            (*(htc_tag)) = (((15 as i32)) as u16);
            break '__kf_sw_1;
        },
        77829 | 69634 => '__kf_sw_1: {
            (*(htc_tag)) = (((16 as i32)) as u16);
            break '__kf_sw_1;
        },
        77834 => '__kf_sw_1: {
            if wmi_is_legacy_d0wow_disable_cmd(buf, cmd_id) {
                (*(htc_tag)) = (((16 as i32)) as u16);
            } else {
                (*(htc_tag)) = (((15 as i32)) as u16);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2115
#[inline(always)]
unsafe extern "C" fn wmi_unified_is_max_pending_commands_reached(mut wmi_handle: *mut wmi_unified) -> bool {
    return ((qdf_atomic_read((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t))) >= ((((*(wmi_handle)).wmi_max_cmds) as i32)));
}

// source line 2122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_cmd_send_fl(mut wmi_handle: *mut wmi_unified, mut buf: *mut sk_buff, mut len: u32, mut cmd_id: u32, mut func: *const u8, mut line: u32) -> u32 {
    let mut pkt: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut htc_tag: u16 = (0 as u16);
    let mut rtpm_inprogress: bool = wmi_get_runtime_pm_inprogress(wmi_handle);
    if rtpm_inprogress {
        htc_tag = (((*((*(wmi_handle)).ops)).wmi_set_htc_tx_tag).unwrap_unchecked())(wmi_handle, buf, cmd_id);
    } else {
        if (((((qdf_atomic_read((((&raw mut (*(wmi_handle)).is_target_suspended)) as *mut atomic_t))) != 0) && ((!(wmi_is_pm_resume_cmd(cmd_id)))))) && ((!(wmi_is_legacy_d0wow_disable_cmd(buf, cmd_id))))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"Target is suspended (via %s:%u)\0".as_ptr()) as *const u8), func, line);
            return (((8 as i32)) as u32);
        }
    }
    if (*(wmi_handle)).wmi_stopinprogress {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%d, WMI stop in progress, wmi_handle:%pK\0".as_ptr()) as *const u8), func, line, wmi_handle);
        return (((4 as i32)) as u32);
    }
    if wmi_has_wow_enable_ack_failed(wmi_handle) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"wow enable ack already failed(via %s:%u)\0".as_ptr()) as *const u8), func, line);
        return (((4 as i32)) as u32);
    }
    if (((*(wmi_handle)).target_type) == ((0 as u32))) {
        let mut buf_ptr: *mut core::ffi::c_void = ((qdf_nbuf_data(buf)) as *mut core::ffi::c_void);
        if (((((*((*(wmi_handle)).ops)).wmi_check_command_params).unwrap_unchecked())((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), buf_ptr, len, cmd_id)) != ((0 as i32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%d, Invalid WMI Param Buffer for Cmd:%d\0".as_ptr()) as *const u8), func, line, cmd_id);
            return (((4 as i32)) as u32);
        }
    }
    if ((qdf_nbuf_push_head(buf, (4u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%d, Failed to send cmd %x, no memory\0".as_ptr()) as *const u8), func, line, cmd_id);
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((qdf_nbuf_data(buf)) as *mut core::ffi::c_void), (((4u64)) as u32));
    (*((((qdf_nbuf_data(buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) = (((((*((((qdf_nbuf_data(buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((!((16777215 as i32)))) as u32)))) | (((cmd_id) & ((((16777215 as i32)) as u32)))));
    qdf_atomic_inc((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
    if wmi_unified_is_max_pending_commands_reached(wmi_handle) {
        wmi_dump_last_cmd_rec_info(wmi_handle);
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"hostcredits = %d\0".as_ptr()) as *const u8), wmi_get_host_credits(wmi_handle));
        htc_dump_counter_info((*(wmi_handle)).htc_handle);
        qdf_atomic_dec((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%d, MAX %d WMI Pending cmds reached\0".as_ptr()) as *const u8), func, line, (((*(wmi_handle)).wmi_max_cmds) as i32));
        wmi_unified_debug_dump(wmi_handle);
        htc_ce_tasklet_debug_dump((*(wmi_handle)).htc_handle);
        __qdf_trigger_self_recovery((((*((*(wmi_handle)).soc)).wmi_psoc) as *mut core::ffi::c_void), (((10 as i32)) as u32), ((b"wmi_unified_cmd_send_fl\0".as_ptr()) as *const u8), (((2189 as i32)) as u32));
        return (((8 as i32)) as u32);
    }
    pkt = ((__qdf_mem_malloc((112u64), func, line)) as *mut _HTC_PACKET);
    if (!(!(pkt).is_null())) {
        qdf_atomic_dec((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
        return (((2 as i32)) as u32);
    }
    if (!(rtpm_inprogress)) {
        wmi_set_system_pm_pkt_tag((((&raw mut (htc_tag))) as *mut u16), buf, cmd_id);
    }
    {
        (*(pkt)).pPktContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(pkt)).pBuffer = qdf_nbuf_data(buf);
        (*(pkt)).ActualLength = ((((((len) as u64)).wrapping_add((4u64)))) as u32);
        (*(pkt)).Endpoint = (*(wmi_handle)).wmi_endpoint_id;
        (((*(pkt)).PktInfo).AsTx).Tag = htc_tag;
        (((*(pkt)).PktInfo).AsTx).Flags = (0 as u32);
        (((*(pkt)).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*(pkt)).pNetBufContext = ((buf) as *mut core::ffi::c_void);
    }
    wmi_log_cmd_id(cmd_id, ((htc_tag) as u32));
    wmi_ext_dbg_msg_cmd_record(wmi_handle, qdf_nbuf_data(buf), ((qdf_nbuf_len(buf)) as u32));
    if ((*(wmi_handle)).log_info).wmi_logging_enable {
        qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_unified_cmd_send_fl\0".as_ptr()) as *const u8));
        if (((((((*((*(wmi_handle)).ops)).is_management_record).unwrap_unchecked())(cmd_id)) as i32)) == ((0 as i32))) {
            let mut tmpbuf: *mut u8 = (qdf_nbuf_data(buf)).wrapping_offset(((*((*(wmi_handle)).soc)).buf_offset_command) as isize);
            {
                if ((wmi_cmd_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_command_log_buf_info).p_buf_tail_idx)))) {
                    (*((((*(wmi_handle)).log_info).wmi_command_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                }
                ((*((((((*(wmi_handle)).log_info).wmi_command_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_log_buf_info).p_buf_tail_idx))) as isize))).command = cmd_id;
                qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_command_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), ((tmpbuf) as *const core::ffi::c_void), wmi_record_max_length);
                ((*((((((*(wmi_handle)).log_info).wmi_command_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                { let __lp = ((((*(wmi_handle)).log_info).wmi_command_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_command_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            wmi_specific_cmd_record(wmi_handle, cmd_id, tmpbuf);
        }
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    }
    return wmi_htc_send_pkt(wmi_handle, pkt, func, line);
}

// source line 2242
unsafe extern "C" fn wmi_unified_get_event_handler_ix(mut wmi_handle: *mut wmi_unified, mut event_id: u32) -> i32 {
    let mut idx: u32 = (0 as u32);
    let mut invalid_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut soc: *mut wmi_soc = (*(wmi_handle)).soc;
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv }; }
            if !(((((idx) < ((*(soc)).max_event_idx))) && (((idx) < ((((256 as i32)) as u32)))))) { break '__kf_loop_1; }
            if (((((*((*(wmi_handle)).event_id).wrapping_offset((idx) as isize))) == (event_id))) && (((*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize))).is_some())) {
                return ((idx) as i32);
            }
        }
    }
    return invalid_idx;
}

// source line 2272
unsafe extern "C" fn wmi_register_event_handler_with_ctx(mut wmi_handle: *mut wmi_unified, mut event_id: u32, mut handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, mut rx_ctx: u32, mut rx_buf_type: u32) -> u32 {
    let mut idx: u32 = (0 as u32);
    let mut evt_id: u32 = 0 as u32;
    let mut soc: *mut wmi_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_soc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is NULL\0".as_ptr()) as *const u8), ((b"wmi_register_event_handler_with_ctx\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = (*(wmi_handle)).soc;
    if ((event_id) >= ((((281 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Event id %d is unavailable\0".as_ptr()) as *const u8), ((b"wmi_register_event_handler_with_ctx\0".as_ptr()) as *const u8), event_id);
        return (((16 as i32)) as u32);
    }
    if (((*((*(wmi_handle)).wmi_events).wrapping_offset((event_id) as isize))) == ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Event id %d is not supported\0".as_ptr()) as *const u8), ((b"wmi_register_event_handler_with_ctx\0".as_ptr()) as *const u8), event_id);
        return (((11 as i32)) as u32);
    }
    evt_id = (*((*(wmi_handle)).wmi_events).wrapping_offset((event_id) as isize));
    if ((wmi_unified_get_event_handler_ix(wmi_handle, evt_id)) != (((1 as i32)).wrapping_neg())) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: event handler already registered 0x%x\0".as_ptr()) as *const u8), ((b"wmi_register_event_handler_with_ctx\0".as_ptr()) as *const u8), evt_id);
        return (((16 as i32)) as u32);
    }
    if (((*(soc)).max_event_idx) == ((((256 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no more event handlers 0x%x\0".as_ptr()) as *const u8), ((b"wmi_register_event_handler_with_ctx\0".as_ptr()) as *const u8), evt_id);
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((49 as i32)) as u32), (((8 as i32)) as u32), ((b"Registered event handler for event 0x%8x\0".as_ptr()) as *const u8), evt_id);
    idx = (*(soc)).max_event_idx;
    (*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize)) = handler_func;
    (*((*(wmi_handle)).event_id).wrapping_offset((idx) as isize)) = evt_id;
    qdf_spin_lock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock), ((b"wmi_register_event_handler_with_ctx\0".as_ptr()) as *const u8));
    ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).exec_ctx = rx_ctx;
    ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).buff_type = rx_buf_type;
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock));
    { let __lp = ((&raw mut (*(soc)).max_event_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 2329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_register_event(mut wmi_handle: *mut wmi_unified, mut event_id: u32, mut handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>) -> u32 {
    return wmi_register_event_handler_with_ctx(wmi_handle, event_id, handler_func, (((1 as i32)) as u32), (0 as u32));
}

// source line 2340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_register_event_handler(mut wmi_handle: *mut wmi_unified, mut event_id: u32, mut handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, mut rx_ctx: u8) -> u32 {
    return wmi_register_event_handler_with_ctx(wmi_handle, event_id, handler_func, ((rx_ctx) as u32), (0 as u32));
}

// source line 2353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_register_raw_event_handler(mut wmi_handle: *mut wmi_unified, mut event_id: u32, mut handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, mut rx_ctx: u32) -> u32 {
    return wmi_register_event_handler_with_ctx(wmi_handle, event_id, handler_func, rx_ctx, (((1 as i32)) as u32));
}

// source line 2365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_unregister_event(mut wmi_handle: *mut wmi_unified, mut event_id: u32) -> u32 {
    let mut idx: u32 = (0 as u32);
    let mut evt_id: u32 = 0 as u32;
    let mut soc: *mut wmi_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_soc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is NULL\0".as_ptr()) as *const u8), ((b"wmi_unified_unregister_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = (*(wmi_handle)).soc;
    if ((((event_id) >= ((((281 as i32)) as u32)))) || ((((*((*(wmi_handle)).wmi_events).wrapping_offset((event_id) as isize))) == ((0 as u32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Event id %d is unavailable\0".as_ptr()) as *const u8), ((b"wmi_unified_unregister_event\0".as_ptr()) as *const u8), event_id);
        return (((16 as i32)) as u32);
    }
    evt_id = (*((*(wmi_handle)).wmi_events).wrapping_offset((event_id) as isize));
    idx = ((wmi_unified_get_event_handler_ix(wmi_handle, evt_id)) as u32);
    if ((idx) == (((((1 as i32)).wrapping_neg()) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: event handler is not registered: evt id 0x%x\0".as_ptr()) as *const u8), ((b"wmi_unified_unregister_event\0".as_ptr()) as *const u8), evt_id);
        return (((16 as i32)) as u32);
    }
    (*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize)) = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    (*((*(wmi_handle)).event_id).wrapping_offset((idx) as isize)) = (0 as u32);
    { let __lp = ((&raw mut (*(soc)).max_event_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
    (*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize)) = (*((*(wmi_handle)).event_handler).wrapping_offset(((*(soc)).max_event_idx) as isize));
    (*((*(wmi_handle)).event_id).wrapping_offset((idx) as isize)) = (*((*(wmi_handle)).event_id).wrapping_offset(((*(soc)).max_event_idx) as isize));
    qdf_spin_lock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock), ((b"wmi_unified_unregister_event\0".as_ptr()) as *const u8));
    ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).exec_ctx = ((*((*(wmi_handle)).ctx).wrapping_offset(((*(soc)).max_event_idx) as isize))).exec_ctx;
    ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).buff_type = ((*((*(wmi_handle)).ctx).wrapping_offset(((*(soc)).max_event_idx) as isize))).buff_type;
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 2413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_unregister_event_handler(mut wmi_handle: *mut wmi_unified, mut event_id: u32) -> u32 {
    let mut idx: u32 = (0 as u32);
    let mut evt_id: u32 = 0 as u32;
    let mut soc: *mut wmi_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_soc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is NULL\0".as_ptr()) as *const u8), ((b"wmi_unified_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = (*(wmi_handle)).soc;
    if ((event_id) >= ((((281 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event id %d is unavailable\0".as_ptr()) as *const u8), ((b"wmi_unified_unregister_event_handler\0".as_ptr()) as *const u8), event_id);
        return (((16 as i32)) as u32);
    }
    if (((*((*(wmi_handle)).wmi_events).wrapping_offset((event_id) as isize))) == ((0 as u32))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Event id %d is not supported\0".as_ptr()) as *const u8), event_id);
        return (((11 as i32)) as u32);
    }
    evt_id = (*((*(wmi_handle)).wmi_events).wrapping_offset((event_id) as isize));
    idx = ((wmi_unified_get_event_handler_ix(wmi_handle, evt_id)) as u32);
    if ((idx) == (((((1 as i32)).wrapping_neg()) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: event handler is not registered: evt id 0x%x\0".as_ptr()) as *const u8), ((b"wmi_unified_unregister_event_handler\0".as_ptr()) as *const u8), evt_id);
        return (((16 as i32)) as u32);
    }
    (*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize)) = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>::None);
    (*((*(wmi_handle)).event_id).wrapping_offset((idx) as isize)) = (0 as u32);
    { let __lp = ((&raw mut (*(soc)).max_event_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
    (*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize)) = (*((*(wmi_handle)).event_handler).wrapping_offset(((*(soc)).max_event_idx) as isize));
    (*((*(wmi_handle)).event_id).wrapping_offset((idx) as isize)) = (*((*(wmi_handle)).event_id).wrapping_offset(((*(soc)).max_event_idx) as isize));
    qdf_spin_lock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock), ((b"wmi_unified_unregister_event_handler\0".as_ptr()) as *const u8));
    ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).exec_ctx = ((*((*(wmi_handle)).ctx).wrapping_offset(((*(soc)).max_event_idx) as isize))).exec_ctx;
    ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).buff_type = ((*((*(wmi_handle)).ctx).wrapping_offset(((*(soc)).max_event_idx) as isize))).buff_type;
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 2467
unsafe extern "C" fn wmi_process_rx_diag_event_worker_thread_ctx(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void) {
    let mut num_diag_events_pending: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(wmi_handle)).diag_eventq_lock)) as *mut qdf_spinlock), ((b"wmi_process_rx_diag_event_worker_thread_ctx\0".as_ptr()) as *const u8));
    {
        num_diag_events_pending = qdf_nbuf_queue_len((((&raw mut (*(wmi_handle)).diag_event_queue)) as *mut __qdf_nbuf_qhead));
        if ((num_diag_events_pending) >= ((((1000 as i32)) as u32))) {
            qdf_spin_unlock_bh((((&raw mut (*(wmi_handle)).diag_eventq_lock)) as *mut qdf_spinlock));
            { let __lp = ((&raw mut (*(wmi_handle)).wmi_rx_diag_events_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Rx diag events dropped count: %d\0".as_ptr()) as *const u8), (*(wmi_handle)).wmi_rx_diag_events_dropped);
            qdf_nbuf_free(((evt_buf) as *mut sk_buff));
            return;
        }
    }
    qdf_nbuf_queue_add((((&raw mut (*(wmi_handle)).diag_event_queue)) as *mut __qdf_nbuf_qhead), ((evt_buf) as *mut sk_buff));
    qdf_spin_unlock_bh((((&raw mut (*(wmi_handle)).diag_eventq_lock)) as *mut qdf_spinlock));
    qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(wmi_handle)).wmi_rx_diag_work_queue, (((&raw mut (*(wmi_handle)).rx_diag_event_work)) as *mut __qdf_work_t));
}

// source line 2493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_process_fw_event_worker_thread_ctx(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void) {
    qdf_spin_lock_bh((((&raw mut (*(wmi_handle)).eventq_lock)) as *mut qdf_spinlock), ((b"wmi_process_fw_event_worker_thread_ctx\0".as_ptr()) as *const u8));
    qdf_nbuf_queue_add((((&raw mut (*(wmi_handle)).event_queue)) as *mut __qdf_nbuf_qhead), ((evt_buf) as *mut sk_buff));
    qdf_spin_unlock_bh((((&raw mut (*(wmi_handle)).eventq_lock)) as *mut qdf_spinlock));
    qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(wmi_handle)).wmi_rx_work_queue, (((&raw mut (*(wmi_handle)).rx_event_work)) as *mut __qdf_work_t));
    return;
}

// source line 2508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_critical_events_in_flight(mut wmi: *mut wmi_unified) -> u32 {
    return ((qdf_atomic_read((((&raw mut (*(wmi)).critical_events_in_flight)) as *mut atomic_t))) as u32);
}

// source line 2514
unsafe extern "C" fn wmi_is_event_critical(mut wmi_handle: *mut wmi_unified, mut event_id: u32) -> bool {
    if (((((*((*(wmi_handle)).wmi_events).wrapping_offset(((77 as i32)) as isize))) == (event_id))) || ((((*((*(wmi_handle)).wmi_events).wrapping_offset(((35 as i32)) as isize))) == (event_id)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2523
unsafe extern "C" fn wmi_discard_fw_event(mut msg: *mut scheduler_msg) -> u32 {
    let mut event_param: *mut wmi_process_fw_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_process_fw_event_params);
    if (!(!((*(msg)).bodyptr).is_null())) {
        return (((4 as i32)) as u32);
    }
    event_param = (((*(msg)).bodyptr) as *mut wmi_process_fw_event_params);
    qdf_nbuf_free((((*(event_param)).evt_buf) as *mut sk_buff));
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(msg)).bodyval = (0 as u32);
    (*(msg)).r#type = (0 as u16);
    return (0 as u32);
}

// source line 2540
unsafe extern "C" fn wmi_process_fw_event_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut params: *mut wmi_process_fw_event_params = (((*(msg)).bodyptr) as *mut wmi_process_fw_event_params);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_id: u32 = 0 as u32;
    wmi_handle = (((*(params)).wmi_handle) as *mut wmi_unified);
    event_id = (((*((((qdf_nbuf_data((((*(params)).evt_buf) as *mut sk_buff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
    wmi_process_fw_event(wmi_handle, (((*(params)).evt_buf) as *mut sk_buff));
    if wmi_is_event_critical(wmi_handle, event_id) {
        qdf_atomic_dec((((&raw mut (*(wmi_handle)).critical_events_in_flight)) as *mut atomic_t));
    }
    __qdf_mem_free((*(msg)).bodyptr);
    return (0 as u32);
}

// source line 2569
unsafe extern "C" fn wmi_process_fw_event_sched_thread_ctx(mut wmi: *mut wmi_unified, mut ev: *mut core::ffi::c_void) -> u32 {
    let mut params_buf: *mut wmi_process_fw_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_process_fw_event_params);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut event_id: u32 = 0 as u32;
    params_buf = ((__qdf_mem_malloc((16u64), ((b"wmi_process_fw_event_sched_thread_ctx\0".as_ptr()) as *const u8), (((2576 as i32)) as u32))) as *mut wmi_process_fw_event_params);
    if (!(!(params_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed\0".as_ptr()) as *const u8), ((b"wmi_process_fw_event_sched_thread_ctx\0".as_ptr()) as *const u8));
        qdf_nbuf_free(((ev) as *mut sk_buff));
        return (((2 as i32)) as u32);
    }
    (*(params_buf)).wmi_handle = ((wmi) as *mut core::ffi::c_void);
    (*(params_buf)).evt_buf = ev;
    event_id = (((*((((qdf_nbuf_data((((*(params_buf)).evt_buf) as *mut sk_buff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
    if wmi_is_event_critical(wmi, event_id) {
        qdf_atomic_inc((((&raw mut (*(wmi)).critical_events_in_flight)) as *mut atomic_t));
    }
    (msg).bodyptr = ((params_buf) as *mut core::ffi::c_void);
    (msg).bodyval = (0 as u32);
    (msg).callback = Some(wmi_process_fw_event_handler);
    (msg).flush_callback = Some(wmi_discard_fw_event);
    if (((0 as u32)) != (scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2599 as i32), ((b"wmi_process_fw_event_sched_thread_ctx\0".as_ptr()) as *const u8)))) {
        qdf_nbuf_free(((ev) as *mut sk_buff));
        __qdf_mem_free(((params_buf) as *mut core::ffi::c_void));
        return (((5 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2615
unsafe extern "C" fn wmi_get_pdev_ep(mut soc: *mut wmi_soc, mut ep: i32) -> *mut wmi_unified {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(soc)).wmi_endpoint_id)) as *mut i32)).wrapping_offset((i) as isize))) == (ep)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((((3 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return (*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize));
}

// source line 2646
unsafe extern "C" fn wmi_mtrace_rx(mut message_id: u32, mut vdev_id: u16, mut data: u32) {
    let mut mtrace_message_id: u16 = ((((((message_id) & ((((127 as i32)) as u32)))) | (((((((message_id) >> (((12 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((7 as i32)) as u32))))) as u16);
    qdf_mtrace((((49 as i32)) as u32), (((54 as i32)) as u32), mtrace_message_id, ((vdev_id) as u8), data);
}

// source line 2658
unsafe extern "C" fn wmi_rx_nbuf_free(mut nbuf: *mut sk_buff) {
    nbuf = wbuff_buff_put(nbuf);
    if !(nbuf).is_null() {
        qdf_nbuf_free(nbuf);
    }
}

// source line 2678
unsafe extern "C" fn wmi_process_control_rx(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut sk_buff) {
    let mut soc: *mut wmi_soc = (*(wmi_handle)).soc;
    let mut id: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut exec_ctx: u32 = 0 as u32;
    id = (((*((((qdf_nbuf_data(evt_buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
    idx = ((wmi_unified_get_event_handler_ix(wmi_handle, id)) as u32);
    if core::hint::unlikely(((idx) == (((((-1i128) as i32)) as u32)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"no handler registered for event id 0x%x\0".as_ptr()) as *const u8), id);
        wmi_rx_nbuf_free(evt_buf);
        return;
    }
    wmi_mtrace_rx(id, (((255 as i32)) as u16), idx);
    qdf_spin_lock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock), ((b"wmi_process_control_rx\0".as_ptr()) as *const u8));
    exec_ctx = ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).exec_ctx;
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock));
    if ((*(wmi_handle)).log_info).wmi_logging_enable {
        let mut data: *mut u8 = qdf_nbuf_data(evt_buf);
        qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_process_control_rx\0".as_ptr()) as *const u8));
        if (((*((*(wmi_handle)).ops)).is_diag_event).unwrap_unchecked())(id) {
            {
                if ((wmi_diag_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).p_buf_tail_idx)))) {
                    (*((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                }
                ((*((((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).p_buf_tail_idx))) as isize))).event = id;
                qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), (((data).wrapping_offset(((*((*(wmi_handle)).soc)).buf_offset_event) as isize)) as *const core::ffi::c_void), wmi_record_max_length);
                ((*((((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                { let __lp = ((((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_diag_event_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        } else {
            if (((*((*(wmi_handle)).ops)).is_management_record).unwrap_unchecked())(id) {
                {
                    if ((wmi_mgmt_rx_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).p_buf_tail_idx)))) {
                        (*((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                    }
                    ((*((((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).p_buf_tail_idx))) as isize))).event = id;
                    qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), (((data).wrapping_offset(((*((*(wmi_handle)).soc)).buf_offset_event) as isize)) as *const core::ffi::c_void), wmi_record_max_length);
                    ((*((((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                    { let __lp = ((((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_mgmt_event_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            } else {
                {
                    if ((wmi_event_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).p_buf_tail_idx)))) {
                        (*((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                    }
                    ((*((((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).p_buf_tail_idx))) as isize))).event = id;
                    qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), (((data).wrapping_offset(((*((*(wmi_handle)).soc)).buf_offset_event) as isize)) as *const core::ffi::c_void), wmi_record_max_length);
                    ((*((((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                    { let __lp = ((((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_rx_event_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
    }
    if ((exec_ctx) == ((0 as u32))) {
        wmi_process_fw_event_worker_thread_ctx(wmi_handle, ((evt_buf) as *mut core::ffi::c_void));
    } else {
        if ((exec_ctx) == ((((1 as i32)) as u32))) {
            wmi_process_fw_event(wmi_handle, evt_buf);
        } else {
            if ((exec_ctx) == ((((2 as i32)) as u32))) {
                wmi_process_fw_event_sched_thread_ctx(wmi_handle, ((evt_buf) as *mut core::ffi::c_void));
            } else {
                if ((exec_ctx) == ((((3 as i32)) as u32))) {
                    wmi_process_rx_diag_event_worker_thread_ctx(wmi_handle, ((evt_buf) as *mut core::ffi::c_void));
                } else {
                    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event context %d\0".as_ptr()) as *const u8), ((b"wmi_process_control_rx\0".as_ptr()) as *const u8), exec_ctx);
                    wmi_rx_nbuf_free(evt_buf);
                }
            }
        }
    }
}

// source line 2744
unsafe extern "C" fn wmi_control_rx(mut ctx: *mut core::ffi::c_void, mut htc_packet: *mut _HTC_PACKET) {
    let mut soc: *mut wmi_soc = ((ctx) as *mut wmi_soc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut evt_buf: *mut sk_buff = (((*(htc_packet)).pPktContext) as *mut sk_buff);
    wmi_handle = wmi_get_pdev_ep(soc, (*(htc_packet)).Endpoint);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get wmi_handle to Endpoint %d\0".as_ptr()) as *const u8), ((b"wmi_control_rx\0".as_ptr()) as *const u8), (*(htc_packet)).Endpoint);
        wmi_rx_nbuf_free(evt_buf);
        return;
    }
    wmi_process_control_rx(wmi_handle, evt_buf);
}

// source line 2772
unsafe extern "C" fn wmi_control_diag_rx(mut ctx: *mut core::ffi::c_void, mut htc_packet: *mut _HTC_PACKET) {
    let mut soc: *mut wmi_soc = ((ctx) as *mut wmi_soc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut evt_buf: *mut sk_buff = (((*(htc_packet)).pPktContext) as *mut sk_buff);
    wmi_handle = (*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset(((0 as i32)) as isize));
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get wmi_handle for diag event end point id:%d\0".as_ptr()) as *const u8), ((b"wmi_control_diag_rx\0".as_ptr()) as *const u8), (*(htc_packet)).Endpoint);
        wmi_rx_nbuf_free(evt_buf);
        return;
    }
    wmi_process_control_rx(wmi_handle, evt_buf);
}

// source line 2821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_cmd_send_over_qmi(mut wmi_handle: *mut wmi_unified, mut buf: *mut sk_buff, mut buflen: u32, mut cmd_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(qdf_nbuf_push_head(buf, (4u64))).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send cmd %x, no memory\0".as_ptr()) as *const u8), ((b"wmi_unified_cmd_send_over_qmi\0".as_ptr()) as *const u8), cmd_id);
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((qdf_nbuf_data(buf)) as *mut core::ffi::c_void), (((4u64)) as u32));
    (*((((qdf_nbuf_data(buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) = (((((*((((qdf_nbuf_data(buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((!((16777215 as i32)))) as u32)))) | (((cmd_id) & ((((16777215 as i32)) as u32)))));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Sending WMI_CMD_ID: 0x%x over qmi\0".as_ptr()) as *const u8), cmd_id);
    status = qdf_wmi_send_recv_qmi(((qdf_nbuf_data(buf)) as *mut core::ffi::c_void), ((((((buflen) as u64)).wrapping_add((4u64)))) as u32), ((wmi_handle) as *mut core::ffi::c_void), Some(wmi_process_qmi_fw_event));
    if (((0 as u32)) != (status)) {
        qdf_nbuf_pull_head(buf, (4u64));
        qdf_trace_msg((((49 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: WMI send on QMI failed. Retrying WMI on HTC\0".as_ptr()) as *const u8), ((b"wmi_unified_cmd_send_over_qmi\0".as_ptr()) as *const u8));
    } else {
        ret = qdf_atomic_inc_return((((&raw mut (*(wmi_handle)).num_stats_over_qmi)) as *mut atomic_t));
        __qdf_trace_noop((((49 as i32)) as u32), ((b"num stats over qmi: %d\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 2852
unsafe extern "C" fn __wmi_process_qmi_fw_event(mut wmi_cb_ctx: *mut core::ffi::c_void, mut buf: *mut core::ffi::c_void, mut len: i32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = ((wmi_cb_ctx) as *mut wmi_unified);
    let mut evt_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut evt_id: u32 = 0 as u32;
    if (((((!(!(wmi_handle).is_null()))) || ((!(!(buf).is_null()))))) || ((!((len) != 0)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is invalid\0".as_ptr()) as *const u8), ((b"__wmi_process_qmi_fw_event\0".as_ptr()) as *const u8), (if (!(!(wmi_handle).is_null())) { ((b"wmi_buf\0".as_ptr()) as *mut u8) } else { (if (!(!(buf).is_null())) { ((b"buf\0".as_ptr()) as *mut u8) } else { ((b"length\0".as_ptr()) as *mut u8) }) }));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    evt_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"__wmi_process_qmi_fw_event\0".as_ptr()) as *const u8), (((2864 as i32)) as u32));
    if (!(!(evt_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_copy(((qdf_nbuf_data(evt_buf)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u32));
    evt_id = (((*((((qdf_nbuf_data(evt_buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Received WMI_EVT_ID: 0x%x over qmi\0".as_ptr()) as *const u8), evt_id);
    wmi_process_control_rx(wmi_handle, evt_buf);
    return (0 as i32);
}

// source line 2876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_process_qmi_fw_event(mut wmi_cb_ctx: *mut core::ffi::c_void, mut buf: *mut core::ffi::c_void, mut len: i32) -> i32 {
    let mut op_sync: *mut qdf_op_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_op_sync);
    let mut ret: i32 = 0 as i32;
    if (__qdf_op_protect((((&raw mut (op_sync))) as *mut *mut qdf_op_sync), ((b"wmi_process_qmi_fw_event\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = __wmi_process_qmi_fw_event(wmi_cb_ctx, buf, len);
    __qdf_op_unprotect(op_sync, ((b"wmi_process_qmi_fw_event\0".as_ptr()) as *const u8));
    return ret;
}

// source line 2890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_process_fw_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut sk_buff) {
    __wmi_control_rx(wmi_handle, evt_buf);
}

// source line 2897
unsafe extern "C" fn wmi_dump_event(mut evt_buf: *mut sk_buff) {
    let mut id: u32 = (((*((((qdf_nbuf_data(evt_buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
    if ((id) != ((((45065 as i32)) as u32))) {
        return;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"EVENT: 0x%x\0".as_ptr()) as *const u8), id);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Time: 0x%llx\0".as_ptr()) as *const u8), qdf_get_log_timestamp());
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Length:%d\n\0".as_ptr()) as *const u8), ((qdf_nbuf_len(evt_buf)) as i32));
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), ((qdf_nbuf_data(evt_buf)) as *mut core::ffi::c_void), ((qdf_nbuf_len(evt_buf)) as i32));
}

// source line 2923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wmi_control_rx(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut sk_buff) {
    let mut id: u32 = 0 as u32;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut wmi_cmd_struct_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tlv_ok_status: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut ev_buf: wmi_raw_event_buffer = core::mem::zeroed::<wmi_raw_event_buffer>();
    let mut ev_buff_type: u32 = 0 as u32;
    let mut tmpbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        wmi_cmd_struct_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        tlv_ok_status = (0 as i32);
        idx = (0 as u32);
        id = (((*((((qdf_nbuf_data(evt_buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
        wmi_dump_event(evt_buf);
        wmi_ext_dbg_msg_event_record(wmi_handle, qdf_nbuf_data(evt_buf), ((qdf_nbuf_len(evt_buf)) as u32));
        if ((qdf_nbuf_pull_head(evt_buf, (4u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            break '__lbl_end;
        }
        data = qdf_nbuf_data(evt_buf);
        len = ((qdf_nbuf_len(evt_buf)) as u32);
        if (((*(wmi_handle)).target_type) == ((0 as u32))) {
            tlv_ok_status = (((*((*(wmi_handle)).ops)).wmi_check_and_pad_event).unwrap_unchecked())((*(wmi_handle)).scn_handle, ((data) as *mut core::ffi::c_void), len, id, (((&raw mut (wmi_cmd_struct_ptr))) as *mut *mut core::ffi::c_void));
            if ((tlv_ok_status) != ((0 as i32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error: id=0x%x, wmitlv check status=%d\0".as_ptr()) as *const u8), ((b"__wmi_control_rx\0".as_ptr()) as *const u8), id, tlv_ok_status);
                break '__lbl_end;
            }
        }
        idx = ((wmi_unified_get_event_handler_ix(wmi_handle, id)) as u32);
        if ((idx) == (((((-1i128) as i32)) as u32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s : event handler is not registered: event id 0x%x\0".as_ptr()) as *const u8), ((b"__wmi_control_rx\0".as_ptr()) as *const u8), id);
            break '__lbl_end;
        }
        if ((*(wmi_handle)).log_info).wmi_logging_enable {
            qdf_spin_lock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"__wmi_control_rx\0".as_ptr()) as *const u8));
            if (((*((*(wmi_handle)).ops)).is_diag_event).unwrap_unchecked())(id) {
            } else {
                if (((*((*(wmi_handle)).ops)).is_management_record).unwrap_unchecked())(id) {
                } else {
                    tmpbuf = (data).wrapping_offset(((*((*(wmi_handle)).soc)).buf_offset_event) as isize);
                    {
                        if ((wmi_event_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_event_log_buf_info).p_buf_tail_idx)))) {
                            (*((((*(wmi_handle)).log_info).wmi_event_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                        }
                        ((*((((((*(wmi_handle)).log_info).wmi_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_event_log_buf_info).p_buf_tail_idx))) as isize))).event = id;
                        qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_event_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), ((tmpbuf) as *const core::ffi::c_void), wmi_record_max_length);
                        ((*((((((*(wmi_handle)).log_info).wmi_event_log_buf_info).buf) as *mut wmi_event_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_event_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                        { let __lp = ((((*(wmi_handle)).log_info).wmi_event_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_event_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    wmi_specific_evt_record(wmi_handle, id, tmpbuf);
                }
            }
            qdf_spin_unlock_bh((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock));
        }
        if (((*(wmi_handle)).target_type) == ((0 as u32))) {
            ev_buff_type = ((*((*(wmi_handle)).ctx).wrapping_offset((idx) as isize))).buff_type;
            if ((ev_buff_type) == ((0 as u32))) {
                if core::hint::likely(((*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize))).is_some()) {
                    (((*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize))).unwrap_unchecked())((*(wmi_handle)).scn_handle, ((wmi_cmd_struct_ptr) as *mut u8), len);
                }
            } else {
                if ((ev_buff_type) == ((((1 as i32)) as u32))) {
                    (ev_buf).evt_raw_buf = ((data) as *mut core::ffi::c_void);
                    (ev_buf).evt_processed_buf = wmi_cmd_struct_ptr;
                    (((*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize))).unwrap_unchecked())((*(wmi_handle)).scn_handle, (((((((&raw mut (ev_buf))) as *mut wmi_raw_event_buffer)) as *mut core::ffi::c_void)) as *mut u8), len);
                }
            }
        } else {
            (((*((*(wmi_handle)).event_handler).wrapping_offset((idx) as isize))).unwrap_unchecked())((*(wmi_handle)).scn_handle, data, len);
        }
    } // label: end
    if (((*(wmi_handle)).target_type) == ((0 as u32))) {
        (((*((*(wmi_handle)).ops)).wmi_free_allocated_event).unwrap_unchecked())(id, (((&raw mut (wmi_cmd_struct_ptr))) as *mut *mut core::ffi::c_void));
    }
    wmi_rx_nbuf_free(evt_buf);
}

// source line 3026
#[inline(always)]
unsafe extern "C" fn wmi_workqueue_watchdog_warn(mut msg_type_id: u32) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WLAN_BUG_RCA: Message type %x has exceeded its allotted time of %ds\0".as_ptr()) as *const u8), ((b"wmi_workqueue_watchdog_warn\0".as_ptr()) as *const u8), msg_type_id, (30 as i32));
}

// source line 3046
#[inline(always)]
unsafe extern "C" fn wmi_workqueue_watchdog_bite(mut arg: *mut core::ffi::c_void) {
    let mut info: *mut wmi_wq_dbg_info = ((arg) as *mut wmi_wq_dbg_info);
    wmi_workqueue_watchdog_warn((*(info)).wd_msg_type_id);
    qdf_print_thread_trace((*(info)).task);
}

// source line 3064
unsafe extern "C" fn wmi_rx_event_work(mut arg: *mut core::ffi::c_void) {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wmi: *mut wmi_unified = ((arg) as *mut wmi_unified);
    let mut wd_timer: __qdf_timer_t = core::mem::zeroed::<__qdf_timer_t>();
    let mut info: wmi_wq_dbg_info = core::mem::zeroed::<wmi_wq_dbg_info>();
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (wd_timer))) as *mut __qdf_timer_t), Some(wmi_workqueue_watchdog_bite), (((((&raw mut (info))) as *mut wmi_wq_dbg_info)) as *mut core::ffi::c_void), (0 as u32));
    qdf_spin_lock_bh((((&raw mut (*(wmi)).eventq_lock)) as *mut qdf_spinlock), ((b"wmi_rx_event_work\0".as_ptr()) as *const u8));
    buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi)).event_queue)) as *mut __qdf_nbuf_qhead));
    qdf_spin_unlock_bh((((&raw mut (*(wmi)).eventq_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while !(buf).is_null() {
        qdf_timer_start((((&raw mut (wd_timer))) as *mut __qdf_timer_t), (30000 as i32));
        (info).wd_msg_type_id = (((*((((qdf_nbuf_data(buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
        (info).wmi_wq = (*(wmi)).wmi_rx_work_queue;
        (info).task = qdf_get_current_task();
        __wmi_control_rx(wmi, buf);
        qdf_timer_stop((((&raw mut (wd_timer))) as *mut __qdf_timer_t));
        qdf_spin_lock_bh((((&raw mut (*(wmi)).eventq_lock)) as *mut qdf_spinlock), ((b"wmi_rx_event_work\0".as_ptr()) as *const u8));
        buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi)).event_queue)) as *mut __qdf_nbuf_qhead));
        qdf_spin_unlock_bh((((&raw mut (*(wmi)).eventq_lock)) as *mut qdf_spinlock));
    }
    qdf_timer_free((((&raw mut (wd_timer))) as *mut __qdf_timer_t));
}

// source line 3100
unsafe extern "C" fn wmi_rx_diag_event_work(mut arg: *mut core::ffi::c_void) {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wmi: *mut wmi_unified = ((arg) as *mut wmi_unified);
    let mut wd_timer: __qdf_timer_t = core::mem::zeroed::<__qdf_timer_t>();
    let mut info: wmi_wq_dbg_info = core::mem::zeroed::<wmi_wq_dbg_info>();
    let mut diag_event_process_count: u32 = (0 as u32);
    if (!(!(wmi).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"wmi_rx_diag_event_work\0".as_ptr()) as *const u8));
        return;
    }
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (wd_timer))) as *mut __qdf_timer_t), Some(wmi_workqueue_watchdog_bite), (((((&raw mut (info))) as *mut wmi_wq_dbg_info)) as *mut core::ffi::c_void), (0 as u32));
    qdf_spin_lock_bh((((&raw mut (*(wmi)).diag_eventq_lock)) as *mut qdf_spinlock), ((b"wmi_rx_diag_event_work\0".as_ptr()) as *const u8));
    buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi)).diag_event_queue)) as *mut __qdf_nbuf_qhead));
    qdf_spin_unlock_bh((((&raw mut (*(wmi)).diag_eventq_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while !(buf).is_null() {
        qdf_timer_start((((&raw mut (wd_timer))) as *mut __qdf_timer_t), (30000 as i32));
        (info).wd_msg_type_id = (((*((((qdf_nbuf_data(buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
        (info).wmi_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
        (info).task = qdf_get_current_task();
        __wmi_control_rx(wmi, buf);
        qdf_timer_stop((((&raw mut (wd_timer))) as *mut __qdf_timer_t));
        if (({ let __old = diag_event_process_count; let __nv = (__old).wrapping_add(1); diag_event_process_count = __nv; __old }) > ((((500 as i32)) as u32))) {
            qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(wmi)).wmi_rx_diag_work_queue, (((&raw mut (*(wmi)).rx_diag_event_work)) as *mut __qdf_work_t));
            break '__kf_loop_1;
        }
        qdf_spin_lock_bh((((&raw mut (*(wmi)).diag_eventq_lock)) as *mut qdf_spinlock), ((b"wmi_rx_diag_event_work\0".as_ptr()) as *const u8));
        buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi)).diag_event_queue)) as *mut __qdf_nbuf_qhead));
        qdf_spin_unlock_bh((((&raw mut (*(wmi)).diag_eventq_lock)) as *mut qdf_spinlock));
    }
    qdf_timer_free((((&raw mut (wd_timer))) as *mut __qdf_timer_t));
}

// source line 3147
unsafe extern "C" fn wmi_runtime_pm_init(mut wmi_handle: *mut wmi_unified) {
    qdf_atomic_init((((&raw mut (*(wmi_handle)).runtime_pm_inprogress)) as *mut atomic_t));
}

// source line 3152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_runtime_pm_inprogress(mut wmi_handle: *mut wmi_unified, mut val: bool) {
    qdf_atomic_set((((&raw mut (*(wmi_handle)).runtime_pm_inprogress)) as *mut atomic_t), ((val) as i32));
}

// source line 3157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_runtime_pm_inprogress(mut wmi_handle: *mut wmi_unified) -> bool {
    return (qdf_atomic_read((((&raw mut (*(wmi_handle)).runtime_pm_inprogress)) as *mut atomic_t))) != 0;
}

// source line 3167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_wow_enable_ack_failed(mut wmi_handle: *mut wmi_unified) {
    qdf_atomic_set((((&raw mut (*(wmi_handle)).is_wow_enable_ack_failed)) as *mut atomic_t), (1 as i32));
}

// source line 3172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_clear_wow_enable_ack_failed(mut wmi_handle: *mut wmi_unified) {
    qdf_atomic_set((((&raw mut (*(wmi_handle)).is_wow_enable_ack_failed)) as *mut atomic_t), (0 as i32));
}

// source line 3177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_has_wow_enable_ack_failed(mut wmi_handle: *mut wmi_unified) -> bool {
    return (qdf_atomic_read((((&raw mut (*(wmi_handle)).is_wow_enable_ack_failed)) as *mut atomic_t))) != 0;
}

// source line 3182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_soc_handle(mut wmi_handle: *mut wmi_unified) -> *mut core::ffi::c_void {
    return (((*(wmi_handle)).soc) as *mut core::ffi::c_void);
}

// source line 3195
#[inline(always)]
unsafe extern "C" fn wmi_interface_logging_init(mut wmi_handle: *mut wmi_unified, mut pdev_idx: u32) {
    if (((0 as u32)) == (wmi_log_init(wmi_handle))) {
        qdf_spinlock_create((((&raw mut ((*(wmi_handle)).log_info).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_interface_logging_init\0".as_ptr()) as *const u8), (3199 as i32));
        wmi_debugfs_init(wmi_handle, pdev_idx);
    }
}

// source line 3210
unsafe extern "C" fn wmi_initialize_worker_context(mut wmi_handle: *mut wmi_unified) -> u32 {
    (*(wmi_handle)).wmi_rx_work_queue = qdf_alloc_unbound_workqueue(((b"wmi_rx_event_work_queue\0".as_ptr()) as *mut u8));
    if (!(!((*(wmi_handle)).wmi_rx_work_queue).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create wmi_rx_event_work_queue\0".as_ptr()) as *const u8), ((b"wmi_initialize_worker_context\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(wmi_handle)).eventq_lock)) as *mut qdf_spinlock), ((b"wmi_initialize_worker_context\0".as_ptr()) as *const u8), (3219 as i32));
    qdf_nbuf_queue_init((((&raw mut (*(wmi_handle)).event_queue)) as *mut __qdf_nbuf_qhead));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(wmi_handle)).rx_event_work)) as *mut __qdf_work_t), Some(wmi_rx_event_work), ((wmi_handle) as *mut core::ffi::c_void));
    (*(wmi_handle)).wmi_rx_diag_work_queue = qdf_alloc_unbound_workqueue(((b"wmi_rx_diag_event_work_queue\0".as_ptr()) as *mut u8));
    if (!(!((*(wmi_handle)).wmi_rx_diag_work_queue).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create wmi_rx_diag_event_work_queue\0".as_ptr()) as *const u8), ((b"wmi_initialize_worker_context\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(wmi_handle)).diag_eventq_lock)) as *mut qdf_spinlock), ((b"wmi_initialize_worker_context\0".as_ptr()) as *const u8), (3230 as i32));
    qdf_nbuf_queue_init((((&raw mut (*(wmi_handle)).diag_event_queue)) as *mut __qdf_nbuf_qhead));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(wmi_handle)).rx_diag_event_work)) as *mut __qdf_work_t), Some(wmi_rx_diag_event_work), ((wmi_handle) as *mut core::ffi::c_void));
    (*(wmi_handle)).wmi_rx_diag_events_dropped = (0 as u32);
    return (0 as u32);
}

// source line 3239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_pdev_handle(mut soc: *mut wmi_soc, mut pdev_idx: u32) -> *mut core::ffi::c_void {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        if ((pdev_idx) >= ((((3 as i32)) as u32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        if (!(!((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((pdev_idx) as isize))).is_null())) {
            wmi_handle = ((__qdf_mem_malloc((896u64), ((b"wmi_unified_get_pdev_handle\0".as_ptr()) as *const u8), (((3250 as i32)) as u32))) as *mut wmi_unified);
            if (!(!(wmi_handle).is_null())) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            status = wmi_initialize_worker_context(wmi_handle);
            if (((0 as u32)) != (status)) {
                break '__lbl_error;
            }
            (*(wmi_handle)).scn_handle = (*(soc)).scn_handle;
            (*(wmi_handle)).event_id = (((&raw mut (*(soc)).event_id)) as *mut u32);
            (*(wmi_handle)).event_handler = (((&raw mut (*(soc)).event_handler)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>);
            (*(wmi_handle)).ctx = (((&raw mut (*(soc)).ctx)) as *mut wmi_unified_exec_ctx);
            (*(wmi_handle)).ops = (*(soc)).ops;
            (*(wmi_handle)).wmi_events = (((&raw mut (*(soc)).wmi_events)) as *mut u32);
            (*(wmi_handle)).services = (((&raw mut (*(soc)).services)) as *mut u32);
            (*(wmi_handle)).soc = soc;
            (*(wmi_handle)).cmd_pdev_id_map = (((&raw mut (*(soc)).cmd_pdev_id_map)) as *mut u32);
            (*(wmi_handle)).evt_pdev_id_map = (((&raw mut (*(soc)).evt_pdev_id_map)) as *mut u32);
            (*(wmi_handle)).cmd_phy_id_map = (((&raw mut (*(soc)).cmd_phy_id_map)) as *mut u32);
            (*(wmi_handle)).evt_phy_id_map = (((&raw mut (*(soc)).evt_phy_id_map)) as *mut u32);
            wmi_interface_logging_init(wmi_handle, pdev_idx);
            qdf_atomic_init((((&raw mut (*(wmi_handle)).is_target_suspended)) as *mut atomic_t));
            qdf_atomic_init((((&raw mut (*(wmi_handle)).is_wow_enable_ack_failed)) as *mut atomic_t));
            (*(wmi_handle)).target_type = (*(soc)).target_type;
            (*(wmi_handle)).wmi_max_cmds = (*(soc)).wmi_max_cmds;
            wmi_interface_sequence_init(wmi_handle);
            if ((wmi_ext_dbgfs_init(wmi_handle, pdev_idx)) != ((0 as u32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize wmi extended debugfs\0".as_ptr()) as *const u8), ((b"wmi_unified_get_pdev_handle\0".as_ptr()) as *const u8));
            }
            (*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((pdev_idx) as isize)) = wmi_handle;
        } else {
            wmi_handle = (*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((pdev_idx) as isize));
        }
        qdf_atomic_init((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
        (*(wmi_handle)).wmi_stopinprogress = ((0 as i32)) != 0;
        (*(wmi_handle)).wmi_endpoint_id = (*((((&raw mut (*(soc)).wmi_endpoint_id)) as *mut i32)).wrapping_offset((pdev_idx) as isize));
        (*(wmi_handle)).htc_handle = (*(soc)).htc_handle;
        (*(wmi_handle)).max_msg_len = (*((((&raw mut (*(soc)).max_msg_len)) as *mut u16)).wrapping_offset((pdev_idx) as isize));
        (*(wmi_handle)).tag_crash_inject = ((0 as i32)) != 0;
        wmi_interface_sequence_reset(wmi_handle);
        return ((wmi_handle) as *mut core::ffi::c_void);
    } // label: error
    __qdf_mem_free(((wmi_handle) as *mut core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 3304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_register_module(mut target_type: u32, mut wmi_attach: Option<unsafe extern "C" fn(*mut wmi_unified)>) {
    if ((target_type) < ((((2 as i32)) as u32))) {
        (*((((&raw mut (wmi_attach_register))) as *mut Option<unsafe extern "C" fn(*mut wmi_unified)>)).wrapping_offset((target_type) as isize)) = wmi_attach;
    }
    return;
}

// source line 3320
unsafe extern "C" fn wmi_wbuff_register(mut wmi_handle: *mut wmi_unified) {
    let mut wbuff_alloc: [wbuff_alloc_request; 4] = core::mem::zeroed::<[wbuff_alloc_request; 4]>();
    let mut reserve: u8 = (((64 as i32)) as u8);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((0 as i32)) as isize))).pool_id = (0 as u8);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((0 as i32)) as isize))).pool_size = (((128 as i32)) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((0 as i32)) as isize))).buffer_size = (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = (((((256 as i32)).wrapping_add(((reserve) as i32)))).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((1 as i32)) as isize))).pool_id = (((1 as i32)) as u8);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((1 as i32)) as isize))).pool_size = (((16 as i32)) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((1 as i32)) as isize))).buffer_size = (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = (((((512 as i32)).wrapping_add(((reserve) as i32)))).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((2 as i32)) as isize))).pool_id = (((2 as i32)) as u8);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((2 as i32)) as isize))).pool_size = (((8 as i32)) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((2 as i32)) as isize))).buffer_size = (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = (((((1024 as i32)).wrapping_add(((reserve) as i32)))).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((3 as i32)) as isize))).pool_id = (((3 as i32)) as u8);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((3 as i32)) as isize))).pool_size = (((8 as i32)) as u16);
    ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset(((3 as i32)) as isize))).buffer_size = (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = (((((2048 as i32)).wrapping_add(((reserve) as i32)))).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u16);
    (*(wmi_handle)).wbuff_handle = wbuff_module_register((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request), (((4 as u64)) as u8), ((reserve) as i32), (4 as i32), (0 as u32));
}

// source line 3352
#[inline(always)]
unsafe extern "C" fn wmi_wbuff_deregister(mut wmi_handle: *mut wmi_unified) {
    wbuff_module_deregister((*(wmi_handle)).wbuff_handle);
    (*(wmi_handle)).wbuff_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
}

// source line 3358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_attach(mut scn_handle: *mut core::ffi::c_void, mut param: *mut wmi_unified_attach_params) -> *mut core::ffi::c_void {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut soc: *mut wmi_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_soc);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        soc = ((__qdf_mem_malloc((7808u64), ((b"wmi_unified_attach\0".as_ptr()) as *const u8), (((3365 as i32)) as u32))) as *mut wmi_soc);
        if (!(!(soc).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        wmi_handle = ((__qdf_mem_malloc((896u64), ((b"wmi_unified_attach\0".as_ptr()) as *const u8), (((3371 as i32)) as u32))) as *mut wmi_unified);
        if (!(!(wmi_handle).is_null())) {
            __qdf_mem_free(((soc) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        status = wmi_initialize_worker_context(wmi_handle);
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        (*(wmi_handle)).soc = soc;
        (*((*(wmi_handle)).soc)).soc_idx = (*(param)).soc_id;
        (*((*(wmi_handle)).soc)).is_async_ep = (*(param)).is_async_ep;
        (*(wmi_handle)).event_id = (((&raw mut (*(soc)).event_id)) as *mut u32);
        (*(wmi_handle)).event_handler = (((&raw mut (*(soc)).event_handler)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>);
        (*(wmi_handle)).ctx = (((&raw mut (*(soc)).ctx)) as *mut wmi_unified_exec_ctx);
        (*(wmi_handle)).wmi_events = (((&raw mut (*(soc)).wmi_events)) as *mut u32);
        (*(wmi_handle)).services = (((&raw mut (*(soc)).services)) as *mut u32);
        (*(wmi_handle)).scn_handle = scn_handle;
        (*(wmi_handle)).cmd_pdev_id_map = (((&raw mut (*(soc)).cmd_pdev_id_map)) as *mut u32);
        (*(wmi_handle)).evt_pdev_id_map = (((&raw mut (*(soc)).evt_pdev_id_map)) as *mut u32);
        (*(wmi_handle)).cmd_phy_id_map = (((&raw mut (*(soc)).cmd_phy_id_map)) as *mut u32);
        (*(wmi_handle)).evt_phy_id_map = (((&raw mut (*(soc)).evt_phy_id_map)) as *mut u32);
        (*(soc)).scn_handle = scn_handle;
        (*(wmi_handle)).target_type = (*(param)).target_type;
        (*(soc)).target_type = (*(param)).target_type;
        if (((*(param)).target_type) >= ((((2 as i32)) as u32))) {
            break '__lbl_error;
        }
        if ((*((((&raw mut (wmi_attach_register))) as *mut Option<unsafe extern "C" fn(*mut wmi_unified)>)).wrapping_offset(((*(param)).target_type) as isize))).is_some() {
            (((*((((&raw mut (wmi_attach_register))) as *mut Option<unsafe extern "C" fn(*mut wmi_unified)>)).wrapping_offset(((*(param)).target_type) as isize))).unwrap_unchecked())(wmi_handle);
        } else {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi attach is not registered\0".as_ptr()) as *const u8), ((b"wmi_unified_attach\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        qdf_atomic_init((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(wmi_handle)).is_target_suspended)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(wmi_handle)).is_target_suspend_acked)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(wmi_handle)).num_stats_over_qmi)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(wmi_handle)).is_wow_enable_ack_failed)) as *mut atomic_t));
        wmi_runtime_pm_init(wmi_handle);
        wmi_interface_logging_init(wmi_handle, (0 as u32));
        wmi_interface_sequence_init(wmi_handle);
        (*(wmi_handle)).use_cookie = (*(param)).use_cookie;
        (*(wmi_handle)).osdev = (*(param)).osdev;
        (*(wmi_handle)).wmi_stopinprogress = ((0 as i32)) != 0;
        (*(wmi_handle)).wmi_max_cmds = (*(param)).max_commands;
        (*(soc)).wmi_max_cmds = (*(param)).max_commands;
        (*(soc)).wmi_psoc = (*(param)).psoc;
        qdf_spinlock_create((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock), ((b"wmi_unified_attach\0".as_ptr()) as *const u8), (3425 as i32));
        (*(soc)).ops = (*(wmi_handle)).ops;
        (*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset(((0 as i32)) as isize)) = wmi_handle;
        if ((wmi_ext_dbgfs_init(wmi_handle, (0 as u32))) != ((0 as u32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize wmi extended debugfs\0".as_ptr()) as *const u8), ((b"wmi_unified_attach\0".as_ptr()) as *const u8));
        }
        wmi_wbuff_register(wmi_handle);
        wmi_hang_event_notifier_register(wmi_handle);
        wmi_minidump_attach(wmi_handle);
        return ((wmi_handle) as *mut core::ffi::c_void);
    } // label: error
    __qdf_mem_free(((soc) as *mut core::ffi::c_void));
    __qdf_mem_free(((wmi_handle) as *mut core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 3446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_detach(mut wmi_handle: *mut wmi_unified) {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut soc: *mut wmi_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_soc);
    let mut i: u8 = 0 as u8;
    wmi_minidump_detach(wmi_handle);
    wmi_hang_event_notifier_unregister();
    wmi_wbuff_deregister(wmi_handle);
    soc = (*(wmi_handle)).soc;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize))).is_null() {
                qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).wmi_rx_work_queue);
                qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).wmi_rx_work_queue);
                wmi_debugfs_remove((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)));
                buf = qdf_nbuf_queue_remove((((&raw mut (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).event_queue)) as *mut __qdf_nbuf_qhead));
                '__kf_loop_2: while !(buf).is_null() {
                    qdf_nbuf_free(buf);
                    buf = qdf_nbuf_queue_remove((((&raw mut (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).event_queue)) as *mut __qdf_nbuf_qhead));
                }
                qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).wmi_rx_diag_work_queue);
                qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).wmi_rx_diag_work_queue);
                buf = qdf_nbuf_queue_remove((((&raw mut (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).diag_event_queue)) as *mut __qdf_nbuf_qhead));
                '__kf_loop_3: while !(buf).is_null() {
                    qdf_nbuf_free(buf);
                    buf = qdf_nbuf_queue_remove((((&raw mut (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).diag_event_queue)) as *mut __qdf_nbuf_qhead));
                }
                wmi_log_buffer_free((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)));
                if !((*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).events_logs_list).is_null() {
                    __qdf_mem_free((((*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).events_logs_list) as *mut core::ffi::c_void));
                }
                qdf_spinlock_destroy((((&raw mut (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).eventq_lock)) as *mut qdf_spinlock));
                qdf_spinlock_destroy((((&raw mut (*((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)))).diag_eventq_lock)) as *mut qdf_spinlock));
                wmi_interface_sequence_deinit((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)));
                wmi_ext_dbgfs_deinit((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)));
                wmi_clear_wow_enable_ack_failed((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize)));
                __qdf_mem_free((((*((((&raw mut (*(soc)).wmi_pdev)) as *mut *mut wmi_unified)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
        }
    }
    qdf_spinlock_destroy((((&raw mut (*(soc)).ctx_lock)) as *mut qdf_spinlock));
    if !((*(soc)).wmi_service_bitmap).is_null() {
        __qdf_mem_free((((*(soc)).wmi_service_bitmap) as *mut core::ffi::c_void));
        (*(soc)).wmi_service_bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    if !((*(soc)).wmi_ext_service_bitmap).is_null() {
        __qdf_mem_free((((*(soc)).wmi_ext_service_bitmap) as *mut core::ffi::c_void));
        (*(soc)).wmi_ext_service_bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    if !((*(soc)).wmi_ext2_service_bitmap).is_null() {
        __qdf_mem_free((((*(soc)).wmi_ext2_service_bitmap) as *mut core::ffi::c_void));
        (*(soc)).wmi_ext2_service_bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    (*(soc)).wmi_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    __qdf_mem_free(((soc) as *mut core::ffi::c_void));
}

// source line 3527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_remove_work(mut wmi_handle: *mut wmi_unified) {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(wmi_handle)).wmi_rx_work_queue);
    qdf_spin_lock_bh((((&raw mut (*(wmi_handle)).eventq_lock)) as *mut qdf_spinlock), ((b"wmi_unified_remove_work\0".as_ptr()) as *const u8));
    buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi_handle)).event_queue)) as *mut __qdf_nbuf_qhead));
    '__kf_loop_1: while !(buf).is_null() {
        qdf_nbuf_free(buf);
        buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi_handle)).event_queue)) as *mut __qdf_nbuf_qhead));
    }
    qdf_spin_unlock_bh((((&raw mut (*(wmi_handle)).eventq_lock)) as *mut qdf_spinlock));
    qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(wmi_handle)).wmi_rx_diag_work_queue);
    qdf_spin_lock_bh((((&raw mut (*(wmi_handle)).diag_eventq_lock)) as *mut qdf_spinlock), ((b"wmi_unified_remove_work\0".as_ptr()) as *const u8));
    buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi_handle)).diag_event_queue)) as *mut __qdf_nbuf_qhead));
    '__kf_loop_2: while !(buf).is_null() {
        qdf_nbuf_free(buf);
        buf = qdf_nbuf_queue_remove((((&raw mut (*(wmi_handle)).diag_event_queue)) as *mut __qdf_nbuf_qhead));
    }
    qdf_spin_unlock_bh((((&raw mut (*(wmi_handle)).diag_eventq_lock)) as *mut qdf_spinlock));
}

// source line 3559
unsafe extern "C" fn wmi_htc_tx_complete(mut ctx: *mut core::ffi::c_void, mut htc_pkt: *mut _HTC_PACKET) {
    let mut soc: *mut wmi_soc = ((ctx) as *mut wmi_soc);
    let mut wmi_cmd_buf: *mut sk_buff = (((*(htc_pkt)).pNetBufContext) as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut log_info: *mut wmi_debug_log_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_debug_log_info);
    let mut cmd_id: u32 = 0 as u32;
    let mut offset_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dma_addr: u64 = 0 as u64;
    let mut phy_addr: u64 = 0 as u64;
    wmi_handle = wmi_get_pdev_ep(soc, (*(htc_pkt)).Endpoint);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get wmi handle\0".as_ptr()) as *const u8), ((b"wmi_htc_tx_complete\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    buf_ptr = qdf_nbuf_data(wmi_cmd_buf);
    log_info = (((&raw mut (*(wmi_handle)).log_info)) as *mut wmi_debug_log_info);
    if ((!(wmi_handle).is_null()) && (((((*(log_info)).wmi_logging_enable) as i32)) != 0)) {
        cmd_id = (((*((((qdf_nbuf_data(wmi_cmd_buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
        dma_addr = ((*((((((&raw mut (*(wmi_cmd_buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr;
        phy_addr = virt_to_phys(((qdf_nbuf_data(wmi_cmd_buf)) as *const core::ffi::c_void));
        qdf_spin_lock_bh((((&raw mut (*(log_info)).wmi_record_lock)) as *mut qdf_spinlock), ((b"wmi_htc_tx_complete\0".as_ptr()) as *const u8));
        offset_ptr = (buf_ptr).wrapping_offset(((*((*(wmi_handle)).soc)).buf_offset_command) as isize);
        if (((*((*(wmi_handle)).ops)).is_management_record).unwrap_unchecked())(cmd_id) {
            {
                if ((wmi_mgmt_tx_cmpl_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).p_buf_tail_idx)))) {
                    (*((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                }
                ((*((((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).command = cmd_id;
                qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), ((offset_ptr) as *const core::ffi::c_void), wmi_record_max_length);
                ((*((((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                { let __lp = ((((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_mgmt_command_tx_cmp_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        } else {
            if ((*((*(wmi_handle)).ops)).is_force_fw_hang_cmd).is_some() {
                if (((*((*(wmi_handle)).ops)).is_force_fw_hang_cmd).unwrap_unchecked())(cmd_id) {
                    qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Tx completion received for WMI_FORCE_FW_HANG_CMDID, current_time:%ld\0".as_ptr()) as *const u8), ((b"wmi_htc_tx_complete\0".as_ptr()) as *const u8), qdf_mc_timer_get_system_time());
                }
            }
            {
                if ((wmi_cmd_cmpl_log_max_entry) <= ((*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx)))) {
                    (*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx)) = (0 as u32);
                }
                ((*((((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_cmp_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).command = cmd_id;
                qdf_mem_copy((((((&raw mut ((*((((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_cmp_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).data)) as *mut u32)) as *mut core::ffi::c_void), ((offset_ptr) as *const core::ffi::c_void), wmi_record_max_length);
                ((*((((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_cmp_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).time = qdf_get_log_timestamp();
                ((*((((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_cmp_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).dma_addr = dma_addr;
                ((*((((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).buf) as *mut wmi_command_cmp_debug)).wrapping_offset(((*((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx))) as isize))).phy_addr = phy_addr;
                { let __lp = ((((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).p_buf_tail_idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (((*(wmi_handle)).log_info).wmi_command_tx_cmp_log_buf_info).length)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(log_info)).wmi_record_lock)) as *mut qdf_spinlock));
    }
    wmi_interface_sequence_check(wmi_handle, wmi_cmd_buf);
    len = ((qdf_nbuf_len(wmi_cmd_buf)) as u32);
    qdf_mem_zero(((buf_ptr) as *mut core::ffi::c_void), len);
    wmi_buf_free(wmi_cmd_buf);
    __qdf_mem_free(((htc_pkt) as *mut core::ffi::c_void));
    qdf_atomic_dec((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
}

// source line 3635
unsafe extern "C" fn wmi_htc_log_pkt(mut ctx: *mut core::ffi::c_void, mut htc_pkt: *mut _HTC_PACKET) {
    let mut wmi_cmd_buf: *mut sk_buff = (((*(htc_pkt)).pNetBufContext) as *mut sk_buff);
    let mut cmd_id: u32 = 0 as u32;
    cmd_id = (((*((((qdf_nbuf_data(wmi_cmd_buf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16777215 as i32)) as u32)));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"WMI command from HTC packet: %s, ID: %d\0".as_ptr()) as *const u8), wmi_id_to_name(cmd_id), cmd_id);
}

// source line 3660
unsafe extern "C" fn wmi_connect_pdev_htc_service(mut soc: *mut wmi_soc, mut pdev_idx: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut response: htc_service_connect_resp = core::mem::zeroed::<htc_service_connect_resp>();
    let mut connect: htc_service_connect_req = core::mem::zeroed::<htc_service_connect_req>();
    qdf_mem_zero((((((&raw mut (connect))) as *mut htc_service_connect_req)) as *mut core::ffi::c_void), (((136u64)) as u32));
    qdf_mem_zero((((((&raw mut (response))) as *mut htc_service_connect_resp)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (connect).pMetaData = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (connect).MetaDataLength = (0 as u8);
    ((connect).EpCallbacks).pContext = ((soc) as *mut core::ffi::c_void);
    ((connect).EpCallbacks).EpTxCompleteMultiple = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET_QUEUE)>::None);
    ((connect).EpCallbacks).EpRecv = Some(wmi_control_rx);
    ((connect).EpCallbacks).EpRecvRefill = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
    ((connect).EpCallbacks).EpSendFull = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET) -> u32>::None);
    ((connect).EpCallbacks).EpTxComplete = Some(wmi_htc_tx_complete);
    ((connect).EpCallbacks).ep_log_pkt = Some(wmi_htc_log_pkt);
    (connect).service_id = (((*((*(soc)).svc_ids).wrapping_offset((pdev_idx) as isize))) as u16);
    status = htc_connect_service((*(soc)).htc_handle, (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (response))) as *mut htc_service_connect_resp));
    if (((0 as u32)) != (status)) {
        if (((((((connect).service_id) as i32)) != ((261 as i32)))) && ((((((connect).service_id) as i32)) != ((262 as i32))))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to connect to WMI CONTROL service status:%d\0".as_ptr()) as *const u8), ((b"wmi_connect_pdev_htc_service\0".as_ptr()) as *const u8), status);
        }
        return status;
    }
    if (*(soc)).is_async_ep {
        htc_set_async_ep((*(soc)).htc_handle, (response).Endpoint, ((1 as i32)) != 0);
    }
    (*((((&raw mut (*(soc)).wmi_endpoint_id)) as *mut i32)).wrapping_offset((pdev_idx) as isize)) = (response).Endpoint;
    (*((((&raw mut (*(soc)).max_msg_len)) as *mut u16)).wrapping_offset((pdev_idx) as isize)) = (((response).MaxMsgLength) as u16);
    return (0 as u32);
}

// source line 3710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_connect_htc_service(mut wmi_handle: *mut wmi_unified, mut htc_handle: *mut opaque_htc_handle) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut wmi_ep_count: u8 = 0 as u8;
    (*((*(wmi_handle)).soc)).htc_handle = htc_handle;
    wmi_ep_count = htc_get_wmi_endpoint_count(htc_handle);
    if ((((wmi_ep_count) as i32)) > ((3 as i32))) {
        return (((5 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((wmi_ep_count) as u32)))) { break '__kf_loop_1; }
            wmi_connect_pdev_htc_service((*(wmi_handle)).soc, i);
        }
    }
    (*(wmi_handle)).htc_handle = htc_handle;
    (*(wmi_handle)).wmi_endpoint_id = (*((((&raw mut (*((*(wmi_handle)).soc)).wmi_endpoint_id)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    (*(wmi_handle)).max_msg_len = (*((((&raw mut (*((*(wmi_handle)).soc)).max_msg_len)) as *mut u16)).wrapping_offset(((0 as i32)) as isize));
    return (0 as u32);
}

// source line 3734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_diag_connect_pdev_htc_service(mut wmi_handle: *mut wmi_unified, mut htc_handle: *mut opaque_htc_handle) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut response: htc_service_connect_resp = { let mut __init: htc_service_connect_resp = core::mem::zeroed();
__init.pMetaData = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut connect: htc_service_connect_req = { let mut __init: htc_service_connect_req = core::mem::zeroed();
__init.service_id = (0 as u16);
__init };
    (connect).pMetaData = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (connect).MetaDataLength = (0 as u8);
    ((connect).EpCallbacks).pContext = (((*(wmi_handle)).soc) as *mut core::ffi::c_void);
    ((connect).EpCallbacks).EpTxCompleteMultiple = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET_QUEUE)>::None);
    ((connect).EpCallbacks).EpRecv = Some(wmi_control_diag_rx);
    ((connect).EpCallbacks).EpRecvRefill = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
    ((connect).EpCallbacks).EpSendFull = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET) -> u32>::None);
    ((connect).EpCallbacks).EpTxComplete = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)>::None);
    ((connect).EpCallbacks).ep_log_pkt = Some(wmi_htc_log_pkt);
    (connect).service_id = (((263 as i32)) as u16);
    status = htc_connect_service(htc_handle, (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (response))) as *mut htc_service_connect_resp));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to connect to WMI DIAG service status:%d\0".as_ptr()) as *const u8), ((b"wmi_diag_connect_pdev_htc_service\0".as_ptr()) as *const u8), status);
        return status;
    }
    if (*((*(wmi_handle)).soc)).is_async_ep {
        htc_set_async_ep(htc_handle, (response).Endpoint, ((1 as i32)) != 0);
    }
    (*((*(wmi_handle)).soc)).wmi_diag_endpoint_id = (response).Endpoint;
    return (0 as u32);
}

// source line 3809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_host_credits(mut wmi_handle: *mut wmi_unified) -> i32 {
    let mut host_credits: i32 = (0 as i32);
    htc_get_control_endpoint_tx_host_credits((*(wmi_handle)).htc_handle, (((&raw mut (host_credits))) as *mut i32));
    return host_credits;
}

// source line 3818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_pending_cmds(mut wmi_handle: *mut wmi_unified) -> i32 {
    return qdf_atomic_read((((&raw mut (*(wmi_handle)).pending_cmds)) as *mut atomic_t));
}

// source line 3823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_target_suspend(mut wmi_handle: *mut wmi_unified, mut val: bool) {
    qdf_atomic_set((((&raw mut (*(wmi_handle)).is_target_suspended)) as *mut atomic_t), ((val) as i32));
}

// source line 3828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_target_suspend_acked(mut wmi_handle: *mut wmi_unified, mut val: bool) {
    qdf_atomic_set((((&raw mut (*(wmi_handle)).is_target_suspend_acked)) as *mut atomic_t), ((val) as i32));
    qdf_atomic_set((((&raw mut (*(wmi_handle)).num_stats_over_qmi)) as *mut atomic_t), (0 as i32));
}

// source line 3834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_is_target_suspended(mut wmi_handle: *mut wmi_unified) -> bool {
    return (qdf_atomic_read((((&raw mut (*(wmi_handle)).is_target_suspended)) as *mut atomic_t))) != 0;
}

// source line 3840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_is_target_suspend_acked(mut wmi_handle: *mut wmi_unified) -> bool {
    return (qdf_atomic_read((((&raw mut (*(wmi_handle)).is_target_suspend_acked)) as *mut atomic_t))) != 0;
}

// source line 3847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_qmi_stats(mut wmi_handle: *mut wmi_unified, mut val: bool) {
    (*(wmi_handle)).is_qmi_stats_enabled = val;
}

// source line 3852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_is_qmi_stats_enabled(mut wmi_handle: *mut wmi_unified) -> bool {
    return (*(wmi_handle)).is_qmi_stats_enabled;
}

// source line 3858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_tag_crash_inject(mut wmi_handle: *mut wmi_unified, mut flag: bool) {
    (*(wmi_handle)).tag_crash_inject = flag;
}

// source line 3863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_is_wow_bus_suspended(mut wmi_handle: *mut wmi_unified, mut val: bool) {
    qdf_atomic_set((((&raw mut (*(wmi_handle)).is_wow_bus_suspended)) as *mut atomic_t), ((val) as i32));
}

// source line 3868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_set_tgt_assert(mut wmi_handle: *mut wmi_unified, mut val: bool) {
    (*(wmi_handle)).tgt_force_assert_enable = val;
}

// source line 3874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_stop(mut wmi_handle: *mut wmi_unified) -> i32 {
    qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"WMI Stop\0".as_ptr()) as *const u8));
    (*(wmi_handle)).wmi_stopinprogress = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 3883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_start(mut wmi_handle: *mut wmi_unified) -> i32 {
    qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"WMI Start\0".as_ptr()) as *const u8));
    (*(wmi_handle)).wmi_stopinprogress = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 3892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_is_blocked(mut wmi_handle: *mut wmi_unified) -> bool {
    return (!((!((*(wmi_handle)).wmi_stopinprogress))));
}

// source line 3898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_flush_endpoint(mut wmi_handle: *mut wmi_unified) {
    htc_flush_endpoint((*(wmi_handle)).htc_handle, (*(wmi_handle)).wmi_endpoint_id, (0 as u16));
}

// source line 3905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_get_endpoint(mut wmi_handle: *mut wmi_unified) -> i32 {
    return (*(wmi_handle)).wmi_endpoint_id;
}

// source line 3910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_pdev_id_conversion_enable(mut wmi_handle: *mut wmi_unified, mut pdev_id_map: *mut u32, mut size: u8) {
    if (((*(wmi_handle)).target_type) == ((0 as u32))) {
        (((*((*(wmi_handle)).ops)).wmi_pdev_id_conversion_enable).unwrap_unchecked())(wmi_handle, pdev_id_map, size);
    }
}

// source line 3920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wmi_validate_handle(mut wmi_handle: *mut wmi_unified, mut func: *const u8) -> i32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle (via %s)\0".as_ptr()) as *const u8), ((b"__wmi_validate_handle\0".as_ptr()) as *const u8), func);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

