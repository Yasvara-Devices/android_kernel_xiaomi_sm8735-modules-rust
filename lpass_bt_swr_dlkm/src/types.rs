// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct blocking_notifier_head {
    pub rwsem: rw_semaphore, // offset=0
    pub head: *mut notifier_block, // offset=32
}
unsafe impl Sync for blocking_notifier_head {}
const _: [(); 40] = [(); core::mem::size_of::<blocking_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<blocking_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(blocking_notifier_head, rwsem)];
const _: [(); 32] = [(); core::mem::offset_of!(blocking_notifier_head, head)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 96],
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=160
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=168
    pub runtime_idle: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];
const _: [(); 160] = [(); core::mem::offset_of!(dev_pm_ops, runtime_suspend)];
const _: [(); 168] = [(); core::mem::offset_of!(dev_pm_ops, runtime_resume)];
const _: [(); 176] = [(); core::mem::offset_of!(dev_pm_ops, runtime_idle)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 640],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 24],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_1: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 200],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_node, name)];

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

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_bt_swr_ctrl_data {
    pub lpass_bt_swr_pdev: *mut platform_device, // offset=0
}
unsafe impl Sync for lpass_bt_swr_ctrl_data {}
const _: [(); 8] = [(); core::mem::size_of::<lpass_bt_swr_ctrl_data>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_bt_swr_ctrl_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_data, lpass_bt_swr_pdev)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_bt_swr_ctrl_platform_data {
    pub handle: *mut core::ffi::c_void, // offset=0
    pub read: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=8
    pub write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>, // offset=16
    pub bulk_write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>, // offset=24
    pub clk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=32
    pub core_vote: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=40
    pub handle_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>, // offset=48
}
unsafe impl Sync for lpass_bt_swr_ctrl_platform_data {}
const _: [(); 56] = [(); core::mem::size_of::<lpass_bt_swr_ctrl_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_bt_swr_ctrl_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, read)];
const _: [(); 16] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, write)];
const _: [(); 24] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, bulk_write)];
const _: [(); 32] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, clk)];
const _: [(); 40] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, core_vote)];
const _: [(); 48] = [(); core::mem::offset_of!(lpass_bt_swr_ctrl_platform_data, handle_irq)];

// module-local | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_bt_swr_priv {
    pub dev: *mut device, // offset=0
    pub vote_lock: mutex, // offset=8
    pub swr_clk_lock: mutex, // offset=32
    pub ssr_lock: mutex, // offset=56
    pub dev_up: bool, // offset=80
    pub initial_boot: bool, // offset=81
    _pad_0: [u8; 6],
    pub lpass_core_hw_vote: *mut clk, // offset=88
    pub lpass_audio_hw_vote: *mut clk, // offset=96
    pub core_hw_vote_count: i32, // offset=104
    pub core_audio_vote_count: i32, // offset=108
    pub swr_clk_users: i32, // offset=112
    _pad_1: [u8; 4],
    pub clk_handle: *mut clk, // offset=120
    pub clk_handle_2x: *mut clk, // offset=128
    pub swr_ctrl_data: *mut lpass_bt_swr_ctrl_data, // offset=136
    pub swr_plat_data: lpass_bt_swr_ctrl_platform_data, // offset=144
    pub lpass_bt_swr_add_child_devices_work: work_struct, // offset=200
    pub pdev_child_devices: [*mut platform_device; 1], // offset=232
    pub child_count: i32, // offset=240
    _pad_2: [u8; 4],
    pub bt_swr_gpio_p: *mut device_node, // offset=248
    pub entry: *mut snd_info_entry, // offset=256
    pub version_entry: *mut snd_info_entry, // offset=264
    pub notifier: blocking_notifier_head, // offset=272
    pub clk_dev: *mut device, // offset=312
}
unsafe impl Sync for lpass_bt_swr_priv {}
const _: [(); 320] = [(); core::mem::size_of::<lpass_bt_swr_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_bt_swr_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_bt_swr_priv, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_bt_swr_priv, vote_lock)];
const _: [(); 32] = [(); core::mem::offset_of!(lpass_bt_swr_priv, swr_clk_lock)];
const _: [(); 56] = [(); core::mem::offset_of!(lpass_bt_swr_priv, ssr_lock)];
const _: [(); 80] = [(); core::mem::offset_of!(lpass_bt_swr_priv, dev_up)];
const _: [(); 81] = [(); core::mem::offset_of!(lpass_bt_swr_priv, initial_boot)];
const _: [(); 88] = [(); core::mem::offset_of!(lpass_bt_swr_priv, lpass_core_hw_vote)];
const _: [(); 96] = [(); core::mem::offset_of!(lpass_bt_swr_priv, lpass_audio_hw_vote)];
const _: [(); 104] = [(); core::mem::offset_of!(lpass_bt_swr_priv, core_hw_vote_count)];
const _: [(); 108] = [(); core::mem::offset_of!(lpass_bt_swr_priv, core_audio_vote_count)];
const _: [(); 112] = [(); core::mem::offset_of!(lpass_bt_swr_priv, swr_clk_users)];
const _: [(); 120] = [(); core::mem::offset_of!(lpass_bt_swr_priv, clk_handle)];
const _: [(); 128] = [(); core::mem::offset_of!(lpass_bt_swr_priv, clk_handle_2x)];
const _: [(); 136] = [(); core::mem::offset_of!(lpass_bt_swr_priv, swr_ctrl_data)];
const _: [(); 144] = [(); core::mem::offset_of!(lpass_bt_swr_priv, swr_plat_data)];
const _: [(); 200] = [(); core::mem::offset_of!(lpass_bt_swr_priv, lpass_bt_swr_add_child_devices_work)];
const _: [(); 232] = [(); core::mem::offset_of!(lpass_bt_swr_priv, pdev_child_devices)];
const _: [(); 240] = [(); core::mem::offset_of!(lpass_bt_swr_priv, child_count)];
const _: [(); 248] = [(); core::mem::offset_of!(lpass_bt_swr_priv, bt_swr_gpio_p)];
const _: [(); 256] = [(); core::mem::offset_of!(lpass_bt_swr_priv, entry)];
const _: [(); 264] = [(); core::mem::offset_of!(lpass_bt_swr_priv, version_entry)];
const _: [(); 272] = [(); core::mem::offset_of!(lpass_bt_swr_priv, notifier)];
const _: [(); 312] = [(); core::mem::offset_of!(lpass_bt_swr_priv, clk_dev)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct notifier_block {
    _pad_0: [u8; 24],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rw_semaphore {
    _pad_0: [u8; 32],
}
unsafe impl Sync for rw_semaphore {}
const _: [(); 32] = [(); core::mem::size_of::<rw_semaphore>()];
const _: [(); 8] = [(); core::mem::align_of::<rw_semaphore>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_ops {
    pub enable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub disable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for snd_event_ops {}
const _: [(); 16] = [(); core::mem::size_of::<snd_event_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_event_ops, enable)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_event_ops, disable)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_info_entry { _opaque: [u8; 0] }
unsafe impl Sync for snd_info_entry {}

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

