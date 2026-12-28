// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum regmap_endian
pub const REGMAP_ENDIAN_DEFAULT: u32 = 0 as u32;
pub const REGMAP_ENDIAN_BIG: u32 = 1 as u32;
pub const REGMAP_ENDIAN_LITTLE: u32 = 2 as u32;
pub const REGMAP_ENDIAN_NATIVE: u32 = 3 as u32;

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct attribute_group {
    _pad_0: [u8; 48],
}
unsafe impl Sync for attribute_group {}
const _: [(); 48] = [(); core::mem::size_of::<attribute_group>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute_group>()];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct boardinfo {
    pub list: list_head, // offset=0
    pub board_info: swr_boardinfo, // offset=16
}
unsafe impl Sync for boardinfo {}
const _: [(); 80] = [(); core::mem::size_of::<boardinfo>()];
const _: [(); 8] = [(); core::mem::align_of::<boardinfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(boardinfo, list)];
const _: [(); 16] = [(); core::mem::offset_of!(boardinfo, board_info)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bus_type {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub r#match: Option<unsafe extern "C" fn(*mut device, *const device_driver) -> i32>, // offset=40
    _pad_1: [u8; 104],
    pub pm: *const dev_pm_ops, // offset=152
    _pad_2: [u8; 8],
}
unsafe impl Sync for bus_type {}
const _: [(); 168] = [(); core::mem::size_of::<bus_type>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(bus_type, name)];
const _: [(); 40] = [(); core::mem::offset_of!(bus_type, r#match)];
const _: [(); 152] = [(); core::mem::offset_of!(bus_type, pm)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    _pad_1: [u8; 128],
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=160
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=168
    pub runtime_idle: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 160] = [(); core::mem::offset_of!(dev_pm_ops, runtime_suspend)];
const _: [(); 168] = [(); core::mem::offset_of!(dev_pm_ops, runtime_resume)];
const _: [(); 176] = [(); core::mem::offset_of!(dev_pm_ops, runtime_idle)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 8],
    pub init_name: *const u8, // offset=80
    pub r#type: *const device_type, // offset=88
    pub bus: *const bus_type, // offset=96
    pub driver: *mut device_driver, // offset=104
    _pad_2: [u8; 600],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 56],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_4: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 80] = [(); core::mem::offset_of!(device, init_name)];
const _: [(); 88] = [(); core::mem::offset_of!(device, r#type)];
const _: [(); 96] = [(); core::mem::offset_of!(device, bus)];
const _: [(); 104] = [(); core::mem::offset_of!(device, driver)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];
const _: [(); 776] = [(); core::mem::offset_of!(device, release)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    pub bus: *const bus_type, // offset=8
    _pad_0: [u8; 40],
    pub probe: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=72
    pub shutdown: Option<unsafe extern "C" fn(*mut device)>, // offset=80
    _pad_2: [u8; 32],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(device_driver, bus)];
const _: [(); 56] = [(); core::mem::offset_of!(device_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(device_driver, remove)];
const _: [(); 80] = [(); core::mem::offset_of!(device_driver, shutdown)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 16],
    pub full_name: *const u8, // offset=16
    _pad_1: [u8; 184],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 16] = [(); core::mem::offset_of!(device_node, full_name)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_type {
    _pad_0: [u8; 8],
    pub groups: *mut *const attribute_group, // offset=8
    pub uevent: Option<unsafe extern "C" fn(*const device, *mut kobj_uevent_env) -> i32>, // offset=16
    _pad_1: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=32
    _pad_2: [u8; 16],
}
unsafe impl Sync for device_type {}
const _: [(); 56] = [(); core::mem::size_of::<device_type>()];
const _: [(); 8] = [(); core::mem::align_of::<device_type>()];
const _: [(); 8] = [(); core::mem::offset_of!(device_type, groups)];
const _: [(); 16] = [(); core::mem::offset_of!(device_type, uevent)];
const _: [(); 32] = [(); core::mem::offset_of!(device_type, release)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct idr {
    pub idr_rt: xarray, // offset=0
    pub idr_base: u32, // offset=16
    pub idr_next: u32, // offset=20
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];
const _: [(); 0] = [(); core::mem::offset_of!(idr, idr_rt)];
const _: [(); 16] = [(); core::mem::offset_of!(idr, idr_base)];
const _: [(); 20] = [(); core::mem::offset_of!(idr, idr_next)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=2592 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobj_uevent_env {
    _pad_0: [u8; 2592],
}
unsafe impl Sync for kobj_uevent_env {}
const _: [(); 2592] = [(); core::mem::size_of::<kobj_uevent_env>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_uevent_env>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex {
    pub owner: atomic64_t, // offset=0
    pub wait_lock: raw_spinlock, // offset=8
    _pad_0: [u8; 4],
    pub first_waiter: *mut mutex_waiter, // offset=16
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];
const _: [(); 0] = [(); core::mem::offset_of!(mutex, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(mutex, wait_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(mutex, first_waiter)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex_waiter { _opaque: [u8; 0] }
unsafe impl Sync for mutex_waiter {}

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pm_message {
    pub event: i32, // offset=0
}
unsafe impl Sync for pm_message {}
const _: [(); 4] = [(); core::mem::size_of::<pm_message>()];
const _: [(); 4] = [(); core::mem::align_of::<pm_message>()];
const _: [(); 0] = [(); core::mem::offset_of!(pm_message, event)];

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

// kernel-abi | clang sizeof=632 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct regmap {
    _pad_0: [u8; 632],
}
unsafe impl Sync for regmap {}
const _: [(); 632] = [(); core::mem::size_of::<regmap>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap>()];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_bus {
    _pad_0: [u8; 8],
    pub write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u64) -> i32>, // offset=8
    pub gather_write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u64, *const core::ffi::c_void, u64) -> i32>, // offset=16
    _pad_1: [u8; 32],
    pub read: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u64, *mut core::ffi::c_void, u64) -> i32>, // offset=56
    _pad_2: [u8; 36],
    pub reg_format_endian_default: u32, // offset=100
    pub val_format_endian_default: u32, // offset=104
    _pad_3: [u8; 20],
}
unsafe impl Sync for regmap_bus {}
const _: [(); 128] = [(); core::mem::size_of::<regmap_bus>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_bus>()];
const _: [(); 8] = [(); core::mem::offset_of!(regmap_bus, write)];
const _: [(); 16] = [(); core::mem::offset_of!(regmap_bus, gather_write)];
const _: [(); 56] = [(); core::mem::offset_of!(regmap_bus, read)];
const _: [(); 100] = [(); core::mem::offset_of!(regmap_bus, reg_format_endian_default)];
const _: [(); 104] = [(); core::mem::offset_of!(regmap_bus, val_format_endian_default)];

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct regmap_config {
    _pad_0: [u8; 328],
}
unsafe impl Sync for regmap_config {}
const _: [(); 328] = [(); core::mem::size_of::<regmap_config>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_config>()];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_boardinfo {
    pub name: [u8; 32], // offset=0
    pub bus_num: i32, // offset=32
    _pad_0: [u8; 4],
    pub addr: u64, // offset=40
    pub of_node: *mut device_node, // offset=48
    pub swr_slave: *mut swr_device, // offset=56
}
unsafe impl Sync for swr_boardinfo {}
const _: [(); 64] = [(); core::mem::size_of::<swr_boardinfo>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_boardinfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_boardinfo, name)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_boardinfo, bus_num)];
const _: [(); 40] = [(); core::mem::offset_of!(swr_boardinfo, addr)];
const _: [(); 48] = [(); core::mem::offset_of!(swr_boardinfo, of_node)];
const _: [(); 56] = [(); core::mem::offset_of!(swr_boardinfo, swr_slave)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct swr_dev_frame_config {
    _pad_0: [u8; 8],
}
unsafe impl Sync for swr_dev_frame_config {}
const _: [(); 8] = [(); core::mem::size_of::<swr_dev_frame_config>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_dev_frame_config>()];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_device {
    pub name: [u8; 32], // offset=0
    pub master: *mut swr_master, // offset=32
    _pad_0: [u8; 8],
    pub dev_list: list_head, // offset=48
    pub dev_num: u8, // offset=64
    _pad_1: [u8; 7],
    pub dev: device, // offset=72
    pub addr: u64, // offset=896
    pub group_id: u8, // offset=904
    pub paging_support: bool, // offset=905
    _pad_2: [u8; 16],
    pub g_scp1_val: u8, // offset=922
    pub g_scp2_val: u8, // offset=923
    _pad_3: [u8; 4],
}
unsafe impl Sync for swr_device {}
const _: [(); 928] = [(); core::mem::size_of::<swr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_device, name)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_device, master)];
const _: [(); 48] = [(); core::mem::offset_of!(swr_device, dev_list)];
const _: [(); 64] = [(); core::mem::offset_of!(swr_device, dev_num)];
const _: [(); 72] = [(); core::mem::offset_of!(swr_device, dev)];
const _: [(); 896] = [(); core::mem::offset_of!(swr_device, addr)];
const _: [(); 904] = [(); core::mem::offset_of!(swr_device, group_id)];
const _: [(); 905] = [(); core::mem::offset_of!(swr_device, paging_support)];
const _: [(); 922] = [(); core::mem::offset_of!(swr_device, g_scp1_val)];
const _: [(); 923] = [(); core::mem::offset_of!(swr_device, g_scp2_val)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct swr_device_id {
    pub name: [u8; 32], // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for swr_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<swr_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_device_id, name)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_driver {
    pub probe: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=8
    pub shutdown: Option<unsafe extern "C" fn(*mut swr_device)>, // offset=16
    pub suspend: Option<unsafe extern "C" fn(*mut swr_device, pm_message) -> i32>, // offset=24
    pub resume: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=32
    pub device_up: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=40
    pub device_down: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=48
    pub reset_device: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=56
    pub driver: device_driver, // offset=64
    pub id_table: *const swr_device_id, // offset=216
}
unsafe impl Sync for swr_driver {}
const _: [(); 224] = [(); core::mem::size_of::<swr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(swr_driver, shutdown)];
const _: [(); 24] = [(); core::mem::offset_of!(swr_driver, suspend)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_driver, resume)];
const _: [(); 40] = [(); core::mem::offset_of!(swr_driver, device_up)];
const _: [(); 48] = [(); core::mem::offset_of!(swr_driver, device_down)];
const _: [(); 56] = [(); core::mem::offset_of!(swr_driver, reset_device)];
const _: [(); 64] = [(); core::mem::offset_of!(swr_driver, driver)];
const _: [(); 216] = [(); core::mem::offset_of!(swr_driver, id_table)];

// kernel-abi | clang sizeof=8400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_master {
    pub dev: device, // offset=0
    pub list: list_head, // offset=824
    pub bus_num: u32, // offset=840
    _pad_0: [u8; 4],
    pub mlock: mutex, // offset=848
    pub devices: list_head, // offset=872
    _pad_1: [u8; 7392],
    pub port_txn: *mut *mut swr_params, // offset=8280
    _pad_2: [u8; 8],
    pub last_tid: u8, // offset=8296
    _pad_3: [u8; 2],
    pub gr_sid: u8, // offset=8299
    _pad_4: [u8; 4],
    pub connect_port: Option<unsafe extern "C" fn(*mut swr_master, *mut swr_params) -> i32>, // offset=8304
    pub disconnect_port: Option<unsafe extern "C" fn(*mut swr_master, *mut swr_params) -> i32>, // offset=8312
    pub read: Option<unsafe extern "C" fn(*mut swr_master, u8, u16, *mut core::ffi::c_void, u32) -> i32>, // offset=8320
    pub write: Option<unsafe extern "C" fn(*mut swr_master, u8, u16, *const core::ffi::c_void) -> i32>, // offset=8328
    pub bulk_write: Option<unsafe extern "C" fn(*mut swr_master, u8, *mut core::ffi::c_void, *const core::ffi::c_void, u64) -> i32>, // offset=8336
    pub get_logical_dev_num: Option<unsafe extern "C" fn(*mut swr_master, u64, *mut u8) -> i32>, // offset=8344
    pub init_port_params: Option<unsafe extern "C" fn(*mut swr_master, u32, u32, *mut swr_dev_frame_config) -> i32>, // offset=8352
    pub slvdev_datapath_control: Option<unsafe extern "C" fn(*mut swr_master, bool) -> i32>, // offset=8360
    pub remove_from_group: Option<unsafe extern "C" fn(*mut swr_master) -> bool>, // offset=8368
    pub device_wakeup_vote: Option<unsafe extern "C" fn(*mut swr_master)>, // offset=8376
    pub device_wakeup_unvote: Option<unsafe extern "C" fn(*mut swr_master)>, // offset=8384
    _pad_5: [u8; 8],
}
unsafe impl Sync for swr_master {}
const _: [(); 8400] = [(); core::mem::size_of::<swr_master>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_master>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_master, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(swr_master, list)];
const _: [(); 840] = [(); core::mem::offset_of!(swr_master, bus_num)];
const _: [(); 848] = [(); core::mem::offset_of!(swr_master, mlock)];
const _: [(); 872] = [(); core::mem::offset_of!(swr_master, devices)];
const _: [(); 8280] = [(); core::mem::offset_of!(swr_master, port_txn)];
const _: [(); 8296] = [(); core::mem::offset_of!(swr_master, last_tid)];
const _: [(); 8299] = [(); core::mem::offset_of!(swr_master, gr_sid)];
const _: [(); 8304] = [(); core::mem::offset_of!(swr_master, connect_port)];
const _: [(); 8312] = [(); core::mem::offset_of!(swr_master, disconnect_port)];
const _: [(); 8320] = [(); core::mem::offset_of!(swr_master, read)];
const _: [(); 8328] = [(); core::mem::offset_of!(swr_master, write)];
const _: [(); 8336] = [(); core::mem::offset_of!(swr_master, bulk_write)];
const _: [(); 8344] = [(); core::mem::offset_of!(swr_master, get_logical_dev_num)];
const _: [(); 8352] = [(); core::mem::offset_of!(swr_master, init_port_params)];
const _: [(); 8360] = [(); core::mem::offset_of!(swr_master, slvdev_datapath_control)];
const _: [(); 8368] = [(); core::mem::offset_of!(swr_master, remove_from_group)];
const _: [(); 8376] = [(); core::mem::offset_of!(swr_master, device_wakeup_vote)];
const _: [(); 8384] = [(); core::mem::offset_of!(swr_master, device_wakeup_unvote)];

// kernel-abi | clang sizeof=116 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_params {
    pub tid: u8, // offset=0
    pub dev_num: u8, // offset=1
    pub num_port: u8, // offset=2
    pub port_id: [u8; 14], // offset=3
    pub num_ch: [u8; 14], // offset=17
    _pad_0: [u8; 1],
    pub ch_rate: [u32; 14], // offset=32
    pub ch_en: [u8; 14], // offset=88
    pub port_type: [u8; 14], // offset=102
}
unsafe impl Sync for swr_params {}
const _: [(); 116] = [(); core::mem::size_of::<swr_params>()];
const _: [(); 4] = [(); core::mem::align_of::<swr_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_params, tid)];
const _: [(); 1] = [(); core::mem::offset_of!(swr_params, dev_num)];
const _: [(); 2] = [(); core::mem::offset_of!(swr_params, num_port)];
const _: [(); 3] = [(); core::mem::offset_of!(swr_params, port_id)];
const _: [(); 17] = [(); core::mem::offset_of!(swr_params, num_ch)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_params, ch_rate)];
const _: [(); 88] = [(); core::mem::offset_of!(swr_params, ch_en)];
const _: [(); 102] = [(); core::mem::offset_of!(swr_params, port_type)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xarray {
    pub xa_lock: spinlock, // offset=0
    pub xa_flags: u32, // offset=4
    pub xa_head: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for xarray {}
const _: [(); 16] = [(); core::mem::size_of::<xarray>()];
const _: [(); 8] = [(); core::mem::align_of::<xarray>()];
const _: [(); 0] = [(); core::mem::offset_of!(xarray, xa_lock)];
const _: [(); 4] = [(); core::mem::offset_of!(xarray, xa_flags)];
const _: [(); 8] = [(); core::mem::offset_of!(xarray, xa_head)];

