// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct apm_cmd_rsp_get_spf_status_t {
    pub status: u32, // offset=0
}
unsafe impl Sync for apm_cmd_rsp_get_spf_status_t {}
const _: [(); 4] = [(); core::mem::size_of::<apm_cmd_rsp_get_spf_status_t>()];
const _: [(); 4] = [(); core::mem::align_of::<apm_cmd_rsp_get_spf_status_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(apm_cmd_rsp_get_spf_status_t, status)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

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
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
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

// kernel-abi | clang sizeof=888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 64],
}
unsafe impl Sync for gpr_device {}
const _: [(); 888] = [(); core::mem::size_of::<gpr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_device, dev)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_driver {
    pub probe: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut gpr_device, *mut core::ffi::c_void) -> i32>, // offset=16
    pub driver: device_driver, // offset=24
    _pad_0: [u8; 8],
}
unsafe impl Sync for gpr_driver {}
const _: [(); 184] = [(); core::mem::size_of::<gpr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr_driver, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(gpr_driver, driver)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gpr_hdr {
    pub header: u32, // offset=0
    pub dst_domain_id: u8, // offset=4
    pub src_domain_id: u8, // offset=5
    _pad_0: [u8; 2],
    pub src_port: u32, // offset=8
    pub dst_port: u32, // offset=12
    _pad_1: [u8; 4],
    pub opcode: u32, // offset=20
}
unsafe impl Sync for gpr_hdr {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_hdr, header)];
const _: [(); 4] = [(); core::mem::offset_of!(gpr_hdr, dst_domain_id)];
const _: [(); 5] = [(); core::mem::offset_of!(gpr_hdr, src_domain_id)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_hdr, src_port)];
const _: [(); 12] = [(); core::mem::offset_of!(gpr_hdr, dst_port)];
const _: [(); 20] = [(); core::mem::offset_of!(gpr_hdr, opcode)];

// kernel-abi | clang sizeof=24 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_pkt {
    pub hdr: gpr_hdr, // offset=0
}
unsafe impl Sync for gpr_pkt {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_pkt>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_pkt>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_pkt, hdr)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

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

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spf_cmd_basic_rsp {
    pub opcode: u32, // offset=0
    pub status: i32, // offset=4
}
unsafe impl Sync for spf_cmd_basic_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<spf_cmd_basic_rsp>()];
const _: [(); 4] = [(); core::mem::align_of::<spf_cmd_basic_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(spf_cmd_basic_rsp, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(spf_cmd_basic_rsp, status)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spf_core {
    pub adev: *mut gpr_device, // offset=0
    pub wait: wait_queue_head, // offset=8
    pub lock: mutex, // offset=32
    pub resp_received: bool, // offset=56
    _pad_0: [u8; 3],
    pub status: i32, // offset=60
}
unsafe impl Sync for spf_core {}
const _: [(); 64] = [(); core::mem::size_of::<spf_core>()];
const _: [(); 8] = [(); core::mem::align_of::<spf_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(spf_core, adev)];
const _: [(); 8] = [(); core::mem::offset_of!(spf_core, wait)];
const _: [(); 32] = [(); core::mem::offset_of!(spf_core, lock)];
const _: [(); 56] = [(); core::mem::offset_of!(spf_core, resp_received)];
const _: [(); 60] = [(); core::mem::offset_of!(spf_core, status)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spf_core_private {
    pub dev: *mut device, // offset=0
    pub lock: mutex, // offset=8
    pub spf_core_drv: *mut spf_core, // offset=32
    pub is_initial_boot: bool, // offset=40
    _pad_0: [u8; 7],
    pub add_chld_dev_work: work_struct, // offset=48
}
unsafe impl Sync for spf_core_private {}
const _: [(); 80] = [(); core::mem::size_of::<spf_core_private>()];
const _: [(); 8] = [(); core::mem::align_of::<spf_core_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(spf_core_private, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(spf_core_private, lock)];
const _: [(); 32] = [(); core::mem::offset_of!(spf_core_private, spf_core_drv)];
const _: [(); 40] = [(); core::mem::offset_of!(spf_core_private, is_initial_boot)];
const _: [(); 48] = [(); core::mem::offset_of!(spf_core_private, add_chld_dev_work)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 40],
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

