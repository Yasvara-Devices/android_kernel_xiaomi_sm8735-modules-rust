// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum probe_type
pub const PROBE_DEFAULT_STRATEGY: u32 = 0 as u32;
pub const PROBE_PREFER_ASYNCHRONOUS: u32 = 1 as u32;
pub const PROBE_FORCE_SYNCHRONOUS: u32 = 2 as u32;

// enum tzbsp_encr_info_for_log_chunks_idx_t
pub const BIG_LOG_CHUNK: u32 = 0 as u32;
pub const ENTIRE_LOG: u32 = 1 as u32;
pub const ERR_FATAL_LOG_CHUNK: u32 = 1 as u32;
pub const MAX_NUM_OF_CHUNKS: u32 = 2 as u32;

// enum tzdbg_stats_type
pub const TZDBG_BOOT: u32 = 0 as u32;
pub const TZDBG_RESET: u32 = 1 as u32;
pub const TZDBG_INTERRUPT: u32 = 2 as u32;
pub const TZDBG_VMID: u32 = 3 as u32;
pub const TZDBG_GENERAL: u32 = 4 as u32;
pub const TZDBG_LOG: u32 = 5 as u32;
pub const TZDBG_QSEE_LOG: u32 = 6 as u32;
pub const TZDBG_HYP_GENERAL: u32 = 7 as u32;
pub const TZDBG_HYP_LOG: u32 = 8 as u32;
pub const TZDBG_RM_LOG: u32 = 9 as u32;
pub const TZDBG_TME_LOG: u32 = 10 as u32;
pub const TZDBG_STATS_MAX: u32 = 11 as u32;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 712],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 28],
    pub probe_type: u32, // offset=36
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 36] = [(); core::mem::offset_of!(device_driver, probe_type)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct encrypted_log_info {
    pub paddr: u64, // offset=0
    pub vaddr: *mut core::ffi::c_void, // offset=8
    pub size: u64, // offset=16
    pub shmb_handle: u64, // offset=24
}
unsafe impl Sync for encrypted_log_info {}
const _: [(); 32] = [(); core::mem::size_of::<encrypted_log_info>()];
const _: [(); 8] = [(); core::mem::align_of::<encrypted_log_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(encrypted_log_info, paddr)];
const _: [(); 8] = [(); core::mem::offset_of!(encrypted_log_info, vaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(encrypted_log_info, size)];
const _: [(); 24] = [(); core::mem::offset_of!(encrypted_log_info, shmb_handle)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hypdbg_boot_info_t {
    pub warm_entry_cnt: u32, // offset=0
    pub warm_exit_cnt: u32, // offset=4
}
unsafe impl Sync for hypdbg_boot_info_t {}
const _: [(); 8] = [(); core::mem::size_of::<hypdbg_boot_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<hypdbg_boot_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(hypdbg_boot_info_t, warm_entry_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(hypdbg_boot_info_t, warm_exit_cnt)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hypdbg_log_pos_t {
    pub wrap: u16, // offset=0
    pub offset: u16, // offset=2
}
unsafe impl Sync for hypdbg_log_pos_t {}
const _: [(); 4] = [(); core::mem::size_of::<hypdbg_log_pos_t>()];
const _: [(); 2] = [(); core::mem::align_of::<hypdbg_log_pos_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(hypdbg_log_pos_t, wrap)];
const _: [(); 2] = [(); core::mem::offset_of!(hypdbg_log_pos_t, offset)];

// module-local | clang sizeof=88 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hypdbg_t {
    pub magic_num: u32, // offset=0
    pub cpu_count: u32, // offset=4
    pub ring_off: u32, // offset=8
    pub log_pos: hypdbg_log_pos_t, // offset=12
    pub log_len: u32, // offset=16
    pub s2_fault_counter: u32, // offset=20
    pub boot_info: [hypdbg_boot_info_t; 8], // offset=24
    pub log_buf_p: [u8; 0], // offset=88
}
unsafe impl Sync for hypdbg_t {}
const _: [(); 88] = [(); core::mem::size_of::<hypdbg_t>()];
const _: [(); 4] = [(); core::mem::align_of::<hypdbg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(hypdbg_t, magic_num)];
const _: [(); 4] = [(); core::mem::offset_of!(hypdbg_t, cpu_count)];
const _: [(); 8] = [(); core::mem::offset_of!(hypdbg_t, ring_off)];
const _: [(); 12] = [(); core::mem::offset_of!(hypdbg_t, log_pos)];
const _: [(); 16] = [(); core::mem::offset_of!(hypdbg_t, log_len)];
const _: [(); 20] = [(); core::mem::offset_of!(hypdbg_t, s2_fault_counter)];
const _: [(); 24] = [(); core::mem::offset_of!(hypdbg_t, boot_info)];
const _: [(); 88] = [(); core::mem::offset_of!(hypdbg_t, log_buf_p)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    pub proc_flags: u32, // offset=0
    _pad_0: [u8; 4],
    pub proc_open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=8
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 16],
    pub proc_lseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=40
    pub proc_release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=48
    _pad_2: [u8; 32],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(proc_ops, proc_flags)];
const _: [(); 8] = [(); core::mem::offset_of!(proc_ops, proc_open)];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];
const _: [(); 40] = [(); core::mem::offset_of!(proc_ops, proc_lseek)];
const _: [(); 48] = [(); core::mem::offset_of!(proc_ops, proc_release)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmdbg_log_hdr_t {
    pub write_idx: u32, // offset=0
    pub size: u32, // offset=4
}
unsafe impl Sync for rmdbg_log_hdr_t {}
const _: [(); 8] = [(); core::mem::size_of::<rmdbg_log_hdr_t>()];
const _: [(); 4] = [(); core::mem::align_of::<rmdbg_log_hdr_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmdbg_log_hdr_t, write_idx)];
const _: [(); 4] = [(); core::mem::offset_of!(rmdbg_log_hdr_t, size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmdbg_log_pos_t {
    pub read_idx: u32, // offset=0
    pub size: u32, // offset=4
}
unsafe impl Sync for rmdbg_log_pos_t {}
const _: [(); 8] = [(); core::mem::size_of::<rmdbg_log_pos_t>()];
const _: [(); 4] = [(); core::mem::align_of::<rmdbg_log_pos_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmdbg_log_pos_t, read_idx)];
const _: [(); 4] = [(); core::mem::offset_of!(rmdbg_log_pos_t, size)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 104],
    pub private: *mut core::ffi::c_void, // offset=104
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];
const _: [(); 104] = [(); core::mem::offset_of!(seq_file, private)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tme_log_pos {
    pub offset: u32, // offset=0
    _pad_0: [u8; 4],
    pub size: u64, // offset=8
}
unsafe impl Sync for tme_log_pos {}
const _: [(); 16] = [(); core::mem::size_of::<tme_log_pos>()];
const _: [(); 8] = [(); core::mem::align_of::<tme_log_pos>()];
const _: [(); 0] = [(); core::mem::offset_of!(tme_log_pos, offset)];
const _: [(); 8] = [(); core::mem::offset_of!(tme_log_pos, size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzbsp_diag_wakeup_info_t {
    pub HPPIR: u32, // offset=0
    pub AHPPIR: u32, // offset=4
}
unsafe impl Sync for tzbsp_diag_wakeup_info_t {}
const _: [(); 8] = [(); core::mem::size_of::<tzbsp_diag_wakeup_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzbsp_diag_wakeup_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzbsp_diag_wakeup_info_t, HPPIR)];
const _: [(); 4] = [(); core::mem::offset_of!(tzbsp_diag_wakeup_info_t, AHPPIR)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzbsp_encr_info_for_log_chunk_t {
    pub size_to_encr: u32, // offset=0
    pub nonce: [u8; 12], // offset=4
    pub tag: [u8; 16], // offset=16
}
unsafe impl Sync for tzbsp_encr_info_for_log_chunk_t {}
const _: [(); 32] = [(); core::mem::size_of::<tzbsp_encr_info_for_log_chunk_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzbsp_encr_info_for_log_chunk_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzbsp_encr_info_for_log_chunk_t, size_to_encr)];
const _: [(); 4] = [(); core::mem::offset_of!(tzbsp_encr_info_for_log_chunk_t, nonce)];
const _: [(); 16] = [(); core::mem::offset_of!(tzbsp_encr_info_for_log_chunk_t, tag)];

// module-local | clang sizeof=324 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzbsp_encr_info_t {
    pub num_of_chunks: u32, // offset=0
    pub chunks: [tzbsp_encr_info_for_log_chunk_t; 2], // offset=4
    pub key: [u8; 256], // offset=68
}
unsafe impl Sync for tzbsp_encr_info_t {}
const _: [(); 324] = [(); core::mem::size_of::<tzbsp_encr_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzbsp_encr_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzbsp_encr_info_t, num_of_chunks)];
const _: [(); 4] = [(); core::mem::offset_of!(tzbsp_encr_info_t, chunks)];
const _: [(); 68] = [(); core::mem::offset_of!(tzbsp_encr_info_t, key)];

// module-local | clang sizeof=300 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzbsp_encr_log_t {
    pub magic_num: u32, // offset=0
    pub version: u32, // offset=4
    pub encr_log_buff_size: u32, // offset=8
    pub wrap_count: u16, // offset=12
    pub key: [u8; 256], // offset=14
    pub nonce: [u8; 12], // offset=270
    pub tag: [u8; 16], // offset=282
    pub log_buf: [u8; 1], // offset=298
    _pad_0: [u8; 1],
}
unsafe impl Sync for tzbsp_encr_log_t {}
const _: [(); 300] = [(); core::mem::size_of::<tzbsp_encr_log_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzbsp_encr_log_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzbsp_encr_log_t, magic_num)];
const _: [(); 4] = [(); core::mem::offset_of!(tzbsp_encr_log_t, version)];
const _: [(); 8] = [(); core::mem::offset_of!(tzbsp_encr_log_t, encr_log_buff_size)];
const _: [(); 12] = [(); core::mem::offset_of!(tzbsp_encr_log_t, wrap_count)];
const _: [(); 14] = [(); core::mem::offset_of!(tzbsp_encr_log_t, key)];
const _: [(); 270] = [(); core::mem::offset_of!(tzbsp_encr_log_t, nonce)];
const _: [(); 282] = [(); core::mem::offset_of!(tzbsp_encr_log_t, tag)];
const _: [(); 298] = [(); core::mem::offset_of!(tzbsp_encr_log_t, log_buf)];

// module-local | clang sizeof=592 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg {
    pub virt_iobase: *mut core::ffi::c_void, // offset=0
    pub hyp_virt_iobase: *mut core::ffi::c_void, // offset=8
    pub rmlog_virt_iobase: *mut core::ffi::c_void, // offset=16
    pub tmelog_virt_iobase: *mut core::ffi::c_void, // offset=24
    pub diag_buf: *mut tzdbg_t, // offset=32
    pub hyp_diag_buf: *mut hypdbg_t, // offset=40
    pub rm_diag_buf: *mut u8, // offset=48
    pub tme_buf: *mut u8, // offset=56
    pub disp_buf: *mut u8, // offset=64
    pub debug_tz: [i32; 11], // offset=72
    _pad_0: [u8; 4],
    pub stat: [tzdbg_stat; 11], // offset=120
    pub hyp_debug_rw_buf_size: u32, // offset=560
    pub rmlog_rw_buf_size: u32, // offset=564
    pub is_hyplog_enabled: bool, // offset=568
    _pad_1: [u8; 3],
    pub tz_version: u32, // offset=572
    pub is_encrypted_log_enabled: bool, // offset=576
    pub is_enlarged_buf: bool, // offset=577
    pub is_full_encrypted_tz_logs_supported: bool, // offset=578
    pub is_full_encrypted_tz_logs_enabled: bool, // offset=579
    pub tz_diag_minor_version: i32, // offset=580
    pub tz_diag_major_version: i32, // offset=584
    _pad_2: [u8; 4],
}
unsafe impl Sync for tzdbg {}
const _: [(); 592] = [(); core::mem::size_of::<tzdbg>()];
const _: [(); 8] = [(); core::mem::align_of::<tzdbg>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg, virt_iobase)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg, hyp_virt_iobase)];
const _: [(); 16] = [(); core::mem::offset_of!(tzdbg, rmlog_virt_iobase)];
const _: [(); 24] = [(); core::mem::offset_of!(tzdbg, tmelog_virt_iobase)];
const _: [(); 32] = [(); core::mem::offset_of!(tzdbg, diag_buf)];
const _: [(); 40] = [(); core::mem::offset_of!(tzdbg, hyp_diag_buf)];
const _: [(); 48] = [(); core::mem::offset_of!(tzdbg, rm_diag_buf)];
const _: [(); 56] = [(); core::mem::offset_of!(tzdbg, tme_buf)];
const _: [(); 64] = [(); core::mem::offset_of!(tzdbg, disp_buf)];
const _: [(); 72] = [(); core::mem::offset_of!(tzdbg, debug_tz)];
const _: [(); 120] = [(); core::mem::offset_of!(tzdbg, stat)];
const _: [(); 560] = [(); core::mem::offset_of!(tzdbg, hyp_debug_rw_buf_size)];
const _: [(); 564] = [(); core::mem::offset_of!(tzdbg, rmlog_rw_buf_size)];
const _: [(); 568] = [(); core::mem::offset_of!(tzdbg, is_hyplog_enabled)];
const _: [(); 572] = [(); core::mem::offset_of!(tzdbg, tz_version)];
const _: [(); 576] = [(); core::mem::offset_of!(tzdbg, is_encrypted_log_enabled)];
const _: [(); 577] = [(); core::mem::offset_of!(tzdbg, is_enlarged_buf)];
const _: [(); 578] = [(); core::mem::offset_of!(tzdbg, is_full_encrypted_tz_logs_supported)];
const _: [(); 579] = [(); core::mem::offset_of!(tzdbg, is_full_encrypted_tz_logs_enabled)];
const _: [(); 580] = [(); core::mem::offset_of!(tzdbg, tz_diag_minor_version)];
const _: [(); 584] = [(); core::mem::offset_of!(tzdbg, tz_diag_major_version)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_boot_info64_t {
    pub wb_entry_cnt: u32, // offset=0
    pub wb_exit_cnt: u32, // offset=4
    pub pc_entry_cnt: u32, // offset=8
    pub pc_exit_cnt: u32, // offset=12
    pub psci_entry_cnt: u32, // offset=16
    pub psci_exit_cnt: u32, // offset=20
    pub warm_jmp_addr: u64, // offset=24
    pub warm_jmp_instr: u32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for tzdbg_boot_info64_t {}
const _: [(); 40] = [(); core::mem::size_of::<tzdbg_boot_info64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<tzdbg_boot_info64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, wb_entry_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, wb_exit_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, pc_entry_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, pc_exit_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, psci_entry_cnt)];
const _: [(); 20] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, psci_exit_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, warm_jmp_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(tzdbg_boot_info64_t, warm_jmp_instr)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_boot_info_t {
    pub wb_entry_cnt: u32, // offset=0
    pub wb_exit_cnt: u32, // offset=4
    pub pc_entry_cnt: u32, // offset=8
    pub pc_exit_cnt: u32, // offset=12
    pub warm_jmp_addr: u32, // offset=16
    pub spare: u32, // offset=20
}
unsafe impl Sync for tzdbg_boot_info_t {}
const _: [(); 24] = [(); core::mem::size_of::<tzdbg_boot_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzdbg_boot_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_boot_info_t, wb_entry_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_boot_info_t, wb_exit_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_boot_info_t, pc_entry_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(tzdbg_boot_info_t, pc_exit_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(tzdbg_boot_info_t, warm_jmp_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(tzdbg_boot_info_t, spare)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_int_t {
    pub int_info: u16, // offset=0
    pub avail: u8, // offset=2
    pub spare: u8, // offset=3
    pub int_num: u32, // offset=4
    pub int_desc: [u8; 16], // offset=8
    pub int_count: [u64; 8], // offset=24
}
unsafe impl Sync for tzdbg_int_t {}
const _: [(); 88] = [(); core::mem::size_of::<tzdbg_int_t>()];
const _: [(); 8] = [(); core::mem::align_of::<tzdbg_int_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_int_t, int_info)];
const _: [(); 2] = [(); core::mem::offset_of!(tzdbg_int_t, avail)];
const _: [(); 3] = [(); core::mem::offset_of!(tzdbg_int_t, spare)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_int_t, int_num)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_int_t, int_desc)];
const _: [(); 24] = [(); core::mem::offset_of!(tzdbg_int_t, int_count)];

// module-local | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_int_t_tz40 {
    pub int_info: u16, // offset=0
    pub avail: u8, // offset=2
    pub spare: u8, // offset=3
    pub int_num: u32, // offset=4
    pub int_desc: [u8; 16], // offset=8
    pub int_count: [u32; 8], // offset=24
}
unsafe impl Sync for tzdbg_int_t_tz40 {}
const _: [(); 56] = [(); core::mem::size_of::<tzdbg_int_t_tz40>()];
const _: [(); 4] = [(); core::mem::align_of::<tzdbg_int_t_tz40>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_int_t_tz40, int_info)];
const _: [(); 2] = [(); core::mem::offset_of!(tzdbg_int_t_tz40, avail)];
const _: [(); 3] = [(); core::mem::offset_of!(tzdbg_int_t_tz40, spare)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_int_t_tz40, int_num)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_int_t_tz40, int_desc)];
const _: [(); 24] = [(); core::mem::offset_of!(tzdbg_int_t_tz40, int_count)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_log_pos_t {
    pub wrap: u16, // offset=0
    pub offset: u16, // offset=2
}
unsafe impl Sync for tzdbg_log_pos_t {}
const _: [(); 4] = [(); core::mem::size_of::<tzdbg_log_pos_t>()];
const _: [(); 2] = [(); core::mem::align_of::<tzdbg_log_pos_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_log_pos_t, wrap)];
const _: [(); 2] = [(); core::mem::offset_of!(tzdbg_log_pos_t, offset)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_log_pos_v2_t {
    pub wrap: u32, // offset=0
    pub offset: u32, // offset=4
}
unsafe impl Sync for tzdbg_log_pos_v2_t {}
const _: [(); 8] = [(); core::mem::size_of::<tzdbg_log_pos_v2_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzdbg_log_pos_v2_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_log_pos_v2_t, wrap)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_log_pos_v2_t, offset)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_log_t {
    pub log_pos: tzdbg_log_pos_t, // offset=0
    pub log_buf: [u8; 0], // offset=4
}
unsafe impl Sync for tzdbg_log_t {}
const _: [(); 4] = [(); core::mem::size_of::<tzdbg_log_t>()];
const _: [(); 2] = [(); core::mem::align_of::<tzdbg_log_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_log_t, log_pos)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_log_t, log_buf)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_log_v2_t {
    pub log_pos: tzdbg_log_pos_v2_t, // offset=0
    pub log_buf: [u8; 0], // offset=8
}
unsafe impl Sync for tzdbg_log_v2_t {}
const _: [(); 8] = [(); core::mem::size_of::<tzdbg_log_v2_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzdbg_log_v2_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_log_v2_t, log_pos)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_log_v2_t, log_buf)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_reset_info_t {
    pub reset_type: u32, // offset=0
    pub reset_cnt: u32, // offset=4
}
unsafe impl Sync for tzdbg_reset_info_t {}
const _: [(); 8] = [(); core::mem::size_of::<tzdbg_reset_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<tzdbg_reset_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_reset_info_t, reset_type)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_reset_info_t, reset_cnt)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_stat {
    pub display_len: u64, // offset=0
    pub display_offset: u64, // offset=8
    pub name: *mut u8, // offset=16
    pub data: *mut u8, // offset=24
    pub avail: bool, // offset=32
    _pad_0: [u8; 7],
}
unsafe impl Sync for tzdbg_stat {}
const _: [(); 40] = [(); core::mem::size_of::<tzdbg_stat>()];
const _: [(); 8] = [(); core::mem::align_of::<tzdbg_stat>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_stat, display_len)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_stat, display_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(tzdbg_stat, name)];
const _: [(); 24] = [(); core::mem::offset_of!(tzdbg_stat, data)];
const _: [(); 32] = [(); core::mem::offset_of!(tzdbg_stat, avail)];

// module-local | clang sizeof=3648 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct tzdbg_t {
    pub magic_num: u32, // offset=0
    pub version: u32, // offset=4
    pub cpu_count: u32, // offset=8
    pub vmid_info_off: u32, // offset=12
    pub boot_info_off: u32, // offset=16
    pub reset_info_off: u32, // offset=20
    pub int_info_off: u32, // offset=24
    pub ring_off: u32, // offset=28
    pub ring_len: u32, // offset=32
    pub wakeup_info_off: u32, // offset=36
    _pad_0: [u8; 3600],
    pub ring_buffer: tzdbg_log_t, // offset=3640
    _pad_1: [u8; 4],
}
unsafe impl Sync for tzdbg_t {}
const _: [(); 3648] = [(); core::mem::size_of::<tzdbg_t>()];
const _: [(); 8] = [(); core::mem::align_of::<tzdbg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_t, magic_num)];
const _: [(); 4] = [(); core::mem::offset_of!(tzdbg_t, version)];
const _: [(); 8] = [(); core::mem::offset_of!(tzdbg_t, cpu_count)];
const _: [(); 12] = [(); core::mem::offset_of!(tzdbg_t, vmid_info_off)];
const _: [(); 16] = [(); core::mem::offset_of!(tzdbg_t, boot_info_off)];
const _: [(); 20] = [(); core::mem::offset_of!(tzdbg_t, reset_info_off)];
const _: [(); 24] = [(); core::mem::offset_of!(tzdbg_t, int_info_off)];
const _: [(); 28] = [(); core::mem::offset_of!(tzdbg_t, ring_off)];
const _: [(); 32] = [(); core::mem::offset_of!(tzdbg_t, ring_len)];
const _: [(); 36] = [(); core::mem::offset_of!(tzdbg_t, wakeup_info_off)];
const _: [(); 3640] = [(); core::mem::offset_of!(tzdbg_t, ring_buffer)];

// module-local | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzdbg_vmid_t {
    pub vmid: u8, // offset=0
    pub desc: [u8; 7], // offset=1
}
unsafe impl Sync for tzdbg_vmid_t {}
const _: [(); 8] = [(); core::mem::size_of::<tzdbg_vmid_t>()];
const _: [(); 1] = [(); core::mem::align_of::<tzdbg_vmid_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzdbg_vmid_t, vmid)];
const _: [(); 1] = [(); core::mem::offset_of!(tzdbg_vmid_t, desc)];

