// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum ipcmem_host_type
pub const IPCMEM_APPS: u32 = 0 as u32;
pub const IPCMEM_CAM1: u32 = 1 as u32;
pub const IPCMEM_LPASS: u32 = 2 as u32;
pub const IPCMEM_SLPI: u32 = 3 as u32;
pub const IPCMEM_SOCCP: u32 = 4 as u32;
pub const IPCMEM_CDSP: u32 = 5 as u32;
pub const IPCMEM_CVP: u32 = 6 as u32;
pub const IPCMEM_CAM: u32 = 7 as u32;
pub const IPCMEM_VPU: u32 = 8 as u32;
pub const IPCMEM_NUM_HOSTS: u32 = 9 as u32;
pub const IPCMEM_GLOBAL_HOST: u32 = 254 as u32;
pub const IPCMEM_INVALID_HOST: u32 = 255 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ac412c9bac1e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ac412c9bac1e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ac412c9bac1e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ac412c9bac1e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d54131c9299b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d54131c9299b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d54131c9299b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d54131c9299b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d54131e61001 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d54131e61001 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d54131e61001>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d54131e61001>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 640],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 56],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_3: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];
const _: [(); 776] = [(); core::mem::offset_of!(device, release)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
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

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_partition_header {
    pub partition_type: u32, // offset=0
    pub region_offset: u32, // offset=4
    pub region_size: u32, // offset=8
}
unsafe impl Sync for global_partition_header {}
const _: [(); 12] = [(); core::mem::size_of::<global_partition_header>()];
const _: [(); 4] = [(); core::mem::align_of::<global_partition_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(global_partition_header, partition_type)];
const _: [(); 4] = [(); core::mem::offset_of!(global_partition_header, region_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(global_partition_header, region_size)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_region_info {
    pub virt_base: *mut core::ffi::c_void, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for global_region_info {}
const _: [(); 16] = [(); core::mem::size_of::<global_region_info>()];
const _: [(); 8] = [(); core::mem::align_of::<global_region_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(global_region_info, virt_base)];
const _: [(); 8] = [(); core::mem::offset_of!(global_region_info, size)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwspinlock { _opaque: [u8; 0] }
unsafe impl Sync for hwspinlock {}

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_api_list {
    pub init: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub register_client: Option<unsafe extern "C" fn(Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, *mut core::ffi::c_void) -> i32>, // offset=8
    pub register_test_client: Option<unsafe extern "C" fn(Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, *mut core::ffi::c_void) -> i32>, // offset=16
    pub msg_send: Option<unsafe extern "C" fn(i32, u64) -> i32>, // offset=24
    pub test_msg_send: Option<unsafe extern "C" fn(i32, u64) -> i32>, // offset=32
    pub partition_info: Option<unsafe extern "C" fn(*mut global_region_info) -> i32>, // offset=40
    pub recover: Option<unsafe extern "C" fn(u32)>, // offset=48
}
unsafe impl Sync for ipclite_api_list {}
const _: [(); 56] = [(); core::mem::size_of::<ipclite_api_list>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_api_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_api_list, init)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_api_list, register_client)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_api_list, register_test_client)];
const _: [(); 24] = [(); core::mem::offset_of!(ipclite_api_list, msg_send)];
const _: [(); 32] = [(); core::mem::offset_of!(ipclite_api_list, test_msg_send)];
const _: [(); 40] = [(); core::mem::offset_of!(ipclite_api_list, partition_info)];
const _: [(); 48] = [(); core::mem::offset_of!(ipclite_api_list, recover)];

// module-local | clang sizeof=704 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_channel {
    pub remote_pid: u32, // offset=0
    _pad_0: [u8; 4],
    pub tx_fifo: *mut ipclite_fifo, // offset=8
    pub rx_fifo: *mut ipclite_fifo, // offset=16
    pub tx_lock: spinlock, // offset=24
    _pad_1: [u8; 4],
    pub irq_info: [ipclite_irq_info; 6], // offset=32
    pub client: ipclite_client, // offset=656
    pub channel_version: u32, // offset=680
    pub version_finalised: u32, // offset=684
    pub gstatus_ptr: *mut u32, // offset=688
    pub status: u32, // offset=696
    _pad_2: [u8; 4],
}
unsafe impl Sync for ipclite_channel {}
const _: [(); 704] = [(); core::mem::size_of::<ipclite_channel>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_channel, remote_pid)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_channel, tx_fifo)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_channel, rx_fifo)];
const _: [(); 24] = [(); core::mem::offset_of!(ipclite_channel, tx_lock)];
const _: [(); 32] = [(); core::mem::offset_of!(ipclite_channel, irq_info)];
const _: [(); 656] = [(); core::mem::offset_of!(ipclite_channel, client)];
const _: [(); 680] = [(); core::mem::offset_of!(ipclite_channel, channel_version)];
const _: [(); 684] = [(); core::mem::offset_of!(ipclite_channel, version_finalised)];
const _: [(); 688] = [(); core::mem::offset_of!(ipclite_channel, gstatus_ptr)];
const _: [(); 696] = [(); core::mem::offset_of!(ipclite_channel, status)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_client {
    pub callback: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, // offset=0
    pub priv_data: *mut core::ffi::c_void, // offset=8
    pub reg_complete: i32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipclite_client {}
const _: [(); 24] = [(); core::mem::size_of::<ipclite_client>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_client, callback)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_client, priv_data)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_client, reg_complete)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_debug_info {
    pub debug_version: u32, // offset=0
    pub debug_level: u32, // offset=4
    pub debug_control: u32, // offset=8
    pub debug_dump: u32, // offset=12
    pub debug_log_index: u32, // offset=16
}
unsafe impl Sync for ipclite_debug_info {}
const _: [(); 20] = [(); core::mem::size_of::<ipclite_debug_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipclite_debug_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_debug_info, debug_version)];
const _: [(); 4] = [(); core::mem::offset_of!(ipclite_debug_info, debug_level)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_debug_info, debug_control)];
const _: [(); 12] = [(); core::mem::offset_of!(ipclite_debug_info, debug_dump)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_debug_info, debug_log_index)];

// module-local | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_debug_info_host {
    pub numsig_sent: u32, // offset=0
    pub numsig_recv: u32, // offset=4
    pub tx_wr_index: u32, // offset=8
    pub tx_rd_index: u32, // offset=12
    pub rx_wr_index: u32, // offset=16
    pub rx_rd_index: u32, // offset=20
    pub num_intr: u32, // offset=24
    pub prev_tx_wr_index: [u32; 2], // offset=28
    pub prev_tx_rd_index: [u32; 2], // offset=36
    pub prev_rx_wr_index: [u32; 2], // offset=44
    pub prev_rx_rd_index: [u32; 2], // offset=52
}
unsafe impl Sync for ipclite_debug_info_host {}
const _: [(); 60] = [(); core::mem::size_of::<ipclite_debug_info_host>()];
const _: [(); 4] = [(); core::mem::align_of::<ipclite_debug_info_host>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_debug_info_host, numsig_sent)];
const _: [(); 4] = [(); core::mem::offset_of!(ipclite_debug_info_host, numsig_recv)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_debug_info_host, tx_wr_index)];
const _: [(); 12] = [(); core::mem::offset_of!(ipclite_debug_info_host, tx_rd_index)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_debug_info_host, rx_wr_index)];
const _: [(); 20] = [(); core::mem::offset_of!(ipclite_debug_info_host, rx_rd_index)];
const _: [(); 24] = [(); core::mem::offset_of!(ipclite_debug_info_host, num_intr)];
const _: [(); 28] = [(); core::mem::offset_of!(ipclite_debug_info_host, prev_tx_wr_index)];
const _: [(); 36] = [(); core::mem::offset_of!(ipclite_debug_info_host, prev_tx_rd_index)];
const _: [(); 44] = [(); core::mem::offset_of!(ipclite_debug_info_host, prev_rx_wr_index)];
const _: [(); 52] = [(); core::mem::offset_of!(ipclite_debug_info_host, prev_rx_rd_index)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_debug_info_overall {
    pub total_numsig_sent: u32, // offset=0
    pub total_numsig_recv: u32, // offset=4
    pub last_sent_host_id: u32, // offset=8
    pub last_recv_host_id: u32, // offset=12
    pub last_sigid_sent: u32, // offset=16
    pub last_sigid_recv: u32, // offset=20
}
unsafe impl Sync for ipclite_debug_info_overall {}
const _: [(); 24] = [(); core::mem::size_of::<ipclite_debug_info_overall>()];
const _: [(); 4] = [(); core::mem::align_of::<ipclite_debug_info_overall>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_debug_info_overall, total_numsig_sent)];
const _: [(); 4] = [(); core::mem::offset_of!(ipclite_debug_info_overall, total_numsig_recv)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_debug_info_overall, last_sent_host_id)];
const _: [(); 12] = [(); core::mem::offset_of!(ipclite_debug_info_overall, last_recv_host_id)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_debug_info_overall, last_sigid_sent)];
const _: [(); 20] = [(); core::mem::offset_of!(ipclite_debug_info_overall, last_sigid_recv)];

// module-local | clang sizeof=51200 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_debug_inmem_buf {
    pub IPCLITELog: [[u8; 100]; 512], // offset=0
}
unsafe impl Sync for ipclite_debug_inmem_buf {}
const _: [(); 51200] = [(); core::mem::size_of::<ipclite_debug_inmem_buf>()];
const _: [(); 1] = [(); core::mem::align_of::<ipclite_debug_inmem_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_debug_inmem_buf, IPCLITELog)];

// module-local | clang sizeof=564 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_debug_struct {
    pub dbg_info_overall: ipclite_debug_info_overall, // offset=0
    pub dbg_info_host: [ipclite_debug_info_host; 9], // offset=24
}
unsafe impl Sync for ipclite_debug_struct {}
const _: [(); 564] = [(); core::mem::size_of::<ipclite_debug_struct>()];
const _: [(); 4] = [(); core::mem::align_of::<ipclite_debug_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_debug_struct, dbg_info_overall)];
const _: [(); 24] = [(); core::mem::offset_of!(ipclite_debug_struct, dbg_info_host)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_fifo {
    pub length: u32, // offset=0
    _pad_0: [u8; 4],
    pub tail: *mut u32, // offset=8
    pub head: *mut u32, // offset=16
    pub fifo: *mut core::ffi::c_void, // offset=24
    pub avail: Option<unsafe extern "C" fn(*mut ipclite_fifo) -> u64>, // offset=32
    pub peak: Option<unsafe extern "C" fn(*mut ipclite_fifo, *mut core::ffi::c_void, u64)>, // offset=40
    pub advance: Option<unsafe extern "C" fn(*mut ipclite_fifo, u64, u32)>, // offset=48
    pub write: Option<unsafe extern "C" fn(*mut ipclite_fifo, *const core::ffi::c_void, u64, u32, u32)>, // offset=56
    pub reset: Option<unsafe extern "C" fn(*mut ipclite_fifo)>, // offset=64
}
unsafe impl Sync for ipclite_fifo {}
const _: [(); 72] = [(); core::mem::size_of::<ipclite_fifo>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_fifo>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_fifo, length)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_fifo, tail)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_fifo, head)];
const _: [(); 24] = [(); core::mem::offset_of!(ipclite_fifo, fifo)];
const _: [(); 32] = [(); core::mem::offset_of!(ipclite_fifo, avail)];
const _: [(); 40] = [(); core::mem::offset_of!(ipclite_fifo, peak)];
const _: [(); 48] = [(); core::mem::offset_of!(ipclite_fifo, advance)];
const _: [(); 56] = [(); core::mem::offset_of!(ipclite_fifo, write)];
const _: [(); 64] = [(); core::mem::offset_of!(ipclite_fifo, reset)];

// module-local | clang sizeof=6440 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_info {
    pub dev: *mut device, // offset=0
    pub channel: [ipclite_channel; 9], // offset=8
    pub ipcmem: ipclite_mem, // offset=6344
    pub hwlock: *mut hwspinlock, // offset=6424
    pub hw_mutex_flags: u64, // offset=6432
}
unsafe impl Sync for ipclite_info {}
const _: [(); 6440] = [(); core::mem::size_of::<ipclite_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_info, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_info, channel)];
const _: [(); 6344] = [(); core::mem::offset_of!(ipclite_info, ipcmem)];
const _: [(); 6424] = [(); core::mem::offset_of!(ipclite_info, hwlock)];
const _: [(); 6432] = [(); core::mem::offset_of!(ipclite_info, hw_mutex_flags)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_irq_info {
    pub mbox_client: mbox_client, // offset=0
    pub mbox_chan: *mut mbox_chan, // offset=56
    pub irq: i32, // offset=64
    pub signal_id: i32, // offset=68
    pub irqname: [u8; 32], // offset=72
}
unsafe impl Sync for ipclite_irq_info {}
const _: [(); 104] = [(); core::mem::size_of::<ipclite_irq_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_irq_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_irq_info, mbox_client)];
const _: [(); 56] = [(); core::mem::offset_of!(ipclite_irq_info, mbox_chan)];
const _: [(); 64] = [(); core::mem::offset_of!(ipclite_irq_info, irq)];
const _: [(); 68] = [(); core::mem::offset_of!(ipclite_irq_info, signal_id)];
const _: [(); 72] = [(); core::mem::offset_of!(ipclite_irq_info, irqname)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_mem {
    pub toc: *mut ipcmem_toc, // offset=0
    pub toc_data: ipcmem_toc_data, // offset=8
    pub mem: ipcmem_region, // offset=40
    pub global_partition: *mut ipcmem_global_partition, // offset=64
    pub partition: *mut *mut ipcmem_partition, // offset=72
}
unsafe impl Sync for ipclite_mem {}
const _: [(); 80] = [(); core::mem::size_of::<ipclite_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_mem, toc)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_mem, toc_data)];
const _: [(); 40] = [(); core::mem::offset_of!(ipclite_mem, mem)];
const _: [(); 64] = [(); core::mem::offset_of!(ipclite_mem, global_partition)];
const _: [(); 72] = [(); core::mem::offset_of!(ipclite_mem, partition)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_global_partition {
    pub hdr: global_partition_header, // offset=0
}
unsafe impl Sync for ipcmem_global_partition {}
const _: [(); 12] = [(); core::mem::size_of::<ipcmem_global_partition>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_global_partition>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_global_partition, hdr)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_host_info {
    pub hwlock_owner: u32, // offset=0
    pub configured_host: u32, // offset=4
}
unsafe impl Sync for ipcmem_host_info {}
const _: [(); 8] = [(); core::mem::size_of::<ipcmem_host_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_host_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_host_info, hwlock_owner)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_host_info, configured_host)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_offsets {
    pub host_info: u32, // offset=0
    pub global_entry: u32, // offset=4
    pub partition_info: u32, // offset=8
    pub partition_entry: u32, // offset=12
    pub debug: u32, // offset=16
    pub reserved: u32, // offset=20
}
unsafe impl Sync for ipcmem_offsets {}
const _: [(); 24] = [(); core::mem::size_of::<ipcmem_offsets>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_offsets>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_offsets, host_info)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_offsets, global_entry)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_offsets, partition_info)];
const _: [(); 12] = [(); core::mem::offset_of!(ipcmem_offsets, partition_entry)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_offsets, debug)];
const _: [(); 20] = [(); core::mem::offset_of!(ipcmem_offsets, reserved)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_partition {
    pub hdr: ipcmem_partition_header, // offset=0
}
unsafe impl Sync for ipcmem_partition {}
const _: [(); 32] = [(); core::mem::size_of::<ipcmem_partition>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_partition>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_partition, hdr)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_partition_entry {
    pub base_offset: u32, // offset=0
    pub size: u32, // offset=4
    pub flags: u32, // offset=8
    pub host0: u32, // offset=12
    pub host1: u32, // offset=16
    pub reserved: u32, // offset=20
}
unsafe impl Sync for ipcmem_partition_entry {}
const _: [(); 24] = [(); core::mem::size_of::<ipcmem_partition_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_partition_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_partition_entry, base_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_partition_entry, size)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_partition_entry, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(ipcmem_partition_entry, host0)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_partition_entry, host1)];
const _: [(); 20] = [(); core::mem::offset_of!(ipcmem_partition_entry, reserved)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_partition_header {
    pub r#type: u32, // offset=0
    pub desc_offset: u32, // offset=4
    pub desc_size: u32, // offset=8
    pub fifo0_offset: u32, // offset=12
    pub fifo0_size: u32, // offset=16
    pub fifo1_offset: u32, // offset=20
    pub fifo1_size: u32, // offset=24
    pub status: u32, // offset=28
}
unsafe impl Sync for ipcmem_partition_header {}
const _: [(); 32] = [(); core::mem::size_of::<ipcmem_partition_header>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_partition_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_partition_header, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_partition_header, desc_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_partition_header, desc_size)];
const _: [(); 12] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo0_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo0_size)];
const _: [(); 20] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo1_offset)];
const _: [(); 24] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo1_size)];
const _: [(); 28] = [(); core::mem::offset_of!(ipcmem_partition_header, status)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_partition_info {
    pub num_entries: u32, // offset=0
    pub entry_size: u32, // offset=4
}
unsafe impl Sync for ipcmem_partition_info {}
const _: [(); 8] = [(); core::mem::size_of::<ipcmem_partition_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_partition_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_partition_info, num_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_partition_info, entry_size)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_region {
    pub aux_base: u64, // offset=0
    pub virt_base: *mut core::ffi::c_void, // offset=8
    pub size: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipcmem_region {}
const _: [(); 24] = [(); core::mem::size_of::<ipcmem_region>()];
const _: [(); 8] = [(); core::mem::align_of::<ipcmem_region>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_region, aux_base)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_region, virt_base)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_region, size)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_toc {
    pub hdr: ipcmem_toc_header, // offset=0
    pub offsets: ipcmem_offsets, // offset=48
}
unsafe impl Sync for ipcmem_toc {}
const _: [(); 72] = [(); core::mem::size_of::<ipcmem_toc>()];
const _: [(); 8] = [(); core::mem::align_of::<ipcmem_toc>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_toc, hdr)];
const _: [(); 48] = [(); core::mem::offset_of!(ipcmem_toc, offsets)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_toc_data {
    pub host_info: *mut ipcmem_host_info, // offset=0
    pub global_entry: *mut ipcmem_partition_entry, // offset=8
    pub partition_info: *mut ipcmem_partition_info, // offset=16
    pub partition_entry: *mut ipcmem_partition_entry, // offset=24
}
unsafe impl Sync for ipcmem_toc_data {}
const _: [(); 32] = [(); core::mem::size_of::<ipcmem_toc_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ipcmem_toc_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_toc_data, host_info)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_toc_data, global_entry)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_toc_data, partition_info)];
const _: [(); 24] = [(); core::mem::offset_of!(ipcmem_toc_data, partition_entry)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_toc_header {
    pub magic_number: u32, // offset=0
    pub init_done: u32, // offset=4
    pub major_version: u32, // offset=8
    pub minor_version: u32, // offset=12
    pub feature_mask: u64, // offset=16
    pub reserved: [u32; 6], // offset=24
}
unsafe impl Sync for ipcmem_toc_header {}
const _: [(); 48] = [(); core::mem::size_of::<ipcmem_toc_header>()];
const _: [(); 8] = [(); core::mem::align_of::<ipcmem_toc_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_toc_header, magic_number)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_toc_header, init_done)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_toc_header, major_version)];
const _: [(); 12] = [(); core::mem::offset_of!(ipcmem_toc_header, minor_version)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_toc_header, feature_mask)];
const _: [(); 24] = [(); core::mem::offset_of!(ipcmem_toc_header, reserved)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mbox_chan {
    _pad_0: [u8; 256],
}
unsafe impl Sync for mbox_chan {}
const _: [(); 256] = [(); core::mem::size_of::<mbox_chan>()];
const _: [(); 8] = [(); core::mem::align_of::<mbox_chan>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mbox_client {
    pub dev: *mut device, // offset=0
    _pad_0: [u8; 16],
    pub knows_txdone: bool, // offset=24
    _pad_1: [u8; 31],
}
unsafe impl Sync for mbox_client {}
const _: [(); 56] = [(); core::mem::size_of::<mbox_client>()];
const _: [(); 8] = [(); core::mem::align_of::<mbox_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(mbox_client, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(mbox_client, knows_txdone)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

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
    _pad_0: [u8; 32],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spinlock {
    pub rlock: raw_spinlock, // offset=0
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spinlock, rlock)];

